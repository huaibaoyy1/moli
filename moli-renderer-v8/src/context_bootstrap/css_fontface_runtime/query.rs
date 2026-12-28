use super::storage::font_face_set_faces_array;
use super::*;
use crate::util::serialize_v8_iter_array;

pub(super) fn font_load_query_is_valid(query: &str) -> bool {
    moli_css_parse::font_load_query_is_valid(query)
}

fn font_face_matches_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    face: v8::Local<'s, v8::Object>,
    query: &str,
) -> bool {
    let Some(query_family) = moli_css_parse::font_load_query_family(query) else {
        return false;
    };
    get_private_value(scope, face, FONT_FACE_FAMILY_SLOT).map(|family| family.to_rust_string_lossy(scope)).is_some_and(|family| family.trim_matches('"').eq_ignore_ascii_case(&query_family))
}

pub(super) fn font_face_set_matching_faces_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    query: &str,
) -> Option<v8::Local<'s, v8::Array>> {
    let faces = font_face_set_faces_array(scope, object)?;
    let mut matching = Vec::new();
    for index in 0..faces.length() {
        let Some(face) = faces.get_index(scope, index) else {
            continue;
        };
        let Ok(face_object) = v8::Local::<v8::Object>::try_from(face) else {
            continue;
        };
        if !font_face_matches_query(scope, face_object, query) {
            continue;
        }
        matching.push(face);
    }
    serialize_v8_iter_array(scope, matching)
}

pub(super) fn make_rejected_dom_exception_promise<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: &str,
    message: &str,
) -> v8::Local<'s, v8::Promise> {
    let resolver = v8::PromiseResolver::new(scope).expect("resolver");
    let exception = crate::context_bootstrap::new_dom_exception_value(scope, message, name);
    let promise = resolver.get_promise(scope);
    promise.mark_as_handled();
    let _ = resolver.reject(scope, exception);
    promise
}

/// 字体加载失败的统一异常。
pub(super) fn network_error_value<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Value> {
    crate::context_bootstrap::new_dom_exception_value(scope, "A network error occurred.", "NetworkError")
}
