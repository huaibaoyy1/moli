use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFetchConfig {
    pub(super) enabled: bool,
    pub(super) session_id: Option<String>,
    pub(super) handle_auth_requests: bool,
    pub(super) request_stage: FetchRequestStage,
    pub(super) url_pattern: String,
    pub(super) resource_type_filter: Option<FetchResourceTypeFilter>,
    pub(super) patterns: Vec<FetchInterceptionPattern>,
    pub(super) fetch_sessions: BTreeMap<Option<String>, TargetFetchSessionConfig>,
    pub(super) fetch_session_order: Vec<Option<String>>,
    pub(super) network_intercepts: BTreeMap<String, TargetNetworkInterceptConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TargetFetchSessionConfig {
    pub(super) handle_auth_requests: bool,
    pub(super) patterns: Vec<FetchInterceptionPattern>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TargetNetworkInterceptConfig {
    pub(super) session_id: Option<String>,
    pub(super) handle_auth_requests: bool,
    pub(super) auth_url_patterns: Vec<String>,
    pub(super) patterns: Vec<FetchInterceptionPattern>,
}

impl Default for TargetFetchConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            session_id: None,
            handle_auth_requests: false,
            request_stage: FetchRequestStage::Request,
            url_pattern: "*".to_owned(),
            resource_type_filter: None,
            patterns: Vec::new(),
            fetch_sessions: BTreeMap::new(),
            fetch_session_order: Vec::new(),
            network_intercepts: BTreeMap::new(),
        }
    }
}

impl TargetFetchConfig {
    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub(crate) fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    pub(crate) fn handle_auth_requests(&self) -> bool {
        self.handle_auth_requests
    }

    #[cfg(test)]
    pub(crate) fn request_stage(&self) -> FetchRequestStage {
        self.request_stage
    }

    #[cfg(test)]
    pub(crate) fn url_pattern(&self) -> &str {
        &self.url_pattern
    }

    #[cfg(test)]
    pub(crate) fn resource_type_filter(&self) -> Option<FetchResourceTypeFilter> {
        self.resource_type_filter
    }

    pub(crate) fn patterns(&self) -> &[FetchInterceptionPattern] {
        &self.patterns
    }

    pub(crate) fn subresource_interception_config(
        &self,
    ) -> (bool, Option<moli_core::page::SubresourceResourceType>) {
        fetch_subresource_interception_config_for_patterns(
            self.enabled || self.handle_auth_requests,
            &self.patterns,
        )
    }

    pub(crate) fn subresource_interception_snapshot(
        &self,
    ) -> TargetFetchSubresourceInterceptionSnapshot {
        TargetFetchSubresourceInterceptionSnapshot {
            enabled: self.enabled,
            event_session_id: self.session_id.clone(),
            handle_auth_requests: self.handle_auth_requests,
            fetch_sessions: self.fetch_sessions.clone(),
            fetch_session_order: self.fetch_session_order.clone(),
            patterns: self.patterns().to_vec(),
            network_intercepts: self.network_intercepts.clone(),
        }
    }

    #[cfg(test)]
    pub(crate) fn config_snapshot_for_session(&self, session_id: Option<&str>) -> Self {
        let mut snapshot = Self::default();
        let key = session_id.map(str::to_owned);
        if let Some(config) = self.fetch_sessions.get(&key) {
            snapshot.fetch_sessions.insert(key, config.clone());
            snapshot
                .fetch_session_order
                .push(session_id.map(str::to_owned));
        }
        snapshot.network_intercepts = self
            .network_intercepts
            .iter()
            .filter(|(_, intercept)| intercept.session_id.as_deref() == session_id)
            .map(|(intercept_id, intercept)| (intercept_id.clone(), intercept.clone()))
            .collect();
        snapshot.rebuild_effective_state();
        snapshot
    }

    #[cfg(test)]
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

    #[cfg(test)]
    pub(crate) fn matching_document_request_stage(&self, url: &Url) -> Option<FetchRequestStage> {
        self.matching_request_stage(DevToolsNetworkResourceType::Document, url)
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

    pub(crate) fn has_document_response_stage_candidate(&self) -> bool {
        self.enabled
            && self.patterns.iter().any(|pattern| {
                pattern.request_stage == FetchRequestStage::Response
                    && pattern.resource_type_filter.is_none_or(|filter| {
                        filter.matches_resource_type(DevToolsNetworkResourceType::Document)
                    })
            })
    }

    #[cfg(test)]
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn configure(
        &mut self,
        session_id: Option<String>,
        handle_auth_requests: bool,
        patterns: Vec<FetchInterceptionPattern>,
    ) {
        if !self.fetch_sessions.contains_key(&session_id) {
            self.fetch_session_order.push(session_id.clone());
        }
        self.fetch_sessions.insert(
            session_id,
            TargetFetchSessionConfig {
                handle_auth_requests,
                patterns,
            },
        );
        self.rebuild_effective_state();
    }

    pub(crate) fn remove_fetch_session(&mut self, session_id: Option<&str>) -> bool {
        let key = session_id.map(str::to_owned);
        let removed = self.fetch_sessions.remove(&key).is_some();
        if removed {
            self.fetch_session_order
                .retain(|ordered_session_id| ordered_session_id != &key);
            self.rebuild_effective_state();
        }
        removed
    }

    pub(crate) fn add_network_intercept(
        &mut self,
        intercept_id: String,
        session_id: Option<String>,
        handle_auth_requests: bool,
        auth_url_patterns: Vec<String>,
        patterns: Vec<FetchInterceptionPattern>,
    ) {
        self.network_intercepts.insert(
            intercept_id,
            TargetNetworkInterceptConfig {
                session_id,
                handle_auth_requests,
                auth_url_patterns,
                patterns,
            },
        );
        self.rebuild_effective_state();
    }

    pub(crate) fn remove_network_intercept(&mut self, intercept_id: &str) -> bool {
        let removed = self.network_intercepts.remove(intercept_id).is_some();
        if removed {
            self.rebuild_effective_state();
        }
        removed
    }

    pub(super) fn rebuild_effective_state(&mut self) {
        self.session_id = self
            .fetch_session_order
            .iter()
            .filter(|session_id| self.fetch_sessions.contains_key(*session_id))
            .find_map(|session_id| session_id.clone())
            .or_else(|| {
                self.network_intercepts
                    .values()
                    .find_map(|intercept| intercept.session_id.clone())
            });
        self.handle_auth_requests = self
            .fetch_sessions
            .values()
            .any(|config| config.handle_auth_requests)
            || self
                .network_intercepts
                .values()
                .any(|intercept| intercept.handle_auth_requests);
        let mut patterns = Vec::new();
        for session_id in &self.fetch_session_order {
            if let Some(config) = self.fetch_sessions.get(session_id) {
                patterns.extend(config.patterns.iter().cloned());
            }
        }
        for intercept in self.network_intercepts.values() {
            patterns.extend(intercept.patterns.iter().cloned());
        }
        let first_pattern = patterns
            .first()
            .cloned()
            .unwrap_or(FetchInterceptionPattern {
                url_pattern: "*".to_owned(),
                resource_type_filter: None,
                request_stage: FetchRequestStage::Request,
            });
        self.enabled = !self.fetch_sessions.is_empty()
            || self
                .network_intercepts
                .values()
                .any(|intercept| !intercept.patterns.is_empty());
        self.request_stage = first_pattern.request_stage;
        self.url_pattern = first_pattern.url_pattern;
        self.resource_type_filter = first_pattern.resource_type_filter;
        self.patterns = patterns;
    }
}

