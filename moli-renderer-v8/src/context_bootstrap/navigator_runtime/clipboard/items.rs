use super::super::{SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, SIMPLE_EVENT_TARGET_SLOT};
use crate::web_api_interfaces;
use crate::{
    blob,
    runtime::{ClipboardPresentationStyle as PresentationStyle, ClipboardSnapshot},
    util::{context_host_ptr_from_context_slot, get_private_value, throw_type_error, v8_string},
    webidl,
};
use anyhow::{Result, anyhow};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const CLIPBOARD_EVENT_LISTENERS_SLOT: &str = "__moliClipboardEventListeners";

const CLIPBOARD_ITEM_DATA_SLOT: &str = "__moliClipboardItemData";
const CLIPBOARD_ITEM_RAW_DATA_SLOT: &str = "__moliClipboardItemRawData";
const CLIPBOARD_ITEM_TYPES_SLOT: &str = "__moliClipboardItemTypes";
const CLIPBOARD_ITEM_PRESENTATION_STYLE_SLOT: &str = "__moliClipboardItemPresentationStyle";

#[derive(Default, WebApiObject)]
#[webapi(interface = web_api_interfaces::Clipboard)]
struct ClipboardObjectDeclaration {
    #[webapi(slot = SIMPLE_EVENT_TARGET_SLOT, value = CLIPBOARD_EVENT_LISTENERS_SLOT)]
    event_target_slot: (),

    #[webapi(slot = SIMPLE_EVENT_TARGET_ORDERED_HANDLERS_SLOT, init = true)]
    ordered_handlers: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Clipboard, enumerable)]
struct ClipboardPrototypeDeclaration {
    #[webapi(accessor_property, getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "Clipboard"))]
    onclipboardchange: (),

    #[webapi(method, length = 0, callback = clipboard_read_callback, returns_promise)]
    read: (),

    #[webapi(method, length = 0, callback = clipboard_read_text_callback, returns_promise)]
    read_text: (),

    #[webapi(method, length = 1, callback = clipboard_write_callback, returns_promise)]
    write: (),

    #[webapi(method, length = 1, callback = clipboard_write_text_callback, returns_promise)]
    write_text: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::ClipboardItem)]
struct ClipboardItemObjectDeclaration<'scope> {
    #[webapi(slot = CLIPBOARD_ITEM_DATA_SLOT)]
    data: v8::Local<'scope, v8::Object>,

    #[webapi(slot = CLIPBOARD_ITEM_RAW_DATA_SLOT)]
    raw_data: v8::Local<'scope, v8::Object>,

    #[webapi(slot = CLIPBOARD_ITEM_TYPES_SLOT)]
    types: v8::Local<'scope, v8::Array>,

    #[webapi(slot = CLIPBOARD_ITEM_PRESENTATION_STYLE_SLOT)]
    presentation_style: String,
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ClipboardItem, enumerable)]
struct ClipboardItemPrototypeDeclaration {
    #[webapi(accessor_property, getter = clipboard_item_types_getter)]
    types: (),

    #[webapi(method, length = 1, callback = clipboard_item_get_type_callback, returns_promise)]
    get_type: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ClipboardItem)]
struct ClipboardItemExtraAccessorsDeclaration {
    #[webapi(accessor_property, getter = clipboard_item_presentation_style_getter)]
    presentation_style: (),
}

#[derive(Default, WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::ClipboardItem, enumerable)]
struct ClipboardItemConstructorDeclaration {
    #[webapi(static_method, length = 1, callback = clipboard_item_supports_callback)]
    supports: (),
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "ClipboardItemOptions")]
struct ClipboardItemOptions {
    #[webidl(converter = "enum", default = PresentationStyle::Unspecified)]
    presentation_style: PresentationStyle,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "ClipboardUnsanitizedFormats")]
struct ClipboardUnsanitizedFormats {
    #[webidl(sequence)]
    unsanitized: Option<Vec<String>>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ClipboardItem")]
struct ClipboardItemConstructorArgs<'scope> {
    #[webidl(required, converter = "raw")]
    items: webidl::Record<webidl::DomString, v8::Local<'scope, v8::Promise>>,

    #[webidl(dictionary)]
    options: ClipboardItemOptions,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Clipboard.read")]
struct ClipboardReadArgs {
    #[webidl(dictionary)]
    formats: ClipboardUnsanitizedFormats,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Clipboard.write")]
struct ClipboardWriteArgs<'scope> {
    #[webidl(required, sequence, interface = web_api_interfaces::ClipboardItem)]
    data: Vec<v8::Local<'scope, v8::Object>>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "Clipboard.writeText")]
struct ClipboardWriteTextArgs {
    #[webidl(required)]
    data: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ClipboardItem.getType")]
struct ClipboardItemGetTypeArgs {
    #[webidl(required, name = "type")]
    mime_type: String,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "ClipboardItem.supports")]
struct ClipboardItemSupportsArgs {
    #[webidl(required, name = "type")]
    mime_type: String,
}

/// 参数为作用域、模板和接口名；按源码序列安装，无返回值或 Rust 错误，保留额外成员的非可枚举属性与原回调。
pub(super) fn install_clipboard_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    match interface_name {
        "Clipboard" => ClipboardPrototypeDeclaration::initialize_prototype_template(
            scope,
            template.prototype_template(scope),
        ),
        "ClipboardItem" => {
            ClipboardItemPrototypeDeclaration::initialize_prototype_template(
                scope,
                template.prototype_template(scope),
            );
            ClipboardItemExtraAccessorsDeclaration::initialize_prototype_template(scope, template.prototype_template(scope));
            ClipboardItemConstructorDeclaration::initialize_template(scope, template);
        }
        _ => {}
    }
}

pub(super) fn build_clipboard_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> Result<v8::Local<'s, v8::Object>> {
    ClipboardObjectDeclaration::default()
        .bind(scope)
        .map_err(|error| anyhow!("failed to bind navigator.clipboard object: {error}"))
}

pub(in crate::context_bootstrap) fn clipboard_item_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(
            scope,
            "Failed to construct 'ClipboardItem': Please use the 'new' operator.",
        );
        return;
    }
    let Some(parsed) = webidl::parse_args::<ClipboardItemConstructorArgs<'s>>(scope, &args) else {
        return;
    };
    if parsed.items.0.is_empty() {
        throw_type_error(
            scope,
            "Failed to construct 'ClipboardItem': The items record must not be empty.",
        );
        return;
    }
    if !initialize_clipboard_item(
        scope,
        args.this(),
        parsed
            .items
            .0
            .into_iter()
            .map(|(mime_type, value)| (mime_type.0, value))
            .collect(),
        parsed.options.presentation_style,
    ) {
        throw_type_error(scope, "Failed to initialize ClipboardItem data.");
        return;
    }
    rv.set(args.this().into());
}

fn initialize_clipboard_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    entries: Vec<(String, v8::Local<'s, v8::Promise>)>,
    presentation_style: PresentationStyle,
) -> bool {
    let data = v8::Object::new(scope);
    let raw_data = v8::Object::new(scope);
    let types = v8::Array::new(scope, entries.len() as i32);
    for (index, (mime_type, promise)) in entries.into_iter().enumerate() {
        let Some(key) = v8_string(scope, &mime_type) else {
            return false;
        };
        let Some(converter) = v8::Function::builder(clipboard_item_data_to_blob_callback)
            .data(key.into())
            .build(scope)
        else {
            return false;
        };
        let Some(normalized) = promise.then(scope, converter) else {
            return false;
        };
        if raw_data.create_data_property(scope, key.into(), promise.into()) != Some(true)
            || data.create_data_property(scope, key.into(), normalized.into()) != Some(true)
            || types.set_index(scope, index as u32, key.into()) != Some(true)
        {
            return false;
        }
    }
    let _ = types.set_integrity_level(scope, v8::IntegrityLevel::Frozen);
    ClipboardItemObjectDeclaration::new(
        data,
        raw_data,
        types,
        presentation_style.as_str().to_owned(),
    )
    .initialize(scope, object)
    .is_ok()
}

fn build_clipboard_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entries: Vec<(String, v8::Local<'s, v8::Promise>)>,
    presentation_style: PresentationStyle,
) -> Option<v8::Local<'s, v8::Object>> {
    let object = ClipboardItemObjectDeclaration::new(
        v8::Object::new(scope),
        v8::Object::new(scope),
        v8::Array::new(scope, 0),
        presentation_style.as_str().to_owned(),
    )
    .bind(scope)
    .ok()?;
    initialize_clipboard_item(scope, object, entries, presentation_style).then_some(object)
}

fn clipboard_item_data_to_blob_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = args.get(0);
    if let Ok(object) = v8::Local::<v8::Object>::try_from(value)
        && blob::is_blob_object(scope, object)
    {
        rv.set(value);
        return;
    }
    let Some(text) = value.to_string(scope) else {
        return;
    };
    let mime_type = args
        .data()
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
        .unwrap_or_default();
    let bytes = text.to_rust_string_lossy(scope).into_bytes();
    if let Some(blob) = blob::build_blob_object(scope, bytes, mime_type) {
        rv.set(blob.into());
    }
}

fn clipboard_item_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::ClipboardItem::is_instance(scope, receiver)
}

fn clipboard_receiver_branded<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> bool {
    web_api_interfaces::Clipboard::is_instance(scope, receiver)
}

fn clipboard_item_presentation_style_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_item_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) =
        get_private_value(scope, args.this(), CLIPBOARD_ITEM_PRESENTATION_STYLE_SLOT)
    {
        rv.set(value);
    }
}

fn clipboard_item_types_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_item_receiver_branded(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    if let Some(value) = get_private_value(scope, args.this(), CLIPBOARD_ITEM_TYPES_SLOT) {
        rv.set(value);
    }
}

fn clipboard_item_get_type_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !clipboard_item_receiver_branded(scope, args.this()) {
        let reason = type_error_value(scope, "Illegal invocation");
        set_rejected_promise(scope, &mut rv, reason);
        return;
    }
    let parsed = match try_parse_promise_args::<ClipboardItemGetTypeArgs>(scope, &args) {
        Ok(parsed) => parsed,
        Err(reason) => {
            set_rejected_promise(scope, &mut rv, reason);
            return;
        }
    };
    let promise = get_private_value(scope, args.this(), CLIPBOARD_ITEM_DATA_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .and_then(|data| {
            let key = v8_string(scope, &parsed.mime_type)?;
            data.get(scope, key.into())
        })
        .and_then(|value| v8::Local::<v8::Promise>::try_from(value).ok());
    if let Some(promise) = promise {
        rv.set(promise.into());
        return;
    }
    let reason = super::super::new_dom_exception_value(
        scope,
        "The requested clipboard type was not found.",
        "NotFoundError",
    );
    set_rejected_promise(scope, &mut rv, reason);
}

fn clipboard_item_supports_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<ClipboardItemSupportsArgs>(scope, &args) else {
        return;
    };
    rv.set(v8::Boolean::new(scope, clipboard_item_type_supported(&parsed.mime_type)).into());
}

fn clipboard_item_type_supported(mime_type: &str) -> bool {
    matches!(
        mime_type,
        "text/plain" | "text/html" | "image/png" | "text/uri-list" | "image/svg+xml"
    ) || mime_type.strip_prefix("web ").is_some_and(valid_mime_type)
}

fn valid_mime_type(mime_type: &str) -> bool {
    if mime_type.contains(';') {
        return false;
    }
    let mut parts = mime_type.split('/');
    let Some(top_level) = parts.next() else {
        return false;
    };
    let Some(subtype) = parts.next() else {
        return false;
    };
    parts.next().is_none() && mime_token(top_level) && mime_token(subtype)
}

fn mime_token(value: &str) -> bool {
    !value.is_empty()
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric()
                || matches!(
                    byte,
                    b'!' | b'#'
                        | b'$'
                        | b'%'
                        | b'&'
                        | b'\''
                        | b'*'
                        | b'+'
                        | b'-'
                        | b'.'
                        | b'^'
                        | b'_'
                        | b'`'
                        | b'|'
                        | b'~'
                )
        })
}

