use crate::web_api_interfaces;
use moli_webapi_declare::{WebApiFunctionTemplate, v8};

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebTransport)]
struct WebTransportSurfaceDeclaration {
    #[webapi(accessor_property, name = "incomingUnidirectionalStreams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    incoming_unidirectional_streams: (),
    #[webapi(accessor_property, name = "incomingBidirectionalStreams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    incoming_bidirectional_streams: (),
    #[webapi(accessor_property, name = "datagrams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    datagrams: (),
    #[webapi(accessor_property, name = "ready", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    ready: (),
    #[webapi(accessor_property, name = "closed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    closed: (),
    #[webapi(method, name = "close", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    close: (),
    #[webapi(method, name = "createBidirectionalStream", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    create_bidirectional_stream: (),
    #[webapi(method, name = "createUnidirectionalStream", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    create_unidirectional_stream: (),
    #[webapi(accessor_property, name = "protocol", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransport"), enumerable)]
    protocol: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebTransportBidirectionalStream)]
struct WebTransportBidirectionalStreamSurfaceDeclaration {
    #[webapi(accessor_property, name = "readable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportBidirectionalStream"), enumerable)]
    readable: (),
    #[webapi(accessor_property, name = "writable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportBidirectionalStream"), enumerable)]
    writable: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebTransportDatagramDuplexStream)]
struct WebTransportDatagramDuplexStreamSurfaceDeclaration {
    #[webapi(accessor_property, name = "readable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    readable: (),
    #[webapi(accessor_property, name = "writable", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    writable: (),
    #[webapi(accessor_property, name = "maxDatagramSize", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    max_datagram_size: (),
    #[webapi(accessor_property, name = "incomingMaxAge", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    incoming_max_age: (),
    #[webapi(accessor_property, name = "outgoingMaxAge", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    outgoing_max_age: (),
    #[webapi(accessor_property, name = "incomingMaxBufferedDatagrams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    incoming_max_buffered_datagrams: (),
    #[webapi(accessor_property, name = "outgoingMaxBufferedDatagrams", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    outgoing_max_buffered_datagrams: (),
    #[webapi(accessor_property, name = "incomingHighWaterMark", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    incoming_high_water_mark: (),
    #[webapi(accessor_property, name = "outgoingHighWaterMark", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebTransportDatagramDuplexStream"), enumerable)]
    outgoing_high_water_mark: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebTransportError)]
struct WebTransportErrorSurfaceDeclaration {
    #[webapi(accessor_property, name = "streamErrorCode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportError"), enumerable)]
    stream_error_code: (),
    #[webapi(accessor_property, name = "source", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebTransportError"), enumerable)]
    source: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WindowControlsOverlay)]
struct WindowControlsOverlaySurfaceDeclaration {
    #[webapi(accessor_property, name = "visible", getter = window_controls_visible_getter, enumerable)]
    visible: (),
    #[webapi(accessor_property, name = "ongeometrychange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WindowControlsOverlay::ongeometrychange"), enumerable)]
    ongeometrychange: (),
    #[webapi(method, name = "getTitlebarAreaRect", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WindowControlsOverlay"), enumerable)]
    get_titlebar_area_rect: (),
}

fn window_controls_visible_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !web_api_interfaces::WindowControlsOverlay::is_instance(scope, args.this()) {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8::Boolean::new(scope, false).into());
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WindowControlsOverlayGeometryChangeEvent)]
struct WindowControlsOverlayGeometryChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "titlebarAreaRect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WindowControlsOverlayGeometryChangeEvent"), enumerable)]
    titlebar_area_rect: (),
    #[webapi(accessor_property, name = "visible", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WindowControlsOverlayGeometryChangeEvent"), enumerable)]
    visible: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRAnchor)]
struct XRAnchorSurfaceDeclaration {
    #[webapi(accessor_property, name = "anchorSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRAnchor"), enumerable)]
    anchor_space: (),
    #[webapi(method, name = "delete", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchor"), enumerable)]
    delete: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRAnchorSet)]
struct XRAnchorSetSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    for_each: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"), enumerable)]
    values: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRAnchorSet"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRBoundedReferenceSpace)]
struct XRBoundedReferenceSpaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "boundsGeometry", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRBoundedReferenceSpace"), enumerable)]
    bounds_geometry: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRCPUDepthInformation)]
struct XRCPUDepthInformationSurfaceDeclaration {
    #[webapi(accessor_property, name = "data", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCPUDepthInformation"), enumerable)]
    data: (),
    #[webapi(method, name = "getDepthInMeters", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRCPUDepthInformation"), enumerable)]
    get_depth_in_meters: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRCamera)]
struct XRCameraSurfaceDeclaration {
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCamera"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCamera"), enumerable)]
    height: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRCompositionLayer)]
struct XRCompositionLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "layout", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    layout: (),
    #[webapi(accessor_property, name = "blendTextureSourceAlpha", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    blend_texture_source_alpha: (),
    #[webapi(accessor_property, name = "forceMonoPresentation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    force_mono_presentation: (),
    #[webapi(accessor_property, name = "opacity", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    opacity: (),
    #[webapi(accessor_property, name = "mipLevels", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    mip_levels: (),
    #[webapi(accessor_property, name = "needsRedraw", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    needs_redraw: (),
    #[webapi(method, name = "destroy", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRCompositionLayer"), enumerable)]
    destroy: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRCubeLayer)]
struct XRCubeLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "space", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCubeLayer"), enumerable)]
    space: (),
    #[webapi(accessor_property, name = "orientation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCubeLayer"), enumerable)]
    orientation: (),
    #[webapi(accessor_property, name = "onredraw", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCubeLayer"), enumerable)]
    onredraw: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRCylinderLayer)]
struct XRCylinderLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "space", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    space: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    transform: (),
    #[webapi(accessor_property, name = "radius", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    radius: (),
    #[webapi(accessor_property, name = "centralAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    central_angle: (),
    #[webapi(accessor_property, name = "aspectRatio", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    aspect_ratio: (),
    #[webapi(accessor_property, name = "onredraw", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRCylinderLayer"), enumerable)]
    onredraw: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRDOMOverlayState)]
struct XRDOMOverlayStateSurfaceDeclaration {
    #[webapi(accessor_property, name = "type", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDOMOverlayState"), enumerable)]
    type_: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRDepthInformation)]
struct XRDepthInformationSurfaceDeclaration {
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    height: (),
    #[webapi(accessor_property, name = "normDepthBufferFromNormView", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    norm_depth_buffer_from_norm_view: (),
    #[webapi(accessor_property, name = "rawValueToMeters", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    raw_value_to_meters: (),
    #[webapi(accessor_property, name = "projectionMatrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    projection_matrix: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRDepthInformation"), enumerable)]
    transform: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XREquirectLayer)]
struct XREquirectLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "space", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    space: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    transform: (),
    #[webapi(accessor_property, name = "radius", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    radius: (),
    #[webapi(accessor_property, name = "centralHorizontalAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    central_horizontal_angle: (),
    #[webapi(accessor_property, name = "upperVerticalAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    upper_vertical_angle: (),
    #[webapi(accessor_property, name = "lowerVerticalAngle", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    lower_vertical_angle: (),
    #[webapi(accessor_property, name = "onredraw", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XREquirectLayer"), enumerable)]
    onredraw: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRFrame)]
struct XRFrameSurfaceDeclaration {
    #[webapi(accessor_property, name = "session", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    session: (),
    #[webapi(method, name = "getPose", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_pose: (),
    #[webapi(method, name = "getViewerPose", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_viewer_pose: (),
    #[webapi(accessor_property, name = "trackedAnchors", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    tracked_anchors: (),
    #[webapi(method, name = "createAnchor", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    create_anchor: (),
    #[webapi(method, name = "fillJointRadii", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    fill_joint_radii: (),
    #[webapi(method, name = "fillPoses", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    fill_poses: (),
    #[webapi(method, name = "getDepthInformation", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_depth_information: (),
    #[webapi(method, name = "getHitTestResults", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_hit_test_results: (),
    #[webapi(method, name = "getHitTestResultsForTransientInput", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_hit_test_results_for_transient_input: (),
    #[webapi(method, name = "getJointPose", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_joint_pose: (),
    #[webapi(method, name = "getLightEstimate", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    get_light_estimate: (),
    #[webapi(accessor_property, name = "detectedPlanes", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRFrame"), enumerable)]
    detected_planes: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRHand)]
struct XRHandSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    size: (),
    #[webapi(method, name = "get", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    get: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    for_each: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"), enumerable)]
    values: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHand"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRHitTestResult)]
struct XRHitTestResultSurfaceDeclaration {
    #[webapi(method, name = "getPose", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHitTestResult"), enumerable)]
    get_pose: (),
    #[webapi(method, name = "createAnchor", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHitTestResult"), enumerable)]
    create_anchor: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRHitTestSource)]
struct XRHitTestSourceSurfaceDeclaration {
    #[webapi(method, name = "cancel", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRHitTestSource"), enumerable)]
    cancel: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRInputSource)]
struct XRInputSourceSurfaceDeclaration {
    #[webapi(accessor_property, name = "handedness", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    handedness: (),
    #[webapi(accessor_property, name = "targetRayMode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    target_ray_mode: (),
    #[webapi(accessor_property, name = "targetRaySpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    target_ray_space: (),
    #[webapi(accessor_property, name = "gripSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    grip_space: (),
    #[webapi(accessor_property, name = "gamepad", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    gamepad: (),
    #[webapi(accessor_property, name = "hand", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    hand: (),
    #[webapi(accessor_property, name = "profiles", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSource"), enumerable)]
    profiles: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRInputSourceArray)]
struct XRInputSourceArraySurfaceDeclaration {
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRInputSourceArray"), enumerable)]
    entries: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRInputSourceArray"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRInputSourceArray"), enumerable)]
    values: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRInputSourceArray"), enumerable)]
    for_each: (),
    #[webapi(accessor_property, name = "length", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourceArray"), enumerable)]
    length: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRInputSourceArray"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRInputSourceEvent)]
struct XRInputSourceEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "frame", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourceEvent"), enumerable)]
    frame: (),
    #[webapi(accessor_property, name = "inputSource", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourceEvent"), enumerable)]
    input_source: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRInputSourcesChangeEvent)]
struct XRInputSourcesChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "session", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourcesChangeEvent"), enumerable)]
    session: (),
    #[webapi(accessor_property, name = "added", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourcesChangeEvent"), enumerable)]
    added: (),
    #[webapi(accessor_property, name = "removed", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRInputSourcesChangeEvent"), enumerable)]
    removed: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRJointPose)]
struct XRJointPoseSurfaceDeclaration {
    #[webapi(accessor_property, name = "radius", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRJointPose"), enumerable)]
    radius: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRJointSpace)]
struct XRJointSpaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "jointName", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRJointSpace"), enumerable)]
    joint_name: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRLayerEvent)]
struct XRLayerEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "layer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRLayerEvent"), enumerable)]
    layer: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRLightEstimate)]
struct XRLightEstimateSurfaceDeclaration {
    #[webapi(accessor_property, name = "sphericalHarmonicsCoefficients", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRLightEstimate"), enumerable)]
    spherical_harmonics_coefficients: (),
    #[webapi(accessor_property, name = "primaryLightDirection", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRLightEstimate"), enumerable)]
    primary_light_direction: (),
    #[webapi(accessor_property, name = "primaryLightIntensity", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRLightEstimate"), enumerable)]
    primary_light_intensity: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRLightProbe)]
struct XRLightProbeSurfaceDeclaration {
    #[webapi(accessor_property, name = "probeSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRLightProbe"), enumerable)]
    probe_space: (),
    #[webapi(accessor_property, name = "onreflectionchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRLightProbe"), enumerable)]
    onreflectionchange: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRPlane)]
struct XRPlaneSurfaceDeclaration {
    #[webapi(accessor_property, name = "planeSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlane"), enumerable)]
    plane_space: (),
    #[webapi(accessor_property, name = "polygon", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlane"), enumerable)]
    polygon: (),
    #[webapi(accessor_property, name = "orientation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlane"), enumerable)]
    orientation: (),
    #[webapi(accessor_property, name = "lastChangedTime", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlane"), enumerable)]
    last_changed_time: (),
    #[webapi(accessor_property, name = "semanticLabel", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlane"), enumerable)]
    semantic_label: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRPlaneSet)]
struct XRPlaneSetSurfaceDeclaration {
    #[webapi(accessor_property, name = "size", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    size: (),
    #[webapi(method, name = "entries", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    entries: (),
    #[webapi(method, name = "forEach", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    for_each: (),
    #[webapi(method, name = "has", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    has: (),
    #[webapi(method, name = "keys", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    keys: (),
    #[webapi(method, name = "values", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"), enumerable)]
    values: (),
    #[webapi(method, symbol = "iterator", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRPlaneSet"))]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRPose)]
struct XRPoseSurfaceDeclaration {
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPose"), enumerable)]
    transform: (),
    #[webapi(accessor_property, name = "emulatedPosition", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRPose"), enumerable)]
    emulated_position: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRProjectionLayer)]
struct XRProjectionLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "textureWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    texture_width: (),
    #[webapi(accessor_property, name = "textureHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    texture_height: (),
    #[webapi(accessor_property, name = "textureArrayLength", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    texture_array_length: (),
    #[webapi(accessor_property, name = "ignoreDepthValues", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    ignore_depth_values: (),
    #[webapi(accessor_property, name = "fixedFoveation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    fixed_foveation: (),
    #[webapi(accessor_property, name = "deltaPose", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRProjectionLayer"), enumerable)]
    delta_pose: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRQuadLayer)]
struct XRQuadLayerSurfaceDeclaration {
    #[webapi(accessor_property, name = "space", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRQuadLayer"), enumerable)]
    space: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRQuadLayer"), enumerable)]
    transform: (),
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRQuadLayer"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRQuadLayer"), enumerable)]
    height: (),
    #[webapi(accessor_property, name = "onredraw", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRQuadLayer"), enumerable)]
    onredraw: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRRay)]
struct XRRaySurfaceDeclaration {
    #[webapi(accessor_property, name = "origin", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRay"), enumerable)]
    origin: (),
    #[webapi(accessor_property, name = "direction", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRay"), enumerable)]
    direction: (),
    #[webapi(accessor_property, name = "matrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRay"), enumerable)]
    matrix: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRReferenceSpace)]
struct XRReferenceSpaceSurfaceDeclaration {
    #[webapi(accessor_property, name = "onreset", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRReferenceSpace"), enumerable)]
    onreset: (),
    #[webapi(method, name = "getOffsetReferenceSpace", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRReferenceSpace"), enumerable)]
    get_offset_reference_space: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRReferenceSpaceEvent)]
struct XRReferenceSpaceEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "referenceSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRReferenceSpaceEvent"), enumerable)]
    reference_space: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRReferenceSpaceEvent"), enumerable)]
    transform: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRRenderState)]
struct XRRenderStateSurfaceDeclaration {
    #[webapi(accessor_property, name = "depthNear", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRenderState"), enumerable)]
    depth_near: (),
    #[webapi(accessor_property, name = "depthFar", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRenderState"), enumerable)]
    depth_far: (),
    #[webapi(accessor_property, name = "inlineVerticalFieldOfView", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRenderState"), enumerable)]
    inline_vertical_field_of_view: (),
    #[webapi(accessor_property, name = "baseLayer", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRenderState"), enumerable)]
    base_layer: (),
    #[webapi(accessor_property, name = "layers", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRenderState"), enumerable)]
    layers: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRRigidTransform)]
struct XRRigidTransformSurfaceDeclaration {
    #[webapi(accessor_property, name = "position", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRigidTransform"), enumerable)]
    position: (),
    #[webapi(accessor_property, name = "orientation", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRigidTransform"), enumerable)]
    orientation: (),
    #[webapi(accessor_property, name = "matrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRigidTransform"), enumerable)]
    matrix: (),
    #[webapi(accessor_property, name = "inverse", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRRigidTransform"), enumerable)]
    inverse: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRSession)]
struct XRSessionSurfaceDeclaration {
    #[webapi(accessor_property, name = "environmentBlendMode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    environment_blend_mode: (),
    #[webapi(accessor_property, name = "interactionMode", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    interaction_mode: (),
    #[webapi(accessor_property, name = "visibilityState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    visibility_state: (),
    #[webapi(accessor_property, name = "renderState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    render_state: (),
    #[webapi(accessor_property, name = "inputSources", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    input_sources: (),
    #[webapi(accessor_property, name = "domOverlayState", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    dom_overlay_state: (),
    #[webapi(accessor_property, name = "preferredReflectionFormat", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    preferred_reflection_format: (),
    #[webapi(accessor_property, name = "onend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onend: (),
    #[webapi(accessor_property, name = "onselect", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onselect: (),
    #[webapi(accessor_property, name = "oninputsourceschange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    oninputsourceschange: (),
    #[webapi(accessor_property, name = "onselectstart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onselectstart: (),
    #[webapi(accessor_property, name = "onselectend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onselectend: (),
    #[webapi(accessor_property, name = "onvisibilitychange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onvisibilitychange: (),
    #[webapi(accessor_property, name = "onsqueeze", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onsqueeze: (),
    #[webapi(accessor_property, name = "onsqueezestart", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onsqueezestart: (),
    #[webapi(accessor_property, name = "onsqueezeend", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onsqueezeend: (),
    #[webapi(accessor_property, name = "depthUsage", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    depth_usage: (),
    #[webapi(accessor_property, name = "depthDataFormat", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    depth_data_format: (),
    #[webapi(accessor_property, name = "depthType", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    depth_type: (),
    #[webapi(accessor_property, name = "depthActive", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    depth_active: (),
    #[webapi(method, name = "cancelAnimationFrame", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    cancel_animation_frame: (),
    #[webapi(method, name = "end", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    end: (),
    #[webapi(method, name = "pauseDepthSensing", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    pause_depth_sensing: (),
    #[webapi(method, name = "requestAnimationFrame", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    request_animation_frame: (),
    #[webapi(method, name = "requestHitTestSource", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    request_hit_test_source: (),
    #[webapi(method, name = "requestHitTestSourceForTransientInput", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    request_hit_test_source_for_transient_input: (),
    #[webapi(method, name = "requestLightProbe", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    request_light_probe: (),
    #[webapi(method, name = "requestReferenceSpace", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    request_reference_space: (),
    #[webapi(method, name = "resumeDepthSensing", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    resume_depth_sensing: (),
    #[webapi(method, name = "updateRenderState", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    update_render_state: (),
    #[webapi(accessor_property, name = "enabledFeatures", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    enabled_features: (),
    #[webapi(accessor_property, name = "maxRenderLayers", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    max_render_layers: (),
    #[webapi(accessor_property, name = "onvisibilitymaskchange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    onvisibilitymaskchange: (),
    #[webapi(method, name = "initiateRoomCapture", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSession"), enumerable)]
    initiate_room_capture: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRSessionEvent)]
struct XRSessionEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "session", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSessionEvent"), enumerable)]
    session: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRSubImage)]
struct XRSubImageSurfaceDeclaration {
    #[webapi(accessor_property, name = "viewport", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRSubImage"), enumerable)]
    viewport: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRSystem)]
struct XRSystemSurfaceDeclaration {
    #[webapi(accessor_property, name = "ondevicechange", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "XRSystem"), enumerable)]
    ondevicechange: (),
    #[webapi(method, name = "isSessionSupported", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSystem"), enumerable)]
    is_session_supported: (),
    #[webapi(method, name = "requestSession", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRSystem"), enumerable)]
    request_session: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRTransientInputHitTestResult)]
struct XRTransientInputHitTestResultSurfaceDeclaration {
    #[webapi(accessor_property, name = "inputSource", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRTransientInputHitTestResult"), enumerable)]
    input_source: (),
    #[webapi(accessor_property, name = "results", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRTransientInputHitTestResult"), enumerable)]
    results: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRTransientInputHitTestSource)]
struct XRTransientInputHitTestSourceSurfaceDeclaration {
    #[webapi(method, name = "cancel", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRTransientInputHitTestSource"), enumerable)]
    cancel: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRView)]
struct XRViewSurfaceDeclaration {
    #[webapi(accessor_property, name = "eye", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    eye: (),
    #[webapi(accessor_property, name = "recommendedViewportScale", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    recommended_viewport_scale: (),
    #[webapi(accessor_property, name = "isFirstPersonObserver", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    is_first_person_observer: (),
    #[webapi(accessor_property, name = "camera", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    camera: (),
    #[webapi(method, name = "requestViewportScale", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    request_viewport_scale: (),
    #[webapi(accessor_property, name = "index", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    index: (),
    #[webapi(accessor_property, name = "projectionMatrix", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    projection_matrix: (),
    #[webapi(accessor_property, name = "transform", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRView"), enumerable)]
    transform: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRViewerPose)]
struct XRViewerPoseSurfaceDeclaration {
    #[webapi(accessor_property, name = "views", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRViewerPose"), enumerable)]
    views: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRViewport)]
struct XRViewportSurfaceDeclaration {
    #[webapi(accessor_property, name = "x", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRViewport"), enumerable)]
    x: (),
    #[webapi(accessor_property, name = "y", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRViewport"), enumerable)]
    y: (),
    #[webapi(accessor_property, name = "width", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRViewport"), enumerable)]
    width: (),
    #[webapi(accessor_property, name = "height", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRViewport"), enumerable)]
    height: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::XRVisibilityMaskChangeEvent)]
struct XRVisibilityMaskChangeEventSurfaceDeclaration {
    #[webapi(accessor_property, name = "session", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRVisibilityMaskChangeEvent"), enumerable)]
    session: (),
    #[webapi(accessor_property, name = "eye", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRVisibilityMaskChangeEvent"), enumerable)]
    eye: (),
    #[webapi(accessor_property, name = "index", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRVisibilityMaskChangeEvent"), enumerable)]
    index: (),
    #[webapi(accessor_property, name = "vertices", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRVisibilityMaskChangeEvent"), enumerable)]
    vertices: (),
    #[webapi(accessor_property, name = "indices", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "XRVisibilityMaskChangeEvent"), enumerable)]
    indices: (),
}

/// 参数为作用域、模板和接口名；按固定源码序列安装纯占位成员，无返回值或 Rust 错误；只在模板创建时调用，不排序 Realm 对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "WebTransport" => {
            WebTransportSurfaceDeclaration::initialize_template(scope, template);
            WebTransportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WebTransportBidirectionalStream" => {
            WebTransportBidirectionalStreamSurfaceDeclaration::initialize_template(scope, template);
            WebTransportBidirectionalStreamSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "WebTransportDatagramDuplexStream" => {
            WebTransportDatagramDuplexStreamSurfaceDeclaration::initialize_template(
                scope, template,
            );
            WebTransportDatagramDuplexStreamSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "WebTransportError" => {
            WebTransportErrorSurfaceDeclaration::initialize_template(scope, template);
            WebTransportErrorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "WindowControlsOverlay" => {
            WindowControlsOverlaySurfaceDeclaration::initialize_template(scope, template);
            WindowControlsOverlaySurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "WindowControlsOverlayGeometryChangeEvent" => {
            WindowControlsOverlayGeometryChangeEventSurfaceDeclaration::initialize_template(
                scope, template,
            );
            WindowControlsOverlayGeometryChangeEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRAnchor" => {
            XRAnchorSurfaceDeclaration::initialize_template(scope, template);
            XRAnchorSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRAnchorSet" => {
            XRAnchorSetSurfaceDeclaration::initialize_template(scope, template);
            XRAnchorSetSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRBoundedReferenceSpace" => {
            XRBoundedReferenceSpaceSurfaceDeclaration::initialize_template(scope, template);
            XRBoundedReferenceSpaceSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRCPUDepthInformation" => {
            XRCPUDepthInformationSurfaceDeclaration::initialize_template(scope, template);
            XRCPUDepthInformationSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRCamera" => {
            XRCameraSurfaceDeclaration::initialize_template(scope, template);
            XRCameraSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRCompositionLayer" => {
            XRCompositionLayerSurfaceDeclaration::initialize_template(scope, template);
            XRCompositionLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRCubeLayer" => {
            XRCubeLayerSurfaceDeclaration::initialize_template(scope, template);
            XRCubeLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRCylinderLayer" => {
            XRCylinderLayerSurfaceDeclaration::initialize_template(scope, template);
            XRCylinderLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRDOMOverlayState" => {
            XRDOMOverlayStateSurfaceDeclaration::initialize_template(scope, template);
            XRDOMOverlayStateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRDepthInformation" => {
            XRDepthInformationSurfaceDeclaration::initialize_template(scope, template);
            XRDepthInformationSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XREquirectLayer" => {
            XREquirectLayerSurfaceDeclaration::initialize_template(scope, template);
            XREquirectLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRFrame" => {
            XRFrameSurfaceDeclaration::initialize_template(scope, template);
            XRFrameSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRHand" => {
            XRHandSurfaceDeclaration::initialize_template(scope, template);
            XRHandSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRHitTestResult" => {
            XRHitTestResultSurfaceDeclaration::initialize_template(scope, template);
            XRHitTestResultSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRHitTestSource" => {
            XRHitTestSourceSurfaceDeclaration::initialize_template(scope, template);
            XRHitTestSourceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRInputSource" => {
            XRInputSourceSurfaceDeclaration::initialize_template(scope, template);
            XRInputSourceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRInputSourceArray" => {
            XRInputSourceArraySurfaceDeclaration::initialize_template(scope, template);
            XRInputSourceArraySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRInputSourceEvent" => {
            XRInputSourceEventSurfaceDeclaration::initialize_template(scope, template);
            XRInputSourceEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRInputSourcesChangeEvent" => {
            XRInputSourcesChangeEventSurfaceDeclaration::initialize_template(scope, template);
            XRInputSourcesChangeEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRJointPose" => {
            XRJointPoseSurfaceDeclaration::initialize_template(scope, template);
            XRJointPoseSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRJointSpace" => {
            XRJointSpaceSurfaceDeclaration::initialize_template(scope, template);
            XRJointSpaceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRLayerEvent" => {
            XRLayerEventSurfaceDeclaration::initialize_template(scope, template);
            XRLayerEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRLightEstimate" => {
            XRLightEstimateSurfaceDeclaration::initialize_template(scope, template);
            XRLightEstimateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRLightProbe" => {
            XRLightProbeSurfaceDeclaration::initialize_template(scope, template);
            XRLightProbeSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRPlane" => {
            XRPlaneSurfaceDeclaration::initialize_template(scope, template);
            XRPlaneSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRPlaneSet" => {
            XRPlaneSetSurfaceDeclaration::initialize_template(scope, template);
            XRPlaneSetSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRPose" => {
            XRPoseSurfaceDeclaration::initialize_template(scope, template);
            XRPoseSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRProjectionLayer" => {
            XRProjectionLayerSurfaceDeclaration::initialize_template(scope, template);
            XRProjectionLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRQuadLayer" => {
            XRQuadLayerSurfaceDeclaration::initialize_template(scope, template);
            XRQuadLayerSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRRay" => {
            XRRaySurfaceDeclaration::initialize_template(scope, template);
            XRRaySurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRReferenceSpace" => {
            XRReferenceSpaceSurfaceDeclaration::initialize_template(scope, template);
            XRReferenceSpaceSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRReferenceSpaceEvent" => {
            XRReferenceSpaceEventSurfaceDeclaration::initialize_template(scope, template);
            XRReferenceSpaceEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRRenderState" => {
            XRRenderStateSurfaceDeclaration::initialize_template(scope, template);
            XRRenderStateSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRRigidTransform" => {
            XRRigidTransformSurfaceDeclaration::initialize_template(scope, template);
            XRRigidTransformSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRSession" => {
            XRSessionSurfaceDeclaration::initialize_template(scope, template);
            XRSessionSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRSessionEvent" => {
            XRSessionEventSurfaceDeclaration::initialize_template(scope, template);
            XRSessionEventSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRSubImage" => {
            XRSubImageSurfaceDeclaration::initialize_template(scope, template);
            XRSubImageSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRSystem" => {
            XRSystemSurfaceDeclaration::initialize_template(scope, template);
            XRSystemSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRTransientInputHitTestResult" => {
            XRTransientInputHitTestResultSurfaceDeclaration::initialize_template(scope, template);
            XRTransientInputHitTestResultSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRTransientInputHitTestSource" => {
            XRTransientInputHitTestSourceSurfaceDeclaration::initialize_template(scope, template);
            XRTransientInputHitTestSourceSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "XRView" => {
            XRViewSurfaceDeclaration::initialize_template(scope, template);
            XRViewSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRViewerPose" => {
            XRViewerPoseSurfaceDeclaration::initialize_template(scope, template);
            XRViewerPoseSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRViewport" => {
            XRViewportSurfaceDeclaration::initialize_template(scope, template);
            XRViewportSurfaceDeclaration::initialize_prototype_template(scope, prototype);
        }
        "XRVisibilityMaskChangeEvent" => {
            XRVisibilityMaskChangeEventSurfaceDeclaration::initialize_template(scope, template);
            XRVisibilityMaskChangeEventSurfaceDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}
