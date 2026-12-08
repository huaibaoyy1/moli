use super::{CommittedDocumentResourceSource, NavigationEngine, NavigationRuntimeConfig};
use crate::{
    LayoutPolicy, OptionalResourceFetchMask,
    network::ResourceRequestClient,
    runtime::{Browser, BrowserConfig, RendererBrowserContextRuntime},
};
use moli_cookie_jar::new_shared_browser_cookie_store;
use moli_fetch::FetchConfig;
use url::Url;

static_assertions::assert_not_impl_any!(Browser: Send, Sync);
static_assertions::assert_not_impl_any!(NavigationEngine: Send, Sync);
static_assertions::assert_not_impl_any!(
    moli_renderer_v8::RendererBrowserContextRuntimeOwnerAccess: Send,
    Sync
);

#[test]
fn navigation_engine_can_share_browser_context_runtime() {
    let browser_context_owner = RendererBrowserContextRuntime::new();
    let browser_context_runtime = browser_context_owner.handle();
    let engine = NavigationEngine::new_with_fetch_config_and_browser_context_access(
        FetchConfig::default(),
        browser_context_owner.owner_access(),
        OptionalResourceFetchMask::NONE,
        true,
    )
    .expect("browser context owner should remain live");

    assert!(
        engine
            .browser_context_runtime()
            .shares_state_with(&browser_context_runtime)
    );
}

#[test]
fn navigation_engine_default_runtime_isolated() {
    let left = NavigationEngine::new();
    let right = NavigationEngine::new();

    assert!(
        !left
            .browser_context_runtime()
            .shares_state_with(&right.browser_context_runtime())
    );
}

#[test]
fn navigation_engine_preserves_the_complete_optional_resource_mask() {
    let mask = OptionalResourceFetchMask::FONT
        | OptionalResourceFetchMask::VIDEO
        | OptionalResourceFetchMask::TEXT_TRACK;
    let engine = NavigationEngine::new_with_fetch_config_and_resource_loading(
        FetchConfig::default(),
        mask,
        true,
    );

    assert_eq!(engine.optional_resource_fetch_mask(), mask);
    assert!(!engine.image_fetch_enabled());
}

#[test]
fn navigation_runtime_config_preserves_mock_layout_policy_at_renderer_owner() {
    let config = NavigationRuntimeConfig::new(
        FetchConfig::default(),
        OptionalResourceFetchMask::FONT,
        false,
        LayoutPolicy::Mock,
    );
    let engine = NavigationEngine::new_with_runtime_config(config);

    assert_eq!(engine.layout_policy(), LayoutPolicy::Mock);
    assert_eq!(engine.runtime_config().layout_policy(), LayoutPolicy::Mock);
    assert_eq!(
        engine.js_runtime.renderer_owner_handle().layout_policy(),
        LayoutPolicy::Mock
    );
    assert_eq!(
        engine.optional_resource_fetch_mask(),
        OptionalResourceFetchMask::FONT
    );
    assert!(!engine.subframe_loading_enabled());
}

#[test]
fn shared_renderer_owner_rejects_a_conflicting_layout_policy() {
    let source = NavigationEngine::new_with_runtime_config(NavigationRuntimeConfig::new(
        FetchConfig::default(),
        OptionalResourceFetchMask::NONE,
        true,
        LayoutPolicy::Mock,
    ));

    let error = NavigationEngine::new_with_runtime_config_and_shared_renderer_owner(
        NavigationRuntimeConfig::new(
            FetchConfig::default(),
            OptionalResourceFetchMask::NONE,
            true,
            LayoutPolicy::OnDemand,
        ),
        &source,
    )
    .expect_err("a renderer owner must not mix browser layout policies");

    assert!(error.to_string().contains("layout policy is configured"));
    assert_eq!(source.layout_policy(), LayoutPolicy::Mock);
}

#[test]
fn browser_configures_layout_policy_before_any_page_creation() {
    let browser = Browser::new(BrowserConfig::default().with_layout_policy(LayoutPolicy::Mock))
        .expect("browser should initialize with mock layout");

    assert_eq!(
        browser.js_runtime.renderer_owner_handle().layout_policy(),
        LayoutPolicy::Mock
    );
}

#[test]
fn hidden_scrollbars_follow_browser_and_shared_navigation_configuration() {
    let browser_config = BrowserConfig::default()
        .with_layout_policy(LayoutPolicy::OnDemand)
        .with_scrollbars_hidden(true);
    let browser = Browser::new(browser_config.clone()).expect("hidden scrollbar browser");
    assert!(
        browser
            .js_runtime
            .renderer_owner_handle()
            .scrollbars_hidden()
    );

    let source = NavigationEngine::new_with_runtime_config((&browser_config).into());
    assert!(source.runtime_config().scrollbars_hidden());
    assert!(
        source
            .js_runtime
            .renderer_owner_handle()
            .scrollbars_hidden()
    );
    let shared = NavigationEngine::new_with_fetch_config_and_shared_renderer_owner(
        FetchConfig::default(),
        &source,
        OptionalResourceFetchMask::NONE,
        true,
    )
    .expect("matching owner configuration");
    assert!(shared.runtime_config().scrollbars_hidden());
    assert!(shared.shares_renderer_owner_with(&source));

    let conflicting = source.runtime_config().with_scrollbars_hidden(false);
    assert!(
        NavigationEngine::new_with_runtime_config_and_shared_renderer_owner(
            conflicting,
            &source
        )
        .is_err()
    );
    assert!(
        source
            .js_runtime
            .renderer_owner_handle()
            .scrollbars_hidden()
    );
}

#[test]
fn hidden_scrollbars_require_real_layout_for_rust_callers() {
    assert!(Browser::new(BrowserConfig::default().with_scrollbars_hidden(true)).is_err());
}

#[test]
fn adopting_shared_backend_does_not_share_page_network_policy() {
    let left = NavigationEngine::new();
    let right = NavigationEngine::new_with_fetch_config_and_shared_renderer_owner(
        FetchConfig::default(),
        &left,
        OptionalResourceFetchMask::NONE,
        true,
    )
    .expect("standalone shared owner should remain live");
    let left_loader = left.resource_request_client().expect("left request client");
    let right_loader = right
        .resource_request_client()
        .expect("right request client");

    assert!(left_loader.shares_resource_runtime_with(&right_loader));
    assert!(!left_loader.shares_page_network_policy_with(&right_loader));
    assert!(!left_loader.shares_memory_cache_partition_with(&right_loader));

    left_loader.set_network_offline(true);
    assert!(
        !right_loader
            .page_network_policy()
            .snapshot()
            .network_offline()
    );
}

#[test]
fn navigation_engine_clone_keeps_the_standalone_owner_live_after_source_drop() {
    let engine = NavigationEngine::new();
    let expected_runtime_id = engine
        .resource_request_client()
        .expect("standalone engine should start with a resource runtime")
        .resource_runtime_diagnostics()
        .runtime_id;
    let clone = engine.clone();

    drop(engine);

    assert_eq!(
        clone
            .resource_request_client()
            .expect("clone must retain the shared standalone lifetime owner")
            .resource_runtime_diagnostics()
            .runtime_id,
        expected_runtime_id
    );
}

#[test]
fn stale_navigation_engine_cache_converges_on_context_current_resource_runtime() {
    let mut replacing_engine = NavigationEngine::new();
    let mut stale_engine = replacing_engine.clone();
    let old_runtime = stale_engine
        .resource_request_client()
        .expect("stale wrapper should cache the initial runtime");
    let replacement_cookie_store = new_shared_browser_cookie_store();

    let replacement = replacing_engine
        .rebuild_resource_request_client(replacement_cookie_store.clone())
        .expect("peer wrapper should replace the context runtime");
    assert!(
        !old_runtime.shares_resource_runtime_with(&replacement),
        "the peer rebuild must install a new runtime"
    );

    let converged = stale_engine
        .ensure_resource_request_client(replacement_cookie_store)
        .expect("stale wrapper should consult the context binding");
    assert!(
        converged.shares_resource_runtime_with(&replacement),
        "an ambient engine cache must not revive the retired runtime"
    );
}

#[test]
fn explicit_config_rebuild_replaces_runtime_with_unchanged_cookie_store() {
    let mut engine = NavigationEngine::new();
    let old_client = engine
        .resource_request_client()
        .expect("engine should start with a runtime");
    let cookie_store = old_client.browser_resource_runtime().cookie_store();
    engine.set_user_agent_override("Moli/Rebuilt-Config");

    let replacement = engine
        .rebuild_resource_request_client(cookie_store)
        .expect("config rebuild should replace the runtime");

    assert!(!old_client.shares_resource_runtime_with(&replacement));
    assert_eq!(
        replacement.browser_identity().user_agent(),
        "Moli/Rebuilt-Config"
    );
}

#[test]
fn engine_with_different_fetch_config_replaces_context_current_runtime() {
    let base_engine = NavigationEngine::new();
    let mut override_engine = base_engine.clone();
    let mut default_engine = base_engine.clone();
    let cookie_store = base_engine
        .resource_request_client()
        .expect("base engine should start with a runtime")
        .browser_resource_runtime()
        .cookie_store();
    override_engine.set_user_agent_override("Moli/Target-Override");
    let override_client = override_engine
        .rebuild_resource_request_client(cookie_store.clone())
        .expect("override target should install its config");

    let restored = default_engine
        .ensure_resource_request_client(cookie_store)
        .expect("default target should reject another target's current backend");

    assert!(!restored.shares_resource_runtime_with(&override_client));
    assert_eq!(
        restored.browser_identity().user_agent(),
        FetchConfig::DEFAULT_USER_AGENT
    );
}

#[test]
fn synthetic_document_source_uses_the_engine_runtime_and_page_policy() {
    let mut engine = NavigationEngine::new();
    let cookie_store = new_shared_browser_cookie_store();
    let final_url = Url::parse("about:blank").expect("synthetic Document URL");

    let client = engine
        .resource_request_client_for_committed_document(
            cookie_store,
            &final_url,
            CommittedDocumentResourceSource::Synthetic,
        )
        .expect("synthetic Document client");
    let engine_client = engine
        .resource_request_client()
        .expect("engine resource request client");

    assert!(client.shares_resource_runtime_with(&engine_client));
    assert!(client.shares_page_network_policy_with(&engine_client));
}

#[tokio::test(flavor = "current_thread")]
async fn navigation_document_source_rejects_a_foreign_browser_runtime() {
    let cookie_store = new_shared_browser_cookie_store();
    let start_url = Url::parse("https://example.test/start").expect("navigation start URL");
    let final_url = Url::parse("https://example.test/final").expect("navigation final URL");
    let foreign_client_owner = ResourceRequestClient::new_with_cookie_store(
        &FetchConfig::default(),
        cookie_store.clone(),
    )
    .expect("foreign request client");
    let foreign_client = foreign_client_owner.handle();
    let navigation = moli_renderer_v8::network::navigation::NavigationResourceLoader::new(
        foreign_client,
        start_url,
        moli_renderer_v8::network::RendererResourceTaskRunner::from_current_tokio()
            .expect("test must own a Tokio runtime"),
    );
    navigation
        .note_service_worker_response_ready()
        .expect("navigation response ready");
    let seed = navigation
        .commit(final_url.clone())
        .expect("navigation seed");
    let mut engine = NavigationEngine::new();

    let error = engine
        .resource_request_client_for_committed_document(
            cookie_store,
            &final_url,
            CommittedDocumentResourceSource::Navigation(Box::new(seed)),
        )
        .expect_err("foreign browser runtime must not commit");

    assert!(
        error
            .to_string()
            .contains("does not belong to the NavigationEngine browser resource runtime")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn navigation_commit_keeps_its_registered_runtime_after_peer_target_replacement() {
    let mut target_a = NavigationEngine::new();
    let mut target_b = target_a.clone();
    let cookie_store = target_a
        .resource_request_client()
        .expect("target A initial request client")
        .browser_resource_runtime()
        .cookie_store();
    target_a.set_user_agent_override("Moli/Target-A");
    let target_a_client = target_a
        .rebuild_resource_request_client(cookie_store.clone())
        .expect("target A runtime");
    let start_url = Url::parse("https://example.test/start").expect("navigation start URL");
    let final_url = Url::parse("https://example.test/final").expect("navigation final URL");
    let navigation = moli_renderer_v8::network::navigation::NavigationResourceLoader::new(
        target_a_client.clone(),
        start_url,
        moli_renderer_v8::network::RendererResourceTaskRunner::from_current_tokio()
            .expect("test must own a Tokio runtime"),
    );
    navigation
        .note_service_worker_response_ready()
        .expect("target A navigation response ready");
    let seed = navigation
        .commit(final_url.clone())
        .expect("target A navigation seed");

    target_b.set_user_agent_override("Moli/Target-B");
    let target_b_client = target_b
        .rebuild_resource_request_client(cookie_store.clone())
        .expect("target B must replace the ambient BrowserContext runtime");
    assert!(!target_a_client.shares_resource_runtime_with(&target_b_client));

    let committed_client = target_a
        .resource_request_client_for_committed_document(
            cookie_store,
            &final_url,
            CommittedDocumentResourceSource::Navigation(Box::new(seed)),
        )
        .expect("target A must commit with the runtime that fetched its response");

    assert!(committed_client.shares_resource_runtime_with(&target_a_client));
    assert_eq!(
        committed_client.browser_identity().user_agent(),
        "Moli/Target-A"
    );
}
