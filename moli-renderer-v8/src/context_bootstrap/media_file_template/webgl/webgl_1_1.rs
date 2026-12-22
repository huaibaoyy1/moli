// 固定安装顺序来自既有已验收表；这里只声明成员，不在 Realm 中重排。
use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebGLRenderingContext, enumerable)]
pub(super) struct WebGl1Part1 {
    #[webapi(method = "clearDepth", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearDepth"))]
    member_400: (),
    #[webapi(method = "clearStencil", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearStencil"))]
    member_401: (),
    #[webapi(method = "colorMask", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "colorMask"))]
    member_402: (),
    #[webapi(method = "disableVertexAttribArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "disableVertexAttribArray"))]
    member_403: (),
    #[webapi(method = "drawArrays", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawArrays"))]
    member_404: (),
    #[webapi(method = "drawElements", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawElements"))]
    member_405: (),
    #[webapi(method = "enableVertexAttribArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "enableVertexAttribArray"))]
    member_406: (),
    #[webapi(method = "scissor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "scissor"))]
    member_407: (),
    #[webapi(method = "uniform1f", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1f"))]
    member_408: (),
    #[webapi(method = "uniform1fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1fv"))]
    member_409: (),
    #[webapi(method = "uniform1i", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1i"))]
    member_410: (),
    #[webapi(method = "uniform1iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1iv"))]
    member_411: (),
    #[webapi(method = "uniform2f", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2f"))]
    member_412: (),
    #[webapi(method = "uniform2fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2fv"))]
    member_413: (),
    #[webapi(method = "uniform2i", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2i"))]
    member_414: (),
    #[webapi(method = "uniform2iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2iv"))]
    member_415: (),
    #[webapi(method = "uniform3f", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3f"))]
    member_416: (),
    #[webapi(method = "uniform3fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3fv"))]
    member_417: (),
    #[webapi(method = "uniform3i", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3i"))]
    member_418: (),
    #[webapi(method = "uniform3iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3iv"))]
    member_419: (),
    #[webapi(method = "uniform4f", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4f"))]
    member_420: (),
    #[webapi(method = "uniform4fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4fv"))]
    member_421: (),
    #[webapi(method = "uniform4i", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4i"))]
    member_422: (),
    #[webapi(method = "uniform4iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4iv"))]
    member_423: (),
    #[webapi(method = "uniformMatrix2fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix2fv"))]
    member_424: (),
    #[webapi(method = "uniformMatrix3fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix3fv"))]
    member_425: (),
    #[webapi(method = "uniformMatrix4fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix4fv"))]
    member_426: (),
    #[webapi(method = "vertexAttrib1f", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib1f"))]
    member_427: (),
    #[webapi(method = "vertexAttrib1fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib1fv"))]
    member_428: (),
    #[webapi(method = "vertexAttrib2f", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib2f"))]
    member_429: (),
    #[webapi(method = "vertexAttrib2fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib2fv"))]
    member_430: (),
    #[webapi(method = "vertexAttrib3f", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib3f"))]
    member_431: (),
    #[webapi(method = "vertexAttrib3fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib3fv"))]
    member_432: (),
    #[webapi(method = "vertexAttrib4f", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib4f"))]
    member_433: (),
    #[webapi(method = "vertexAttrib4fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib4fv"))]
    member_434: (),
    #[webapi(method = "vertexAttribPointer", length = 6, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttribPointer"))]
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
    #[webapi(method = "makeXRCompatible", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"), returns_promise)]
    member_441: (),
}
