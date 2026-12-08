use super::target_session_owner::TargetSessionOwnerMut;
use super::*;
use crate::automation::{DevToolsNetworkInterceptId, DevToolsNetworkResourceType};
use crate::conn::state::{
    TargetFetchConfig, TargetFetchOwner, TargetFetchSubresourceInterceptionSnapshot,
};
use crate::conn::{
    CapturedBody, CommandOwnerScope, CompletedFetchResponseBodyStreamReadDispatch,
    FetchInterceptionPattern, FetchRequestStage, InFlightSubresourceFetchRequest,
    PausedDocumentTransfer, PendingFetchAuthNavigation, PendingFetchNavigation,
    PendingFetchResponseBodyStreamRead, PendingFetchResponseBodyStreamReadStart,
    PendingSubresourceFetchAuthRequest, PendingSubresourceFetchRequest,
    PendingSubresourceFetchResponseRequest, TargetRuntimeSlot,
};
use crate::domains::network::TargetIoStreamRead;

mod requests;
mod streams;
pub(crate) use requests::SessionOwnerPendingFetchState;
