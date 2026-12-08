use crate::automation::{AutomationCommand, DevToolsAuthChallengeAction, DevToolsContinueInterceptedResponseCommand, DevToolsContinueWithAuthCommand, DevToolsRequestId, FrontendProtocol};
use crate::conn::{BackgroundNavigationBodyCompletionSink, BackgroundNavigationClaimError, CdpConnection, Cmd, CommandOwnerScope, PendingStreamingDocumentResponseNavigation};
use crate::domains::command_output::CommandOutputPlan;
use crate::domains::{activity, network, page};
use moli_core::page::{CompletedPageCommand};

use super::super::helpers::{response_headers_with_presence_from_params};
use super::super::navigation::{complete_tokened_materialized_navigation_as_background_events_async};
use super::super::params::{ContinueResponseParams};
use super::super::state::{action_session_id_for_devtools_context, take_pending_subresource_response_request_for_action_session};
use super::super::{FetchCommandOutput, FetchCommandTaskStep, PendingFetchCommandDispatch, PendingFetchCommandKind, PendingFetchCommandOperation};

const CONTINUE_RESPONSE_AFTER_BODY_TAKEN_ERROR: &str =
    "Unable to continue request as is after body is taken";
const CONTINUE_RESPONSE_PARTIAL_OVERRIDE_ERROR: &str =
    "Cannot override only status or headers, both should be provided";

use super::request::{start_devtools_fetch_command, emit_devtools_empty_success, optional_response_code};
use super::fulfill::pending_request_action_output_plan;
pub(in crate::domains::fetch) enum PendingContinueResponseState {
    ResponseTransfer {
        request_id: String,
        transfer: Box<crate::conn::PausedDocumentTransfer>,
        response_code: Option<u16>,
        response_headers: Vec<(String, Vec<u8>)>,
    },
    SubresourceResponse {
        pending: Box<crate::conn::PendingSubresourceFetchResponseRequest>,
    },
}

pub(in crate::domains::fetch) fn start_continue_response_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: ContinueResponseParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let response_code = match optional_response_code(params.response_code) {
        Ok(code) => code,
        Err(()) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let response_headers = match response_headers_with_presence_from_params(
        params.response_headers,
        params
            .binary_response_headers
            .as_ref()
            .map(|headers| headers.as_ref()),
    ) {
        Ok(headers) => headers,
        Err(()) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let command = build_cdp_continue_intercepted_response_command(
        conn,
        cmd,
        params.request_id.as_ref(),
        response_code,
        response_headers,
        params.response_phrase,
    );
    start_devtools_fetch_command(
        conn,
        cmd.id,
        cmd.session_id,
        AutomationCommand::ContinueInterceptedResponse(command),
    )
}

pub(in crate::domains::fetch) fn build_cdp_continue_intercepted_response_command(
    conn: &CdpConnection,
    cmd: &Cmd<'_>,
    request_id: &str,
    response_code: Option<u16>,
    response_headers: Option<Vec<(String, Vec<u8>)>>,
    response_phrase: Option<String>,
) -> DevToolsContinueInterceptedResponseCommand {
    let (browser_context_id, target_id) =
        devtools_fetch_owner_identity_for_session(conn, cmd.session_id);
    DevToolsContinueInterceptedResponseCommand {
        context: cmd.automation_context(target_id.as_deref(), browser_context_id.as_deref()),
        request_id: DevToolsRequestId::from(request_id),
        response_code,
        response_headers,
        response_phrase,
        auth_credentials: None,
    }
}

pub(in crate::domains::fetch) fn devtools_fetch_owner_identity_for_session(
    conn: &CdpConnection,
    session_id: Option<&str>,
) -> (Option<String>, Option<String>) {
    conn.target_owner_identity_for_session(session_id)
        .map(|(browser_context_id, target_id)| (Some(browser_context_id), target_id))
        .unwrap_or((None, None))
}

pub(in crate::domains::fetch) fn start_devtools_continue_intercepted_response_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: &DevToolsContinueInterceptedResponseCommand,
) -> FetchCommandTaskStep {
    let command_session_id = owner.session_id();
    let request_id = command.request_id.as_str().to_owned();
    let response_code = command.response_code;
    let response_headers = command.response_headers.clone();
    let action_session_id = action_session_id_for_devtools_context(
        command_session_id,
        command.context.protocol,
        command.context.session_id.as_ref(),
    );
    if let Some(transfer) =
        conn.take_available_fetch_response_transfer_for_owner(owner, &request_id)
    {
        let _ = &command.response_phrase;
        let transfer_response_headers = response_headers.clone().unwrap_or_default();
        if let Some(sender) = conn.background_navigation_completion_sender_for_owner(owner) {
            match transfer.into_pending_streaming_document_response_navigation() {
                Ok(pending) => {
                    // Chromium ACKs Fetch.continueResponse when the response-stage
                    // pause is released; parser/DCL/body completion continues
                    // asynchronously. Keep streaming main-document bodies on the
                    // same background completion path as Page.navigate so the
                    // command result never waits for body EOF.
                    continue_streaming_document_response_in_background(
                        conn,
                        sender,
                        pending,
                        response_code,
                        transfer_response_headers,
                    );
                    return FetchCommandTaskStep::Complete(CommandOutputPlan::success());
                }
                Err(transfer) => {
                    return FetchCommandTaskStep::Pending(
                        PendingFetchCommandDispatch::new_for_owner(
                            command_id,
                            owner.clone(),
                            PendingFetchCommandKind::ContinueResponse {
                                state: Box::new(PendingContinueResponseState::ResponseTransfer {
                                    request_id,
                                    transfer,
                                    response_code,
                                    response_headers: transfer_response_headers,
                                }),
                            },
                            PendingFetchCommandOperation::Ready,
                        ),
                    );
                }
            }
        }
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::ContinueResponse {
                state: Box::new(PendingContinueResponseState::ResponseTransfer {
                    request_id,
                    transfer: Box::new(transfer),
                    response_code,
                    response_headers: transfer_response_headers,
                }),
            },
            PendingFetchCommandOperation::Ready,
        ));
    }
    if let Some(pending) = take_pending_subresource_response_request_for_action_session(
        conn,
        owner,
        action_session_id,
        &request_id,
    ) {
        if pending.response_body_taken_as_stream {
            conn.register_pending_subresource_fetch_response_request_for_owner(
                owner, request_id, pending,
            );
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                CONTINUE_RESPONSE_AFTER_BODY_TAKEN_ERROR,
            ));
        }
        let has_remaining_response_stage_chain = pending
            .response_stage_pause_state()
            .is_some_and(|chain| !chain.remaining_sessions.is_empty());
        if has_remaining_response_stage_chain && command.auth_credentials.is_none() {
            if response_code.is_none()
                && response_headers.is_none()
                && command.response_phrase.is_none()
            {
                let Some(event) = super::super::subresource::next_chained_subresource_response_pause_event(
                    conn, pending,
                ) else {
                    return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                        -32000,
                        "RequestNotFound",
                    ));
                };
                let mut plan = CommandOutputPlan::default();
                plan.push_success();
                plan.push_background_event(event);
                return FetchCommandTaskStep::Complete(plan);
            }
            if let (Some(override_response_code), Some(response_headers)) =
                (response_code, response_headers.clone())
            {
                let mut pending = pending;
                pending.apply_response_head_override(override_response_code, response_headers);
                let Some(event) = super::super::subresource::next_chained_subresource_response_pause_event(
                    conn, pending,
                ) else {
                    return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                        -32000,
                        "RequestNotFound",
                    ));
                };
                let mut plan = CommandOutputPlan::default();
                plan.push_success();
                plan.push_background_event(event);
                return FetchCommandTaskStep::Complete(plan);
            }
            if response_code.is_some()
                || response_headers.is_some()
                || command.response_phrase.is_some()
            {
                conn.register_pending_subresource_fetch_response_request_for_owner(
                    owner, request_id, pending,
                );
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32602,
                    CONTINUE_RESPONSE_PARTIAL_OVERRIDE_ERROR,
                ));
            }
        }
        let accumulated_response_head_override = pending.response_head_overridden
            && response_code.is_none()
            && response_headers.is_none()
            && command.auth_credentials.is_none();
        let continue_response_code = response_code
            .or_else(|| accumulated_response_head_override.then_some(pending.response_status));
        let continue_response_headers = if accumulated_response_head_override {
            Some(pending.response_headers.clone())
        } else {
            response_headers
        };
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation().cloned() {
            if continue_response_code.is_some() != continue_response_headers.is_some() || (command.response_phrase.is_some() && continue_response_code.is_none()) {
                conn.register_pending_subresource_fetch_response_request_for_owner(owner, request_id, pending);
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32602, CONTINUE_RESPONSE_PARTIAL_OVERRIDE_ERROR));
            }
            return FetchCommandTaskStep::Complete(if continuation.continue_response(continue_response_code, continue_response_headers) { CommandOutputPlan::success() } else { CommandOutputPlan::error(-32000,"RequestNotFound") });
        }
        let pending_internal_id = pending.internal_id;
        let page = match conn.loaded_page_mut_for_protocol_access_for_owner(owner) {
            Ok(page) => page,
            Err(message) if message == "NoDocumentLoaded" => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    "NoDocumentLoaded",
                ));
            }
            Err(message) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
            }
        };
        let pending_page = match page.start_continue_pending_subresource_response(
            pending_internal_id,
            continue_response_code,
            continue_response_headers,
        ) {
            Ok(pending_page) => pending_page,
            Err(error) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    format!("subresource response continue failed: {error}"),
                ));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::ContinueResponse {
                state: Box::new(PendingContinueResponseState::SubresourceResponse {
                    pending: Box::new(pending),
                }),
            },
            PendingFetchCommandOperation::Page(pending_page),
        ));
    }
    if let Some(step) = super::super::auth::start_devtools_continue_with_auth_command_for_pending(
        conn,
        command_id,
        owner,
        &continue_response_auth_command(command),
    ) {
        return step;
    }
    pending_request_action_output_plan(
        conn,
        owner,
        &request_id,
        command.context.protocol == FrontendProtocol::Cdp,
    )
    .map_or_else(FetchCommandTaskStep::Complete, |()| {
        FetchCommandTaskStep::Complete(CommandOutputPlan::success())
    })
}

fn continue_response_auth_command(
    command: &DevToolsContinueInterceptedResponseCommand,
) -> DevToolsContinueWithAuthCommand {
    let (action, username, password) = command.auth_credentials.as_ref().map_or(
        (DevToolsAuthChallengeAction::Default, None, None),
        |credentials| {
            (
                DevToolsAuthChallengeAction::ProvideCredentials,
                Some(credentials.username.clone()),
                Some(credentials.password.clone()),
            )
        },
    );
    DevToolsContinueWithAuthCommand {
        context: command.context.clone(),
        request_id: command.request_id.clone(),
        action,
        username,
        password,
    }
}

async fn continue_response_transfer_inline(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    out: &mut FetchCommandOutput,
    request_id: String,
    transfer: crate::conn::PausedDocumentTransfer,
    response_code: Option<u16>,
    response_headers: Vec<(String, Vec<u8>)>,
) {
    match transfer
        .continue_response_async(conn, response_code, response_headers)
        .await
    {
        Ok((document_navigation_token, navigation_state, navigation)) => {
            let navigation =
                network::materialize_navigation_load_result(conn, &navigation_state, navigation);
            emit_devtools_empty_success(out);
            complete_tokened_materialized_navigation_as_background_events_async(
                conn,
                out,
                document_navigation_token,
                navigation_state,
                navigation,
            )
            .await;
        }
        Err(transfer) => {
            conn.register_pending_fetch_response_transfer_for_owner(owner, request_id, transfer);
            out.push_error(-32000, "ResponseBodyStreamActive");
        }
    }
}

pub(in crate::domains::fetch) async fn complete_continue_response_command_async(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Option<Result<CompletedPageCommand, String>>,
    state: PendingContinueResponseState,
    out: &mut FetchCommandOutput,
) {
    match state {
        PendingContinueResponseState::ResponseTransfer {
            request_id,
            transfer,
            response_code,
            response_headers,
        } => {
            continue_response_transfer_inline(
                conn,
                owner,
                out,
                request_id,
                *transfer,
                response_code,
                response_headers,
            )
            .await;
        }
        PendingContinueResponseState::SubresourceResponse { pending } => {
            let pending = *pending;
            let Some(completed) = completed else {
                out.push_error(-32000, "Missing renderer completion");
                return;
            };
            let completion = match completed {
                Ok(completion) => completion,
                Err(error) => {
                    out.push_error(-32000, error);
                    return;
                }
            };
            match conn.loaded_page_mut_for_protocol_access_for_owner(owner) {
                Ok(page) => {
                    if let Err(error) =
                        page.finish_continue_pending_subresource_response(completion)
                    {
                        out.push_error(
                            -32000,
                            format!("subresource response continue failed: {error}"),
                        );
                        return;
                    }
                }
                Err(message) if message == "NoDocumentLoaded" => {
                    out.push_error(-32000, "NoDocumentLoaded");
                    return;
                }
                Err(message) => {
                    out.push_error(-32000, message);
                    return;
                }
            }
            emit_devtools_empty_success(out);
            let mut events = Vec::new();
            activity::flush_post_subresource_response_activity_background_events_async(
                conn,
                &mut events,
                owner.session_id(),
                &pending,
            )
            .await;
            out.extend_background_events(events);
        }
    }
}

/// 用现有唯一导航 claim 继续响应；参数为连接、完成通道、原导航及响应覆盖，返回空，过期/构建错误由原完成通道交付。
/// 调用后 actor 必须交还调度，DocumentCommit 之前不能等待依赖该 actor 的 parser 子资源。
pub(in crate::domains::fetch) fn continue_streaming_document_response_in_background(
    conn: &mut CdpConnection,
    sender: tokio::sync::mpsc::UnboundedSender<page::BackgroundNavigationCompletion>,
    pending: PendingStreamingDocumentResponseNavigation,
    response_code: Option<u16>,
    response_headers: Vec<(String, Vec<u8>)>,
) {
    let PendingStreamingDocumentResponseNavigation {
        document_navigation_token,
        navigation,
        response,
        network_observation_journal,
        body_progress_source,
    } = pending;
    let job = match conn.background_streaming_response_navigation_load_job_for_navigation(
        &document_navigation_token,
        &navigation,
        response,
        network_observation_journal,
        response_code,
        response_headers,
        body_progress_source,
    ) {
        Ok(job) => job,
        Err(BackgroundNavigationClaimError::AlreadyClaimed) => return,
        Err(BackgroundNavigationClaimError::Stale) => {
            let _ = sender.send(page::BackgroundNavigationCompletion::new(
                document_navigation_token,
                navigation,
                Err(moli_fetch::FetchCancelled.into()),
            ));
            return;
        }
    };
    tokio::task::spawn_local(async move {
        let body_completion_sink = BackgroundNavigationBodyCompletionSink::new(
            sender.clone(),
            document_navigation_token.clone(),
            navigation.clone(),
        );
        let navigation_result = job.run(Some(body_completion_sink)).await;
        let _ = sender.send(page::BackgroundNavigationCompletion::new(
            document_navigation_token,
            navigation,
            navigation_result,
        ));
    });
}

