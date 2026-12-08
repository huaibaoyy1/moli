use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::{Value, json};
use url::Url;

use super::super::fetch_support::{
    ClaimedSubresourceContinueRequest, CompletedDocumentBodyRead, DocumentBodySource,
    InFlightSubresourceFetchRequest, PausedDocumentTransfer, PausedDocumentTransfers,
    PendingDocumentBodyRead, PendingFetchAuthNavigation, PendingFetchNavigation,
    PendingFetchResponseBodyStreamRead, PendingFetchResponseBodyStreamReadStart,
    PendingSubresourceFetchAuthRequest, PendingSubresourceFetchOwnerKind,
    PendingSubresourceFetchRequest, PendingSubresourceFetchResponseRequest,
    ResponseStageUrlMatchPolicy, fetch_subresource_interception_config_for_patterns,
    matching_fetch_pattern,
};
pub(super) use super::super::fetch_support::{
    FetchInterceptionPattern, FetchRequestStage, FetchResourceTypeFilter, OpenBodyStreamError,
};
use super::DocumentNavigationToken;
use super::navigation_outcome::NavigationDispatchState;
use super::runtime_slot::TargetRuntimeSlot;
use crate::automation::{DevToolsNetworkInterceptId, DevToolsNetworkResourceType};
use moli_fetch::url_pattern_matches;

mod pending;
pub use pending::*;
mod config;
pub use config::*;
mod types;
pub(crate) use types::*;
mod owner;
pub use owner::*;
#[cfg(test)]
mod tests;
