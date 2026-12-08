#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationRedirect {
    pub source: moli_fetch::RedirectSource,
    pub from_url: Url,
    pub to_url: Url,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    pub network_extra_info_available: bool,
    pub request_extra_info: Option<NetworkRequestExtraInfo>,
    pub response_extra_info: Option<NetworkResponseExtraInfo>,
    pub redirect_has_extra_info: bool,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub cookie_set_reports: Vec<StoredCookieSetReport>,
    pub from_cache: bool,
    pub negotiated_http_version: Option<NegotiatedHttpVersion>,
}

impl From<RedirectInfo> for NavigationRedirect {
    fn from(value: RedirectInfo) -> Self {
        Self {
            source: value.source,
            from_url: value.from_url,
            to_url: value.to_url,
            status: value.status,
            headers: value.headers,
            network_extra_info_available: value.network_extra_info_available,
            request_extra_info: value.request_extra_info,
            response_extra_info: value.response_extra_info,
            redirect_has_extra_info: value.redirect_has_extra_info,
            request_cookie_report: value.request_cookie_report,
            cookie_set_reports: value.cookie_set_reports,
            from_cache: value.from_cache,
            negotiated_http_version: value.negotiated_http_version,
        }
    }
}

impl From<NavigationRedirect> for RedirectInfo {
    fn from(value: NavigationRedirect) -> Self {
        Self {
            source: value.source,
            from_url: value.from_url,
            to_url: value.to_url,
            status: value.status,
            headers: value.headers,
            network_extra_info_available: value.network_extra_info_available,
            request_extra_info: value.request_extra_info,
            response_extra_info: value.response_extra_info,
            redirect_has_extra_info: value.redirect_has_extra_info,
            request_cookie_report: value.request_cookie_report,
            cookie_set_reports: value.cookie_set_reports,
            from_cache: value.from_cache,
            negotiated_http_version: value.negotiated_http_version,
        }
    }
}

#[derive(Debug)]
pub struct NavigationResponse {
    pub final_url: Url,
    pub status: u16,
    pub headers: Vec<(String, Vec<u8>)>,
    body: ResponseBody,
    pub request_cookie_report: Option<StoredCookieQueryReport>,
    pub cookie_set_reports: Vec<StoredCookieSetReport>,
    pub redirected: bool,
    pub redirect_chain: Vec<NavigationRedirect>,
    pub from_cache: bool,
    pub negotiated_http_version: Option<NegotiatedHttpVersion>,
    network_request_headers: Option<Vec<(String, String)>>,
}

impl Clone for NavigationResponse {
    fn clone(&self) -> Self {
        Self {
            final_url: self.final_url.clone(),
            status: self.status,
            headers: self.headers.clone(),
            body: self
                .body
                .clone_materialized()
                .expect("NavigationResponse body should remain materialized"),
            request_cookie_report: self.request_cookie_report.clone(),
            cookie_set_reports: self.cookie_set_reports.clone(),
            redirected: self.redirected,
            redirect_chain: self.redirect_chain.clone(),
            from_cache: self.from_cache,
            negotiated_http_version: self.negotiated_http_version,
            network_request_headers: self.network_request_headers.clone(),
        }
    }
}

impl NavigationResponse {
    pub fn body_text(&self) -> &str {
        self.body
            .as_materialized_text()
            .expect("NavigationResponse body should remain materialized text")
    }

    pub fn body_bytes(&self) -> &[u8] {
        self.body
            .as_materialized_bytes()
            .expect("NavigationResponse body should remain materialized")
    }

    /// Clones the complete materialized byte payload for compatibility callers
    /// whose public contract requires an owned full-body buffer.
    pub fn clone_body_bytes(&self) -> Vec<u8> {
        self.body_bytes().to_vec()
    }

    /// Moves the complete materialized payload out of this response.
    ///
    /// The response head remains usable and the response body becomes empty.
    /// This is intended for handing large payloads to an owning backing store
    /// without briefly retaining both the response buffer and a clone.
    pub fn take_body_bytes(&mut self) -> Vec<u8> {
        std::mem::replace(
            &mut self.body,
            ResponseBody::materialized_text(String::new(), Vec::new()),
        )
        .try_into_materialized_bytes()
        .expect("NavigationResponse body should remain materialized")
    }

    pub fn materialized_body(&self) -> ResponseBody {
        self.body
            .clone_materialized()
            .expect("NavigationResponse body should remain materialized")
    }

    pub fn head(&self) -> ResponseHead {
        ResponseHead {
            final_url: self.final_url.clone(),
            status: self.status,
            headers: self.headers.clone(),
            request_cookie_report: self.request_cookie_report.clone(),
            cookie_set_reports: self.cookie_set_reports.clone(),
            redirected: self.redirected,
            redirect_chain: self
                .redirect_chain
                .clone()
                .into_iter()
                .map(Into::into)
                .collect(),
            from_cache: self.from_cache,
            negotiated_http_version: self.negotiated_http_version,
        }
    }

    pub fn from_head_and_body(head: ResponseHead, body: String, body_bytes: Vec<u8>) -> Self {
        Self::from_head_and_materialized_body(
            head,
            ResponseBody::materialized_text(body, body_bytes),
        )
    }

    /// Headers configured on the HTTP transfer that produced this response.
    /// `None` distinguishes local, cached, and synthetic responses from a
    /// response observed at the network transport boundary.
    pub fn with_network_request_headers(
        mut self,
        network_request_headers: Option<Vec<(String, String)>>,
    ) -> Self {
        self.network_request_headers = network_request_headers;
        self
    }

    pub fn network_request_headers(&self) -> Option<&[(String, String)]> {
        self.network_request_headers.as_deref()
    }

    pub fn from_head_and_materialized_body(head: ResponseHead, body: ResponseBody) -> Self {
        let body = body
            .try_into_materialized_text_body()
            .expect("NavigationResponse body should remain materialized text");
        Self {
            final_url: head.final_url,
            status: head.status,
            headers: head.headers,
            body,
            request_cookie_report: head.request_cookie_report,
            cookie_set_reports: head.cookie_set_reports,
            redirected: head.redirected,
            redirect_chain: head.redirect_chain.into_iter().map(Into::into).collect(),
            from_cache: head.from_cache,
            negotiated_http_version: head.negotiated_http_version,
            network_request_headers: None,
        }
    }

    pub fn from_head_and_text_body(head: ResponseHead, body: String) -> Self {
        Self::from_head_and_body(head, body, Vec::new())
    }

    pub fn from_text_body(
        final_url: Url,
        status: u16,
        headers: Vec<(String, Vec<u8>)>,
        body: String,
    ) -> Self {
        Self::from_head_and_text_body(
            ResponseHead {
                final_url,
                status,
                headers,
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            body,
        )
    }

    pub fn with_status_headers_from(
        source: &Self,
        status: u16,
        headers: Vec<(String, Vec<u8>)>,
    ) -> Self {
        let mut head = source.head();
        head.status = status;
        head.headers = headers;
        Self::from_head_and_materialized_body(head, source.materialized_body())
            .with_network_request_headers(source.network_request_headers.clone())
    }

    pub fn into_parts(self) -> (ResponseHead, String, Vec<u8>) {
        let head = ResponseHead {
            final_url: self.final_url,
            status: self.status,
            headers: self.headers,
            request_cookie_report: self.request_cookie_report,
            cookie_set_reports: self.cookie_set_reports,
            redirected: self.redirected,
            redirect_chain: self.redirect_chain.into_iter().map(Into::into).collect(),
            from_cache: self.from_cache,
            negotiated_http_version: self.negotiated_http_version,
        };
        let (body, body_bytes) = self
            .body
            .try_into_lossy_materialized_text()
            .expect("NavigationResponse body should remain materialized text");
        (head, body, body_bytes)
    }

    /// Consumes a materialized navigation response when the next renderer step
    /// only accepts text and intentionally discards the exact byte payload.
    pub fn into_text_parts(self) -> (ResponseHead, String) {
        let (head, body, _) = self.into_parts();
        (head, body)
    }

    /// Consumes a materialized response and transfers its exact byte payload
    /// without retaining the text view or copying UTF-8 text storage.
    pub fn into_byte_parts(self) -> (ResponseHead, Vec<u8>) {
        let (head, body) = self.into_body();
        let bytes = body
            .try_into_materialized_bytes()
            .expect("NavigationResponse body should remain materialized");
        (head, bytes)
    }

    pub fn into_body(self) -> (ResponseHead, ResponseBody) {
        let head = ResponseHead {
            final_url: self.final_url,
            status: self.status,
            headers: self.headers,
            request_cookie_report: self.request_cookie_report,
            cookie_set_reports: self.cookie_set_reports,
            redirected: self.redirected,
            redirect_chain: self.redirect_chain.into_iter().map(Into::into).collect(),
            from_cache: self.from_cache,
            negotiated_http_version: self.negotiated_http_version,
        };
        (head, self.body)
    }
}

impl From<Response> for NavigationResponse {
    fn from(value: Response) -> Self {
        let network_request_headers = value
            .network_request_extra_info()
            .map(|extra_info| extra_info.headers.clone());
        let (head, body) = value.into_body();
        Self::from_head_and_materialized_body(head, body)
            .with_network_request_headers(network_request_headers)
    }
}

impl From<NavigationResponse> for Response {
    fn from(value: NavigationResponse) -> Self {
        let network_request_headers = value.network_request_headers.clone();
        let request_cookie_report = value.request_cookie_report.clone().unwrap_or_default();
        let (head, body) = value.into_body();
        Self::from_head_and_materialized_body(head, body)
            .expect("NavigationResponse body should remain materialized at Response boundary")
            .with_network_request_extra_info(network_request_headers.map(|headers| {
                NetworkRequestExtraInfo {
                    headers,
                    cookie_report: request_cookie_report,
                }
            }))
    }
}

