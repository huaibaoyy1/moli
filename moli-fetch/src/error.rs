use anyhow::{Result, bail};
use http::StatusCode;

pub const NET_ERR_ABORTED_ERROR_TEXT: &str = "net::ERR_ABORTED";

/// Explicit request cancellation, independent of diagnostic context or wording.
#[derive(Debug, Clone, Copy)]
pub struct FetchCancelled;

impl std::fmt::Display for FetchCancelled {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(NET_ERR_ABORTED_ERROR_TEXT)
    }
}

impl std::error::Error for FetchCancelled {}

/// Recognizes cancellation through typed causes, including shared body errors.
pub fn is_fetch_cancelled(error: &anyhow::Error) -> bool {
    error.is::<FetchCancelled>()
        || error.chain().any(|cause| cause.is::<FetchCancelled>())
}

pub(crate) fn browser_network_error_text(error: &anyhow::Error) -> &'static str {
    if is_fetch_cancelled(error) {
        return NET_ERR_ABORTED_ERROR_TEXT;
    }

    if let Some(error) = error
        .chain()
        .find_map(|cause| cause.downcast_ref::<wreq::Error>())
    {
        if error.is_proxy_connect() {
            return "net::ERR_PROXY_CONNECTION_FAILED";
        }
        if error.is_timeout() {
            return "net::ERR_TIMED_OUT";
        }
        if error.is_connection_reset() {
            return "net::ERR_CONNECTION_RESET";
        }
        if error.is_tls() {
            return "net::ERR_CERT_AUTHORITY_INVALID";
        }
        if error.is_connect() {
            return "net::ERR_CONNECTION_REFUSED";
        }
        return "net::ERR_FAILED";
    }

    "net::ERR_FAILED"
}

pub fn ensure_http_status_success(
    request_url: &str,
    status: u16,
    allow_http_auth_challenge_status: bool,
) -> Result<()> {
    if (200..=299).contains(&status) {
        return Ok(());
    }

    if allow_http_auth_challenge_status && matches!(status, 401 | 407) {
        return Ok(());
    }

    let reason = StatusCode::from_u16(status)
        .ok()
        .and_then(|status| status.canonical_reason())
        .unwrap_or("Unknown");
    bail!("HTTP request `{request_url}` returned {} {reason}", status)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancellation_survives_context_without_matching_diagnostic_text() {
        for error in [
            anyhow::Error::new(FetchCancelled),
            anyhow::Error::new(FetchCancelled)
                .context("transport stopped")
                .context("failed to prepare page"),
            anyhow::anyhow!("inner detail").context(FetchCancelled),
        ] {
            assert!(is_fetch_cancelled(&error), "{error:#}");
            assert_eq!(
                browser_network_error_text(&error),
                NET_ERR_ABORTED_ERROR_TEXT
            );
        }
    }

    #[test]
    fn cancellation_words_cannot_change_a_non_cancelled_failure() {
        for message in ["net::ERR_ABORTED", "request cancelled", "Callback aborted"] {
            let error = anyhow::anyhow!(message).context("failed to fetch");
            assert!(!is_fetch_cancelled(&error));
            assert_eq!(browser_network_error_text(&error), "net::ERR_FAILED");
        }
    }
}
