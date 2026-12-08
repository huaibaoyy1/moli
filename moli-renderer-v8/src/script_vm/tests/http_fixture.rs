use crate::network::{ResourceRequestClient, ResourceRequestClientOwner};
pub(super) use moli_renderer_v8_test_support::StaticHttpServer;

pub(super) fn static_http_loader(
    resolve_entries: impl IntoIterator<Item = String>,
) -> ResourceRequestClientOwner {
    let mut config = moli_fetch::FetchConfig::default();
    config.set_http_host_resolve(resolve_entries.into_iter().collect());
    config.set_http_no_proxy(Some("*".to_owned()));
    ResourceRequestClient::new(&config).expect("static HTTP fixture loader")
}
