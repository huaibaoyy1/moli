use moli_fetch::{WebSocketConnector, WebSocketRequest, WebSocketShutdown};
use moli_header_field::HeaderFields;

use crate::{
    ConnectOptions,
    frames::{FrameReader, FrameWriter},
    handshake::{HandshakeResponse, validate_handshake_response},
    request::PreparedWebSocketRequest,
};

/// 已打开的连接；丢弃即断开。
pub(crate) struct Connection {
    pub reader: FrameReader,
    pub writer: FrameWriter,
    /// 所属网络运行时的关闭信号。
    pub shutdown: WebSocketShutdown,
}

pub(crate) struct OpenedConnection {
    pub connection: Connection,
    pub request_headers: HeaderFields,
    pub response: HandshakeResponse,
}

pub(crate) async fn open_websocket_connection(
    connector: &WebSocketConnector,
    request: PreparedWebSocketRequest,
    context: &ConnectOptions,
) -> Result<OpenedConnection, String> {
    // 页面自定义头保留原写法；其余头的大小写与顺序由传输层按 Chrome 排列。
    let headers = request
        .headers
        .iter()
        .map(|(name, value)| {
            let name = context
                .extra_headers
                .iter()
                .find(|(extra, _)| extra.eq_ignore_ascii_case(name.as_str()))
                .map_or(name.as_str(), |(extra, _)| extra.as_str());
            (name.to_owned(), value.as_bytes().to_vec())
        })
        .collect();
    // WebSocket opening handshakes use credentials=include, including across
    // origins: https://websockets.spec.whatwg.org/#opening-handshake
    let handshake = connector
        .connect(WebSocketRequest {
            url: request.url,
            headers: HeaderFields::from_bytes(headers),
            http_proxy: context.http_proxy.clone(),
            http_no_proxy: context.http_no_proxy.clone(),
            http_host_resolve: context.http_host_resolve.clone(),
            proxy_bearer_token: context.proxy_bearer_token.clone(),
            tls: context.tls.clone(),
            emulation: context.emulation.clone(),
        })
        .await
        .map_err(|error| format!("{error:#}"))?;
    let mut response = HandshakeResponse::new(());
    *response.status_mut() = handshake.status;
    *response.headers_mut() = handshake.response_headers;
    validate_handshake_response(&handshake.request_headers, &response)?;
    let io = handshake
        .io
        .ok_or_else(|| "WebSocket server did not switch protocols".to_owned())?;
    let (reader, writer) = tokio::io::split(io);
    Ok(OpenedConnection {
        connection: Connection {
            reader: FrameReader::new(reader),
            writer: FrameWriter(writer),
            shutdown: handshake.shutdown,
        },
        request_headers: handshake.request_headers,
        response,
    })
}
