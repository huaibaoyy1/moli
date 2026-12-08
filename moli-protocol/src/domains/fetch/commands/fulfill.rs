use crate::automation::{AutomationCommand, DevToolsContinueInterceptedResponseCommand, DevToolsFulfillInterceptedRequestCommand, DevToolsRequestId, FrontendProtocol};
use crate::conn::{CapturedBody, CdpConnection, Cmd, CommandOwnerScope};
use crate::domains::command_output::CommandOutputPlan;
use crate::domains::{activity, network};
use moli_core::page::{CompletedPageCommand, RendererSyntheticResponseBody, SubresourceResourceType};

use super::super::helpers::{decode_base64_bytes, response_headers_from_params};
use super::super::navigation::{complete_tokened_materialized_navigation_as_background_events_async};
use super::super::params::{CloseWebSocketParams, DispatchWebSocketMessageParams, FulfillRequestParams, WebSocketMessageOpcode};
use super::super::state::{action_session_id_for_devtools_context, pending_request_action_result_with_id_validation, take_pending_navigation, take_pending_subresource_fetch_request_for_action_session, take_pending_subresource_response_request_for_action_session};
use super::super::{FetchCommandOutput, FetchCommandTaskStep, PendingFetchCommandDispatch, PendingFetchCommandKind, PendingFetchCommandOperation};

use super::request::{start_devtools_fetch_command, emit_devtools_empty_success};
use super::response::{devtools_fetch_owner_identity_for_session, start_devtools_continue_intercepted_response_command};
pub(in crate::domains::fetch) enum PendingFulfillRequestState {
    SubresourceFetch {
        pending: Box<crate::conn::PendingSubresourceFetchRequest>,
        request_id: String,
        network_request_id: String,
        websocket_socket_id: Option<u64>,
        register_synthetic_websocket: bool,
    },
    SubresourceResponse {
        pending: Box<crate::conn::PendingSubresourceFetchResponseRequest>,
    },
    Navigation {
        pending: Box<crate::conn::PendingFetchNavigation>,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        decoded_body: Option<RendererSyntheticResponseBody>,
    },
    ResponseTransfer {
        transfer: Box<crate::conn::PausedDocumentTransfer>,
        response_code: u16,
        response_headers: Vec<(String, Vec<u8>)>,
        decoded_body: Option<RendererSyntheticResponseBody>,
    },
}

pub(in crate::domains::fetch) enum PendingWebSocketCommandOperation {
    DispatchText,
    DispatchBinary,
    Close,
}

pub(in crate::domains::fetch) fn start_fulfill_request_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: FulfillRequestParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let body = match params.body {
        Some(body) => match decode_base64_bytes(&body) {
            Ok(bytes) => Some(bytes),
            Err(()) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32602,
                    "InvalidParams",
                ));
            }
        },
        None => None,
    };
    let response_headers = match response_headers_from_params(
        params.response_headers,
        params.binary_response_headers.as_deref(),
    ) {
        Ok(headers) => headers,
        Err(()) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let response_code = params.response_code.unwrap_or(200);
    let command = build_cdp_fulfill_intercepted_request_command(
        conn,
        cmd,
        params.request_id,
        response_code,
        response_headers,
        body,
        params.response_phrase,
    );
    start_devtools_fetch_command(
        conn,
        cmd.id,
        cmd.session_id,
        AutomationCommand::FulfillInterceptedRequest(command),
    )
}

pub(in crate::domains::fetch) fn build_cdp_fulfill_intercepted_request_command(
    conn: &CdpConnection,
    cmd: &Cmd<'_>,
    request_id: String,
    response_code: u16,
    response_headers: Vec<(String, Vec<u8>)>,
    body: Option<Vec<u8>>,
    response_phrase: Option<String>,
) -> DevToolsFulfillInterceptedRequestCommand {
    let (browser_context_id, target_id) =
        devtools_fetch_owner_identity_for_session(conn, cmd.session_id);
    DevToolsFulfillInterceptedRequestCommand {
        context: cmd.automation_context(target_id.as_deref(), browser_context_id.as_deref()),
        request_id: DevToolsRequestId::from(request_id),
        response_code,
        response_headers,
        body,
        response_phrase,
    }
}

/// 用原暂停能力回填；参数为连接、命令编号、owner和响应，返回原任务步骤，校验错误写协议结果。
/// Response省略正文时沿原响应续传，保留原字节与一次性消费，不在actor复制正文或读盘。
pub(in crate::domains::fetch) fn start_devtools_fulfill_intercepted_request_command(
    conn: &mut CdpConnection,
    command_id: Option<u64>,
    owner: &CommandOwnerScope,
    command: DevToolsFulfillInterceptedRequestCommand,
) -> FetchCommandTaskStep {
    let command_session_id = owner.session_id();
    let validate_request_id = command.context.protocol == FrontendProtocol::Cdp;
    let request_id = command.request_id.into_string();
    let response_code = command.response_code;
    let response_headers = command.response_headers;
    let decoded_body = command.body.map(RendererSyntheticResponseBody::from_bytes);
    let _ = command.response_phrase;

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
        let pending = pending;
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation() {
            let body = decoded_body
                .unwrap_or_else(RendererSyntheticResponseBody::empty)
                .into_body_bytes();
            if !continuation.fulfill(response_code, response_headers, body) {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    "RequestNotFound",
                ));
            }
            return FetchCommandTaskStep::Complete(CommandOutputPlan::success());
        }
        let network_request_id = pending.network_request_id.clone();
        let websocket_socket_id = pending.websocket_socket_id;
        let register_synthetic_websocket =
            pending.resource_type == SubresourceResourceType::WebSocket && response_code == 101;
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
        let pending_page = match page.start_fulfill_pending_subresource_fetch(
            pending.internal_id,
            response_code,
            response_headers.clone(),
            decoded_body.unwrap_or_else(RendererSyntheticResponseBody::empty),
        ) {
            Ok(pending_page) => pending_page,
            Err(error) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    format!("subresource fetch fulfill failed: {error}"),
                ));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FulfillRequest {
                state: Box::new(PendingFulfillRequestState::SubresourceFetch {
                    pending: Box::new(pending),
                    request_id,
                    network_request_id,
                    websocket_socket_id,
                    register_synthetic_websocket,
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
        // Response省略body等价于保留原正文并改响应头，复用原续传以免复制正文或在actor读盘。
        if decoded_body.is_none() {
            conn.register_pending_subresource_fetch_response_request_for_owner(owner, request_id.clone(), pending);
            return start_devtools_continue_intercepted_response_command(conn, command_id, owner, &DevToolsContinueInterceptedResponseCommand {
                context: command.context,
                request_id: DevToolsRequestId::from(request_id),
                response_code: Some(response_code),
                response_headers: Some(response_headers),
                response_phrase: None,
                auth_credentials: None,
            });
        }
        if let Some(continuation) = pending.detached_parser_script_fetch_continuation() {
            let body = decoded_body.unwrap_or_else(RendererSyntheticResponseBody::empty).into_body_bytes();
            return FetchCommandTaskStep::Complete(if continuation.fulfill(response_code, response_headers, body) { CommandOutputPlan::success() } else { CommandOutputPlan::error(-32000,"RequestNotFound") });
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
        let pending_page = match page.start_fulfill_pending_subresource_response(
            pending.internal_id,
            response_code,
            response_headers.clone(),
            decoded_body.unwrap_or_else(RendererSyntheticResponseBody::empty),
        ) {
            Ok(pending_page) => pending_page,
            Err(error) => {
                return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                    -32000,
                    format!("subresource response fulfill failed: {error}"),
                ));
            }
        };
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FulfillRequest {
                state: Box::new(PendingFulfillRequestState::SubresourceResponse {
                    pending: Box::new(pending),
                }),
            },
            PendingFetchCommandOperation::Page(pending_page),
        ));
    }

    if let Some(pending) = take_pending_navigation(conn, owner, action_session_id, &request_id) {
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FulfillRequest {
                state: Box::new(PendingFulfillRequestState::Navigation {
                    pending: Box::new(pending),
                    response_code,
                    response_headers: response_headers.clone(),
                    decoded_body,
                }),
            },
            PendingFetchCommandOperation::Ready,
        ));
    }

    if let Some(transfer) =
        conn.take_available_fetch_response_transfer_for_owner(owner, &request_id)
    {
        return FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new_for_owner(
            command_id,
            owner.clone(),
            PendingFetchCommandKind::FulfillRequest {
                state: Box::new(PendingFulfillRequestState::ResponseTransfer {
                    transfer: Box::new(transfer),
                    response_code,
                    response_headers,
                    decoded_body,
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

pub(in crate::domains::fetch) async fn complete_fulfill_request_command_async(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Option<Result<CompletedPageCommand, String>>,
    state: PendingFulfillRequestState,
    out: &mut FetchCommandOutput,
) {
    match state {
        PendingFulfillRequestState::SubresourceFetch {
            pending,
            request_id,
            network_request_id,
            websocket_socket_id,
            register_synthetic_websocket,
        } => {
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
                    if let Err(error) = page.finish_fulfill_pending_subresource_fetch(completion) {
                        out.push_error(
                            -32000,
                            format!("subresource fetch fulfill failed: {error}"),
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
            if register_synthetic_websocket && let Some(socket_id) = websocket_socket_id {
                conn.register_synthetic_websocket_request_for_owner(
                    owner,
                    request_id,
                    network_request_id,
                    socket_id,
                );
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
        PendingFulfillRequestState::SubresourceResponse { pending } => {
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
                    if let Err(error) = page.finish_fulfill_pending_subresource_response(completion)
                    {
                        out.push_error(
                            -32000,
                            format!("subresource response fulfill failed: {error}"),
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
        PendingFulfillRequestState::Navigation {
            pending,
            response_code,
            response_headers,
            decoded_body,
        } => {
            let pending = *pending;
            emit_devtools_empty_success(out);
            let token = pending.document_navigation_token;
            let body = CapturedBody::from_optional_renderer_synthetic_response_body(decoded_body);
            let navigation_state = pending.navigation;
            let navigation = conn
                .build_navigation_from_buffered_body_source_for_navigation_async(
                    token.as_ref(),
                    &navigation_state,
                    navigation_state.requested_url.clone(),
                    response_code,
                    response_headers,
                    body,
                    pending.request_cookie_report,
                    Default::default(),
                    network::MainDocumentBodyProgressSource::default(),
                )
                .await;
            let navigation =
                network::materialize_navigation_load_result(conn, &navigation_state, navigation);
            complete_tokened_materialized_navigation_as_background_events_async(
                conn,
                out,
                token,
                navigation_state,
                navigation,
            )
            .await;
        }
        PendingFulfillRequestState::ResponseTransfer {
            transfer,
            response_code,
            response_headers,
            decoded_body,
        } => {
            let transfer = *transfer;
            emit_devtools_empty_success(out);
            let (token, navigation_state, navigation) = transfer
                .fulfill_synthetic_async(
                    conn,
                    response_code,
                    response_headers,
                    CapturedBody::from_optional_renderer_synthetic_response_body(decoded_body),
                )
                .await;
            let navigation =
                network::materialize_navigation_load_result(conn, &navigation_state, navigation);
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

pub(in crate::domains::fetch) fn pending_request_action_output_plan(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    request_id: &str,
    validate_request_id: bool,
) -> Result<(), CommandOutputPlan> {
    pending_request_action_result_with_id_validation(conn, owner, request_id, validate_request_id)
}

pub(in crate::domains::fetch) fn start_dispatch_websocket_message_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: DispatchWebSocketMessageParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let Some(socket_id) =
        conn.synthetic_websocket_socket_id_for_session_owner(cmd.session_id, &params.request_id)
    else {
        return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "RequestNotFound"));
    };

    let page = match conn.loaded_page_mut_for_protocol_access(cmd.session_id) {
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
    let (operation, pending_page) = match WebSocketMessageOpcode::parse(&params.opcode) {
        Some(WebSocketMessageOpcode::Text) => (
            PendingWebSocketCommandOperation::DispatchText,
            page.start_receive_synthetic_websocket_text(socket_id, params.data),
        ),
        Some(WebSocketMessageOpcode::Binary) => {
            let bytes = match decode_base64_bytes(&params.data) {
                Ok(bytes) => bytes,
                Err(()) => {
                    return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                        -32602,
                        "InvalidParams",
                    ));
                }
            };
            (
                PendingWebSocketCommandOperation::DispatchBinary,
                page.start_receive_synthetic_websocket_binary(socket_id, bytes),
            )
        }
        None => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let pending = match pending_page {
        Ok(pending) => pending,
        Err(error) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    };
    FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new(
        conn,
        cmd.id,
        cmd.session_id,
        PendingFetchCommandKind::DispatchWebSocketMessage { operation },
        PendingFetchCommandOperation::Page(pending),
    ))
}

pub(in crate::domains::fetch) fn start_close_websocket_command(
    conn: &mut CdpConnection,
    cmd: &Cmd<'_>,
) -> FetchCommandTaskStep {
    let params: CloseWebSocketParams = match cmd.get_params() {
        Ok(Some(params)) => params,
        _ => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32602,
                "InvalidParams",
            ));
        }
    };
    let Some(socket_id) =
        conn.synthetic_websocket_socket_id_for_session_owner(cmd.session_id, &params.request_id)
    else {
        return FetchCommandTaskStep::Complete(CommandOutputPlan::error(-32000, "RequestNotFound"));
    };

    let page = match conn.loaded_page_mut_for_protocol_access(cmd.session_id) {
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
    let pending = match page.start_close_synthetic_websocket_from_server(
        socket_id,
        params.code,
        params.reason,
    ) {
        Ok(pending) => pending,
        Err(error) => {
            return FetchCommandTaskStep::Complete(CommandOutputPlan::error(
                -32000,
                error.to_string(),
            ));
        }
    };
    FetchCommandTaskStep::Pending(PendingFetchCommandDispatch::new(
        conn,
        cmd.id,
        cmd.session_id,
        PendingFetchCommandKind::CloseWebSocket,
        PendingFetchCommandOperation::Page(pending),
    ))
}

pub(in crate::domains::fetch) fn complete_websocket_page_command(
    conn: &mut CdpConnection,
    owner: &CommandOwnerScope,
    completed: Option<Result<CompletedPageCommand, String>>,
    operation: PendingWebSocketCommandOperation,
    out: &mut FetchCommandOutput,
) {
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
    let result = match conn.loaded_page_mut_for_protocol_access_for_owner(owner) {
        Ok(page) => match operation {
            PendingWebSocketCommandOperation::DispatchText => {
                page.finish_receive_synthetic_websocket_text(completion)
            }
            PendingWebSocketCommandOperation::DispatchBinary => {
                page.finish_receive_synthetic_websocket_binary(completion)
            }
            PendingWebSocketCommandOperation::Close => {
                page.finish_close_synthetic_websocket_from_server(completion)
            }
        },
        Err(message) if message == "NoDocumentLoaded" => {
            out.push_error(-32000, "NoDocumentLoaded");
            return;
        }
        Err(message) => {
            out.push_error(-32000, message);
            return;
        }
    };
    match result {
        Ok(()) => out.push_success(),
        Err(error) => out.push_error(-32000, error.to_string()),
    }
}

