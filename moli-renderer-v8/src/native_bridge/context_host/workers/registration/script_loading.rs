use super::*;

/// 参数为 Worker 主脚本 URL、创建者 origin/策略和加载句柄；返回校验后的脚本或加载错误，保持 CSP/MIME/同源与 credentials 边界。
pub(super) async fn fetch_worker_script_source(
    request_client: &crate::network::ResourceRequestClient,
    resource_task_runner: crate::network::RendererResourceTaskRunner,
    cancel_handle: moli_fetch::FetchCancelHandle,
    script_url: &Url,
    initiator_url: &Url,
    network_partition_key: Option<String>,
    creator_policy_context: SubresourcePolicyContext,
    script_kind: WorkerScriptKind,
    module_credentials_mode: moli_fetch::RequestCredentialsMode,
    document_referrer_policy: Option<String>,
    browser_context_runtime: RendererBrowserContextRuntime,
    reserved_service_worker_client_id: Option<ServiceWorkerClientId>,
) -> Result<LoadedWorkerScript, WorkerScriptLoadFailure> {
    let mut request_url = script_url.clone();
    request_url.set_fragment(None);
    let mut request = moli_fetch::Request::new("GET", request_url.as_str(), None, vec![])
        .map_err(WorkerScriptLoadFailure::without_response)?
        .with_page_network_policy()
        .with_resource_type(moli_fetch::RequestResourceType::Script)
        // Worker 主脚本按 HTML 规范以 same-origin 模式、destination "worker" 获取（上游 `59b0aa9754`）。
        .with_request_mode(moli_fetch::RequestMode::SameOrigin)
        .with_browser_request_metadata(moli_fetch::BrowserRequestMetadata::Worker)
        .with_network_partition_key(network_partition_key.clone())
        .with_initiator_url(initiator_url)
        .with_request_origin(moli_url::WebOrigin::from_url(initiator_url))
        .with_credentials_mode(match script_kind {
            WorkerScriptKind::Classic => moli_fetch::RequestCredentialsMode::SameOrigin,
            WorkerScriptKind::Module => module_credentials_mode,
        });
    if let Some(document_referrer_policy) = document_referrer_policy {
        request = request.with_script_fetch_metadata(moli_fetch::ScriptFetchRequestMetadata {
            document_referrer_policy: Some(document_referrer_policy),
            ..moli_fetch::ScriptFetchRequestMetadata::default()
        });
    }
    if let Some(client_id) = reserved_service_worker_client_id
        && let Some(response) = browser_context_runtime
            .fetch_service_worker_main_resource_for_worker(
                client_id,
                &request,
                request_client,
                resource_task_runner,
                ServiceWorkerRequestDestination::Worker,
            )
            .await
            .map_err(|error| {
                WorkerScriptLoadFailure::without_response(format!(
                    "failed to fetch worker script `{script_url}` through service worker: {error}"
                ))
            })?
    {
        return loaded_worker_script_from_navigation_response(
            response,
            initiator_url,
            network_partition_key,
            creator_policy_context,
            script_kind,
        );
    }
    let observed = request_client
        .fetch_text_stream_with_cancel_and_network_metadata(request, cancel_handle)
        .await
        .map_err(|error| {
            WorkerScriptLoadFailure::without_response(format!(
                "failed to fetch worker script `{script_url}`: {error}"
            ))
        })?;
    let (response, request_observation) = observed.into_parts();
    let network_request_headers =
        request_observation.map(moli_fetch::NetworkRequestObservation::into_headers);

    loaded_worker_script_from_navigation_response(
        crate::protocol_types::NavigationResponse::from(response)
            .with_network_request_headers(network_request_headers),
        initiator_url,
        network_partition_key,
        creator_policy_context,
        script_kind,
    )
}

fn loaded_worker_script_from_navigation_response(
    response: crate::protocol_types::NavigationResponse,
    initiator_url: &Url,
    network_partition_key: Option<String>,
    creator_policy_context: SubresourcePolicyContext,
    script_kind: WorkerScriptKind,
) -> Result<LoadedWorkerScript, WorkerScriptLoadFailure> {
    let response_head = response.head();
    if let Err(error) = crate::worker::ensure_worker_script_redirect_chain_same_origin(
        initiator_url,
        &response_head.redirect_chain,
        &response.final_url,
    ) {
        return Err(WorkerScriptLoadFailure::with_response(error, response));
    }
    if let Err(error) =
        moli_fetch::ensure_http_status_success(response.final_url.as_str(), response.status, false)
    {
        return Err(WorkerScriptLoadFailure::with_response(error, response));
    }
    let content_security_policies =
        crate::content_security_policy::content_security_policy_headers(&response.headers);
    let content_security_report_only_policies =
        crate::content_security_policy::content_security_policy_report_only_headers(
            &response.headers,
        );
    let content_security_reporting_endpoints =
        crate::content_security_policy::content_security_policy_reporting_endpoints_from_headers(
            &response.headers,
            &response.final_url,
        );
    let response_referrer_policy =
        crate::referrer_policy::response_referrer_policy_from_headers(&response.headers);
    let policy_context =
        dedicated_worker_policy_context_from_headers(&response.headers, creator_policy_context);
    if script_kind == WorkerScriptKind::Module
        && crate::worker::worker_response_has_webassembly_mime(&response.headers)
    {
        return Ok(LoadedWorkerScript {
            final_url: response.final_url.clone(),
            source: WorkerScriptSource::binary(response.clone_body_bytes()),
            response_referrer_policy,
            network_partition_key,
            policy_context,
            content_security_policies,
            content_security_report_only_policies,
            content_security_reporting_endpoints,
            network_response: response,
        });
    }
    let check_mime = match script_kind {
        WorkerScriptKind::Classic => crate::worker::ensure_classic_worker_main_script_mime,
        WorkerScriptKind::Module => crate::worker::ensure_worker_script_mime_acceptable,
    };
    if let Err(error) = check_mime(&response.final_url, &response.headers, response.body_bytes()) {
        return Err(WorkerScriptLoadFailure::with_response(error, response));
    }

    Ok(LoadedWorkerScript {
        final_url: response.final_url.clone(),
        source: WorkerScriptSource::text(response.body_text().to_owned()),
        response_referrer_policy,
        network_partition_key,
        policy_context,
        content_security_policies,
        content_security_report_only_policies,
        content_security_reporting_endpoints,
        network_response: response,
    })
}

fn dedicated_worker_policy_context_from_headers(
    headers: &[(String, Vec<u8>)],
    creator_policy_context: SubresourcePolicyContext,
) -> SubresourcePolicyContext {
    SubresourcePolicyContext {
        cross_origin_embedder_policy:
            crate::cross_origin_isolation::cross_origin_embedder_policy_from_headers(headers),
        // Chromium's DedicatedWorkerHost currently keeps Document-Isolation-Policy
        // aligned with the creator while deriving the worker COEP from the script response.
        document_isolation_policy: creator_policy_context.document_isolation_policy,
        cross_origin_isolated: creator_policy_context.cross_origin_isolated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedicated_worker_policy_context_uses_response_coep_and_creator_dip() {
        let creator_policy_context = SubresourcePolicyContext {
            document_isolation_policy:
                crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndRequireCorp,
            cross_origin_isolated: true,
            ..Default::default()
        };
        let headers: Vec<(String, Vec<u8>)> = vec![
            (
                "Cross-Origin-Embedder-Policy".to_owned(),
                b"credentialless".to_vec(),
            ),
            (
                "Document-Isolation-Policy".to_owned(),
                b"isolate-and-credentialless".to_vec(),
            ),
        ];

        let policy_context =
            dedicated_worker_policy_context_from_headers(&headers, creator_policy_context);

        assert_eq!(
            policy_context.cross_origin_embedder_policy,
            crate::cross_origin_isolation::CrossOriginEmbedderPolicy::Credentialless
        );
        assert_eq!(
            policy_context.document_isolation_policy,
            crate::cross_origin_isolation::DocumentIsolationPolicy::IsolateAndRequireCorp
        );
        assert!(policy_context.cross_origin_isolated);
    }
}
