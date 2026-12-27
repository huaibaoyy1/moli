use super::{
    font_faces::sync_document_fonts,
    shared::{
        ADOPTED_STYLE_SHEETS_SLOT, FONT_FACE_SET_OWNER_DOCUMENT_SLOT, FONTS_SLOT, STYLE_SHEETS_SLOT,
    },
    style_sheets::sync_document_style_sheets,
};
use crate::{
    context_bootstrap::{
        adopted_style_sheet_installations_from_value,
        clear_css_style_sheet_document_adopted_owner_tracking,
        new_style_sheet_list_object, sync_css_style_sheet_document_adopted_owner_tracking,
        },
    document_runtime::DomHandle,
    native_bridge::{
        JsContextHost,
        document::detached_native_handle_for_runtime,
        node::{node_is_document, node_runtime_and_handle_from_object},
    },
    util::{
        context_host_ptr_from_global_bridge,
        get_private_object, set_private_value, throw_type_error, },
    };

use super::adopted_sheets::{
    AdoptedStyleSheetsArrayOwner, adopted_style_sheets_array, adopted_style_sheets_from_assignment, adopted_style_sheets_proxy, replace_adopted_style_sheets,
};

pub(crate) fn node_document_adopted_style_sheets_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    get_document_adopted_style_sheets_for_receiver(scope, args.this(), &mut rv);
}

pub(crate) fn node_document_adopted_style_sheets_setter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    set_document_adopted_style_sheets_for_receiver(scope, args.this(), args.get(0));
    rv.set_undefined();
}

fn get_document_adopted_style_sheets_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some((_runtime_ptr, handle)) = document_runtime_and_handle_from_receiver(scope, receiver)
    else {
        throw_document_style_sheets_illegal_invocation(scope, "adoptedStyleSheets");
        rv.set_undefined();
        return;
    };
    let holder = receiver;
    let owner = AdoptedStyleSheetsArrayOwner::Document {
        validation_document: handle,
        style_document: handle,
    };
    let array = adopted_style_sheets_array(scope, holder, ADOPTED_STYLE_SHEETS_SLOT, owner);
    if let Some(proxy) = adopted_style_sheets_proxy(scope, array) {
        rv.set(proxy);
    }
}

fn set_document_adopted_style_sheets_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    value: v8::Local<'s, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_runtime_and_handle_from_receiver(scope, receiver)
    else {
        throw_document_style_sheets_illegal_invocation(scope, "adoptedStyleSheets");
        return;
    };
    let holder = receiver;
    let owner = AdoptedStyleSheetsArrayOwner::Document {
        validation_document: handle,
        style_document: handle,
    };
    let Some(sheets) = adopted_style_sheets_from_assignment(scope, value, "Document", Some(handle)) else {
        return;
    };
    let array = adopted_style_sheets_array(scope, holder, ADOPTED_STYLE_SHEETS_SLOT, owner);
    clear_css_style_sheet_document_adopted_owner_tracking(scope, array.into(), handle);
    replace_adopted_style_sheets(scope, array, &sheets);
    let installations = adopted_style_sheet_installations_from_value(scope, array.into());
    unsafe { &mut *runtime_ptr }
        .set_document_adopted_style_sheet_installations(handle, installations);
    sync_css_style_sheet_document_adopted_owner_tracking(scope, array.into(), handle);
    super::sync_document_fonts_for_handle(scope, unsafe { &*runtime_ptr }, handle);
}

pub(crate) fn node_document_style_sheets_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    get_document_style_sheets_for_receiver(scope, args.this(), &mut rv);
}

fn get_document_style_sheets_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
    rv: &mut v8::ReturnValue<'_, v8::Value>,
) {
    let Some((runtime_ptr, handle)) = document_runtime_and_handle_from_receiver(scope, receiver)
    else {
        throw_document_style_sheets_illegal_invocation(scope, "styleSheets");
        rv.set_undefined();
        return;
    };
    let runtime = unsafe { &*runtime_ptr };
    let holder = receiver;
    if let Some(existing) = get_private_object(scope, holder, STYLE_SHEETS_SLOT) {
        rv.set(existing.into());
        return;
    }
    let list = new_style_sheet_list_object(scope);
    set_private_value(scope, holder, STYLE_SHEETS_SLOT, list.into());
    let _ = sync_document_style_sheets(scope, holder, runtime.dom_host(), handle);
    rv.set(list.into());
}

fn document_runtime_and_handle_from_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<(*mut JsContextHost, DomHandle)> {
    if let Ok((runtime_ptr, handle)) = node_runtime_and_handle_from_object(scope, receiver)
        && node_is_document(unsafe { &*runtime_ptr }, handle)
    {
        return Some((runtime_ptr, handle));
    }
    let runtime_ptr = context_host_ptr_from_global_bridge(scope)?;
    let handle = detached_native_handle_for_runtime(scope, runtime_ptr, receiver)?;
    node_is_document(unsafe { &*runtime_ptr }, handle).then_some((runtime_ptr, handle))
}

fn throw_document_style_sheets_illegal_invocation(scope: &mut v8::PinScope<'_, '_>, member: &str) {
    throw_type_error(
        scope,
        &format!("Failed to get '{member}' on 'Document': Illegal invocation."),
    );
}

pub(in crate::native_bridge) fn document_fonts_getter_function<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    let holder = args.this();
    let Some((runtime_ptr, handle)) = document_runtime_and_handle_from_receiver(scope, holder)
    else {
        let mut rv = rv;
        rv.set_undefined();
        return;
    };
    document_fonts_for_receiver(scope, holder, runtime_ptr, handle, rv);
}

fn document_fonts_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
    runtime_ptr: *mut JsContextHost,
    handle: DomHandle,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let is_detached = detached_native_handle_for_runtime(scope, runtime_ptr, holder).is_some();
    unsafe { &mut *runtime_ptr }
        .apply_pending_stylesheet_source_css_projections(scope, runtime_ptr);
    let runtime = unsafe { &*runtime_ptr };
    if let Some(existing) = get_private_object(scope, holder, FONTS_SLOT) {
        rv.set(existing.into());
        return;
    }
    let Some(fonts) = create_document_font_face_set(scope, holder) else {
        rv.set_undefined();
        return;
    };
    if !is_detached {
        let _ = sync_document_fonts(scope, holder, runtime, handle);
    }
    rv.set(fonts.into());
}

pub(in crate::native_bridge::document) fn detached_document_fonts_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let holder = args.this();
    if let Some(existing) = get_private_object(scope, holder, FONTS_SLOT) {
        rv.set(existing.into());
        return;
    }
    let Some(fonts) = create_document_font_face_set(scope, holder) else {
        rv.set_undefined();
        return;
    };
    rv.set(fonts.into());
}

/// 创建所属Document的字体集合并私有缓存；参数为scope/Document，返回同Realm集合；分配失败返回None，不能把内部缓存发布为实例属性。
fn create_document_font_face_set<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    holder: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    // FontFaceSource creates its set natively in the Document's realm; the
    // public FontFaceSet interface object is not a callable constructor.
    let context = holder.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    let fonts = crate::context_bootstrap::new_font_face_set(scope)?;
    set_private_value(
        scope,
        fonts,
        FONT_FACE_SET_OWNER_DOCUMENT_SLOT,
        holder.into(),
    );
    set_private_value(scope, holder, FONTS_SLOT, fonts.into());
    Some(fonts)
}
