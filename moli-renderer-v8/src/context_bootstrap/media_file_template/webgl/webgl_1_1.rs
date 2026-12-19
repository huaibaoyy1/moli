// 固定安装顺序来自既有已验收表；这里只声明成员，不在 Realm 中重排。
use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebGLRenderingContext, enumerable)]
pub(super) struct WebGl1Part1 {
    #[webapi(method = "clearDepth", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_400: (),
    #[webapi(method = "clearStencil", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_401: (),
    #[webapi(method = "colorMask", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_402: (),
    #[webapi(method = "disableVertexAttribArray", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_403: (),
    #[webapi(method = "drawArrays", length = 3, callback = webgl_noop_callback)]
    member_404: (),
    #[webapi(method = "drawElements", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_405: (),
    #[webapi(method = "enableVertexAttribArray", length = 1, callback = webgl_noop_callback)]
    member_406: (),
    #[webapi(method = "scissor", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_407: (),
    #[webapi(method = "uniform1f", length = 2, callback = webgl_noop_callback)]
    member_408: (),
    #[webapi(method = "uniform1fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_409: (),
    #[webapi(method = "uniform1i", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_410: (),
    #[webapi(method = "uniform1iv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_411: (),
    #[webapi(method = "uniform2f", length = 3, callback = webgl_noop_callback)]
    member_412: (),
    #[webapi(method = "uniform2fv", length = 2, callback = webgl_noop_callback)]
    member_413: (),
    #[webapi(method = "uniform2i", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_414: (),
    #[webapi(method = "uniform2iv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_415: (),
    #[webapi(method = "uniform3f", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_416: (),
    #[webapi(method = "uniform3fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_417: (),
    #[webapi(method = "uniform3i", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_418: (),
    #[webapi(method = "uniform3iv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_419: (),
    #[webapi(method = "uniform4f", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_420: (),
    #[webapi(method = "uniform4fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_421: (),
    #[webapi(method = "uniform4i", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_422: (),
    #[webapi(method = "uniform4iv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_423: (),
    #[webapi(method = "uniformMatrix2fv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_424: (),
    #[webapi(method = "uniformMatrix3fv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_425: (),
    #[webapi(method = "uniformMatrix4fv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_426: (),
    #[webapi(method = "vertexAttrib1f", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_427: (),
    #[webapi(method = "vertexAttrib1fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_428: (),
    #[webapi(method = "vertexAttrib2f", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_429: (),
    #[webapi(method = "vertexAttrib2fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_430: (),
    #[webapi(method = "vertexAttrib3f", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_431: (),
    #[webapi(method = "vertexAttrib3fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_432: (),
    #[webapi(method = "vertexAttrib4f", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_433: (),
    #[webapi(method = "vertexAttrib4fv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_434: (),
    #[webapi(method = "vertexAttribPointer", length = 6, callback = webgl_noop_callback)]
    member_435: (),
    #[webapi(method = "viewport", length = 4, callback = webgl_viewport_callback)]
    member_436: (),
    #[webapi(accessor_property = "drawingBufferFormat", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_437: (),
    #[webapi(constant = "RGB8", value = 0x8051u32, dont_delete)]
    member_438: (),
    #[webapi(constant = "RGBA8", value = 0x8058u32, dont_delete)]
    member_439: (),
    #[webapi(method = "drawingBufferStorage", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_440: (),
    #[webapi(method = "makeXRCompatible", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_441: (),
}
