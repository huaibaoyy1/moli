use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRWebGLBinding)]
struct XRWebGLBindingSurfaceDeclaration {
    #[webapi(accessor_property, name = "nativeProjectionScaleFactor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    native_projection_scale_factor: (),
    #[webapi(accessor_property, name = "usesDepthValues", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    uses_depth_values: (),
    #[webapi(method, name = "createCubeLayer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    create_cube_layer: (),
    #[webapi(method, name = "createCylinderLayer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    create_cylinder_layer: (),
    #[webapi(method, name = "createEquirectLayer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    create_equirect_layer: (),
    #[webapi(method, name = "createProjectionLayer", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    create_projection_layer: (),
    #[webapi(method, name = "createQuadLayer", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    create_quad_layer: (),
    #[webapi(method, name = "getSubImage", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    get_sub_image: (),
    #[webapi(method, name = "getViewSubImage", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    get_view_sub_image: (),
    #[webapi(method, name = "getCameraImage", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    get_camera_image: (),
    #[webapi(method, name = "getDepthInformation", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    get_depth_information: (),
    #[webapi(method, name = "getReflectionCubeMap", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLBinding"), enumerable)]
    get_reflection_cube_map: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRWebGLDepthInformation)]
struct XRWebGLDepthInformationSurfaceDeclaration {
    #[webapi(accessor_property, name = "texture", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLDepthInformation"), enumerable)]
    texture: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRWebGLLayer)]
struct XRWebGLLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "antialias", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    antialias: (),
    #[webapi(accessor_property, name = "ignoreDepthValues", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    ignore_depth_values: (),
    #[webapi(accessor_property, name = "framebufferWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    framebuffer_width: (),
    #[webapi(accessor_property, name = "framebufferHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    framebuffer_height: (),
    #[webapi(accessor_property, name = "framebuffer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    framebuffer: (),
    #[webapi(method, name = "getViewport", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRWebGLLayer"), enumerable)]
    get_viewport: (),
    #[webapi(static_method, name = "getNativeFramebufferScaleFactor", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "XRWebGLLayer::getNativeFramebufferScaleFactor"), enumerable)]
    get_native_framebuffer_scale_factor: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRWebGLSubImage)]
struct XRWebGLSubImageSurfaceDeclaration {
    #[webapi(accessor_property, name = "colorTexture", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    color_texture: (),
    #[webapi(accessor_property, name = "depthStencilTexture", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    depth_stencil_texture: (),
    #[webapi(accessor_property, name = "motionVectorTexture", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    motion_vector_texture: (),
    #[webapi(accessor_property, name = "imageIndex", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    image_index: (),
    #[webapi(accessor_property, name = "colorTextureWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    color_texture_width: (),
    #[webapi(accessor_property, name = "colorTextureHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    color_texture_height: (),
    #[webapi(accessor_property, name = "depthStencilTextureWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    depth_stencil_texture_width: (),
    #[webapi(accessor_property, name = "depthStencilTextureHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    depth_stencil_texture_height: (),
    #[webapi(accessor_property, name = "motionVectorTextureWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    motion_vector_texture_width: (),
    #[webapi(accessor_property, name = "motionVectorTextureHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRWebGLSubImage"), enumerable)]
    motion_vector_texture_height: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XSLTProcessor)]
struct XSLTProcessorSurfaceDeclaration {
    #[webapi(method, name = "clearParameters", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    clear_parameters: (),
    #[webapi(method, name = "getParameter", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    get_parameter: (),
    #[webapi(method, name = "importStylesheet", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    import_stylesheet: (),
    #[webapi(method, name = "removeParameter", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    remove_parameter: (),
    #[webapi(method, name = "reset", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    reset: (),
    #[webapi(method, name = "setParameter", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    set_parameter: (),
    #[webapi(method, name = "transformToDocument", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    transform_to_document: (),
    #[webapi(method, name = "transformToFragment", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XSLTProcessor"), enumerable)]
    transform_to_fragment: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitSpeechGrammar)]
struct WebkitSpeechGrammarSurfaceDeclaration {
    #[webapi(accessor_property, name = "src", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechGrammar"), enumerable)]
    src: (),
    #[webapi(accessor_property, name = "weight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechGrammar"), enumerable)]
    weight: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitSpeechGrammarList)]
struct WebkitSpeechGrammarListSurfaceDeclaration {
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitSpeechGrammarList"), enumerable)]
    length: (),
    #[webapi(method, name = "addFromString", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "webkitSpeechGrammarList"), enumerable)]
    add_from_string: (),
    #[webapi(method, name = "addFromUri", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "webkitSpeechGrammarList"), enumerable)]
    add_from_uri: (),
    #[webapi(method, name = "item", length = 1, callback = webkit_speech_grammar_list_item, enumerable)]
    item: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

fn webkit_speech_grammar_list_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WebkitSpeechGrammarList::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::null(scope).into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitSpeechRecognition)]
struct WebkitSpeechRecognitionSurfaceDeclaration {
    #[webapi(accessor_property, name = "grammars", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    grammars: (),
    #[webapi(accessor_property, name = "lang", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    lang: (),
    #[webapi(accessor_property, name = "continuous", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    continuous: (),
    #[webapi(accessor_property, name = "interimResults", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    interim_results: (),
    #[webapi(accessor_property, name = "maxAlternatives", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    max_alternatives: (),
    #[webapi(accessor_property, name = "onaudiostart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onaudiostart: (),
    #[webapi(accessor_property, name = "onsoundstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onsoundstart: (),
    #[webapi(accessor_property, name = "onspeechstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onspeechstart: (),
    #[webapi(accessor_property, name = "onspeechend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onspeechend: (),
    #[webapi(accessor_property, name = "onsoundend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onsoundend: (),
    #[webapi(accessor_property, name = "onaudioend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onaudioend: (),
    #[webapi(accessor_property, name = "onresult", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onresult: (),
    #[webapi(accessor_property, name = "onnomatch", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onnomatch: (),
    #[webapi(accessor_property, name = "onerror", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onerror: (),
    #[webapi(accessor_property, name = "onstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onstart: (),
    #[webapi(accessor_property, name = "onend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    onend: (),
    #[webapi(method, name = "abort", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    abort: (),
    #[webapi(method, name = "start", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    start: (),
    #[webapi(method, name = "stop", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    stop: (),
    #[webapi(accessor_property, name = "unspokenPunctuation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    unspoken_punctuation: (),
    #[webapi(accessor_property, name = "quality", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    quality: (),
    #[webapi(accessor_property, name = "processLocally", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    process_locally: (),
    #[webapi(accessor_property, name = "phrases", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition"), enumerable)]
    phrases: (),
    #[webapi(static_method, name = "available", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition::available"), enumerable, returns_promise)]
    available: (),
    #[webapi(static_method, name = "install", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_static_method_callback, data = crate::util::v8str(scope, "webkitSpeechRecognition::install"), enumerable, returns_promise)]
    install: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitSpeechRecognitionError)]
struct WebkitSpeechRecognitionErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "error", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognitionError"), enumerable)]
    error: (),
    #[webapi(accessor_property, name = "message", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognitionError"), enumerable)]
    message: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebkitSpeechRecognitionEvent)]
struct WebkitSpeechRecognitionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "resultIndex", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognitionEvent"), enumerable)]
    result_index: (),
    #[webapi(accessor_property, name = "results", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "webkitSpeechRecognitionEvent"), enumerable)]
    results: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::CSSPositionTryDescriptors)]
struct CSSPositionTryDescriptorsSurfaceDeclaration {
    #[webapi(accessor_property, name = "margin", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin: (),
    #[webapi(accessor_property, name = "marginTop", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_top: (),
    #[webapi(accessor_property, name = "marginRight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_right: (),
    #[webapi(accessor_property, name = "marginBottom", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_bottom: (),
    #[webapi(accessor_property, name = "marginLeft", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_left: (),
    #[webapi(accessor_property, name = "marginBlock", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_block: (),
    #[webapi(accessor_property, name = "marginBlockStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_block_start: (),
    #[webapi(accessor_property, name = "marginBlockEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_block_end: (),
    #[webapi(accessor_property, name = "marginInline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_inline: (),
    #[webapi(accessor_property, name = "marginInlineStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_inline_start: (),
    #[webapi(accessor_property, name = "marginInlineEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    margin_inline_end: (),
    #[webapi(accessor_property, name = "margin-top", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_top: (),
    #[webapi(accessor_property, name = "margin-right", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_right: (),
    #[webapi(accessor_property, name = "margin-bottom", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_bottom: (),
    #[webapi(accessor_property, name = "margin-left", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_left: (),
    #[webapi(accessor_property, name = "margin-block", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_block: (),
    #[webapi(accessor_property, name = "margin-block-start", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_block_start: (),
    #[webapi(accessor_property, name = "margin-block-end", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_block_end: (),
    #[webapi(accessor_property, name = "margin-inline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_inline: (),
    #[webapi(accessor_property, name = "margin-inline-start", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_inline_start: (),
    #[webapi(accessor_property, name = "margin-inline-end", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_margin_inline_end: (),
    #[webapi(accessor_property, name = "inset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset: (),
    #[webapi(accessor_property, name = "insetBlock", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_block: (),
    #[webapi(accessor_property, name = "insetBlockStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_block_start: (),
    #[webapi(accessor_property, name = "insetBlockEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_block_end: (),
    #[webapi(accessor_property, name = "insetInline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_inline: (),
    #[webapi(accessor_property, name = "insetInlineStart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_inline_start: (),
    #[webapi(accessor_property, name = "insetInlineEnd", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inset_inline_end: (),
    #[webapi(accessor_property, name = "top", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    top: (),
    #[webapi(accessor_property, name = "left", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    left: (),
    #[webapi(accessor_property, name = "right", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    right: (),
    #[webapi(accessor_property, name = "bottom", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    bottom: (),
    #[webapi(accessor_property, name = "inset-block", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_block: (),
    #[webapi(accessor_property, name = "inset-block-start", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_block_start: (),
    #[webapi(accessor_property, name = "inset-block-end", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_block_end: (),
    #[webapi(accessor_property, name = "inset-inline", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_inline: (),
    #[webapi(accessor_property, name = "inset-inline-start", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_inline_start: (),
    #[webapi(accessor_property, name = "inset-inline-end", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inset_inline_end: (),
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "minWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    min_width: (),
    #[webapi(accessor_property, name = "maxWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    max_width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    height: (),
    #[webapi(accessor_property, name = "minHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    min_height: (),
    #[webapi(accessor_property, name = "maxHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    max_height: (),
    #[webapi(accessor_property, name = "blockSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    block_size: (),
    #[webapi(accessor_property, name = "minBlockSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    min_block_size: (),
    #[webapi(accessor_property, name = "maxBlockSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    max_block_size: (),
    #[webapi(accessor_property, name = "inlineSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    inline_size: (),
    #[webapi(accessor_property, name = "minInlineSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    min_inline_size: (),
    #[webapi(accessor_property, name = "maxInlineSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    max_inline_size: (),
    #[webapi(accessor_property, name = "min-width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_min_width: (),
    #[webapi(accessor_property, name = "max-width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_max_width: (),
    #[webapi(accessor_property, name = "min-height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_min_height: (),
    #[webapi(accessor_property, name = "max-height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_max_height: (),
    #[webapi(accessor_property, name = "block-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_block_size: (),
    #[webapi(accessor_property, name = "min-block-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_min_block_size: (),
    #[webapi(accessor_property, name = "max-block-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_max_block_size: (),
    #[webapi(accessor_property, name = "inline-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_inline_size: (),
    #[webapi(accessor_property, name = "min-inline-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_min_inline_size: (),
    #[webapi(accessor_property, name = "max-inline-size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_max_inline_size: (),
    #[webapi(accessor_property, name = "placeSelf", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    place_self: (),
    #[webapi(accessor_property, name = "alignSelf", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    align_self: (),
    #[webapi(accessor_property, name = "justifySelf", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    justify_self: (),
    #[webapi(accessor_property, name = "place-self", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_place_self: (),
    #[webapi(accessor_property, name = "align-self", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_align_self: (),
    #[webapi(accessor_property, name = "justify-self", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_justify_self: (),
    #[webapi(accessor_property, name = "positionAnchor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    position_anchor: (),
    #[webapi(accessor_property, name = "position-anchor", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_position_anchor: (),
    #[webapi(accessor_property, name = "positionArea", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    position_area: (),
    #[webapi(accessor_property, name = "position-area", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "CSSPositionTryDescriptors"), enumerable)]
    css_position_area: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "XRWebGLBinding" => {
            XRWebGLBindingSurfaceDeclaration::initialize_template(scope, template);
            XRWebGLBindingSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRWebGLDepthInformation" => {
            XRWebGLDepthInformationSurfaceDeclaration::initialize_template(scope, template);
            XRWebGLDepthInformationSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRWebGLLayer" => {
            XRWebGLLayerSurfaceDeclaration::initialize_template(scope, template);
            XRWebGLLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRWebGLSubImage" => {
            XRWebGLSubImageSurfaceDeclaration::initialize_template(scope, template);
            XRWebGLSubImageSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XSLTProcessor" => {
            XSLTProcessorSurfaceDeclaration::initialize_template(scope, template);
            XSLTProcessorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "webkitSpeechGrammar" => {
            WebkitSpeechGrammarSurfaceDeclaration::initialize_template(scope, template);
            WebkitSpeechGrammarSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "webkitSpeechGrammarList" => {
            WebkitSpeechGrammarListSurfaceDeclaration::initialize_template(scope, template);
            WebkitSpeechGrammarListSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "webkitSpeechRecognition" => {
            WebkitSpeechRecognitionSurfaceDeclaration::initialize_template(scope, template);
            WebkitSpeechRecognitionSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "webkitSpeechRecognitionError" => {
            WebkitSpeechRecognitionErrorSurfaceDeclaration::initialize_template(scope, template);
            WebkitSpeechRecognitionErrorSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "webkitSpeechRecognitionEvent" => {
            WebkitSpeechRecognitionEventSurfaceDeclaration::initialize_template(scope, template);
            WebkitSpeechRecognitionEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "CSSPositionTryDescriptors" => {
            CSSPositionTryDescriptorsSurfaceDeclaration::initialize_template(scope, template);
            CSSPositionTryDescriptorsSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
