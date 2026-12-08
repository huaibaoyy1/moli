use crate::web_api_interfaces;
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    sync::{
        LazyLock,
        atomic::{AtomicU64, Ordering},
    },
};

use super::{
    css_style::{
        CssStyleDeclarationItemArgs, CssStyleDeclarationPropertyArgs,
        CssStyleDeclarationSetPropertyArgs, CssStyleEntry as StyleEntry,
        camel_case_style_property_name, canonical_style_property_identifier,
        canonical_style_property_name, mask_compat_property_name, mask_compat_value_is_supported,
        parse_css_declaration_list, serialize_css_style_entries,
        serialize_css_style_entries_with_pdb_block, stylo_declaration_block_property_names,
        stylo_mask_property_name, top_level_comma_separated_component_values,
        webkit_transform_origin_compat_property_name,
        webkit_transform_origin_compat_value_is_supported,
    },
    util::{
        call_script_visible_function, get_private_value, serialize_v8_array, set_private_value,
        throw_type_error, v8_string,
    },
    webidl,
};
use crate::native_bridge::element::{
    cssom_text_decoration_line_value_is_compat, serialize_animation_range_shorthand,
    serialize_animation_shorthand_from_longhands, serialize_transition_shorthand_from_longhands,
};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const STYLE_NAMES_SLOT: &str = "__moliStyleNames";
const STYLE_INDEXED_LENGTH_SLOT: &str = "__moliStyleIndexedLength";
const STYLE_INTERFACE_SLOT: &str = "__moliStyleInterface";
const STYLE_CHANGE_CALLBACK_SLOT: &str = "__moliStyleChangeCallback";
const STYLE_STYLO_DECLARATION_BLOCK_SLOT: &str = "__moliStyleStyloDeclarationBlock";
const STYLE_STYLO_DECLARATION_BLOCK_ID_SLOT: &str = "__moliStyleStyloDeclarationBlockId";
const STYLE_PRIORITY_PREFIX: &str = "__moliStylePriority:";
const STYLE_VALUE_PREFIX: &str = "__moliStyleValue:";
const OVERSCROLL_BEHAVIOR_LONGHANDS: [&str; 2] = ["overscroll-behavior-x", "overscroll-behavior-y"];

thread_local! {
    static STYLO_DECLARATION_BLOCKS: RefCell<HashMap<u64, moli_css_parse::CssDeclarationBlock>> =
        RefCell::new(HashMap::new());
}

#[cfg(test)]
thread_local! {
    static RAW_STYLE_ENTRIES_SNAPSHOT_COUNT: std::cell::Cell<usize> = const {
        std::cell::Cell::new(0)
    };
}

#[cfg(test)]
pub(crate) fn reset_raw_style_entries_snapshot_count_for_test() {
    RAW_STYLE_ENTRIES_SNAPSHOT_COUNT.with(|count| count.set(0));
}

#[cfg(test)]
pub(crate) fn raw_style_entries_snapshot_count_for_test() -> usize {
    RAW_STYLE_ENTRIES_SNAPSHOT_COUNT.with(std::cell::Cell::get)
}

#[cfg(test)]
fn note_raw_style_entries_snapshot() {
    RAW_STYLE_ENTRIES_SNAPSHOT_COUNT.with(|count| count.set(count.get() + 1));
}

#[cfg(not(test))]
fn note_raw_style_entries_snapshot() {}

static NEXT_STYLO_DECLARATION_BLOCK_ID: AtomicU64 = AtomicU64::new(1);

fn next_stylo_declaration_block_id() -> u64 {
    let id = NEXT_STYLO_DECLARATION_BLOCK_ID
        .fetch_add(1, Ordering::Relaxed)
        .max(1);
    if id == u64::MAX {
        NEXT_STYLO_DECLARATION_BLOCK_ID.store(1, Ordering::Relaxed);
    }
    id
}

fn remove_stylo_declaration_block(id: u64) {
    STYLO_DECLARATION_BLOCKS.with(|blocks| {
        blocks.borrow_mut().remove(&id);
    });
}

pub(crate) fn create_lightweight_css_style_stylo_declaration_block(
    block: &moli_css_parse::CssDeclarationBlock,
) -> u64 {
    let id = next_stylo_declaration_block_id();
    STYLO_DECLARATION_BLOCKS.with(|blocks| {
        blocks.borrow_mut().insert(id, block.clone());
    });
    id
}

pub(crate) fn store_lightweight_css_style_stylo_declaration_block(
    id: u64,
    block: &moli_css_parse::CssDeclarationBlock,
) {
    STYLO_DECLARATION_BLOCKS.with(|blocks| {
        blocks.borrow_mut().insert(id, block.clone());
    });
}

pub(crate) fn lightweight_css_style_stylo_declaration_block_css_text(id: u64) -> Option<String> {
    crate::style_engine::ensure_stylo_browser_compat_prefs();
    STYLO_DECLARATION_BLOCKS.with(|blocks| blocks.borrow().get(&id).map(|block| block.css_text()))
}

pub(crate) fn remove_lightweight_css_style_stylo_declaration_block(id: u64) {
    remove_stylo_declaration_block(id);
}

pub(crate) fn set_lightweight_css_style_stylo_declaration_block_id<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    style: v8::Local<'s, v8::Object>,
    id: u64,
) -> bool {
    if !is_lightweight_style_object(scope, style)
        || !lightweight_style_interface_uses_standard_declarations(scope, style)
    {
        return false;
    }
    if let Some(previous) = stylo_declaration_block_id(scope, style)
        && previous != id
    {
        remove_stylo_declaration_block(previous);
    }
    let value = v8::Boolean::new(scope, true);
    set_style_private_value(
        scope,
        style,
        STYLE_STYLO_DECLARATION_BLOCK_SLOT,
        value.into(),
    );
    set_stylo_declaration_block_id(scope, style, id);
    true
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::CSSStyleDeclaration
)]
struct LightweightCssStylePropertiesDeclaration<'scope> {
    #[webapi(slot = STYLE_INTERFACE_SLOT)]
    interface: &'static str,
    #[webapi(slot = STYLE_NAMES_SLOT)]
    names: v8::Local<'scope, v8::Array>,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::CSSFontFaceDescriptors,
    own_to_string_tag = "CSSFontFaceDescriptors"
)]
struct LightweightCssFontFaceDescriptorsDeclaration<'scope> {
    #[webapi(slot = STYLE_INTERFACE_SLOT)]
    interface: &'static str,
    #[webapi(slot = STYLE_NAMES_SLOT)]
    names: v8::Local<'scope, v8::Array>,
}

#[derive(WebApiObject)]
#[webapi(
    interface = web_api_interfaces::CSSPageDescriptors,
    own_to_string_tag = "CSSPageDescriptors"
)]
struct LightweightCssPageDescriptorsDeclaration<'scope> {
    #[webapi(slot = STYLE_INTERFACE_SLOT)]
    interface: &'static str,
    #[webapi(slot = STYLE_NAMES_SLOT)]
    names: v8::Local<'scope, v8::Array>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSStyleProperties)]
struct LightweightCssStylePrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = style_length_getter_callback,
        enumerable
    )]
    length: (),
    #[webapi(
        accessor_property = "cssText",
        getter = style_css_text_getter_callback,
        setter = style_css_text_setter_callback,
        enumerable
    )]
    css_text: (),
    #[webapi(method = "setProperty", length = 2, callback = style_set_property_callback)]
    set_property: (),
    #[webapi(
        method = "getPropertyValue",
        length = 1,
        callback = style_get_property_value_callback
    )]
    get_property_value: (),
    #[webapi(
        method = "removeProperty",
        length = 1,
        callback = style_remove_property_callback
    )]
    remove_property: (),
    #[webapi(
        method = "getPropertyPriority",
        length = 1,
        callback = style_get_property_priority_callback
    )]
    get_property_priority: (),
    #[webapi(method, length = 1, callback = style_item_callback)]
    item: (),
}

