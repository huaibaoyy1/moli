use crate::network_host::url_helpers::ResolveContextUrlError;
use std::fmt;

#[derive(Debug)]
pub(crate) enum RequestUrlError {
    Resolve(ResolveContextUrlError),
    AssociatedDocumentUnavailable,
    OpaqueWorkerBase { input: String },
}

impl From<ResolveContextUrlError> for RequestUrlError {
    fn from(error: ResolveContextUrlError) -> Self {
        Self::Resolve(error)
    }
}

impl fmt::Display for RequestUrlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Resolve(error) => error.fmt(f),
            Self::AssociatedDocumentUnavailable => {
                f.write_str("Request settings Document is unavailable")
            }
            Self::OpaqueWorkerBase { input } => write!(f, "Failed to parse URL from {input}"),
        }
    }
}

impl std::error::Error for RequestUrlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Resolve(error) => Some(error),
            Self::AssociatedDocumentUnavailable | Self::OpaqueWorkerBase { .. } => None,
        }
    }
}
