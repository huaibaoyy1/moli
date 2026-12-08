use super::*;
use crate::page_task_queue::RendererResourceCompletionTestHarness;
use anyhow::Result;
use moli_fetch::FetchConfig;
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use url::Url;

#[tokio::test(flavor = "multi_thread")]
async fn local_and_blocked_cors_resources_never_issue_preflight() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir().join(format!("moli-preflight-local-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&root)?;
    std::fs::write(root.join("main.js"), b"local")?;
    let owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = owner.handle();
    let policy = loader.page_network_policy();
    policy.set_local_resource_directory(Some(crate::network::PageLocalResourceDirectory::open(&root)?));
    policy.set_resource_fetch_enabled(crate::types::SubresourceResourceType::Fetch, false);
    let headers = vec![("X-Challenge".to_owned(), "yes".to_owned())];
    let request = |name: &str| -> Result<Request> {
        Ok(Request::new_browser_bytes("GET", &format!("http://{addr}/{name}"), None, headers.clone(), moli_url::WebOrigin::from_url(&Url::parse("http://origin.test/")?))?.with_request_mode(RequestMode::Cors).with_browser_request_metadata(BrowserRequestMetadata::Fetch))
    };
    let response = tokio::time::timeout(Duration::from_secs(1), fetch_browser_subresource_with_preflight_headers(loader.clone(), request("main.js?cache=1")?, None, headers.clone())).await?.map_err(anyhow::Error::msg)?;
    assert_eq!(response.body_text(), "local");
    let raw = tokio::time::timeout(Duration::from_secs(1), fetch_browser_subresource_raw_stream_with_preflight_headers_and_network_metadata(&loader, request("main.js")?, None, headers.clone())).await?.map_err(anyhow::Error::msg)?;
    assert_eq!(raw.into_response().into_materialized_raw_response().await?.clone_body_bytes(), b"local");
    let missing = fetch_browser_subresource_with_preflight_headers(loader.clone(), request("missing.js")?, None, headers.clone()).await.unwrap_err();
    assert!(missing.contains("ERR_BLOCKED_BY_CLIENT"));
    policy.set_blocked_url_patterns(&["*main.js*".to_owned()]);
    assert!(fetch_browser_subresource_with_preflight_headers(loader, request("main.js")?, None, headers).await.unwrap_err().contains("ERR_BLOCKED_BY_CLIENT"));
    assert!(tokio::time::timeout(Duration::from_millis(100), listener.accept()).await.is_err());
    std::fs::remove_file(root.join("main.js"))?;
    std::fs::remove_dir(root)?;
    Ok(())
}

async fn read_http_request_text(stream: &mut tokio::net::TcpStream) -> Result<String> {
    Ok(String::from_utf8(read_http_request_bytes(stream).await?)?)
}

async fn read_http_request_bytes(stream: &mut tokio::net::TcpStream) -> Result<Vec<u8>> {
    let mut request = Vec::new();
    let mut byte = [0_u8; 1];
    loop {
        let read = stream.read(&mut byte).await?;
        if read == 0 {
            anyhow::bail!("client closed before sending complete request");
        }
        request.push(byte[0]);
        if request.ends_with(b"\r\n\r\n") {
            return Ok(request);
        }
    }
}

#[test]
fn invalid_location_is_only_ignored_by_manual_mode() {
    let url = Url::parse("https://origin.test/path").unwrap();
    let headers = vec![("Location".to_owned(), b"http://[".to_vec())];
    for mode in [RequestRedirectMode::Follow, RequestRedirectMode::Error] {
        assert!(validate_redirect_mode_parts(&url, 302, &headers, mode).is_err());
        assert!(validate_redirect_mode_parts(&url, 200, &headers, mode).is_ok());
    }
    assert!(validate_redirect_mode_parts(&url, 302, &headers, RequestRedirectMode::Manual).is_ok());
}

#[test]
fn manual_cors_redirect_state_rewrites_request_and_next_preflight_headers() -> Result<()> {
    let request_headers = vec![
        ("Content-Type".to_owned(), "application/json".to_owned()),
        ("X-Challenge".to_owned(), "yes".to_owned()),
    ];
    let request = Request::new(
        "POST",
        "https://origin.test/start",
        Some("payload".to_owned()),
        request_headers.clone(),
    )?
    .with_initiator_url(&Url::parse("https://origin.test/page")?)
    .with_request_origin(moli_url::WebOrigin::from_url(&Url::parse(
        "https://origin.test/page",
    )?))
    .with_browser_request_metadata(BrowserRequestMetadata::Xhr);
    let mut redirects = ManualCorsRedirectState::new(request, request_headers);

    let transition = redirects
        .advance(
            ResponseHead {
                final_url: Url::parse("https://origin.test/start")?,
                status: 303,
                headers: vec![("Location".to_owned(), b"https://target.test/final".to_vec())],
                request_cookie_report: None,
                cookie_set_reports: Vec::new(),
                redirected: false,
                redirect_chain: Vec::new(),
                from_cache: false,
                negotiated_http_version: None,
            },
            true,
        )
        .map_err(anyhow::Error::msg)?;

    assert_eq!(transition, ManualCorsRedirectTransition::FollowedRedirect);
    assert_eq!(
        redirects.request().url.as_str(),
        "https://target.test/final"
    );
    assert_eq!(redirects.request().method, "GET");
    assert!(redirects.request().body.is_none());
    assert_eq!(
        redirects.preflight_request_headers(),
        &[("X-Challenge".to_owned(), "yes".to_owned())]
    );
    assert_eq!(redirects.request().redirect_chain().len(), 1);
    assert_eq!(redirects.request().redirect_chain()[0].status, 303);
    assert!(redirects.request().redirect_chain()[0].network_extra_info_available);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn cors_preflight_uses_streaming_head_response_without_a_referrer_url() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let (mut preflight, _) = listener.accept().await.unwrap();
        let preflight_request = read_http_request_text(&mut preflight).await.unwrap();
        assert!(preflight_request.starts_with("OPTIONS /resource HTTP/1.1"));
        assert!(
            preflight_request
                .to_ascii_lowercase()
                .contains("\r\norigin: http://origin.test\r\n")
        );
        assert!(
            !preflight_request
                .to_ascii_lowercase()
                .contains("\r\nreferer:")
        );
        assert!(
            preflight_request
                .to_ascii_lowercase()
                .contains("access-control-request-method: put")
        );
        let preflight_body = "preflight body is not needed by validation";
        let preflight_response = format!(
            concat!(
                "HTTP/1.1 200 OK\r\n",
                "Access-Control-Allow-Origin: http://origin.test\r\n",
                "Access-Control-Allow-Methods: PUT\r\n",
                "Access-Control-Allow-Headers: x-test\r\n",
                "Content-Length: {}\r\n",
                "Connection: close\r\n",
                "\r\n",
                "{}"
            ),
            preflight_body.len(),
            preflight_body
        );
        preflight
            .write_all(preflight_response.as_bytes())
            .await
            .unwrap();

        let (mut actual, _) = listener.accept().await.unwrap();
        let actual_request = read_http_request_text(&mut actual).await.unwrap();
        assert!(actual_request.starts_with("PUT /resource HTTP/1.1"));
        assert!(
            actual_request
                .to_ascii_lowercase()
                .contains("\r\norigin: http://origin.test\r\n")
        );
        let body = "ok";
        let response = format!(
            concat!(
                "HTTP/1.1 200 OK\r\n",
                "Access-Control-Allow-Origin: http://origin.test\r\n",
                "Content-Length: {}\r\n",
                "Connection: close\r\n",
                "\r\n",
                "{}"
            ),
            body.len(),
            body
        );
        actual.write_all(response.as_bytes()).await.unwrap();
    });

    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request = Request::new(
        "PUT",
        &format!("http://{addr}/resource"),
        None,
        vec![("X-Test".to_owned(), "yes".to_owned())],
    )?
    .with_request_origin(moli_url::WebOrigin::from_url(&Url::parse(
        "http://origin.test/page",
    )?))
    .with_credentials_mode(RequestCredentialsMode::SameOrigin)
    .with_browser_request_metadata(BrowserRequestMetadata::Fetch);

    let response = fetch_browser_subresource_with_preflight(loader, request, None)
        .await
        .map_err(anyhow::Error::msg)?;
    assert_eq!(response.status, 200);
    assert_eq!(response.body_text(), "ok");

    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn unsafe_xhr_redirect_preflights_next_origin_in_buffered_path() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let source_origin = format!("http://127.0.0.1:{}", addr.port());
    let target_url = format!("http://localhost:{}/final", addr.port());
    let target_url_for_server = target_url.clone();
    let source_origin_for_server = source_origin.clone();
    let server = tokio::spawn(async move {
        let (mut redirect, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut redirect).await.unwrap();
        assert!(request.starts_with("POST /start HTTP/1.1"));
        assert!(request.to_ascii_lowercase().contains("x-challenge: yes"));
        let redirect_response = format!(
            concat!(
                "HTTP/1.1 307 Temporary Redirect\r\n",
                "Location: {}\r\n",
                "Content-Length: 0\r\n",
                "Connection: close\r\n",
                "\r\n"
            ),
            target_url_for_server
        );
        redirect
            .write_all(redirect_response.as_bytes())
            .await
            .unwrap();
        drop(redirect);

        let (mut preflight, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut preflight).await.unwrap();
        let request_lower = request.to_ascii_lowercase();
        assert!(request.starts_with("OPTIONS /final HTTP/1.1"));
        assert!(request_lower.contains("access-control-request-method: post"));
        assert!(request_lower.contains("access-control-request-headers: x-challenge"));
        let preflight_response = format!(
            concat!(
                "HTTP/1.1 204 No Content\r\n",
                "Access-Control-Allow-Origin: {}\r\n",
                "Access-Control-Allow-Methods: POST\r\n",
                "Access-Control-Allow-Headers: x-challenge\r\n",
                "Content-Length: 0\r\n",
                "Connection: close\r\n",
                "\r\n"
            ),
            source_origin_for_server
        );
        preflight
            .write_all(preflight_response.as_bytes())
            .await
            .unwrap();
        drop(preflight);

        let (mut final_response, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut final_response).await.unwrap();
        assert!(request.starts_with("POST /final HTTP/1.1"));
        assert!(request.to_ascii_lowercase().contains("x-challenge: yes"));
        let response = format!(
            concat!(
                "HTTP/1.1 200 OK\r\n",
                "Access-Control-Allow-Origin: {}\r\n",
                "Content-Type: text/plain\r\n",
                "Content-Length: 12\r\n",
                "Connection: close\r\n",
                "\r\n",
                "buffered-xhr"
            ),
            source_origin_for_server
        );
        final_response.write_all(response.as_bytes()).await.unwrap();
    });

    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("{source_origin}/start"))?;
    let document_url = Url::parse(&format!("{source_origin}/page"))?;
    let request_headers = vec![("X-Challenge".to_owned(), "yes".to_owned())];
    let request = Request::new(
        "POST",
        request_url.as_str(),
        Some("payload".to_owned()),
        request_headers.clone(),
    )?
    .with_initiator_url(&document_url)
    .with_request_origin(moli_url::WebOrigin::from_url(&document_url))
    .with_credentials_mode(RequestCredentialsMode::SameOrigin)
    .with_browser_request_metadata(BrowserRequestMetadata::Xhr);

    let response = fetch_browser_subresource_with_preflight_headers(
        loader,
        request,
        Some(FetchCancelHandle::new()),
        request_headers,
    )
    .await
    .map_err(anyhow::Error::msg)?;
    assert_eq!(response.final_url.as_str(), target_url);
    assert_eq!(response.body_text(), "buffered-xhr");
    assert!(response.redirected);
    assert_eq!(response.redirect_chain.len(), 1);
    assert_eq!(response.redirect_chain[0].from_url, request_url);
    assert_eq!(response.redirect_chain[0].to_url.as_str(), target_url);
    assert_eq!(response.redirect_chain[0].status, 307);

    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn cors_preflight_emits_observed_record_before_actual_completion() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let (mut preflight, _) = listener.accept().await.unwrap();
        let preflight_request = read_http_request_text(&mut preflight).await.unwrap();
        assert!(preflight_request.starts_with("OPTIONS /resource HTTP/1.1"));
        assert!(
            preflight_request
                .to_ascii_lowercase()
                .contains("access-control-request-method: get")
        );
        assert!(
            preflight_request
                .to_ascii_lowercase()
                .contains("access-control-request-headers: content-type")
        );
        preflight
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Access-Control-Allow-Origin: http://origin.test\r\n",
                    "Access-Control-Allow-Headers: content-type\r\n",
                    "Content-Length: 0\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                )
                .as_bytes(),
            )
            .await
            .unwrap();

        let (mut actual, _) = listener.accept().await.unwrap();
        let actual_request = read_http_request_text(&mut actual).await.unwrap();
        assert!(actual_request.starts_with("GET /resource HTTP/1.1"));
        actual
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Access-Control-Allow-Origin: http://origin.test\r\n",
                    "Content-Type: text/plain\r\n",
                    "Content-Length: 2\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                    "ok",
                )
                .as_bytes(),
            )
            .await
            .unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("http://{addr}/resource"))?;
    let document_url = Url::parse("http://origin.test/page")?;
    let request_headers = vec![("Content-Type".to_owned(), "custom/type".to_owned())];
    let request = Request::new("GET", request_url.as_str(), None, request_headers.clone())?
        .with_initiator_url(&document_url)
        .with_request_origin(moli_url::WebOrigin::from_url(&document_url))
        .with_credentials_mode(RequestCredentialsMode::SameOrigin)
        .with_browser_request_metadata(BrowserRequestMetadata::Fetch);

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request,
        Some(FetchCancelHandle::new()),
        request_headers.clone(),
        73,
        AsyncSubresourceNetworkContext {
            frame_id: Some("FRAME-1".to_owned()),
            request_origin: moli_url::WebOrigin::from_url(&document_url),
            document_url: document_url.clone(),
            resource_type: SubresourceResourceType::Fetch,
            policy_context: Default::default(),
        },
        request_url.clone(),
        "GET".to_owned(),
        request_headers.into(),
        None,
    );

    match next_async_subresource_event(&mut queue).await? {
        AsyncSubresourceFetchEvent::ObservedNetworkRecord(record) => {
            assert_eq!(record.frame_id(), Some("FRAME-1"));
            assert_eq!(record.document_url(), &document_url);
            assert_eq!(record.url(), &request_url);
            assert_eq!(record.method(), "OPTIONS");
            assert_eq!(record.resource_type(), SubresourceResourceType::Fetch);
            assert!(matches!(
                record.outcome(),
                crate::types::SubresourceNetworkOutcome::Success { status: 200, .. }
            ));
        }
        other => anyhow::bail!("expected observed preflight record first, got {other:?}"),
    }

    let body_source_id = match next_async_subresource_event(&mut queue).await? {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 73);
            assert_eq!(started.head.status, 200);
            started.body_source_id
        }
        other => anyhow::bail!("expected actual streaming response second, got {other:?}"),
    };
    let mut body = Vec::new();
    loop {
        match next_async_subresource_event(&mut queue).await? {
            AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
                assert_eq!(chunk.body_source_id, body_source_id);
                body.extend_from_slice(&chunk.bytes);
            }
            AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
                assert_eq!(finished.internal_id, 73);
                assert_eq!(finished.body_source_id, body_source_id);
                assert!(finished.result.is_ok());
                break;
            }
            other => anyhow::bail!("unexpected actual fetch event: {other:?}"),
        }
    }
    assert_eq!(body, b"ok");

    server.await?;
    Ok(())
}

async fn next_async_subresource_event(
    queue: &mut RendererResourceCompletionTestHarness,
) -> Result<AsyncSubresourceFetchEvent> {
    for _ in 0..100 {
        if let Some(event) = queue.pop_next_async_subresource_event() {
            return Ok(event);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    anyhow::bail!("timed out waiting for async subresource event")
}

#[tokio::test(flavor = "multi_thread")]
async fn image_body_is_received_directly_into_one_parkable_image() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = read_http_request_bytes(&mut stream).await.unwrap();
        assert!(request.starts_with(b"GET /image.png HTTP/1.1"));
        let header = b"\r\nX-Image-Bytes: \xff\xe9\xc3\xa9\r\n";
        assert!(request.windows(header.len()).any(|bytes| bytes == header));
        stream
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Content-Type: image/png\r\n",
                    "Content-Length: 9\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                    "first"
                )
                .as_bytes(),
            )
            .await
            .unwrap();
        tokio::task::yield_now().await;
        stream.write_all(b"tail").await.unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("http://{addr}/image.png"))?;
    let document_url = Url::parse(&format!("http://{addr}/page"))?;
    let request_headers = moli_fetch::RequestHeaders::from_bytes(vec![(
        "X-Image-Bytes".to_owned(),
        vec![0xff, 0xe9, 0xc3, 0xa9],
    )]);
    let request = Request::new("GET", request_url.as_str(), None, request_headers.clone())?
        .with_initiator_url(&document_url)
        .with_request_origin(moli_url::WebOrigin::from_url(&document_url))
        .with_request_mode(RequestMode::NoCors)
        .with_redirect_mode(RequestRedirectMode::Follow)
        .with_browser_request_metadata(BrowserRequestMetadata::Image);

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request,
        Some(FetchCancelHandle::new()),
        Vec::new(),
        75,
        AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(&document_url),
            document_url,
            resource_type: SubresourceResourceType::Image,
            policy_context: Default::default(),
        },
        request_url,
        "GET".to_owned(),
        request_headers.clone(),
        None,
    );

    let AsyncSubresourceFetchEvent::Completion(completion) =
        next_async_subresource_event(&mut queue).await?
    else {
        anyhow::bail!("image transport must emit one buffered terminal completion");
    };
    assert_eq!(completion.internal_id, 75);
    assert_eq!(completion.request_headers, request_headers);
    let response = completion
        .result
        .as_ref()
        .map_err(|error| anyhow::anyhow!(error.clone()))?;
    assert_eq!(response.status, 200);
    assert!(response.body_bytes().is_empty());
    let encoded = completion
        .result
        .encoded()
        .expect("image completion must carry its encoded backing");
    assert_eq!(encoded.snapshot()?.as_ref(), b"firsttail");

    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn service_worker_redirect_chain_prefixes_streaming_network_fallback() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut stream).await.unwrap();
        assert!(request.starts_with("GET /target HTTP/1.1"));
        stream
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Content-Type: text/plain\r\n",
                    "Content-Length: 6\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                    "target",
                )
                .as_bytes(),
            )
            .await
            .unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let target_url = Url::parse(&format!("http://{addr}/target"))?;
    let source_url = Url::parse(&format!("http://{addr}/synthetic"))?;
    let request = Request::get(target_url.as_str())?
        .with_initiator_url(&Url::parse(&format!("http://{addr}/page"))?)
        .with_request_origin(moli_url::WebOrigin::from_url(&Url::parse(&format!(
            "http://{addr}/page"
        ))?))
        .with_browser_request_metadata(BrowserRequestMetadata::Fetch);
    let initial_redirect_chain = vec![RedirectInfo {
        source: moli_fetch::RedirectSource::ServiceWorker,
        from_url: source_url.clone(),
        to_url: target_url.clone(),
        status: 302,
        headers: vec![(
            "Location".to_owned(),
            target_url.as_str().as_bytes().to_vec(),
        )],
        network_extra_info_available: false,
        request_extra_info: None,
        response_extra_info: None,
        redirect_has_extra_info: false,
        request_cookie_report: None,
        cookie_set_reports: Vec::new(),
        from_cache: false,
        negotiated_http_version: None,
    }];

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request.with_redirect_chain(initial_redirect_chain),
        Some(FetchCancelHandle::new()),
        Vec::new(),
        74,
        AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(
                &(Url::parse(&format!("http://{addr}/page"))?),
            ),
            document_url: Url::parse(&format!("http://{addr}/page"))?,
            resource_type: SubresourceResourceType::Fetch,
            policy_context: Default::default(),
        },
        target_url.clone(),
        "GET".to_owned(),
        Vec::new().into(),
        None,
    );

    let body_source_id = match next_async_subresource_event(&mut queue).await? {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 74);
            assert_eq!(started.head.final_url, target_url);
            assert!(started.head.redirected);
            assert_eq!(started.head.redirect_chain.len(), 1);
            let synthetic_redirect = &started.head.redirect_chain[0];
            assert_eq!(synthetic_redirect.from_url, source_url);
            assert_eq!(synthetic_redirect.to_url, target_url);
            assert!(synthetic_redirect.request_extra_info.is_none());
            assert!(synthetic_redirect.response_extra_info.is_none());
            assert!(!synthetic_redirect.redirect_has_extra_info);
            assert!(synthetic_redirect.negotiated_http_version.is_none());
            started.body_source_id
        }
        other => anyhow::bail!("expected prefixed streaming response, got {other:?}"),
    };
    loop {
        match next_async_subresource_event(&mut queue).await? {
            AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
                assert_eq!(chunk.body_source_id, body_source_id);
            }
            AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
                assert_eq!(finished.internal_id, 74);
                assert!(finished.result.is_ok());
                break;
            }
            other => anyhow::bail!("unexpected async subresource event: {other:?}"),
        }
    }

    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn xhr_subresource_uses_streaming_events_until_body_finish() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut stream).await.unwrap();
        assert!(request.starts_with("GET /xhr HTTP/1.1"));
        stream
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Content-Type: text/plain\r\n",
                    "Content-Length: 9\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                    "hello"
                )
                .as_bytes(),
            )
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(25)).await;
        stream.write_all(b"-xhr").await.unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("http://{addr}/xhr"))?;
    let request = Request::get(request_url.as_str())?
        .with_request_origin(moli_url::WebOrigin::from_url(&request_url))
        .with_browser_request_metadata(BrowserRequestMetadata::Xhr);

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request,
        Some(FetchCancelHandle::new()),
        Vec::new(),
        41,
        AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(
                &(Url::parse("http://origin.test/page")?),
            ),
            document_url: Url::parse("http://origin.test/page")?,
            resource_type: SubresourceResourceType::Xhr,
            policy_context: Default::default(),
        },
        request_url,
        "GET".to_owned(),
        Vec::new().into(),
        None,
    );

    let event = next_async_subresource_event(&mut queue).await?;
    let body_source_id = match event {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 41);
            assert_eq!(started.head.status, 200);
            started.body_source_id
        }
        other => anyhow::bail!("expected streaming start for XHR, got {other:?}"),
    };

    let mut body = Vec::new();
    loop {
        match next_async_subresource_event(&mut queue).await? {
            AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
                assert_eq!(chunk.body_source_id, body_source_id);
                body.extend_from_slice(&chunk.bytes);
            }
            AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
                assert_eq!(finished.internal_id, 41);
                assert_eq!(finished.body_source_id, body_source_id);
                assert!(
                    finished.result.is_ok(),
                    "streaming XHR finish failed: {:?}",
                    finished.result
                );
                break;
            }
            other => anyhow::bail!("unexpected async subresource event: {other:?}"),
        }
    }

    assert_eq!(body, b"hello-xhr");
    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn same_origin_unsafe_xhr_streams_while_redirect_preflight_is_armed() -> Result<()> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (head_sent_tx, head_sent_rx) = tokio::sync::oneshot::channel();
    let (send_tail_tx, send_tail_rx) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut stream).await.unwrap();
        assert!(request.starts_with("POST /xhr HTTP/1.1"));
        assert!(request.to_ascii_lowercase().contains("x-challenge: yes"));
        stream
            .write_all(
                concat!(
                    "HTTP/1.1 200 OK\r\n",
                    "Content-Type: text/plain\r\n",
                    "Content-Length: 9\r\n",
                    "Connection: close\r\n",
                    "\r\n",
                    "hello"
                )
                .as_bytes(),
            )
            .await
            .unwrap();
        let _ = head_sent_tx.send(());
        send_tail_rx
            .await
            .expect("test should release the final response bytes");
        stream.write_all(b"-xhr").await.unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("http://{addr}/xhr"))?;
    let document_url = Url::parse(&format!("http://{addr}/page"))?;
    let request_headers = vec![("X-Challenge".to_owned(), "yes".to_owned())];
    let request = Request::new(
        "POST",
        request_url.as_str(),
        Some("payload".to_owned()),
        request_headers.clone(),
    )?
    .with_initiator_url(&document_url)
    .with_request_origin(moli_url::WebOrigin::from_url(&document_url))
    .with_browser_request_metadata(BrowserRequestMetadata::Xhr);
    assert!(browser_request_needs_manual_preflight_redirects(
        &request,
        &request_headers,
    ));

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request,
        Some(FetchCancelHandle::new()),
        request_headers.clone(),
        42,
        AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(&document_url),
            document_url,
            resource_type: SubresourceResourceType::Xhr,
            policy_context: Default::default(),
        },
        request_url,
        "POST".to_owned(),
        request_headers.into(),
        Some("payload".to_owned()),
    );

    head_sent_rx
        .await
        .expect("server should publish the response head and first bytes");
    let body_source_id = match tokio::time::timeout(
        Duration::from_secs(2),
        next_async_subresource_event(&mut queue),
    )
    .await
    .map_err(|_| anyhow::anyhow!("XHR response head waited for the complete response body"))??
    {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 42);
            assert_eq!(started.head.status, 200);
            started.body_source_id
        }
        other => anyhow::bail!("expected headers-first XHR stream, got {other:?}"),
    };

    send_tail_tx
        .send(())
        .expect("server should still be waiting for final response bytes");
    let mut body = Vec::new();
    loop {
        match next_async_subresource_event(&mut queue).await? {
            AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
                assert_eq!(chunk.body_source_id, body_source_id);
                body.extend_from_slice(&chunk.bytes);
            }
            AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
                assert_eq!(finished.internal_id, 42);
                assert_eq!(finished.body_source_id, body_source_id);
                assert!(finished.result.is_ok());
                break;
            }
            other => anyhow::bail!("unexpected async subresource event: {other:?}"),
        }
    }

    assert_eq!(body, b"hello-xhr");
    server.await?;
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn unsafe_xhr_redirect_preflights_next_origin_then_streams_final_response() -> Result<()>
{
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let source_origin = format!("http://127.0.0.1:{}", addr.port());
    let target_url = format!("http://localhost:{}/final", addr.port());
    let target_url_for_server = target_url.clone();
    let source_origin_for_server = source_origin.clone();
    let (head_sent_tx, head_sent_rx) = tokio::sync::oneshot::channel();
    let (send_tail_tx, send_tail_rx) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        let (mut redirect, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut redirect).await.unwrap();
        assert!(request.starts_with("POST /start HTTP/1.1"));
        let redirect_response = format!(
            concat!(
                "HTTP/1.1 307 Temporary Redirect\r\n",
                "Location: {}\r\n",
                "Content-Length: 0\r\n",
                "Connection: close\r\n",
                "\r\n"
            ),
            target_url_for_server
        );
        redirect
            .write_all(redirect_response.as_bytes())
            .await
            .unwrap();
        drop(redirect);

        let (mut preflight, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut preflight).await.unwrap();
        let request_lower = request.to_ascii_lowercase();
        assert!(request.starts_with("OPTIONS /final HTTP/1.1"));
        assert!(request_lower.contains("access-control-request-method: post"));
        assert!(request_lower.contains("access-control-request-headers: x-challenge"));
        let preflight_response = format!(
            concat!(
                "HTTP/1.1 204 No Content\r\n",
                "Access-Control-Allow-Origin: {}\r\n",
                "Access-Control-Allow-Methods: POST\r\n",
                "Access-Control-Allow-Headers: x-challenge\r\n",
                "Content-Length: 0\r\n",
                "Connection: close\r\n",
                "\r\n"
            ),
            source_origin_for_server
        );
        preflight
            .write_all(preflight_response.as_bytes())
            .await
            .unwrap();
        drop(preflight);

        let (mut final_response, _) = listener.accept().await.unwrap();
        let request = read_http_request_text(&mut final_response).await.unwrap();
        assert!(request.starts_with("POST /final HTTP/1.1"));
        assert!(request.to_ascii_lowercase().contains("x-challenge: yes"));
        let response_head = format!(
            concat!(
                "HTTP/1.1 200 OK\r\n",
                "Access-Control-Allow-Origin: {}\r\n",
                "Content-Type: text/plain\r\n",
                "Content-Length: 9\r\n",
                "Connection: close\r\n",
                "\r\n",
                "hello"
            ),
            source_origin_for_server
        );
        final_response
            .write_all(response_head.as_bytes())
            .await
            .unwrap();
        let _ = head_sent_tx.send(());
        send_tail_rx
            .await
            .expect("test should release the redirected response tail");
        final_response.write_all(b"-xhr").await.unwrap();
    });

    let mut queue = RendererResourceCompletionTestHarness::new();
    let loader_owner = ResourceRequestClient::new(&FetchConfig::default())?;
    let loader = loader_owner.handle();
    let request_url = Url::parse(&format!("{source_origin}/start"))?;
    let document_url = Url::parse(&format!("{source_origin}/page"))?;
    let request_headers = vec![("X-Challenge".to_owned(), "yes".to_owned())];
    let request = Request::new(
        "POST",
        request_url.as_str(),
        Some("payload".to_owned()),
        request_headers.clone(),
    )?
    .with_initiator_url(&document_url)
    .with_request_origin(moli_url::WebOrigin::from_url(&document_url))
    .with_credentials_mode(RequestCredentialsMode::SameOrigin)
    .with_browser_request_metadata(BrowserRequestMetadata::Xhr);

    spawn_async_subresource_fetch(
        crate::network::RendererResourceTaskRunner::from_current_tokio()?,
        queue.sender(),
        loader,
        request,
        Some(FetchCancelHandle::new()),
        request_headers.clone(),
        43,
        AsyncSubresourceNetworkContext {
            frame_id: None,
            request_origin: moli_url::WebOrigin::from_url(&document_url),
            document_url: document_url.clone(),
            resource_type: SubresourceResourceType::Xhr,
            policy_context: Default::default(),
        },
        request_url.clone(),
        "POST".to_owned(),
        request_headers.into(),
        Some("payload".to_owned()),
    );

    head_sent_rx
        .await
        .expect("server should publish the redirected final response head");
    match next_async_subresource_event(&mut queue).await? {
        AsyncSubresourceFetchEvent::ObservedNetworkRecord(record) => {
            assert_eq!(record.document_url(), &document_url);
            assert_eq!(record.url().as_str(), target_url);
            assert_eq!(record.method(), "OPTIONS");
            assert!(matches!(
                record.outcome(),
                crate::types::SubresourceNetworkOutcome::Success { status: 204, .. }
            ));
        }
        other => anyhow::bail!("expected redirected-hop preflight first, got {other:?}"),
    }
    let body_source_id = match next_async_subresource_event(&mut queue).await? {
        AsyncSubresourceFetchEvent::StreamingStarted(started) => {
            assert_eq!(started.internal_id, 43);
            assert_eq!(started.head.final_url.as_str(), target_url);
            assert!(started.head.redirected);
            assert_eq!(started.head.redirect_chain.len(), 1);
            assert_eq!(started.head.redirect_chain[0].from_url, request_url);
            assert_eq!(started.head.redirect_chain[0].to_url.as_str(), target_url);
            assert_eq!(started.head.redirect_chain[0].status, 307);
            started.body_source_id
        }
        other => anyhow::bail!("expected redirected final response stream, got {other:?}"),
    };

    send_tail_tx
        .send(())
        .expect("server should still be waiting for redirected response bytes");
    let mut body = Vec::new();
    loop {
        match next_async_subresource_event(&mut queue).await? {
            AsyncSubresourceFetchEvent::StreamingChunk(chunk) => {
                assert_eq!(chunk.body_source_id, body_source_id);
                body.extend_from_slice(&chunk.bytes);
            }
            AsyncSubresourceFetchEvent::StreamingFinished(finished) => {
                assert_eq!(finished.internal_id, 43);
                assert!(finished.result.is_ok());
                break;
            }
            other => anyhow::bail!("unexpected async subresource event: {other:?}"),
        }
    }

    assert_eq!(body, b"hello-xhr");
    server.await?;
    Ok(())
}
