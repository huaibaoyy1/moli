//! RFC 9218 `Priority` 请求头取值；分级以真 Chrome 154（Linux arm64，有界面）逐资源实测为准。
use crate::{BrowserRequestMetadata as Kind, Request, RequestResourceType as Type, ResourceLoadPriority as Load};

/// 计算子资源请求的 `Priority` 头。
///
/// 参数 `request` 为已分类请求，`kind` 为其浏览器资源类别。返回头值；Chrome 的默认级别（`u=3`）且非增量时
/// 不发该头，返回 `None`。无错误。与 `runtime::request_fetch_load_priority` 分开：后者是内部调度级别，
/// 会压低子框架资源并把解析阻塞脚本提到最高，线上头值没有这两项调整。
pub(super) fn subresource_priority_header(request: &Request, kind: Kind) -> Option<&'static str> {
    let base = match (kind, request.resource_type) {
        _ if request.is_worker_main_script() => return Some("u=4, i"),
        // `importScripts` 阻塞 Worker，级别最高；静态与动态导入按普通模块。
        (Kind::Script, _) if request.is_from_worker() && request.request_mode == crate::RequestMode::NoCors => return Some("u=0, i"),
        (Kind::Prefetch, _) => Load::VeryLow,
        (_, Type::Beacon | Type::Ping | Type::CspReport | Type::LinkPrefetch | Type::SpeculationRules | Type::Dictionary) => Load::VeryLow,
        (Kind::Beacon | Kind::Ping, _) => Load::VeryLow,
        (Kind::Style, Type::LatePreloadCssStyleSheet) | (Kind::Script, Type::LatePreloadScript) | (Kind::Manifest, _) => Load::Medium,
        (Kind::Font, _) if request.priority_hints.link_preload => Load::High,
        (Kind::Style | Kind::Font, _) => Load::VeryHigh,
        (Kind::Script, Type::ClassicAsyncOrDeferScript) | (Kind::Image | Kind::Audio | Kind::Video | Kind::TextTrack, _) => Load::Low,
        _ => Load::High,
    };
    let hint = request.priority_hints.fetch_priority;
    let load = crate::runtime::apply_fetch_priority_hint(base, request.resource_type, hint);
    let load = crate::runtime::apply_in_document_image_priority_boost(load, request.resource_type, hint, request.priority_hints.in_document_image_priority_boost);
    // 整体消费后才可用的资源不声明增量传输。
    let incremental = !matches!(kind, Kind::Style | Kind::StyleModule | Kind::Script | Kind::JsonModule | Kind::AudioWorklet | Kind::Font | Kind::Manifest | Kind::Worker | Kind::SharedWorker | Kind::ServiceWorker);
    match (load, incremental) {
        (Load::VeryHigh, true) => Some("u=0, i"),
        (Load::VeryHigh, false) => Some("u=0"),
        (Load::High, true) => Some("u=1, i"),
        (Load::High, false) => Some("u=1"),
        (Load::Medium, true) => Some("u=2, i"),
        (Load::Medium, false) => Some("u=2"),
        (Load::Low, true) => Some("i"),
        (Load::Low, false) => None,
        (Load::VeryLow, true) => Some("u=4, i"),
        (Load::VeryLow, false) => Some("u=4"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FetchPriorityHint;

    /// 逐项对照 Chrome 154 实测值，含默认级别不发头、作者 `fetchpriority` 与首屏图片提升。
    #[test]
    fn priority_header_matches_measured_chrome_154_values() {
        let request = |resource_type| Request::get("https://example.test/a").unwrap().with_resource_type(resource_type);
        for (kind, resource_type, expected) in [
            (Kind::Style, Type::CssStyleSheet, Some("u=0")),
            (Kind::Font, Type::Font, Some("u=0")),
            (Kind::Script, Type::ParserBlockingScript, Some("u=1")),
            (Kind::Script, Type::Script, Some("u=1")),
            (Kind::Script, Type::LatePreloadScript, Some("u=2")),
            (Kind::Script, Type::ClassicAsyncOrDeferScript, None),
            (Kind::JsonModule, Type::Script, Some("u=1")),
            (Kind::StyleModule, Type::CssStyleSheet, Some("u=1")),
            (Kind::Manifest, Type::Manifest, Some("u=2")),
            (Kind::Image, Type::Image, Some("i")),
            (Kind::Video, Type::Media, Some("i")),
            (Kind::Audio, Type::Media, Some("i")),
            (Kind::Fetch, Type::Raw, Some("u=1, i")),
            (Kind::Xhr, Type::Raw, Some("u=1, i")),
            (Kind::EventSource, Type::Raw, Some("u=1, i")),
            (Kind::Beacon, Type::Beacon, Some("u=4, i")),
            (Kind::Worker, Type::Script, Some("u=1")),
            (Kind::SharedWorker, Type::Script, Some("u=1")),
            (Kind::ServiceWorker, Type::Script, Some("u=1")),
            (Kind::Prefetch, Type::LinkPrefetch, Some("u=4, i")),
        ] {
            assert_eq!(subresource_priority_header(&request(resource_type), kind), expected, "{kind:?} {resource_type:?}");
        }
        for kind in [Kind::Worker, Kind::SharedWorker, Kind::ServiceWorker] {
            assert_eq!(subresource_priority_header(&request(Type::Script).with_request_mode(crate::RequestMode::SameOrigin).with_browser_request_metadata(kind), kind), Some("u=4, i"), "{kind:?} 主脚本");
        }
        assert_eq!(subresource_priority_header(&request(Type::Script).with_request_mode(crate::RequestMode::NoCors).with_worker_client(true), Kind::Script), Some("u=0, i"));
        let image = request(Type::Image);
        assert_eq!(subresource_priority_header(&image.clone().with_in_document_image_priority_boost(true), Kind::Image), Some("u=2, i"));
        assert_eq!(subresource_priority_header(&image.with_fetch_priority_hint(Some(FetchPriorityHint::High)), Kind::Image), Some("u=1, i"));
        assert_eq!(subresource_priority_header(&request(Type::Raw).with_fetch_priority_hint(Some(FetchPriorityHint::Low)), Kind::Fetch), Some("i"));
        assert_eq!(subresource_priority_header(&request(Type::Image).with_subframe_context(true), Kind::Image), Some("i"));
    }
}
