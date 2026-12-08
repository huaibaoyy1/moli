use super::*;

#[derive(Debug, Clone)]
pub(crate) struct TargetFetchSubresourceInterceptionSnapshot {
    pub(super) enabled: bool,
    pub(super) event_session_id: Option<String>,
    pub(super) handle_auth_requests: bool,
    pub(super) fetch_sessions: BTreeMap<Option<String>, TargetFetchSessionConfig>,
    pub(super) fetch_session_order: Vec<Option<String>>,
    pub(super) patterns: Vec<FetchInterceptionPattern>,
    pub(super) network_intercepts: BTreeMap<String, TargetNetworkInterceptConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetFetchRequestStageSession {
    pub(crate) session_id: Option<String>,
    pub(crate) owner_kind: PendingSubresourceFetchOwnerKind,
    pub(crate) request_stage: FetchRequestStage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetFetchResponseStageSession {
    pub(crate) session_id: Option<String>,
    pub(crate) owner_kind: PendingSubresourceFetchOwnerKind,
    pub(crate) blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TargetFetchAuthRequiredSession {
    pub(crate) session_id: Option<String>,
    pub(crate) owner_kind: PendingSubresourceFetchOwnerKind,
    pub(crate) blocked_intercepts: Vec<DevToolsNetworkInterceptId>,
}

impl TargetFetchSubresourceInterceptionSnapshot {
    pub(super) fn ordered_fetch_sessions(
        &self,
    ) -> impl Iterator<Item = (&Option<String>, &TargetFetchSessionConfig)> {
        self.fetch_session_order
            .iter()
            .filter_map(|session_id| self.fetch_sessions.get_key_value(session_id))
    }

    pub(crate) fn event_session_id<'a>(
        &'a self,
        default_session_id: Option<&'a str>,
    ) -> Option<&'a str> {
        self.event_session_id.as_deref().or(default_session_id)
    }

    pub(crate) fn matching_request_stage(
        &self,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Option<FetchRequestStage> {
        if !self.enabled {
            return None;
        }
        matching_fetch_pattern(&self.patterns, resource_type, url)
            .map(|pattern| pattern.request_stage)
    }

    pub(crate) fn matching_fetch_request_stage_sessions(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Vec<TargetFetchRequestStageSession> {
        if !self.enabled {
            return Vec::new();
        }
        self.ordered_fetch_sessions()
            .filter_map(|(session_id, config)| {
                let request_stage = if config.patterns.iter().any(|pattern| {
                    pattern.request_stage == FetchRequestStage::Request
                        && pattern.matches_request(resource_type, url)
                }) {
                    FetchRequestStage::Request
                } else if config.patterns.iter().any(|pattern| {
                    pattern.request_stage == FetchRequestStage::Response
                        && pattern.matches_request(resource_type, url)
                }) {
                    FetchRequestStage::Response
                } else {
                    return None;
                };
                Some(TargetFetchRequestStageSession {
                    session_id: session_id
                        .clone()
                        .or_else(|| default_session_id.map(str::to_owned)),
                    owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                    request_stage,
                })
            })
            .collect()
    }

    pub(crate) fn matching_request_stage_pause_sessions(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Vec<TargetFetchRequestStageSession> {
        let mut sessions = self
            .matching_fetch_request_stage_sessions(default_session_id, resource_type, url)
            .into_iter()
            .filter(|session| session.request_stage == FetchRequestStage::Request)
            .collect::<Vec<_>>();
        if let Some(network_session) =
            self.matching_network_request_stage_session(default_session_id, resource_type, url)
        {
            sessions.push(network_session);
        }
        sessions
    }

    pub(super) fn matching_network_request_stage_session(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Option<TargetFetchRequestStageSession> {
        if !self.enabled {
            return None;
        }
        self.network_intercepts
            .values()
            .find(|intercept| {
                intercept.patterns.iter().any(|pattern| {
                    pattern.request_stage == FetchRequestStage::Request
                        && pattern.matches_request(resource_type, url)
                })
            })
            .map(|intercept| TargetFetchRequestStageSession {
                session_id: intercept
                    .session_id
                    .clone()
                    .or_else(|| default_session_id.map(str::to_owned)),
                owner_kind: PendingSubresourceFetchOwnerKind::NetworkOrBidi,
                request_stage: FetchRequestStage::Request,
            })
    }

    pub(crate) fn matching_fetch_response_stage_sessions(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Vec<TargetFetchResponseStageSession> {
        if !self.enabled {
            return Vec::new();
        }
        self.ordered_fetch_sessions()
            .filter(|(_, config)| {
                config.patterns.iter().any(|pattern| {
                    pattern.request_stage == FetchRequestStage::Response
                        && pattern.matches_request(resource_type, url)
                })
            })
            .map(|(session_id, _)| TargetFetchResponseStageSession {
                session_id: session_id
                    .clone()
                    .or_else(|| default_session_id.map(str::to_owned)),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                blocked_intercepts: Vec::new(),
            })
            .collect()
    }

    pub(crate) fn matching_response_stage_pause_sessions(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Vec<TargetFetchResponseStageSession> {
        let mut sessions =
            self.matching_fetch_response_stage_sessions(default_session_id, resource_type, url);
        if let Some(network_session) =
            self.matching_network_response_stage_session(default_session_id, resource_type, url)
        {
            sessions.push(network_session);
        }
        sessions
    }

    pub(super) fn matching_network_response_stage_session(
        &self,
        default_session_id: Option<&str>,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Option<TargetFetchResponseStageSession> {
        if !self.enabled {
            return None;
        }
        let blocked_intercepts = matching_network_intercepts(
            &self.network_intercepts,
            FetchRequestStage::Response,
            resource_type,
            url,
        );
        if blocked_intercepts.is_empty() {
            return None;
        }
        let intercept = self.network_intercepts.values().find(|intercept| {
            intercept.patterns.iter().any(|pattern| {
                pattern.request_stage == FetchRequestStage::Response
                    && pattern.matches_request(resource_type, url)
            })
        })?;
        Some(TargetFetchResponseStageSession {
            session_id: intercept
                .session_id
                .clone()
                .or_else(|| default_session_id.map(str::to_owned)),
            owner_kind: PendingSubresourceFetchOwnerKind::NetworkOrBidi,
            blocked_intercepts,
        })
    }

    pub(crate) fn matching_fetch_auth_required_sessions(
        &self,
        default_session_id: Option<&str>,
    ) -> Vec<TargetFetchAuthRequiredSession> {
        self.ordered_fetch_sessions()
            .filter(|(_, config)| config.handle_auth_requests)
            .map(|(session_id, _)| TargetFetchAuthRequiredSession {
                session_id: session_id
                    .clone()
                    .or_else(|| default_session_id.map(str::to_owned)),
                owner_kind: PendingSubresourceFetchOwnerKind::Fetch,
                blocked_intercepts: Vec::new(),
            })
            .collect()
    }

    pub(crate) fn matching_auth_required_pause_sessions(
        &self,
        default_session_id: Option<&str>,
        url: &Url,
    ) -> Vec<TargetFetchAuthRequiredSession> {
        let mut sessions = self.matching_fetch_auth_required_sessions(default_session_id);
        if let Some(network_session) =
            self.matching_network_auth_required_session(default_session_id, url)
        {
            sessions.push(network_session);
        }
        sessions
    }

    pub(super) fn matching_network_auth_required_session(
        &self,
        default_session_id: Option<&str>,
        url: &Url,
    ) -> Option<TargetFetchAuthRequiredSession> {
        if !self.enabled {
            return None;
        }
        let blocked_intercepts =
            matching_auth_required_network_intercepts(&self.network_intercepts, url);
        if blocked_intercepts.is_empty() {
            return None;
        }
        let intercept = self
            .network_intercepts
            .values()
            .find(|intercept| network_intercept_matches_auth_required(intercept, url))?;
        Some(TargetFetchAuthRequiredSession {
            session_id: intercept
                .session_id
                .clone()
                .or_else(|| default_session_id.map(str::to_owned)),
            owner_kind: PendingSubresourceFetchOwnerKind::NetworkOrBidi,
            blocked_intercepts,
        })
    }

    pub(crate) fn response_stage_owner_kind(
        &self,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Option<PendingSubresourceFetchOwnerKind> {
        if !self.enabled {
            return None;
        }
        if self.fetch_sessions.values().any(|config| {
            matching_fetch_pattern(&config.patterns, resource_type, url)
                .is_some_and(|pattern| pattern.request_stage == FetchRequestStage::Response)
        }) {
            return Some(PendingSubresourceFetchOwnerKind::Fetch);
        }
        (!matching_network_intercepts(
            &self.network_intercepts,
            FetchRequestStage::Response,
            resource_type,
            url,
        )
        .is_empty())
        .then_some(PendingSubresourceFetchOwnerKind::NetworkOrBidi)
    }

    pub(crate) fn response_stage_candidate_owner_kind(
        &self,
        resource_type: DevToolsNetworkResourceType,
    ) -> Option<PendingSubresourceFetchOwnerKind> {
        if !self.enabled {
            return None;
        }
        if self.fetch_sessions.values().any(|config| {
            config.patterns.iter().any(|pattern| {
                pattern.request_stage == FetchRequestStage::Response
                    && pattern
                        .resource_type_filter
                        .is_none_or(|filter| filter.matches_resource_type(resource_type))
            })
        }) {
            return Some(PendingSubresourceFetchOwnerKind::Fetch);
        }
        self.network_intercepts
            .values()
            .any(|intercept| {
                intercept.patterns.iter().any(|pattern| {
                    pattern.request_stage == FetchRequestStage::Response
                        && pattern
                            .resource_type_filter
                            .is_none_or(|filter| filter.matches_resource_type(resource_type))
                })
            })
            .then_some(PendingSubresourceFetchOwnerKind::NetworkOrBidi)
    }

    pub(crate) fn auth_required_owner_kind(
        &self,
        url: &Url,
    ) -> Option<PendingSubresourceFetchOwnerKind> {
        if self
            .fetch_sessions
            .values()
            .any(|config| config.handle_auth_requests)
        {
            return Some(PendingSubresourceFetchOwnerKind::Fetch);
        }
        (!matching_auth_required_network_intercepts(&self.network_intercepts, url).is_empty())
            .then_some(PendingSubresourceFetchOwnerKind::NetworkOrBidi)
    }

    pub(crate) fn matching_network_intercepts(
        &self,
        request_stage: FetchRequestStage,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> Vec<DevToolsNetworkInterceptId> {
        if !self.enabled {
            return Vec::new();
        }
        matching_network_intercepts(&self.network_intercepts, request_stage, resource_type, url)
    }

    pub(crate) fn matches_auth_required(&self, url: &Url) -> bool {
        matches_auth_required(self.handle_auth_requests, &self.network_intercepts, url)
    }

    pub(crate) fn matching_auth_required_network_intercepts(
        &self,
        url: &Url,
    ) -> Vec<DevToolsNetworkInterceptId> {
        matching_auth_required_network_intercepts(&self.network_intercepts, url)
    }

    pub(crate) fn has_response_stage_candidate(
        &self,
        resource_type: DevToolsNetworkResourceType,
    ) -> bool {
        self.enabled
            && self.patterns.iter().any(|pattern| {
                pattern.request_stage == FetchRequestStage::Response
                    && pattern
                        .resource_type_filter
                        .is_none_or(|filter| filter.matches_resource_type(resource_type))
            })
    }

    pub(crate) fn matches_response_stage(
        &self,
        resource_type: DevToolsNetworkResourceType,
        url: &Url,
    ) -> bool {
        self.enabled
            && self.patterns.iter().any(|pattern| {
                pattern.request_stage == FetchRequestStage::Response
                    && pattern.matches_request(resource_type, url)
            })
    }
}

pub(super) fn matching_network_intercepts(
    intercepts: &BTreeMap<String, TargetNetworkInterceptConfig>,
    request_stage: FetchRequestStage,
    resource_type: DevToolsNetworkResourceType,
    url: &Url,
) -> Vec<DevToolsNetworkInterceptId> {
    intercepts
        .iter()
        .filter(|(_, intercept)| {
            intercept.patterns.iter().any(|pattern| {
                pattern.request_stage == request_stage
                    && pattern.matches_request(resource_type, url)
            })
        })
        .map(|(intercept_id, _)| DevToolsNetworkInterceptId::from(intercept_id.as_str()))
        .collect()
}

pub(super) fn matches_auth_required(
    handle_auth_requests: bool,
    intercepts: &BTreeMap<String, TargetNetworkInterceptConfig>,
    url: &Url,
) -> bool {
    if !handle_auth_requests {
        return false;
    }
    if intercepts.is_empty() {
        return true;
    }
    intercepts
        .values()
        .any(|intercept| network_intercept_matches_auth_required(intercept, url))
}

pub(super) fn matching_auth_required_network_intercepts(
    intercepts: &BTreeMap<String, TargetNetworkInterceptConfig>,
    url: &Url,
) -> Vec<DevToolsNetworkInterceptId> {
    intercepts
        .iter()
        .filter(|(_, intercept)| network_intercept_matches_auth_required(intercept, url))
        .map(|(intercept_id, _)| DevToolsNetworkInterceptId::from(intercept_id.as_str()))
        .collect()
}

pub(super) fn network_intercept_matches_auth_required(
    intercept: &TargetNetworkInterceptConfig,
    url: &Url,
) -> bool {
    intercept.handle_auth_requests
        && intercept
            .auth_url_patterns
            .iter()
            .any(|pattern| url_pattern_matches(pattern, url.as_str()))
}

