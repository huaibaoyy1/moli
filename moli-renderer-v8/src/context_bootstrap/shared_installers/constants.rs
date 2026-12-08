use super::*;
use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

#[derive(Default, WebApiObject)]
#[webapi(plain, enumerable)]
struct NodeFilterConstantsObjectDeclaration {
    #[webapi(constant = "FILTER_ACCEPT", value = 1u32)]
    _filter_accept: (),
    #[webapi(constant = "FILTER_REJECT", value = 2u32)]
    _filter_reject: (),
    #[webapi(constant = "FILTER_SKIP", value = 3u32)]
    _filter_skip: (),
    #[webapi(constant = "SHOW_ALL", value = 0xFFFF_FFFFu32)]
    _show_all: (),
    #[webapi(constant = "SHOW_ELEMENT", value = 0x1u32)]
    _show_element: (),
    #[webapi(constant = "SHOW_ATTRIBUTE", value = 0x2u32)]
    _show_attribute: (),
    #[webapi(constant = "SHOW_TEXT", value = 0x4u32)]
    _show_text: (),
    #[webapi(constant = "SHOW_CDATA_SECTION", value = 0x8u32)]
    _show_cdata_section: (),
    #[webapi(constant = "SHOW_ENTITY_REFERENCE", value = 0x10u32)]
    _show_entity_reference: (),
    #[webapi(constant = "SHOW_ENTITY", value = 0x20u32)]
    _show_entity: (),
    #[webapi(constant = "SHOW_PROCESSING_INSTRUCTION", value = 0x40u32)]
    _show_processing_instruction: (),
    #[webapi(constant = "SHOW_COMMENT", value = 0x80u32)]
    _show_comment: (),
    #[webapi(constant = "SHOW_DOCUMENT", value = 0x100u32)]
    _show_document: (),
    #[webapi(constant = "SHOW_DOCUMENT_TYPE", value = 0x200u32)]
    _show_document_type: (),
    #[webapi(constant = "SHOW_DOCUMENT_FRAGMENT", value = 0x400u32)]
    _show_document_fragment: (),
    #[webapi(constant = "SHOW_NOTATION", value = 0x800u32)]
    _show_notation: (),
}

#[derive(WebApiObject)]
#[webapi(fragment, prototype = "Window")]
struct NodeFilterGlobalDeclaration<'scope> {
    #[webapi(data_property = "NodeFilter")]
    node_filter: v8::Local<'scope, v8::Function>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLTrackElement, enumerable)]
struct HtmlTrackElementConstantsDeclaration {
    #[webapi(constant = "NONE", value = 0u32)]
    _none: (),
    #[webapi(constant = "LOADING", value = 1u32)]
    _loading: (),
    #[webapi(constant = "LOADED", value = 2u32)]
    _loaded: (),
    #[webapi(constant = "ERROR", value = 3u32)]
    _error: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLMediaElement, enumerable)]
struct MediaElementPrototypeConstantsDeclaration {
    #[webapi(constant = "NETWORK_EMPTY", value = 0u32)]
    _network_empty: (),
    #[webapi(constant = "NETWORK_IDLE", value = 1u32)]
    _network_idle: (),
    #[webapi(constant = "NETWORK_LOADING", value = 2u32)]
    _network_loading: (),
    #[webapi(constant = "NETWORK_NO_SOURCE", value = 3u32)]
    _network_no_source: (),
    #[webapi(constant = "HAVE_NOTHING", value = 0u32)]
    _have_nothing: (),
    #[webapi(constant = "HAVE_METADATA", value = 1u32)]
    _have_metadata: (),
    #[webapi(constant = "HAVE_CURRENT_DATA", value = 2u32)]
    _have_current_data: (),
    #[webapi(constant = "HAVE_FUTURE_DATA", value = 3u32)]
    _have_future_data: (),
    #[webapi(constant = "HAVE_ENOUGH_DATA", value = 4u32)]
    _have_enough_data: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::Window, enumerable)]
struct WindowConstantsDeclaration {
    #[webapi(constant = "TEMPORARY", value = 0u32, dont_delete)]
    temporary: (),
    #[webapi(constant = "PERSISTENT", value = 1u32, dont_delete)]
    persistent: (),
}

pub(in crate::context_bootstrap) fn install_constructor_constant_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "Window" => {
            WindowConstantsDeclaration::initialize_template(scope, template);
            WindowConstantsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HTMLTrackElement" => {
            HtmlTrackElementConstantsDeclaration::initialize_template(scope, template);
            HtmlTrackElementConstantsDeclaration::initialize_prototype_template(scope, prototype);
        }
        "HTMLMediaElement" => {
            MediaElementPrototypeConstantsDeclaration::initialize_template(scope, template);
        }
        _ => {}
    }
}

pub(in crate::context_bootstrap) fn install_node_filter_constants<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) {
    let template = v8::FunctionTemplate::builder(illegal_constructor_callback)
        .length(0)
        .build(scope);
    template.remove_prototype();
    let node_filter = template
        .get_function(scope)
        .expect("NodeFilter callback interface object should materialize");
    node_filter.set_name(v8str(scope, "NodeFilter"));
    NodeFilterConstantsObjectDeclaration::default()
        .initialize(scope, node_filter.into())
        .expect("NodeFilter constants declaration should initialize");
    NodeFilterGlobalDeclaration::new(node_filter)
        .initialize(scope, global)
        .expect("NodeFilter global declaration should initialize");
}
