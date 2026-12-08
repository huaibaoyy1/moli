use crate::automation::{AutomationCommand, DevToolsContinueInterceptedRequestCommand, DevToolsContinueInterceptedResponseCommand, DevToolsFailInterceptedRequestCommand, DevToolsRequestFailure, DevToolsRequestId, FrontendProtocol};
use crate::conn::{BackgroundNavigationBodyCompletionSink, CdpConnection, Cmd, CommandOwnerScope, DEFAULT_LOADER_ID, monotonic_timestamp_seconds};
use crate::domains::command_output::CommandOutputPlan;
use crate::domains::{activity, network, page};
use moli_core::page::{CompletedPageCommand, SubresourceResourceType};
use moli_url_policy::BrowserUrlScheme;
use url::Url;
use super::super::helpers::{decode_base64_to_string};
use super::super::navigation::{complete_tokened_materialized_navigation_as_background_events_async, load_or_pause_navigation_for_auth_as_background_events_async};
use super::super::params::{ContinueRequestParams, ErrorReason, FailRequestParams};
use super::super::state::{PreparedSubresourceCorrelation, action_session_id_for_devtools_context, take_pending_navigation, take_pending_subresource_fetch_request_for_action_session, take_pending_subresource_response_request_for_action_session};
use super::super::{FetchCommandOutput, FetchCommandTaskStep, PendingFetchCommandDispatch, PendingFetchCommandKind, CompletedFetchCommandOperation, PendingFetchCommandOperation};
const BLOCKED_BY_CLIENT_ERROR_TEXT: &str = "net::ERR_BLOCKED_BY_CLIENT";
use super::fulfill::{start_devtools_fulfill_intercepted_request_command, pending_request_action_output_plan};
use super::response::{start_devtools_continue_intercepted_response_command, devtools_fetch_owner_identity_for_session};
pub(in crate::domains::fetch) fn emit_devtools_empty_success(out: &mut FetchCommandOutput) {
    out.push_success();
}

pub(in crate::domains::fetch) fn start_devtools_fetch_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    command_session_id: Option<&str>,
    command: AutomationCommand,
) -> FetchCommandTaskStep {
    let owner = CommandOwnerScope::capture(conn, command_session_id);
    start_devtools_fetch_command_for_owner(conn, command_id, &owner, command)
}

pub(in crate::domains::fetch) fn start_devtools_fetch_command_for_owner(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: AutomationCommand,
) -> FetchCommandTaskStep {
    match command {
        AutomationCommand::ContinueInterceptedRequest(command) => {
            start_devtools_continue_intercepted_request_command(conn, command_id, owner, &command)
        }
        AutomationCommand::ContinueInterceptedResponse(command) => {
            start_devtools_continue_intercepted_response_command(conn, command_id, owner, &command)
        }
        AutomationCommand::ContinueWithAuth(command) => {
            super::super::auth::start_devtools_continue_with_auth_command(
                conn, command_id, owner, &command,
            )
        }
        AutomationCommand::FailInterceptedRequest(command) => {
            start_devtools_fail_intercepted_request_command(conn, command_id, owner, command)
        }
        AutomationCommand::FulfillInterceptedRequest(command) => {
            start_devtools_fulfill_intercepted_request_command(conn, command_id, owner, command)
        }
        _ => FetchCommandTaskStep::Complete(CommandOutputPlan::error(
            -32000,
            "UnsupportedDevToolsCommand",
        )),
    }
}

pub(in crate::domains::fetch) fn navigation_fail_request_failure(error_reason: Option<ErrorReason>) -> DevToolsRequestFailure {
    match error_reason {
        Some(ErrorReason::Aborted) => DevToolsRequestFailure::Aborted,
        Some(ErrorReason::BlockedByClient) => {
            DevToolsRequestFailure::Failed(BLOCKED_BY_CLIENT_ERROR_TEXT.to_owned())
        }
        Some(reason) => DevToolsRequestFailure::Failed(reason.as_ref().to_owned()),
        None => DevToolsRequestFailure::Failed("Fetch request failed".to_owned()),
    }
}

pub(in crate::domains::fetch) fn optional_response_code(code: Option<i64>) -> Result<Option<u16>, ()> {
    code.map(u16::try_from).transpose().map_err(|_| ())
}

fn parse_continue_request_url(raw_url: &str) -> Result<Url, ()> {
    let url = Url::parse(raw_url).map_err(|_| ())?;
    match BrowserUrlScheme::from_url(&url) {
        BrowserUrlScheme::Http
        | BrowserUrlScheme::Https
        | BrowserUrlScheme::WebSocket
        | BrowserUrlScheme::SecureWebSocket => Ok(url),
        _ => Err(()),
    }
}

pub(in crate::domains::fetch) enum PendingContinueRequestState {
    SubresourceFetch {
        correlation: PreparedSubresourceCorrelation,
    },
    Navigation {
        pending: Box<crate::conn::PendingFetchNavigation>,
    },
}

pub(in crate::domains::fetch) fn start_continue_request_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: ContinueRequestParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let command = match build_cdp_continue_intercepted_request_command(conn, cmd, params) {
        Ok(command) => command,
        Err(()) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    start_devtools_fetch_command(
        conn,
        cmd.id,
        cmd.session_id,
        AutomationCommand::ContinueInterceptedRequest(command),
    )
}

pub(in crate::domains::fetch) fn build_cdp_continue_intercepted_request_command(
    conn: &CdpConnection,
    cmd: &Cmd<'_>,
    params: ContinueRequestParams,
) -> Result<DevToolsContinueInterceptedRequestCommand, ()> {
    if let Some(url) = params.url.as_deref() {
        parse_continue_request_url(url)?;
    }
    let decoded_post_data = match params.post_data.as_ref().map(AsRef::as_ref) {
        Some(post_data) => match decode_base64_to_string(post_data) {
            Ok(body) => Some(body),
            Err(()) => return Err(()),
        },
        None => None,
    };
    let headers = params.headers.map(|headers| {
        let mut fields = moli_fetch::RequestHeaders::default();
        for header in headers {
            if let Some((_, value)) = fields
                .iter_mut()
                .find(|(name, _)| name.eq_ignore_ascii_case(&header.name))
            {
                *value = header.value.into_bytes();
            } else {
                fields.push((header.name, header.value.into_bytes()));
            }
        }
        fields
    });
    let (browser_context_id, target_id) =
        devtools_fetch_owner_identity_for_session(conn, cmd.session_id);
    Ok(DevToolsContinueInterceptedRequestCommand {
        context: cmd.automation_context(target_id.as_deref(), browser_context_id.as_deref()),
        request_id: DevToolsRequestId::from(params.request_id.as_ref().to_owned()),
        url: params.url,
        method: params.method,
        post_data: decoded_post_data,
        headers,
        intercept_response: params.intercept_response.unwrap_or(false),
    })
}

pub(in crate::domains::fetch) fn parsed_continue_request_url(
    command: &DevToolsContinueInterceptedRequestCommand,
) -> Result<Option<Url>, ()> {
    match command.url.as_deref() {
        Some(url) => parse_continue_request_url(url).map(Some),
        None => Ok(None),
    }
}

/// 释放原暂停阶段；参数为连接、命令编号、所属目标及请求，返回既有任务步骤，校验错误保留为协议错误。
/// CDP 不带请求改写的 continueRequest 也可释放响应暂停，必须复用响应完成链，不能当成不存在的请求。
fn start_devtools_continue_intercepted_request_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: &DevToolsContinueInterceptedRequestCommand,
) -> FetchCommandTaskStep {
    let command_session_id = owner.session_id();
    let parsed_url = match parsed_continue_request_url(command) {
        Ok(parsed_url) => parsed_url,
        Err(()) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let request_id = command.request_id.as_str().to_owned();
    let action_session_id = action_session_id_for_devtools_context(
        command_session_id,
        command.context.protocol,
        command.context.session_id.as_ref(),
    );
    if let Some(pending) = take_pending_subresource_fetch_request_for_action_session(
        conn,
        owner,
        action_session_id,
        &request_id,
    ) {
        let mut pending = pending;
        let command_headers =
            command
                .headers
                .clone()
                .map(|headers| match command.context.protocol {
                    FrontendProtocol::Cdp => moli_fetch::RequestHeaderOverride::current_request(
                        headers,
                        pending
                            .request_stage_pause_state()
                            .and_then(|chain| chain.header_override.as_ref()),
                    ),
                    FrontendProtocol::WebDriverClassic | FrontendProtocol::WebDriverBidi => {
                        moli_fetch::RequestHeaderOverride::RedirectChain(headers)
                    }
                });
        if pending
            .request_stage_pause_state()
            .is_some_and(|chain| !chain.remaining_sessions.is_empty())
        {
            pending.apply_request_stage_continue_modifications(
                parsed_url,
                command.method.clone(),
                command.post_data.clone(),
                command_headers,
            );
            let Some(event) =
                super::super::subresource::next_chained_subresource_request_pause_event(conn, pending)
            else {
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
        let (chain_url, chain_method, chain_body, chain_headers) =
            pending.accumulated_request_stage_continue_modifications();
        let parsed_url = parsed_url.or(chain_url);
        let method = command.method.clone().or(chain_method);
        let post_data = if command.post_data.is_some() {
            command.post_data.clone().map(Some)
        } else {
            chain_body
        };
        let headers = command_headers.or(chain_headers);
        pending.request_stage_chain = None;
        let configured_response_stage = conn
            .target_fetch_subresource_interception_snapshot_for_owner(owner)
            .is_some_and(|snapshot| {
                snapshot.has_response_stage_candidate(pending.resource_type.into())
            });
        let intercept_response = command.intercept_response || configured_response_stage;
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation().cloned() {
            if intercept_response {
                let registered = if command.intercept_response {
                    conn.register_in_flight_response_stage_subresource_fetch_request_for_owner(owner, Some(request_id.clone()), pending.clone(), Vec::new())
                } else { conn.register_in_flight_deferred_response_stage_subresource_fetch_request_for_owner(owner, Some(request_id.clone()), pending.clone()) };
                if !registered { continuation.fail("Parser response owner is closed".to_owned()); return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000,"RequestNotFound")); }
            }
            if !continuation.continue_request(parsed_url, intercept_response) {
                if intercept_response { conn.take_in_flight_subresource_fetch_request_for_owner(owner, pending.internal_id); }
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    "RequestNotFound",
                ));
            }
            return FetchCommandTaskStep::Complete(CommandOutputPlan::success());
        }
        let handle_auth_requests = conn.target_fetch_handle_auth_requests_for_owner(owner);
        let should_register =
            pending.resource_type != SubresourceResourceType::WebSocket || intercept_response;
        let correlation = match if configured_response_stage && !command.intercept_response {
            PreparedSubresourceCorrelation::prepare_deferred_response_stage(
                conn,
                owner,
                &request_id,
                &pending,
            )
        } else {
            PreparedSubresourceCorrelation::prepare(
                conn,
                owner,
                &request_id,
                &pending,
                should_register,
            )
        } {
            Some(correlation) => correlation,
            None => {
                conn.register_pending_subresource_fetch_request_for_owner(
                    owner, request_id, pending,
                );
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    "RequestNotFound",
                ));
            }
        };
        let pending_page = match conn.loaded_page_mut_for_protocol_access_for_owner(owner) {
            Ok(page) => page
                .start_continue_pending_subresource_fetch(
                    pending.internal_id,
                    parsed_url,
                    method,
                    post_data,
                    headers,
                    intercept_response,
                    handle_auth_requests,
                )
                .map_err(|error| format!("subresource fetch continue failed: {error}")),
            Err(message) => Err(message.to_owned()),
        };
        let pending_page = match pending_page {
            Ok(pending_page) => pending_page,
            Err(message) => {
                correlation.rollback(conn);
                conn.register_pending_subresource_fetch_request_for_owner(
                    owner, request_id, pending,
                );
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, message));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::ContinueRequest {
                state: Box::new(PendingContinueRequestState::SubresourceFetch { correlation }),
            },
            PendingFetchCommandOperation::Page(pending_page),
        ));
    }
    if let Some(mut pending) = take_pending_navigation(conn, owner, action_session_id, &request_id)
    {
        if command.intercept_response {
            pending.intercept_response = true;
            pending.response_stage_url_match_policy =
                crate::conn::ResponseStageUrlMatchPolicy::AlreadyMatched;
        }
        if let Some(parsed) = parsed_url {
            pending.navigation.requested_url = parsed;
        }
        if let Some(method) = command.method.clone() {
            pending.navigation.request_method = method;
        }
        if let Some(body) = command.post_data.clone() {
            pending.navigation.set_request_body_text(body);
        }
        if let Some(headers) = command.headers.clone() {
            if command.context.protocol == FrontendProtocol::Cdp {
                pending
                    .navigation
                    .redirect_headers
                    .get_or_insert_with(|| pending.navigation.request_headers.clone());
            } else {
                pending.navigation.redirect_headers = None;
            }
            pending.navigation.request_headers = headers;
        }
        pending.request_cookie_report = page::navigation_cookie_access_report(
            conn,
            command_session_id,
            &pending.navigation.requested_url,
            &pending.navigation.request_method,
            None,
            pending.navigation.request_load_policy,
            None,
        );
        network::record_main_document_request_body(conn, &pending.navigation);
        // 使用现有导航任务捕获输入，只在唯一 pending wait 中等待网络，actor 继续处理控制请求。
        let operation = if !pending.intercept_response && !conn.target_fetch_matches_auth_required_for_owner(owner, &pending.navigation.requested_url) {
            let Some(token) = pending.document_navigation_token.as_ref() else {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "NavigationSuperseded"));
            };
            let Some(job) = conn.navigation_load_job_for_navigation(token, &pending.navigation, network::MainDocumentBodyProgressSource::default(), None) else {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "NavigationSuperseded"));
            };
            let body_sink = conn.background_navigation_completion_sender_for_owner(owner).map(|sender| BackgroundNavigationBodyCompletionSink::new(sender, token.clone(), pending.navigation.clone()));
            PendingFetchCommandOperation::Navigation { job: Box::new(job), body_sink }
        } else {
            PendingFetchCommandOperation::Ready
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::ContinueRequest {
                state: Box::new(PendingContinueRequestState::Navigation { pending: Box::new(pending) }),
            },
            operation,
        ));
    }
    if command.context.protocol == FrontendProtocol::Cdp && command.url.is_none() && command.method.is_none() && command.post_data.is_none() && command.headers.is_none() && !command.intercept_response {
        return start_devtools_continue_intercepted_response_command(conn, command_id, owner, &DevToolsContinueInterceptedResponseCommand {
            context: command.context.clone(),
            request_id: command.request_id.clone(),
            response_code: None,
            response_headers: None,
            response_phrase: None,
            auth_credentials: None,
        });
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

pub(in crate::domains::fetch) async fn complete_continue_request_command_async(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: CompletedFetchCommandOperation,
    state: PendingContinueRequestState,
    out: &mut FetchCommandOutput,
    command_context: &mut crate::conn::CommandDispatchContext,
) {
    match state {
        PendingContinueRequestState::SubresourceFetch { correlation } => {
            if let Err(error) = finish_continue_subresource_request(conn, owner, completed.into_page_completion()) {
                correlation.rollback(conn);
                out.push_error(-32000, error);
                return;
            }
            emit_devtools_empty_success(out);
        }
        PendingContinueRequestState::Navigation { pending } => {
            emit_devtools_empty_success(out);
            match completed {
                CompletedFetchCommandOperation::Navigation(navigation) => super::super::navigation::complete_prepared_navigation_into_fetch_output(conn, out, *pending, *navigation, command_context).await,
                _ => load_or_pause_navigation_for_auth_as_background_events_async(conn, out, *pending, None, None).await,
            }
        }
    }
}

fn finish_continue_subresource_request(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Option<Result<CompletedPageCommand, String>>,
) -> Result<(), String> {
    let completion = completed.ok_or_else(|| "Missing renderer completion".to_owned())??;
    let page = conn.loaded_page_mut_for_protocol_access_for_owner(owner)?;
    page.finish_continue_pending_subresource_fetch(completion)
        .map(|_| ())
        .map_err(|error| format!("subresource fetch continue failed: {error}"))
}

pub(in crate::domains::fetch) enum PendingFailRequestState {
    Navigation {
        pending: Box<crate::conn::PendingFetchNavigation>,
        failure: DevToolsRequestFailure,
    },
    SubresourceFetch {
        pending: Box<crate::conn::PendingSubresourceFetchRequest>,
    },
    SubresourceResponse {
        pending: Box<crate::conn::PendingSubresourceFetchResponseRequest>,
    },
    ResponseTransfer {
        transfer: Box<crate::conn::PausedDocumentTransfer>,
        failure: DevToolsRequestFailure,
    },
}

pub(in crate::domains::fetch) fn start_fail_request_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: FailRequestParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let failure = navigation_fail_request_failure(params.error_reason);
    let command = build_cdp_fail_intercepted_request_command(conn, cmd, params.request_id, failure);
    start_devtools_fetch_command(
        conn,
        cmd.id,
        cmd.session_id,
        AutomationCommand::FailInterceptedRequest(command),
    )
}

pub(in crate::domains::fetch) fn build_cdp_fail_intercepted_request_command(
    conn: &CdpConnection,
    cmd: &Cmd<'_>,
    request_id: String,
    failure: DevToolsRequestFailure,
) -> DevToolsFailInterceptedRequestCommand {
    let (browser_context_id, target_id) =
        devtools_fetch_owner_identity_for_session(conn, cmd.session_id);
    DevToolsFailInterceptedRequestCommand {
        context: cmd.automation_context(target_id.as_deref(), browser_context_id.as_deref()),
        request_id: DevToolsRequestId::from(request_id),
        failure,
    }
}

fn start_devtools_fail_intercepted_request_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: DevToolsFailInterceptedRequestCommand,
) -> FetchCommandTaskStep {
    let command_session_id = owner.session_id();
    let validate_request_id = command.context.protocol == FrontendProtocol::Cdp;
    let request_id = command.request_id.into_string();
    let failure = command.failure;
    let error_text = failure.to_string();
    let action_session_id = action_session_id_for_devtools_context(
        command_session_id,
        command.context.protocol,
        command.context.session_id.as_ref(),
    );

    if let Some(pending) = take_pending_navigation(conn, owner, action_session_id, &request_id) {
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FailRequest {
                state: Box::new(PendingFailRequestState::Navigation {
                    pending: Box::new(pending),
                    failure,
                }),
            },
            PendingFetchCommandOperation::Ready,
        ));
    }

    if let Some(pending) = take_pending_subresource_fetch_request_for_action_session(
        conn,
        owner,
        action_session_id,
        &request_id,
    ) {
        let pending = pending;
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation() {
            if !continuation.fail(error_text.clone()) {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    "RequestNotFound",
                ));
            }
            let mut plan = CommandOutputPlan::success();
            let mut events = Vec::new();
            let loader_id = conn
                .current_document_loader_id_for_owner(owner)
                .unwrap_or_else(|| DEFAULT_LOADER_ID.to_owned());
            network::emit_loading_failed(
                &mut events,
                command_session_id,
                &pending.network_request_id,
                &pending.frame_id,
                &loader_id,
                monotonic_timestamp_seconds(),
                &error_text,
                pending.resource_type.into(),
            );
            plan.extend_background_events(events);
            return FetchCommandTaskStep::Complete(plan);
        }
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
        let pending_page = match page
            .start_fail_pending_subresource_fetch(pending.internal_id, error_text.clone())
        {
            Ok(pending_page) => pending_page,
            Err(error) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    format!("subresource fetch fail failed: {error}"),
                ));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FailRequest {
                state: Box::new(PendingFailRequestState::SubresourceFetch {
                    pending: Box::new(pending),
                }),
            },
            PendingFetchCommandOperation::Page(pending_page),
        ));
    }

    if let Some(pending) = take_pending_subresource_response_request_for_action_session(
        conn,
        owner,
        action_session_id,
        &request_id,
    ) {
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation() {
            return FetchCommandTaskStep::Complete(if continuation.fail(error_text.clone()) { CommandOutputPlan::success() } else { CommandOutputPlan::error(-32000,"RequestNotFound") });
        }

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
        let pending_page = match page
            .start_fail_pending_subresource_response(pending.internal_id, error_text.clone())
        {
            Ok(pending_page) => pending_page,
            Err(error) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    format!("subresource response fail failed: {error}"),
                ));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FailRequest {
                state: Box::new(PendingFailRequestState::SubresourceResponse {
                    pending: Box::new(pending),
                }),
            },
            PendingFetchCommandOperation::Page(pending_page),
        ));
    }

    if let Some(transfer) =
        conn.take_fetch_response_transfer_for_cancellation_for_owner(owner, &request_id)
    {
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FailRequest {
                state: Box::new(PendingFailRequestState::ResponseTransfer {
                    transfer: Box::new(transfer),
                    failure,
                }),
            },
            PendingFetchCommandOperation::Ready,
        ));
    }

    pending_request_action_output_plan(conn, owner, &request_id, validate_request_id)
        .map_or_else(FetchCommandTaskStep::Complete, |()| {
            FetchCommandTaskStep::Complete(CommandOutputPlan::success())
        })
}

pub(in crate::domains::fetch) async fn complete_fail_request_command_async(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Option<Result<CompletedPageCommand, String>>,
    state: PendingFailRequestState,
    out: &mut FetchCommandOutput,
) {
    match state {
        PendingFailRequestState::Navigation { pending, failure } => {
            let pending = *pending;
            emit_devtools_empty_success(out);
            let token = pending.document_navigation_token;
            let navigation_state = pending.navigation;
            let navigation = network::materialize_navigation_load_result(
                conn,
                &navigation_state,
                Err(failure.into()),
            );
            complete_tokened_materialized_navigation_as_background_events_async(
                conn,
                out,
                token,
                navigation_state,
                navigation,
            )
            .await;
        }
        PendingFailRequestState::SubresourceFetch { pending } => {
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
                    if let Err(error) = page.finish_fail_pending_subresource_fetch(completion) {
                        out.push_error(-32000, format!("subresource fetch fail failed: {error}"));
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
            activity::flush_post_subresource_fetch_request_activity_background_events_async(
                conn,
                &mut events,
                owner.session_id(),
                &pending,
            )
            .await;
            out.extend_background_events(events);
        }
        PendingFailRequestState::SubresourceResponse { pending } => {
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
                    if let Err(error) = page.finish_fail_pending_subresource_response(completion) {
                        out.push_error(
                            -32000,
                            format!("subresource response fail failed: {error}"),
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
        PendingFailRequestState::ResponseTransfer { transfer, failure } => {
            let transfer = *transfer;
            let (token, navigation_state, navigation) = transfer.fail(failure.into());
            let navigation =
                network::materialize_navigation_load_result(conn, &navigation_state, navigation);
            emit_devtools_empty_success(out);
            complete_tokened_materialized_navigation_as_background_events_async(
                conn,
                out,
                token,
                navigation_state,
                navigation,
            )
            .await;
        }
    }
}

