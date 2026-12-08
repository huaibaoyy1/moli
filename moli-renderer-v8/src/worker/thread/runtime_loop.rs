use super::bootstrap::*;
use super::*;

/// 在所属线程处理消息、微任务与资源完成；参数为已启动Worker状态，无返回值，关闭时销毁全部所属资源。
pub(super) async fn run(state: WorkerExecutionState) {
    let WorkerExecutionState {
        mut worker_isolate,
        clock_participant,
        page_clock,
        context,
        state,
        module_graph_fetch_tx,
        mut module_graph_fetch_rx,
        mut module_evaluation_rx,
        mut worker_runtime_wake_rx,
        worker_timer_queues,
        mut fetch_completion_rx,
        mut xhr_completion_rx,
        mut websocket_event_rx,
        mut webcrypto_completion_rx,
        mut opfs_completion_rx,
        mut pending_bootstrap_messages,
        mut pending_module_bootstrap,
        mut bootstrap_completion,
        script_url,
        mut rx,
        parent_tx,
        isolate_handle,
        termination_requested,
        inspector_task_runner,
        resource_owner_id,
        service_worker_worker_client,
    } = state;
    // ── Event loop ─────────────────────────────────────────────────────────
    // Process incoming messages and timers until closed or terminated.
    let mut active_timers: Vec<ActiveTimer> = Vec::new();
    let mut clock_executed=0;
    let mut suspended_wake = None;

    enum WorkerLoopWake {
        Message(Option<WorkerMessage>),
        Fetch(Option<WorkerFetchEvent>),
        Xhr(Option<WorkerXhrCompletion>),
        ModuleGraphFetch(Option<Box<WorkerModuleGraphFetchCompletion>>),
        ModuleEvaluation(Option<WorkerModuleEvaluationCompletion>),
        ModuleRuntime,
        IndexedDb,
        RuntimeWake(Option<()>),
        WebSocket(Option<moli_websocket::Event>),
        WebCrypto(Option<WorkerWebCryptoCompletion>),
        Opfs(Option<WorkerOpfsCompletion>),
        Timer,
    }

    loop {
        if termination_requested.load(Ordering::Acquire) {
            trace!(url = %script_url, "worker termination won before the next task");
            break;
        }
        if page_clock.is_host_paused() {
            if let Some(participant) = &clock_participant { participant.publish(None, clock_executed); }
            clock_executed = 0;
            tokio::select! {
                wake = worker_runtime_wake_rx.recv() => { if wake.is_none() { break; } }
                message = rx.recv() => match message {
                    None | Some(WorkerMessage::Terminate) => break,
                    Some(message) => pending_bootstrap_messages.push_back(message),
                }
            }
            continue;
        }
        drain_worker_file_reader_queue(worker_isolate.worker_isolate_mut(), &context);

        if state.borrow().closed {
            trace!(url = %script_url, "worker closed via self.close()");
            break;
        }

        super::timers::update(&worker_timer_queues, &mut active_timers);

        super::timers::reconcile(&worker_timer_queues,&mut active_timers);
        let logical_deadline=active_timers.iter().filter(|timer|worker_timer_queues.metadata(timer.id).is_some_and(|timer|timer.logical && timer.paused.is_none())).map(|timer|timer.next_fire).min();
        let ready_port_tasks = pending_module_bootstrap.is_none() && state.borrow().message_port_delivery_tasks.has_ready();
        let barrier_deadline=if !rx.is_empty() || !pending_bootstrap_messages.is_empty() || ready_port_tasks { Some(page_clock.now_instant()) } else { logical_deadline };
        if let Some(participant)=&clock_participant { participant.publish(barrier_deadline,clock_executed); } clock_executed=0;
        let ready_clock_timer=active_timers.iter().any(|timer|worker_timer_queues.metadata(timer.id).is_some_and(|metadata|metadata.paused.is_none() && if metadata.logical { (page_clock.is_advancing() || !page_clock.is_frozen()) && timer.next_fire<=page_clock.now_instant() } else { timer.next_fire<=Instant::now() }));
        let nearest_timer=active_timers.iter().filter_map(|timer| { let metadata=worker_timer_queues.metadata(timer.id)?;if metadata.paused.is_some() { None } else if metadata.logical { page_clock.real_deadline(timer.next_fire) } else { Some(timer.next_fire) } }).min().map(tokio::time::Instant::from_std);
        let has_pending_module_runtime_activity = worker_has_pending_module_runtime_activity(
            worker_isolate.worker_isolate_mut(),
            &context,
        );
        let has_runnable_module_runtime_activity = worker_has_runnable_module_runtime_activity(
            worker_isolate.worker_isolate_mut(),
            &context,
        );
        let has_pending_indexed_db_tasks =
            worker_has_pending_indexed_db_tasks(worker_isolate.worker_isolate_mut(), &context);

        let next_message = async {
            if ready_port_tasks {
                // 先获取调度预算，只有此分支被选中才取出等待任务。
                tokio::task::consume_budget().await;
                state.borrow_mut().message_port_delivery_tasks.take_ready()
            } else {
                rx.recv().await
            }
        };
        // Wait for either a message, a fetch completion, or a timer.
        let wake = if let Some(wake) = suspended_wake.take() { wake } else if ready_clock_timer { WorkerLoopWake::Timer } else if !ready_port_tasks && pending_module_bootstrap.is_none()
            && let Some(message) = pending_bootstrap_messages.pop_front()
        {
            WorkerLoopWake::Message(Some(message))
        } else if has_runnable_module_runtime_activity {
            WorkerLoopWake::ModuleRuntime
        } else if let Some(deadline) = nearest_timer {
            tokio::select! {
                msg = next_message => WorkerLoopWake::Message(msg),
                completion = fetch_completion_rx.recv() => WorkerLoopWake::Fetch(completion),
                completion = xhr_completion_rx.recv() => WorkerLoopWake::Xhr(completion),
                completion = module_graph_fetch_rx.recv() => WorkerLoopWake::ModuleGraphFetch(completion.map(Box::new)),
                completion = module_evaluation_rx.recv() => WorkerLoopWake::ModuleEvaluation(completion),
                wake = worker_runtime_wake_rx.recv() => WorkerLoopWake::RuntimeWake(wake),
                event = websocket_event_rx.recv() => WorkerLoopWake::WebSocket(event),
                completion = webcrypto_completion_rx.recv() => WorkerLoopWake::WebCrypto(completion),
                completion = opfs_completion_rx.recv() => WorkerLoopWake::Opfs(completion),
                _ = async {}, if has_pending_indexed_db_tasks => WorkerLoopWake::IndexedDb,
                _ = tokio::time::sleep_until(deadline) => WorkerLoopWake::Timer,
            }
        } else {
            tokio::select! {
                msg = next_message => WorkerLoopWake::Message(msg),
                completion = fetch_completion_rx.recv() => WorkerLoopWake::Fetch(completion),
                completion = xhr_completion_rx.recv() => WorkerLoopWake::Xhr(completion),
                completion = module_graph_fetch_rx.recv() => WorkerLoopWake::ModuleGraphFetch(completion.map(Box::new)),
                completion = module_evaluation_rx.recv() => WorkerLoopWake::ModuleEvaluation(completion),
                wake = worker_runtime_wake_rx.recv() => WorkerLoopWake::RuntimeWake(wake),
                event = websocket_event_rx.recv() => WorkerLoopWake::WebSocket(event),
                completion = webcrypto_completion_rx.recv() => WorkerLoopWake::WebCrypto(completion),
                completion = opfs_completion_rx.recv() => WorkerLoopWake::Opfs(completion),
                _ = async {}, if has_pending_indexed_db_tasks => WorkerLoopWake::IndexedDb,
            }
        };

        // `MessagePortWake` and `Terminate` can be sent through different
        // clones of the worker channel. The explicit lifecycle bit, rather
        // than cross-sender queue order, decides whether the selected task is
        // still allowed to enter V8.
        if termination_requested.load(Ordering::Acquire) {
            trace!(url = %script_url, "worker termination discarded a selected task");
            break;
        }

        if page_clock.is_host_paused() { suspended_wake = Some(wake); continue; }
        // Process wake if any.
        match wake {
            WorkerLoopWake::Message(Some(WorkerMessage::ControlTimers { action, id, response_tx })) => {
                if response_tx.is_closed() { continue; }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                let _ = response_tx.send(crate::worker::timer_control::execute(scope, action, id));
            }
            WorkerLoopWake::Message(Some(WorkerMessage::CancelEvaluations)) => {
                worker_isolate.poll_executions(&context);
            }
            #[cfg(test)]
            WorkerLoopWake::Message(Some(WorkerMessage::ExecutionQueueLength(response))) => {
                let _ = response.send(worker_isolate.execution_queue_length());
            }
            WorkerLoopWake::Message(Some(WorkerMessage::Evaluate {
                expression,
                await_promise,
                response_tx,
            })) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(WorkerMessage::Evaluate {
                        expression,
                        await_promise,
                        response_tx,
                    });
                    continue;
                }
                worker_isolate.evaluate(&context, &expression, await_promise, response_tx);
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::Post(payload))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(WorkerMessage::Post(payload));
                    continue;
                }
                dispatch_message_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &payload,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::MessagePortWake(port_id, task))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(WorkerMessage::MessagePortWake(port_id, task));
                    continue;
                }
                let execution_terminated = dispatch_message_port_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    port_id,
                    task,
                    &parent_tx,
                    &script_url,
                );
                if execution_terminated || termination_requested.load(Ordering::Acquire) {
                    trace!(url = %script_url, "worker termination interrupted MessagePort delivery");
                    break;
                }
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SharedWorkerConnect(port_id))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::SharedWorkerConnect(port_id));
                    continue;
                }
                dispatch_shared_worker_connect_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    port_id,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::BroadcastChannelWake(channel_id))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::BroadcastChannelWake(channel_id));
                    continue;
                }
                dispatch_broadcast_channel_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    channel_id,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerLifecycleEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerLifecycleEvent(event));
                    continue;
                }
                dispatch_service_worker_lifecycle_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerFetchEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerFetchEvent(event));
                    continue;
                }
                dispatch_service_worker_fetch_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerNavigationPreloadResponseStarted(started),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerNavigationPreloadResponseStarted(started),
                    );
                    continue;
                }
                start_service_worker_navigation_preload_response(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *started,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerNavigationPreloadStreamChunk(chunk),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerNavigationPreloadStreamChunk(chunk),
                    );
                    continue;
                }
                enqueue_service_worker_navigation_preload_stream_chunk(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    chunk,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerNavigationPreloadStreamFinished(finished),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerNavigationPreloadStreamFinished(finished),
                    );
                    continue;
                }
                finish_service_worker_navigation_preload_stream(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *finished,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerNavigationPreloadFailure(failure),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerNavigationPreloadFailure(failure),
                    );
                    continue;
                }
                fail_service_worker_navigation_preload_response(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *failure,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerFetchStreamCancel {
                event_id,
                body_source_id,
            })) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerFetchStreamCancel {
                            event_id,
                            body_source_id,
                        },
                    );
                    continue;
                }
                cancel_service_worker_fetch_stream(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    event_id,
                    body_source_id,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerFetchRequestSignalAbort { event_id, reason },
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerFetchRequestSignalAbort { event_id, reason },
                    );
                    continue;
                }
                abort_service_worker_fetch_request_signal(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    event_id,
                    reason,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerMessageEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerMessageEvent(event));
                    continue;
                }
                dispatch_service_worker_message_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerNotificationEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerNotificationEvent(event));
                    continue;
                }
                dispatch_service_worker_notification_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerPushEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerPushEvent(event));
                    continue;
                }
                dispatch_service_worker_push_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerSyncEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerSyncEvent(event));
                    continue;
                }
                dispatch_service_worker_sync_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerPeriodicSyncEvent(event))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerPeriodicSyncEvent(event));
                    continue;
                }
                dispatch_service_worker_periodic_sync_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    *event,
                    &parent_tx,
                    &script_url,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerControllerChange)) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerControllerChange);
                    continue;
                }
                dispatch_service_worker_controller_change_event(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                );
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerClientQueryResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerClientQueryResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_client_query_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerClientNavigateResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerClientNavigateResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_client_navigate_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerClientFocusResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerClientFocusResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_client_focus_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerClientsOpenWindowResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerClientsOpenWindowResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_clients_open_window_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerShowNotificationResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerShowNotificationResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_show_notification_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerGetNotificationsResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerGetNotificationsResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_get_notifications_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerSyncRegistrationResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerSyncRegistrationResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_sync_registration_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerSyncGetTagsResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerSyncGetTagsResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_sync_get_tags_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerPeriodicSyncRegistrationResult(result),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerPeriodicSyncRegistrationResult(result),
                    );
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_periodic_sync_registration_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerPeriodicSyncGetTagsResult(result),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerPeriodicSyncGetTagsResult(result),
                    );
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_periodic_sync_get_tags_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerPeriodicSyncUnregistrationResult(result),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerPeriodicSyncUnregistrationResult(result),
                    );
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_periodic_sync_unregistration_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerPushSubscribeResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerPushSubscribeResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_push_subscribe_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::ServiceWorkerPushGetSubscriptionResult(result),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::ServiceWorkerPushGetSubscriptionResult(result),
                    );
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_push_get_subscription_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ServiceWorkerPushUnsubscribeResult(
                result,
            ))) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ServiceWorkerPushUnsubscribeResult(result));
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_service_worker_push_unsubscribe_result(scope, &state, result);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::DispatchPendingPromiseRejections)) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::DispatchPendingPromiseRejections);
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                dispatch_queued_worker_promise_rejections(scope);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(
                WorkerMessage::DispatchContentSecurityPolicyViolation(violation),
            )) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages.push_back(
                        WorkerMessage::DispatchContentSecurityPolicyViolation(violation),
                    );
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                super::super::global_scope::dispatch_worker_csp_violation_event_for_state(
                    scope, &state, &violation,
                );
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::NestedWorkerEvent {
                worker_id,
                message,
            })) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::NestedWorkerEvent { worker_id, message });
                    continue;
                }
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                let result = dispatch_nested_worker_event(scope, &state, worker_id, &message);
                if let Some(error) = result.unhandled_error && !crate::worker::worker_termination_requested(scope) {
                    let global = ctx.global(scope);
                    let report = V8ExceptionReport {
                        summary: error.message,
                        source: Some(error.filename),
                        line: Some(error.lineno as usize),
                        column: Some(error.colno as usize),
                        source_line: None,
                        stack: None,
                        callback_context: None,
                        exception: None,
                    };
                    if !dispatch_worker_error_event(scope, global, &report, None, &script_url)
                        && !crate::worker::worker_termination_requested(scope)
                    {
                        report_exception_to_parent(
                            &report,
                            &script_url,
                            error.event_kind,
                            &parent_tx,
                        );
                    }
                }
                if result.dispatched {
                    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(
                        scope,
                    );
                    drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
                }
            }
            WorkerLoopWake::Message(Some(WorkerMessage::RunEnvironmentNotification)) => {
                if let Some(invalidation) = inspector_task_runner.claim_environment_for_owner() {
                    invalidation.notify_isolate(worker_isolate.worker_isolate_mut());
                }
            }
            #[cfg(feature = "devtools-protocol")]
            WorkerLoopWake::Message(Some(WorkerMessage::RunInspectorTask(mode))) => {
                if let Some(task) = inspector_task_runner.claim_task(mode) {
                    dispatch_worker_inspector_task(
                        &mut worker_isolate,
                        &context,
                        task,
                        &state,
                        &module_graph_fetch_tx,
                    );
                }
                if mode == WorkerInspectorTaskMode::Interrupt {
                    inspector_task_runner.request_interrupt_if_needed();
                }
            }
            #[cfg(test)]
            WorkerLoopWake::Message(Some(WorkerMessage::ResourceOwnerSlotDiagnostics {
                response_tx,
            })) => {
                if pending_module_bootstrap.is_some() {
                    pending_bootstrap_messages
                        .push_back(WorkerMessage::ResourceOwnerSlotDiagnostics { response_tx });
                    continue;
                }
                let result = worker_resource_owner_slot_diagnostics(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                );
                let _ = response_tx.send(result);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SetExtraHttpHeaders(headers))) => {
                let (loader, headers_for_loader) = {
                    let mut state = state.borrow_mut();
                    state.extra_http_headers = headers;
                    (state.loader.clone(), state.extra_http_headers.clone())
                };
                loader
                    .request_client()
                    .set_extra_http_headers(&headers_for_loader);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SetNetworkOffline(offline))) => {
                let loader = {
                    let mut state = state.borrow_mut();
                    state.network_offline = offline;
                    state.loader.clone()
                };
                loader.request_client().set_network_offline(offline);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SetCacheDisabled(disabled))) => {
                state
                    .borrow()
                    .loader
                    .request_client()
                    .set_cache_disabled(disabled);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SetBlockedUrlPatterns(patterns))) => {
                let (loader, patterns_for_loader) = {
                    let mut state = state.borrow_mut();
                    state.blocked_url_patterns = patterns;
                    (state.loader.clone(), state.blocked_url_patterns.clone())
                };
                loader
                    .request_client()
                    .set_blocked_url_patterns(&patterns_for_loader);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::SetFetchSubresourceInterception {
                enabled,
                resource_type,
            })) => {
                let mut state = state.borrow_mut();
                state.fetch_subresource_interception_enabled = enabled;
                state.fetch_subresource_interception_resource_type = resource_type;
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ContinuePendingFetch(request))) => {
                continue_pending_worker_fetch(&state, request);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ContinuePendingXhr(request))) => {
                continue_pending_worker_xhr(&state, request);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ContinuePendingCspReport(request))) => {
                continue_pending_worker_csp_report(&state, request);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ContinuePendingFetchResponse {
                request,
                response_code,
                response_headers,
            })) => {
                continue_pending_worker_fetch_response(
                    &state,
                    request,
                    response_code,
                    response_headers,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::ContinuePendingXhrResponse {
                request,
                response_code,
                response_headers,
            })) => {
                continue_pending_worker_xhr_response(
                    &state,
                    request,
                    response_code,
                    response_headers,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingFetch {
                request,
                error_text,
            })) => {
                fail_pending_worker_fetch(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingXhr {
                request,
                error_text,
            })) => {
                fail_pending_worker_xhr(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingCspReport {
                request,
                error_text,
            })) => {
                fail_pending_worker_csp_report(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingFetchAuth {
                request,
                error_text,
            })) => {
                fail_pending_worker_fetch_auth(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingXhrAuth {
                request,
                error_text,
            })) => {
                fail_pending_worker_xhr_auth(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingFetchResponse {
                request,
                error_text,
            })) => {
                fail_pending_worker_fetch_response(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FailPendingXhrResponse {
                request,
                error_text,
            })) => {
                fail_pending_worker_xhr_response(&state, request, error_text);
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FulfillPendingFetch {
                request,
                response_code,
                response_headers,
                response_body,
            })) => {
                fulfill_pending_worker_fetch(
                    &state,
                    request,
                    response_code,
                    response_headers,
                    response_body,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FulfillPendingXhr {
                request,
                response_code,
                response_headers,
                response_body,
            })) => {
                fulfill_pending_worker_xhr(
                    &state,
                    request,
                    response_code,
                    response_headers,
                    response_body,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FulfillPendingCspReport {
                request,
                response_code,
                response_headers,
                response_body,
            })) => {
                fulfill_pending_worker_csp_report(
                    &state,
                    request,
                    response_code,
                    response_headers,
                    response_body,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FulfillPendingFetchResponse {
                request,
                response_code,
                response_headers,
                response_body,
            })) => {
                fulfill_pending_worker_fetch_response(
                    &state,
                    request,
                    response_code,
                    response_headers,
                    response_body,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::FulfillPendingXhrResponse {
                request,
                response_code,
                response_headers,
                response_body,
            })) => {
                fulfill_pending_worker_xhr_response(
                    &state,
                    request,
                    response_code,
                    response_headers,
                    response_body,
                );
            }
            WorkerLoopWake::Message(Some(WorkerMessage::Terminate)) => {
                trace!(url = %script_url, "worker terminated by parent");
                break;
            }
            WorkerLoopWake::Message(None)
                if nearest_timer.is_none()
                    && !has_pending_indexed_db_tasks
                    && pending_module_bootstrap.is_none()
                    && !has_pending_module_runtime_activity
                    && !worker_has_pending_async(&state) =>
            {
                trace!(url = %script_url, "worker channel closed");
                break;
            }
            WorkerLoopWake::Message(None) | WorkerLoopWake::Timer => {
                // No message, but we might have timers or pending async work to process.
            }
            WorkerLoopWake::ModuleRuntime => {
                drain_worker_dynamic_module_imports_for_context(
                    worker_isolate.worker_isolate_mut(),
                    &context,
                    &state,
                    &module_graph_fetch_tx,
                );
            }
            WorkerLoopWake::IndexedDb => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                flush_one_worker_indexed_db_task(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::RuntimeWake(Some(())) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                if crate::context_bootstrap::indexed_db_has_pending_tasks(scope) {
                    flush_one_worker_indexed_db_task(scope, &state, &module_graph_fetch_tx);
                } else {
                    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(
                        scope,
                    );
                    drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
                }
            }
            WorkerLoopWake::RuntimeWake(None) => {
                // The platform registration owns the sender until isolate
                // cleanup; if it is gone, other wake sources can still drive
                // shutdown and pending work.
            }
            WorkerLoopWake::Fetch(Some(completion)) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_worker_fetch_completion(scope, &state, completion);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Fetch(None)
                if nearest_timer.is_none()
                    && !has_pending_indexed_db_tasks
                    && pending_module_bootstrap.is_none()
                    && !has_pending_module_runtime_activity
                    && !worker_has_pending_async(&state) =>
            {
                trace!(url = %script_url, "worker fetch channel closed");
                break;
            }
            WorkerLoopWake::Fetch(None) => {
                // Fetch sender dropped, but other work may still be pending.
            }
            WorkerLoopWake::Xhr(Some(completion)) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_worker_xhr_completion(scope, &state, completion);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Xhr(None)
                if nearest_timer.is_none()
                    && !has_pending_indexed_db_tasks
                    && pending_module_bootstrap.is_none()
                    && !has_pending_module_runtime_activity
                    && !worker_has_pending_async(&state) =>
            {
                trace!(url = %script_url, "worker xhr channel closed");
                break;
            }
            WorkerLoopWake::Xhr(None) => {
                // XHR sender dropped, but other work may still be pending.
            }
            WorkerLoopWake::WebCrypto(Some(completion)) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_worker_webcrypto_completion(scope, &state, completion);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::WebCrypto(None)
                if nearest_timer.is_none()
                    && !has_pending_indexed_db_tasks
                    && pending_module_bootstrap.is_none()
                    && !has_pending_module_runtime_activity
                    && !worker_has_pending_async(&state) =>
            {
                trace!(url = %script_url, "worker webcrypto channel closed");
                break;
            }
            WorkerLoopWake::WebCrypto(None) => {
                // WebCrypto sender dropped, but other work may still be pending.
            }
            WorkerLoopWake::Opfs(Some(completion)) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                drain_worker_opfs_completion(scope, &state, completion);
                perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::Opfs(None)
                if nearest_timer.is_none()
                    && !has_pending_indexed_db_tasks
                    && pending_module_bootstrap.is_none()
                    && !has_pending_module_runtime_activity
                    && !worker_has_pending_async(&state) =>
            {
                trace!(url = %script_url, "worker OPFS channel closed");
                break;
            }
            WorkerLoopWake::Opfs(None) => {
                // OPFS sender dropped, but other work may still be pending.
            }
            WorkerLoopWake::ModuleGraphFetch(Some(completion)) => {
                #[cfg(feature = "devtools-protocol")]
                let runtime_inspector = worker_isolate.worker_runtime_inspector_rc();
                let isolate = worker_isolate.worker_isolate_mut();
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                let global = ctx.global(scope);
                if !crate::worker::module_runtime::complete_worker_module_graph_fetch(scope, &completion) {
                    trace!(url = %script_url, fetch_id = completion.fetch_id(), "worker module graph fetch completion had no registered request");
                    continue;
                }
                if let Some(violation) = completion.csp_report_only_violation() {
                    let loader = state.borrow().loader.clone();
                    dispatch_worker_csp_violation_event(scope, &loader, violation);
                }
                if let Some(violation) = completion.csp_violation() {
                    let loader = state.borrow().loader.clone();
                    dispatch_worker_csp_violation_event(scope, &loader, violation);
                }
                if worker_dynamic_module_import_waits_for_fetch(scope, completion.fetch_id()) {
                    while let Some(advance) = resume_worker_dynamic_module_fetch(scope, &completion) {
                        handle_worker_dynamic_module_import_advance(
                            scope,
                            advance,
                            &state,
                            &module_graph_fetch_tx,
                        );
                    }
                }
                if let Some(bootstrap) = pending_module_bootstrap.as_mut()
                    && bootstrap.pending_requests().is_some_and(|requests| requests.contains_fetch_id(completion.fetch_id()))
                {
                    let module_script_resource = completion.result().ok().and_then(|source| source.resource().cloned());
                    let resume = bootstrap.resume(scope, &completion);
                    if let Some(resource) = module_script_resource {
                        report_service_worker_module_script_resource(&state, resource);
                    }
                    match resume {
                        WorkerModuleBootstrapResume::Complete => {
                            pending_module_bootstrap = None;
                            bootstrap_completion
                                .mark_success(worker_bootstrap_success(scope, global, &state));
                            perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                            drain_worker_dynamic_module_imports(
                                scope,
                                &state,
                                &module_graph_fetch_tx,
                            );
                            #[cfg(feature = "devtools-protocol")]
                            forward_worker_script_loaded(&runtime_inspector, &parent_tx);
                        }
                        WorkerModuleBootstrapResume::NeedFetches(requests) => {
                            start_worker_module_graph_fetch_batch(
                                scope,
                                requests,
                                &state,
                                &module_graph_fetch_tx,
                            );
                        }
                        WorkerModuleBootstrapResume::WaitingFetches => {}
                        WorkerModuleBootstrapResume::WaitingEvaluation => {}
                        WorkerModuleBootstrapResume::Failed(error) => {
                            let (report, exception, parent_event_kind) = *error;
                            let exception =
                                exception.as_ref().map(|value| v8::Local::new(scope, value));
                            let global = ctx.global(scope);
                            bootstrap_completion.mark_failure(
                                scope,
                                &report,
                                &script_url,
                                parent_event_kind,
                                WorkerErrorPhase::Bootstrap,
                                WorkerErrorSource::Runtime,
                            );
                            dispatch_worker_exception_with_phase(
                                scope,
                                global,
                                report,
                                exception,
                                parent_event_kind,
                                WorkerErrorPhase::Bootstrap,
                                &parent_tx,
                                &script_url,
                            );
                            #[cfg(feature = "devtools-protocol")]
                            forward_worker_script_loaded(&runtime_inspector, &parent_tx);
                            break;
                        }
                    }
                }
                drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
            }
            WorkerLoopWake::ModuleGraphFetch(None) => {
                // The worker thread owns the sender; None can only happen during teardown.
            }
            WorkerLoopWake::ModuleEvaluation(Some(completion)) => {
                #[cfg(feature = "devtools-protocol")]
                let runtime_inspector = worker_isolate.worker_runtime_inspector_rc();
                let isolate = worker_isolate.worker_isolate_mut();
                let scope = pin!(v8::HandleScope::new(isolate));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                let global = ctx.global(scope);
                if resume_worker_dynamic_module_evaluation(scope, &completion) {
                    drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
                } else if pending_module_bootstrap.is_some() {
                    let resume = pending_module_bootstrap
                        .as_mut()
                        .expect("checked pending module bootstrap")
                        .resume_evaluation(scope, completion);
                    match resume {
                        WorkerModuleBootstrapResume::Complete => {
                            pending_module_bootstrap = None;
                            bootstrap_completion
                                .mark_success(worker_bootstrap_success(scope, global, &state));
                            perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(scope);
                            drain_worker_dynamic_module_imports(
                                scope,
                                &state,
                                &module_graph_fetch_tx,
                            );
                            #[cfg(feature = "devtools-protocol")]
                            forward_worker_script_loaded(&runtime_inspector, &parent_tx);
                        }
                        WorkerModuleBootstrapResume::NeedFetches(requests) => {
                            start_worker_module_graph_fetch_batch(
                                scope,
                                requests,
                                &state,
                                &module_graph_fetch_tx,
                            );
                        }
                        WorkerModuleBootstrapResume::WaitingFetches => {}
                        WorkerModuleBootstrapResume::WaitingEvaluation => {}
                        WorkerModuleBootstrapResume::Failed(error) => {
                            let (report, exception, parent_event_kind) = *error;
                            let exception =
                                exception.as_ref().map(|value| v8::Local::new(scope, value));
                            let global = ctx.global(scope);
                            bootstrap_completion.mark_failure(
                                scope,
                                &report,
                                &script_url,
                                parent_event_kind,
                                WorkerErrorPhase::Bootstrap,
                                WorkerErrorSource::Runtime,
                            );
                            dispatch_worker_exception_with_phase(
                                scope,
                                global,
                                report,
                                exception,
                                parent_event_kind,
                                WorkerErrorPhase::Bootstrap,
                                &parent_tx,
                                &script_url,
                            );
                            #[cfg(feature = "devtools-protocol")]
                            forward_worker_script_loaded(&runtime_inspector, &parent_tx);
                            break;
                        }
                    }
                } else {
                    trace!(
                        url = %script_url,
                        evaluation_id = completion.evaluation_id(),
                        result = ?completion.result(),
                        "worker module evaluation completion received without active job"
                    );
                }
            }
            WorkerLoopWake::ModuleEvaluation(None) => {
                // The worker thread owns the sender; None can only happen during teardown.
            }
            WorkerLoopWake::WebSocket(Some(event)) => {
                let scope = pin!(v8::HandleScope::new(worker_isolate.worker_isolate_mut()));
                let scope = &mut scope.init();
                let ctx = v8::Local::new(scope, &context);
                let scope = &mut v8::ContextScope::new(scope, ctx);
                if dispatch_worker_websocket_event(scope, &state, event) {
                    perform_worker_microtask_checkpoint_and_report_pending_promise_rejections(
                        scope,
                    );
                    drain_worker_dynamic_module_imports(scope, &state, &module_graph_fetch_tx);
                }
            }
            WorkerLoopWake::WebSocket(None) => {
                // The worker state owns the sender; None can only happen during teardown.
            }
        }

        clock_executed+=super::timers::fire_ready(&worker_timer_queues,&mut active_timers,&page_clock,&mut worker_isolate,&context,&state,&module_graph_fetch_tx,&parent_tx,&script_url);

        worker_isolate.poll_executions(&context);
        #[cfg(feature = "devtools-protocol")]
        forward_pending_worker_runtime_protocol_messages(
            worker_isolate.worker_runtime_inspector(),
            &parent_tx,
        );

        if state.borrow().closed {
            trace!(url = %script_url, "worker closed via self.close()");
            break;
        }
    }

    // ── Cleanup ────────────────────────────────────────────────────────────
    // Stop admitting inside-settings work before any V8-owned completion
    // routes are destroyed. Ordinary transports are cancelled here;
    // explicitly keepalive loads are reduced to browser-runtime network-only
    // records and therefore cannot retain this WorkerGlobalScope.
    worker_isolate.cancel_executions();
    inspector_task_runner.dispose("Worker exited before Inspector task dispatch");
    let resource_loader = state.borrow().loader.clone();
    resource_loader.begin_detach();
    if matches!(state.borrow().global_kind, WorkerGlobalKind::Shared { .. }) {
        let _ = parent_tx.send(WorkerToParentMessage::SharedWorkerClosed);
    }
    #[cfg(feature = "devtools-protocol")]
    {
        let runtime_inspector = worker_isolate.worker_runtime_inspector_rc();
        let isolate = worker_isolate.worker_isolate_mut();
        let scope = pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        let ctx = v8::Local::new(scope, &context);
        runtime_inspector.context_destroyed(ctx);
    }
    state
        .borrow_mut()
        .v8_finalizers
        .clear_for_context_teardown();
    close_worker_owned_broadcast_channels(&state);
    close_worker_owned_message_ports(&state);
    resource_loader.finish_detach();
    crate::blob::cleanup_owner_resources(resource_owner_id);
    *isolate_handle.lock() = None;
    drop(active_timers);
    drop(context);
    drop(state);
    drop(service_worker_worker_client);
    worker_isolate.unregister_worker_isolate_platform();
    debug!(url = %script_url, "worker exited");
}
