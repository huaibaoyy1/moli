//! Browser handshake validation, independent of the socket transport.
use base64::{Engine, engine::general_purpose::STANDARD};
use moli_header_field::HeaderFields;

fn derive_accept_key(key: &[u8]) -> String {
    let mut value = key.to_vec();
    value.extend_from_slice(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    STANDARD.encode(moli_crypto::sha1_digest(&value))
}

pub(crate) type HandshakeResponse = http::Response<()>;

pub(crate) fn validate_handshake_response(
    request: &HeaderFields,
    response: &HandshakeResponse,
) -> Result<(), String> {
    if response.status() != http::StatusCode::SWITCHING_PROTOCOLS {
        return Err(format!(
            "WebSocket server returned HTTP status {}",
            response.status()
        ));
    }
    if !header_values_contain_token(response.headers(), http::header::UPGRADE, "websocket") {
        return Err("WebSocket handshake response is missing `Upgrade: websocket`".to_owned());
    }
    if !header_values_contain_token(response.headers(), http::header::CONNECTION, "upgrade") {
        return Err("WebSocket handshake response is missing `Connection: Upgrade`".to_owned());
    }
    let key = request_values(request, "sec-websocket-key")
        .next()
        .ok_or_else(|| "WebSocket request is missing Sec-WebSocket-Key".to_owned())?;
    let expected_accept = derive_accept_key(key);
    let accept = response
        .headers()
        .get(http::header::SEC_WEBSOCKET_ACCEPT)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| "WebSocket handshake response is missing Sec-WebSocket-Accept".to_owned())?;
    if accept.trim() != expected_accept {
        return Err("WebSocket handshake response has invalid Sec-WebSocket-Accept".to_owned());
    }
    if response
        .headers()
        .get_all(http::header::SEC_WEBSOCKET_ACCEPT)
        .iter()
        .count()
        != 1
    {
        return Err("WebSocket server returned multiple Sec-WebSocket-Accept values".to_owned());
    }
    if response
        .headers()
        .contains_key(http::header::SEC_WEBSOCKET_EXTENSIONS)
    {
        return Err("WebSocket server selected an unrequested extension".to_owned());
    }
    validate_response_subprotocol(request, response)
}

fn header_values_contain_token(
    headers: &http::HeaderMap,
    name: http::header::HeaderName,
    token: &str,
) -> bool {
    headers.get_all(name).iter().any(|value| {
        value
            .to_str()
            .ok()
            .into_iter()
            .flat_map(|value| value.split(','))
            .any(|value| value.trim().eq_ignore_ascii_case(token))
    })
}

fn validate_response_subprotocol(
    request: &HeaderFields,
    response: &HandshakeResponse,
) -> Result<(), String> {
    let selected_protocols = response
        .headers()
        .get_all(http::header::SEC_WEBSOCKET_PROTOCOL)
        .iter()
        .map(|value| {
            value
                .to_str()
                .map(|value| value.trim())
                .map_err(|error| format!("WebSocket response protocol is invalid: {error}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if selected_protocols.is_empty() {
        return Ok(());
    }
    if selected_protocols.len() != 1 {
        return Err("WebSocket server selected multiple subprotocols".to_owned());
    }
    let selected = selected_protocols[0];
    if selected.is_empty() {
        return Err("WebSocket server selected an empty subprotocol".to_owned());
    }
    if selected.contains(',') {
        return Err("WebSocket server selected multiple subprotocols".to_owned());
    }

    let requested = requested_subprotocols(request)?;
    if requested.iter().any(|protocol| protocol == selected) {
        Ok(())
    } else {
        Err(format!(
            "WebSocket server selected unrequested subprotocol `{selected}`"
        ))
    }
}

fn request_values<'a>(request: &'a HeaderFields, name: &str) -> impl Iterator<Item = &'a [u8]> {
    request
        .iter()
        .filter(move |(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_slice())
}

fn requested_subprotocols(request: &HeaderFields) -> Result<Vec<String>, String> {
    let mut protocols = Vec::new();
    for value in request_values(request, "sec-websocket-protocol") {
        let value = std::str::from_utf8(value)
            .map_err(|error| format!("WebSocket request protocol is invalid: {error}"))?;
        protocols.extend(
            value
                .split(',')
                .map(str::trim)
                .filter(|protocol| !protocol.is_empty())
                .map(ToOwned::to_owned),
        );
    }
    Ok(protocols)
}
