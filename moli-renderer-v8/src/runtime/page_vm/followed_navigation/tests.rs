use super::{
    LoadedFollowedLocationNavigation, about_blank_navigation_response,
    build_followed_location_navigation_request, load_followed_location_navigation,
};
use crate::network::ResourceRequestClient;
use moli_fetch::{BrowserNavigationRequestKind, outgoing_request_headers};
use url::Url;

/// 无参数；断言 follow 导航继承来源和 Page 策略；失败触发断言，不发起网络。
#[test]
fn followed_location_navigation_request_uses_document_url_as_initiator() {
    let initiator_url =
        Url::parse("https://example.com/path/index.html?from=challenge").unwrap();
    let target_url = Url::parse("https://example.com/path/index.html?from=challenge").unwrap();

    let request = build_followed_location_navigation_request(
        &initiator_url,
        &target_url,
        "GET",
        None,
        Vec::new(),
        BrowserNavigationRequestKind::Navigate,
    )
    .unwrap();
    assert!(request.uses_page_network_policy());
    let headers = outgoing_request_headers(&Default::default(), &request, None);

    assert_eq!(
        request.cookie_context.initiator_url.as_ref(),
        Some(&initiator_url)
    );
    assert_eq!(
        moli_fetch::Request::get(target_url.as_str())
            .unwrap()
            .cookie_context
            .initiator_url,
        None
    );
    assert_eq!(
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("referer"))
            .map(|(_, value)| value.as_str()),
        Some(initiator_url.as_str())
    );
    assert_eq!(
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("sec-fetch-site"))
            .map(|(_, value)| value.as_str()),
        Some("same-origin")
    );
}

/// 无参数；断言 reload 导航种类与浏览器请求头保留；失败触发断言，不联网。
#[test]
fn followed_location_reload_preserves_request_kind_and_browser_headers() {
    let initiator_url = Url::parse("https://example.com/current").unwrap();
    let target_url = initiator_url.clone();

    let request = build_followed_location_navigation_request(
        &initiator_url,
        &target_url,
        "GET",
        None,
        Vec::new(),
        BrowserNavigationRequestKind::Reload,
    )
    .unwrap();
    let headers = outgoing_request_headers(&Default::default(), &request, None);

    assert_eq!(
        request.browser_navigation_kind(),
        BrowserNavigationRequestKind::Reload
    );
    assert_eq!(
        headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("cache-control"))
            .map(|(_, value)| value.as_str()),
        Some("max-age=0")
    );
}

/// 无参数；断言表单导航原始 POST 正文及请求头保留；失败触发断言，不联网。
#[test]
fn followed_location_navigation_preserves_post_request() {
    let initiator_url = Url::parse("https://example.com/form").unwrap();
    let target_url = Url::parse("https://example.com/submit").unwrap();
    let body = b"answer=42".to_vec();

    let request = build_followed_location_navigation_request(
        &initiator_url,
        &target_url,
        "POST",
        Some(body.clone()),
        vec![(
            "Content-Type".to_owned(),
            "application/x-www-form-urlencoded".to_owned(),
        )],
        BrowserNavigationRequestKind::Navigate,
    )
    .unwrap();

    assert_eq!(request.method, "POST");
    assert_eq!(request.body, Some(body));
    assert_eq!(
        request.request_headers.to_byte_strings(),
        vec![(
            "Content-Type".to_owned(),
            "application/x-www-form-urlencoded".to_owned(),
        )]
    );
}

/// 无参数；断言本地 URL 方法不能被偷偷改为 GET；返回空，失败触发断言，只访问 data/blob 本地分支。
#[tokio::test]
async fn local_navigation_fetch_preserves_the_request_method() {
    let loader = ResourceRequestClient::new(&Default::default()).unwrap();
    let initiator = Url::parse("https://navigation.test/form").unwrap();
    for method in ["HEAD", "POST"] {
        let result = load_followed_location_navigation(
            &loader,
            initiator.clone(),
            Url::parse("blob:https://navigation.test/unregistered").unwrap(),
            method.to_owned(),
            None,
            Vec::new(),
            BrowserNavigationRequestKind::Navigate,
            None,
            false,
        )
        .await;
        match result {
            Err(error) => assert_eq!(
                error.to_string(),
                format!("blob URL fetch requires GET, got `{method}`")
            ),
            Ok(_) => panic!("blob navigation must not substitute GET for {method}"),
        }
    }
    let data = load_followed_location_navigation(
        &loader,
        initiator,
        Url::parse("data:text/html,<p>payload</p>").unwrap(),
        "POST".to_owned(),
        Some(b"upload".to_vec()),
        Vec::new(),
        BrowserNavigationRequestKind::Navigate,
        None,
        false,
    )
    .await
    .unwrap();
    assert!(matches!(
        data,
        LoadedFollowedLocationNavigation::ExternalDocument {
            response_status: 200,
            ..
        }
    ));
}

#[test]
fn about_blank_followed_location_navigation_uses_synthetic_response() {
    let url = Url::parse("about:blank#fragment").unwrap();
    let response = about_blank_navigation_response(&url).unwrap();

    assert_eq!(response.head().final_url.as_str(), "about:blank#fragment");
    assert_eq!(response.head().status, 200);
    assert_eq!(
        response
            .head()
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map(|(_, value)| value.as_slice()),
        Some(b"text/html; charset=utf-8".as_slice())
    );
}
