#[tokio::test]
async fn websocket_stream_pending_write_rejects_when_server_closes_first() {
    run_page_vm_async_test(async move {
        let (url, server) = spawn_close_after_goodbye_websocket_server().await;
        let url_literal = serde_json::to_string(&url).expect("serialize websocket url");
        let mut page_vm = test_page_vm();
        let local_executor = page_vm.local_executor.clone();

        let events = local_executor
            .run(async move {
                page_vm.vm_mut().eval(&format!(
                    r#"
                    (() => {{
                        const stream = new WebSocketStream({url_literal});
                        globalThis.__wsStreamEvents = [];
                        globalThis.__wsStreamDone = false;
                        stream.opened.then(async (opened) => {{
                            const writer = opened.writable.getWriter();
                            const goodbyePromise = writer.write('Goodbye');
                            const bigMessagePromise = writer.write(new Uint8Array(8 * 1024 * 1024));
                            const goodbye = await goodbyePromise.then(
                                () => 'goodbye-ok',
                                error => `goodbye-error:${{error && error.name}}`
                            );
                            globalThis.__wsStreamEvents.push(goodbye);
                            const closed = await stream.closed.then(
                                () => 'closed-ok',
                                error => `closed-error:${{error && error.constructor === WebSocketError}}:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            globalThis.__wsStreamEvents.push(closed);
                            const pendingError = await bigMessagePromise.then(
                                () => null,
                                error => error
                            );
                            globalThis.__wsStreamEvents.push(
                                `pending:${{pendingError && pendingError.name}}:${{pendingError instanceof DOMException}}`
                            );
                            const writerClosed = await writer.closed.then(
                                () => 'writer-closed-ok',
                                error => `writer-closed-error:${{error && error.name}}:${{error === pendingError}}`
                            );
                            globalThis.__wsStreamEvents.push(writerClosed);
                            const later = await writer.write('word').then(
                                () => 'later-ok',
                                error => `later-error:${{error && error.name}}:${{error === pendingError}}`
                            );
                            globalThis.__wsStreamEvents.push(later);
                            globalThis.__wsStreamDone = true;
                        }}, (error) => {{
                            globalThis.__wsStreamEvents.push(`opened-error:${{error && error.name}}:${{error && error.closeCode}}`);
                            globalThis.__wsStreamDone = true;
                        }});
                    }})()
                    "#
                ))?;

                drive_websocket_until_done(
                    &mut page_vm,
                    "String(globalThis.__wsStreamDone === true)",
                    "websocket stream pending write should reject when server closes first",
                )
                .await?;
                page_vm
                    .vm_mut()
                    .eval("JSON.stringify(globalThis.__wsStreamEvents)")
            })
            .await
            .expect("websocket stream pending write close test should run on owner lane");

        server
            .await
            .expect("websocket stream pending write close server should finish");
        assert_eq!(
            events,
            r#"["goodbye-ok","closed-error:true:WebSocketError:1000","pending:InvalidStateError:true","writer-closed-error:InvalidStateError:true","later-error:InvalidStateError:true"]"#
        );
        })
        .await;
}

#[tokio::test]
async fn websocket_stream_wpt_target_sent_messages_observe_backpressure() {
    run_page_vm_async_test(async move {
        let (url, server) = spawn_send_backpressure_websocket_server().await;
        let url_literal = serde_json::to_string(&url).expect("serialize websocket url");
        let mut page_vm = test_page_vm();
        let local_executor = page_vm.local_executor.clone();

        let events = local_executor
            .run(async move {
                page_vm.vm_mut().eval(&format!(
                    r#"
                    (() => {{
                        const stream = new WebSocketStream({url_literal});
                        globalThis.__wsStreamEvents = [];
                        globalThis.__wsStreamDone = false;
                        stream.opened.then(async (opened) => {{
                            const writer = opened.writable.getWriter();
                            const readyBefore = writer.ready;
                            globalThis.__wsStreamEvents.push(
                                `ready-before-same:${{readyBefore === writer.ready}}`
                            );
                            const start = Date.now();
                            const writePromise = writer.write(new Uint8Array(8 * 1024 * 1024));
                            globalThis.__wsStreamEvents.push(`desired-during:${{writer.desiredSize}}`);
                            const readyDuring = writer.ready;
                            globalThis.__wsStreamEvents.push(
                                `ready-during-same:${{readyDuring === writer.ready}}`
                            );
                            let readySettled = false;
                            readyDuring.then(
                                () => {{ readySettled = true; }},
                                () => {{ readySettled = true; }}
                            );
                            await Promise.resolve();
                            globalThis.__wsStreamEvents.push(
                                `ready-during:${{readySettled ? 'resolved' : 'pending'}}`
                            );
                            await writePromise;
                            const elapsed = Date.now() - start;
                            globalThis.__wsStreamEvents.push(`write-elapsed:${{elapsed >= 1800}}`);
                            globalThis.__wsStreamEvents.push(`desired-after:${{writer.desiredSize}}`);
                            globalThis.__wsStreamEvents.push(
                                `ready-after-same:${{writer.ready === writer.ready}}`
                            );
                            const readyAfter = await writer.ready.then(
                                () => 'ready-after:resolved',
                                error => `ready-after-error:${{error && error.name}}`
                            );
                            globalThis.__wsStreamEvents.push(readyAfter);
                            const closed = await stream.closed.then(
                                info => `closed:${{info.closeCode}}:${{info.reason}}`,
                                error => `closed-error:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            globalThis.__wsStreamEvents.push(closed);
                            globalThis.__wsStreamDone = true;
                        }}, (error) => {{
                            globalThis.__wsStreamEvents.push(`opened-error:${{error && error.name}}:${{error && error.closeCode}}`);
                            globalThis.__wsStreamDone = true;
                        }});
                    }})()
                    "#
                ))?;

                drive_websocket_until_done(
                    &mut page_vm,
                    "String(globalThis.__wsStreamDone === true)",
                    "websocket stream sent-message backpressure should delay write resolution",
                )
                .await?;
                page_vm
                    .vm_mut()
                    .eval("JSON.stringify(globalThis.__wsStreamEvents)")
            })
            .await
            .expect("websocket stream send-backpressure test should run on owner lane");

        server
            .await
            .expect("websocket stream send-backpressure server should finish");
        assert_eq!(
            events,
            r#"["ready-before-same:true","desired-during:0","ready-during-same:true","ready-during:pending","write-elapsed:true","desired-after:1","ready-after-same:true","ready-after:resolved","closed:1005:"]"#
        );
        })
        .await;
}

#[tokio::test]
async fn websocket_stream_wpt_target_received_messages_observe_backpressure() {
    run_page_vm_async_test(async move {
        let (url, server) = spawn_receive_backpressure_websocket_server().await;
        let url_literal = serde_json::to_string(&url).expect("serialize websocket url");
        let mut page_vm = test_page_vm();
        let local_executor = page_vm.local_executor.clone();

        let events = local_executor
            .run(async move {
                page_vm.vm_mut().eval(&format!(
                    r#"
                    (() => {{
                        const stream = new WebSocketStream({url_literal});
                        globalThis.__wsStreamEvents = [];
                        globalThis.__wsStreamDone = false;
                        stream.opened.then(async (opened) => {{
                            const reader = opened.readable.getReader();
                            await new Promise(resolve => setTimeout(resolve, 2000));
                            await reader.read();
                            for (let i = 0; i < 32; ++i) {{
                                await reader.read();
                            }}
                            const elapsed = await reader.read();
                            globalThis.__wsStreamEvents.push(
                                `receive-elapsed:${{Number(elapsed.value) >= 1.8}}`
                            );
                            const closeInfo = await stream.closed;
                            globalThis.__wsStreamEvents.push(
                                `closed:${{closeInfo.closeCode}}:${{closeInfo.reason}}`
                            );
                            globalThis.__wsStreamDone = true;
                        }}, (error) => {{
                            globalThis.__wsStreamEvents.push(
                                `opened-error:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            globalThis.__wsStreamDone = true;
                        }});
                    }})()
                    "#
                ))?;

                for _ in 0..400 {
                    while page_vm
                        .run_exact_page_websocket_selected_task_for_test()
                        .await?
                        .is_some()
                    {}
                    let loader = page_vm.main_document_resource_loader();
                    page_vm
                        .advance_timers_until_deadline_for_test(loader.request_client())
                        .await?;
                    if page_vm.vm_mut().eval("String(globalThis.__wsStreamDone === true)")?
                        == "true"
                    {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(25)).await;
                }
                assert_eq!(
                    page_vm.vm_mut().eval("String(globalThis.__wsStreamDone === true)")?,
                    "true",
                    "websocket stream received-message backpressure should complete; events={}",
                    page_vm
                        .vm_mut()
                        .eval("JSON.stringify(globalThis.__wsStreamEvents)")
                        .unwrap_or_else(|error| format!("<failed to read __wsStreamEvents: {error}>"))
                );
                page_vm
                    .vm_mut()
                    .eval("JSON.stringify(globalThis.__wsStreamEvents)")
            })
            .await
            .expect("websocket stream receive-backpressure test should run on owner lane");

        server
            .await
            .expect("websocket stream receive-backpressure server should finish");
        assert_eq!(events, r#"["receive-elapsed:true","closed:1005:"]"#);
        })
        .await;
}

#[tokio::test]
async fn websocket_stream_abrupt_close_errors_readable_and_writable_with_same_object() {
    run_page_vm_async_test(async move {
        let (url, server) = spawn_abrupt_close_after_open_websocket_server().await;
        let url_literal = serde_json::to_string(&url).expect("serialize websocket url");
        let mut page_vm = test_page_vm();
        let local_executor = page_vm.local_executor.clone();

        let events = local_executor
            .run(async move {
                page_vm.vm_mut().eval(&format!(
                    r#"
                    (() => {{
                        const stream = new WebSocketStream({url_literal});
                        globalThis.__wsStreamEvents = [];
                        globalThis.__wsStreamDone = false;
                        stream.opened.then(async (opened) => {{
                            globalThis.__wsStreamEvents.push('opened');
                            const writer = opened.writable.getWriter();
                            const readPromise = opened.readable.getReader().read();
                            const closedError = await stream.closed.then(
                                () => 'closed-ok',
                                error => error
                            );
                            globalThis.__wsStreamEvents.push(
                                `closed-error:${{closedError instanceof WebSocketError}}:${{closedError && closedError.name}}:${{closedError && closedError.closeCode}}`
                            );
                            const read = await readPromise.then(
                                () => 'read-ok',
                                error => `read-error:${{error === closedError}}:${{error instanceof WebSocketError}}:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            const ready = await writer.ready.then(
                                () => 'ready-ok',
                                error => `ready-error:${{error === closedError}}:${{error instanceof WebSocketError}}:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            const writerClosed = await writer.closed.then(
                                () => 'writer-closed-ok',
                                error => `writer-closed-error:${{error === closedError}}:${{error instanceof WebSocketError}}:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            const write = await writer.write('after-abrupt-close').then(
                                () => 'write-ok',
                                error => `write-error:${{error === closedError}}:${{error instanceof WebSocketError}}:${{error && error.name}}:${{error && error.closeCode}}`
                            );
                            globalThis.__wsStreamEvents.push(read, ready, writerClosed, write);
                            globalThis.__wsStreamDone = true;
                        }}, (error) => {{
                            globalThis.__wsStreamEvents.push(`opened-error:${{error && error.name}}:${{error && error.closeCode}}`);
                            globalThis.__wsStreamDone = true;
                        }});
                    }})()
                    "#
                ))?;

                drive_websocket_until_done(
                    &mut page_vm,
                    "String(globalThis.__wsStreamDone === true)",
                    "websocket stream abrupt close should error streams",
                )
                .await?;
                page_vm
                    .vm_mut()
                    .eval("JSON.stringify(globalThis.__wsStreamEvents)")
            })
            .await
            .expect("websocket stream abrupt close test should run on owner lane");

        server
            .await
            .expect("websocket stream abrupt close server should finish");
        assert_eq!(
            events,
            r#"["opened","closed-error:true:WebSocketError:1006","read-error:true:true:WebSocketError:1006","ready-error:true:true:WebSocketError:1006","writer-closed-error:true:true:WebSocketError:1006","write-error:true:true:WebSocketError:1006"]"#
        );
        })
        .await;
}

#[test]
fn websocket_stream_remote_close_variants_match_wpt() {
    run_page_vm_local_runtime_test("page-vm-ws-stream-remote-close", || async {
        run_page_vm_async_test(async move {
        async fn run_case(
            close_frame: Option<(u16, String)>,
            after_open_expression: &str,
        ) -> String {
            let (url, server) = spawn_server_close_websocket_server_with_frame(close_frame).await;
            let url_literal = serde_json::to_string(&url).expect("serialize websocket url");
            let mut page_vm = test_page_vm();
            let local_executor = page_vm.local_executor.clone();

            let events = local_executor
                .run(async move {
                    page_vm.vm_mut().eval(&format!(
                        r#"
                        (() => {{
                            const stream = new WebSocketStream({url_literal});
                            globalThis.__wsStreamEvents = [];
                            globalThis.__wsStreamDone = false;
                            stream.opened.then(() => {{
                                globalThis.__wsStreamEvents.push('opened');
                                {after_open_expression};
                            }}, (error) => {{
                                globalThis.__wsStreamEvents.push(`opened-error:${{error && error.name}}:${{error && error.closeCode}}`);
                                globalThis.__wsStreamDone = true;
                            }});
                            stream.closed.then((closeInfo) => {{
                                globalThis.__wsStreamEvents.push(`closed:${{closeInfo.closeCode}}:${{closeInfo.reason}}`);
                                globalThis.__wsStreamDone = true;
                            }}, (error) => {{
                                globalThis.__wsStreamEvents.push(`closed-error:${{error && error.name}}:${{error && error.closeCode}}:${{error && error.reason}}`);
                                globalThis.__wsStreamDone = true;
                            }});
                        }})()
                        "#
                    ))?;

                    drive_websocket_until_done(
                        &mut page_vm,
                        "String(globalThis.__wsStreamDone === true)",
                        "websocket stream remote close variant should complete",
                    )
                    .await?;
                    page_vm
                        .vm_mut()
                        .eval("JSON.stringify(globalThis.__wsStreamEvents)")
                })
                .await
                .expect("websocket stream remote close variant should run on owner lane");

            server
                .await
                .expect("websocket stream remote close variant server should finish");
            events
        }

        assert_eq!(run_case(None, "").await, r#"["opened","closed:1005:"]"#);
        assert_eq!(
            run_case(Some((4000, "robot".to_owned())), "").await,
            r#"["opened","closed:4000:robot"]"#
        );
        assert_eq!(
            run_case(Some((4000, "ロボット".to_owned())), "").await,
            r#"["opened","closed:4000:ロボット"]"#
        );
        assert_eq!(
            run_case(
                Some((4222, "remote".to_owned())),
                "stream.close({ closeCode: 4111, reason: 'local' })",
            )
            .await,
            r#"["opened","closed:4222:remote"]"#
        );
            })
            .await;
    });
}
