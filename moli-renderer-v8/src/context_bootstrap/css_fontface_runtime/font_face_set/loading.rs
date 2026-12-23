use super::*;
use crate::webidl;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "FontFaceSet.check")]
struct FontFaceSetCheckArgs {
    #[webidl(required)]
    font: String,
    #[webidl(default = " ")]
    text: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "FontFaceSet.load")]
struct FontFaceSetLoadArgs {
    #[webidl(required)]
    font: String,
    #[webidl(default = " ")]
    text: String,
}

pub(in crate::context_bootstrap) fn font_face_set_check_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    apply_pending_stylesheet_source_css_projections(scope);
    let Some(parsed) = webidl::parse_args::<FontFaceSetCheckArgs>(scope, &args) else {
        return;
    };
    let _ = &parsed.text;
    if !font_load_query_is_valid(&parsed.font) {
        crate::context_bootstrap::throw_dom_exception_value(scope, &format!("Could not resolve '{}' as a font.", parsed.font), "SyntaxError");
        return;
    }
    // 没有匹配的 FontFace 时按标准返回 true；有匹配但未加载完成时返回 false。
    let faces = font_face_set_matching_faces_array(scope, args.this(), &parsed.font).unwrap_or_else(|| v8::Array::new(scope, 0));
    let ready = face_objects(scope, faces).into_iter().all(|face| face_status(scope, face) == "loaded");
    rv.set_bool(ready);
}

pub(in crate::context_bootstrap) fn font_face_set_load_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    apply_pending_stylesheet_source_css_projections(scope);
    let this = args.this();
    let Some(parsed) = webidl::parse_args::<FontFaceSetLoadArgs>(scope, &args) else {
        return;
    };
    let _ = &parsed.text;
    if !font_load_query_is_valid(&parsed.font) {
        rv.set(
            make_rejected_dom_exception_promise(
                scope,
                "SyntaxError",
                &format!("Could not resolve '{}' as a font.", parsed.font),
            )
            .into(),
        );
        return;
    }
    let matching_faces = font_face_set_matching_faces_array(scope, this, &parsed.font)
        .unwrap_or_else(|| v8::Array::new(scope, 0));
    let faces = face_objects(scope, matching_faces);
    let mut statuses = Vec::new();
    for face in faces { statuses.push(super::super::font_face::loading::start(scope, face)); }
    if statuses.iter().any(|status| status == "error") {
        let Some(resolver) = v8::PromiseResolver::new(scope) else { return; };
        rv.set(resolver.get_promise(scope).into());
        let error = super::super::query::network_error_value(scope);
        let _ = resolver.reject(scope, error);
        return;
    }
    set_font_face_set_status(scope, this, "loading");
    let _ = dispatch_font_face_set_event(scope, this, "loading", None);
    replace_font_face_set_ready_promise(scope, this);
    set_font_face_set_status(scope, this, "loaded");
    let _ = dispatch_font_face_set_event(scope, this, "loadingdone", Some(matching_faces));
    let faces_value = matching_faces.into();
    match resolved_promise(scope, faces_value) {
        Some(promise) => rv.set(v8::Local::<v8::Value>::from(promise)),
        None => rv.set(v8::undefined(scope).into()),
    }
}

/// 取出数组中的 FontFace 对象。
fn face_objects<'s>(scope: &mut v8::PinScope<'s, '_>, faces: v8::Local<'s, v8::Array>) -> Vec<v8::Local<'s, v8::Object>> {
    (0..faces.length()).filter_map(|index| faces.get_index(scope, index)).filter_map(|face| v8::Local::<v8::Object>::try_from(face).ok()).collect()
}

fn face_status<'s>(scope: &mut v8::PinScope<'s, '_>, face: v8::Local<'s, v8::Object>) -> String {
    super::super::font_face::loading::text_slot(scope, face, FONT_FACE_STATUS_SLOT)
}
