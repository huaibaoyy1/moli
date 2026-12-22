// 固定安装顺序来自既有已验收表；这里只声明成员，不在 Realm 中重排。
use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebGL2RenderingContext, enumerable)]
pub(super) struct WebGl2Part1 {
    #[webapi(constant = "RASTERIZER_DISCARD", value = 0x8C89u32, dont_delete)]
    member_400: (),
    #[webapi(
        constant = "MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS",
        value = 0x8C8Au32,
        dont_delete
    )]
    member_401: (),
    #[webapi(
        constant = "MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS",
        value = 0x8C8Bu32,
        dont_delete
    )]
    member_402: (),
    #[webapi(constant = "INTERLEAVED_ATTRIBS", value = 0x8C8Cu32, dont_delete)]
    member_403: (),
    #[webapi(constant = "SEPARATE_ATTRIBS", value = 0x8C8Du32, dont_delete)]
    member_404: (),
    #[webapi(constant = "TRANSFORM_FEEDBACK_BUFFER", value = 0x8C8Eu32, dont_delete)]
    member_405: (),
    #[webapi(
        constant = "TRANSFORM_FEEDBACK_BUFFER_BINDING",
        value = 0x8C8Fu32,
        dont_delete
    )]
    member_406: (),
    #[webapi(constant = "RGBA32UI", value = 0x8D70u32, dont_delete)]
    member_407: (),
    #[webapi(constant = "RGB32UI", value = 0x8D71u32, dont_delete)]
    member_408: (),
    #[webapi(constant = "RGBA16UI", value = 0x8D76u32, dont_delete)]
    member_409: (),
    #[webapi(constant = "RGB16UI", value = 0x8D77u32, dont_delete)]
    member_410: (),
    #[webapi(constant = "RGBA8UI", value = 0x8D7Cu32, dont_delete)]
    member_411: (),
    #[webapi(constant = "RGB8UI", value = 0x8D7Du32, dont_delete)]
    member_412: (),
    #[webapi(constant = "RGBA32I", value = 0x8D82u32, dont_delete)]
    member_413: (),
    #[webapi(constant = "RGB32I", value = 0x8D83u32, dont_delete)]
    member_414: (),
    #[webapi(constant = "RGBA16I", value = 0x8D88u32, dont_delete)]
    member_415: (),
    #[webapi(constant = "RGB16I", value = 0x8D89u32, dont_delete)]
    member_416: (),
    #[webapi(constant = "RGBA8I", value = 0x8D8Eu32, dont_delete)]
    member_417: (),
    #[webapi(constant = "RGB8I", value = 0x8D8Fu32, dont_delete)]
    member_418: (),
    #[webapi(constant = "RED_INTEGER", value = 0x8D94u32, dont_delete)]
    member_419: (),
    #[webapi(constant = "RGB_INTEGER", value = 0x8D98u32, dont_delete)]
    member_420: (),
    #[webapi(constant = "RGBA_INTEGER", value = 0x8D99u32, dont_delete)]
    member_421: (),
    #[webapi(constant = "SAMPLER_2D_ARRAY", value = 0x8DC1u32, dont_delete)]
    member_422: (),
    #[webapi(constant = "SAMPLER_2D_ARRAY_SHADOW", value = 0x8DC4u32, dont_delete)]
    member_423: (),
    #[webapi(constant = "SAMPLER_CUBE_SHADOW", value = 0x8DC5u32, dont_delete)]
    member_424: (),
    #[webapi(constant = "UNSIGNED_INT_VEC2", value = 0x8DC6u32, dont_delete)]
    member_425: (),
    #[webapi(constant = "UNSIGNED_INT_VEC3", value = 0x8DC7u32, dont_delete)]
    member_426: (),
    #[webapi(constant = "UNSIGNED_INT_VEC4", value = 0x8DC8u32, dont_delete)]
    member_427: (),
    #[webapi(constant = "INT_SAMPLER_2D", value = 0x8DCAu32, dont_delete)]
    member_428: (),
    #[webapi(constant = "INT_SAMPLER_3D", value = 0x8DCBu32, dont_delete)]
    member_429: (),
    #[webapi(constant = "INT_SAMPLER_CUBE", value = 0x8DCCu32, dont_delete)]
    member_430: (),
    #[webapi(constant = "INT_SAMPLER_2D_ARRAY", value = 0x8DCFu32, dont_delete)]
    member_431: (),
    #[webapi(constant = "UNSIGNED_INT_SAMPLER_2D", value = 0x8DD2u32, dont_delete)]
    member_432: (),
    #[webapi(constant = "UNSIGNED_INT_SAMPLER_3D", value = 0x8DD3u32, dont_delete)]
    member_433: (),
    #[webapi(constant = "UNSIGNED_INT_SAMPLER_CUBE", value = 0x8DD4u32, dont_delete)]
    member_434: (),
    #[webapi(constant = "UNSIGNED_INT_SAMPLER_2D_ARRAY", value = 0x8DD7u32, dont_delete)]
    member_435: (),
    #[webapi(constant = "DEPTH_COMPONENT32F", value = 0x8CACu32, dont_delete)]
    member_436: (),
    #[webapi(constant = "DEPTH32F_STENCIL8", value = 0x8CADu32, dont_delete)]
    member_437: (),
    #[webapi(constant = "FLOAT_32_UNSIGNED_INT_24_8_REV", value = 0x8DADu32, dont_delete)]
    member_438: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_COLOR_ENCODING",
        value = 0x8210u32,
        dont_delete
    )]
    member_439: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_COMPONENT_TYPE",
        value = 0x8211u32,
        dont_delete
    )]
    member_440: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_RED_SIZE",
        value = 0x8212u32,
        dont_delete
    )]
    member_441: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_GREEN_SIZE",
        value = 0x8213u32,
        dont_delete
    )]
    member_442: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_BLUE_SIZE",
        value = 0x8214u32,
        dont_delete
    )]
    member_443: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_ALPHA_SIZE",
        value = 0x8215u32,
        dont_delete
    )]
    member_444: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_DEPTH_SIZE",
        value = 0x8216u32,
        dont_delete
    )]
    member_445: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_STENCIL_SIZE",
        value = 0x8217u32,
        dont_delete
    )]
    member_446: (),
    #[webapi(constant = "FRAMEBUFFER_DEFAULT", value = 0x8218u32, dont_delete)]
    member_447: (),
    #[webapi(constant = "UNSIGNED_INT_24_8", value = 0x84FAu32, dont_delete)]
    member_448: (),
    #[webapi(constant = "DEPTH24_STENCIL8", value = 0x88F0u32, dont_delete)]
    member_449: (),
    #[webapi(constant = "UNSIGNED_NORMALIZED", value = 0x8C17u32, dont_delete)]
    member_450: (),
    #[webapi(constant = "DRAW_FRAMEBUFFER_BINDING", value = 0x8CA6u32, dont_delete)]
    member_451: (),
    #[webapi(constant = "READ_FRAMEBUFFER", value = 0x8CA8u32, dont_delete)]
    member_452: (),
    #[webapi(constant = "DRAW_FRAMEBUFFER", value = 0x8CA9u32, dont_delete)]
    member_453: (),
    #[webapi(constant = "READ_FRAMEBUFFER_BINDING", value = 0x8CAAu32, dont_delete)]
    member_454: (),
    #[webapi(constant = "RENDERBUFFER_SAMPLES", value = 0x8CABu32, dont_delete)]
    member_455: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_TEXTURE_LAYER",
        value = 0x8CD4u32,
        dont_delete
    )]
    member_456: (),
    #[webapi(constant = "MAX_COLOR_ATTACHMENTS", value = 0x8CDFu32, dont_delete)]
    member_457: (),
    #[webapi(constant = "COLOR_ATTACHMENT1", value = 0x8CE1u32, dont_delete)]
    member_458: (),
    #[webapi(constant = "COLOR_ATTACHMENT2", value = 0x8CE2u32, dont_delete)]
    member_459: (),
    #[webapi(constant = "COLOR_ATTACHMENT3", value = 0x8CE3u32, dont_delete)]
    member_460: (),
    #[webapi(constant = "COLOR_ATTACHMENT4", value = 0x8CE4u32, dont_delete)]
    member_461: (),
    #[webapi(constant = "COLOR_ATTACHMENT5", value = 0x8CE5u32, dont_delete)]
    member_462: (),
    #[webapi(constant = "COLOR_ATTACHMENT6", value = 0x8CE6u32, dont_delete)]
    member_463: (),
    #[webapi(constant = "COLOR_ATTACHMENT7", value = 0x8CE7u32, dont_delete)]
    member_464: (),
    #[webapi(constant = "COLOR_ATTACHMENT8", value = 0x8CE8u32, dont_delete)]
    member_465: (),
    #[webapi(constant = "COLOR_ATTACHMENT9", value = 0x8CE9u32, dont_delete)]
    member_466: (),
    #[webapi(constant = "COLOR_ATTACHMENT10", value = 0x8CEAu32, dont_delete)]
    member_467: (),
    #[webapi(constant = "COLOR_ATTACHMENT11", value = 0x8CEBu32, dont_delete)]
    member_468: (),
    #[webapi(constant = "COLOR_ATTACHMENT12", value = 0x8CECu32, dont_delete)]
    member_469: (),
    #[webapi(constant = "COLOR_ATTACHMENT13", value = 0x8CEDu32, dont_delete)]
    member_470: (),
    #[webapi(constant = "COLOR_ATTACHMENT14", value = 0x8CEEu32, dont_delete)]
    member_471: (),
    #[webapi(constant = "COLOR_ATTACHMENT15", value = 0x8CEFu32, dont_delete)]
    member_472: (),
    #[webapi(
        constant = "FRAMEBUFFER_INCOMPLETE_MULTISAMPLE",
        value = 0x8D56u32,
        dont_delete
    )]
    member_473: (),
    #[webapi(constant = "MAX_SAMPLES", value = 0x8D57u32, dont_delete)]
    member_474: (),
    #[webapi(constant = "HALF_FLOAT", value = 0x140Bu32, dont_delete)]
    member_475: (),
    #[webapi(constant = "RG", value = 0x8227u32, dont_delete)]
    member_476: (),
    #[webapi(constant = "RG_INTEGER", value = 0x8228u32, dont_delete)]
    member_477: (),
    #[webapi(constant = "R8", value = 0x8229u32, dont_delete)]
    member_478: (),
    #[webapi(constant = "RG8", value = 0x822Bu32, dont_delete)]
    member_479: (),
    #[webapi(constant = "R16F", value = 0x822Du32, dont_delete)]
    member_480: (),
    #[webapi(constant = "R32F", value = 0x822Eu32, dont_delete)]
    member_481: (),
    #[webapi(constant = "RG16F", value = 0x822Fu32, dont_delete)]
    member_482: (),
    #[webapi(constant = "RG32F", value = 0x8230u32, dont_delete)]
    member_483: (),
    #[webapi(constant = "R8I", value = 0x8231u32, dont_delete)]
    member_484: (),
    #[webapi(constant = "R8UI", value = 0x8232u32, dont_delete)]
    member_485: (),
    #[webapi(constant = "R16I", value = 0x8233u32, dont_delete)]
    member_486: (),
    #[webapi(constant = "R16UI", value = 0x8234u32, dont_delete)]
    member_487: (),
    #[webapi(constant = "R32I", value = 0x8235u32, dont_delete)]
    member_488: (),
    #[webapi(constant = "R32UI", value = 0x8236u32, dont_delete)]
    member_489: (),
    #[webapi(constant = "RG8I", value = 0x8237u32, dont_delete)]
    member_490: (),
    #[webapi(constant = "RG8UI", value = 0x8238u32, dont_delete)]
    member_491: (),
    #[webapi(constant = "RG16I", value = 0x8239u32, dont_delete)]
    member_492: (),
    #[webapi(constant = "RG16UI", value = 0x823Au32, dont_delete)]
    member_493: (),
    #[webapi(constant = "RG32I", value = 0x823Bu32, dont_delete)]
    member_494: (),
    #[webapi(constant = "RG32UI", value = 0x823Cu32, dont_delete)]
    member_495: (),
    #[webapi(constant = "VERTEX_ARRAY_BINDING", value = 0x85B5u32, dont_delete)]
    member_496: (),
    #[webapi(constant = "R8_SNORM", value = 0x8F94u32, dont_delete)]
    member_497: (),
    #[webapi(constant = "RG8_SNORM", value = 0x8F95u32, dont_delete)]
    member_498: (),
    #[webapi(constant = "RGB8_SNORM", value = 0x8F96u32, dont_delete)]
    member_499: (),
    #[webapi(constant = "RGBA8_SNORM", value = 0x8F97u32, dont_delete)]
    member_500: (),
    #[webapi(constant = "SIGNED_NORMALIZED", value = 0x8F9Cu32, dont_delete)]
    member_501: (),
    #[webapi(constant = "COPY_READ_BUFFER", value = 0x8F36u32, dont_delete)]
    member_502: (),
    #[webapi(constant = "COPY_WRITE_BUFFER", value = 0x8F37u32, dont_delete)]
    member_503: (),
    #[webapi(constant = "COPY_READ_BUFFER_BINDING", value = 0x8F36u32, dont_delete)]
    member_504: (),
    #[webapi(constant = "COPY_WRITE_BUFFER_BINDING", value = 0x8F37u32, dont_delete)]
    member_505: (),
    #[webapi(constant = "UNIFORM_BUFFER", value = 0x8A11u32, dont_delete)]
    member_506: (),
    #[webapi(constant = "UNIFORM_BUFFER_BINDING", value = 0x8A28u32, dont_delete)]
    member_507: (),
    #[webapi(constant = "UNIFORM_BUFFER_START", value = 0x8A29u32, dont_delete)]
    member_508: (),
    #[webapi(constant = "UNIFORM_BUFFER_SIZE", value = 0x8A2Au32, dont_delete)]
    member_509: (),
    #[webapi(constant = "MAX_VERTEX_UNIFORM_BLOCKS", value = 0x8A2Bu32, dont_delete)]
    member_510: (),
    #[webapi(
        constant = "MAX_FRAGMENT_UNIFORM_BLOCKS",
        value = 0x8A2Du32,
        dont_delete
    )]
    member_511: (),
    #[webapi(
        constant = "MAX_COMBINED_UNIFORM_BLOCKS",
        value = 0x8A2Eu32,
        dont_delete
    )]
    member_512: (),
    #[webapi(
        constant = "MAX_UNIFORM_BUFFER_BINDINGS",
        value = 0x8A2Fu32,
        dont_delete
    )]
    member_513: (),
    #[webapi(constant = "MAX_UNIFORM_BLOCK_SIZE", value = 0x8A30u32, dont_delete)]
    member_514: (),
    #[webapi(
        constant = "MAX_COMBINED_VERTEX_UNIFORM_COMPONENTS",
        value = 0x8A31u32,
        dont_delete
    )]
    member_515: (),
    #[webapi(
        constant = "MAX_COMBINED_FRAGMENT_UNIFORM_COMPONENTS",
        value = 0x8A33u32,
        dont_delete
    )]
    member_516: (),
    #[webapi(
        constant = "UNIFORM_BUFFER_OFFSET_ALIGNMENT",
        value = 0x8A34u32,
        dont_delete
    )]
    member_517: (),
    #[webapi(constant = "ACTIVE_UNIFORM_BLOCKS", value = 0x8A36u32, dont_delete)]
    member_518: (),
    #[webapi(constant = "UNIFORM_TYPE", value = 0x8A37u32, dont_delete)]
    member_519: (),
    #[webapi(constant = "UNIFORM_SIZE", value = 0x8A38u32, dont_delete)]
    member_520: (),
    #[webapi(constant = "UNIFORM_BLOCK_INDEX", value = 0x8A3Au32, dont_delete)]
    member_521: (),
    #[webapi(constant = "UNIFORM_OFFSET", value = 0x8A3Bu32, dont_delete)]
    member_522: (),
    #[webapi(constant = "UNIFORM_ARRAY_STRIDE", value = 0x8A3Cu32, dont_delete)]
    member_523: (),
    #[webapi(constant = "UNIFORM_MATRIX_STRIDE", value = 0x8A3Du32, dont_delete)]
    member_524: (),
    #[webapi(constant = "UNIFORM_IS_ROW_MAJOR", value = 0x8A3Eu32, dont_delete)]
    member_525: (),
    #[webapi(constant = "UNIFORM_BLOCK_BINDING", value = 0x8A3Fu32, dont_delete)]
    member_526: (),
    #[webapi(constant = "UNIFORM_BLOCK_DATA_SIZE", value = 0x8A40u32, dont_delete)]
    member_527: (),
    #[webapi(constant = "UNIFORM_BLOCK_ACTIVE_UNIFORMS", value = 0x8A42u32, dont_delete)]
    member_528: (),
    #[webapi(
        constant = "UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES",
        value = 0x8A43u32,
        dont_delete
    )]
    member_529: (),
    #[webapi(
        constant = "UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER",
        value = 0x8A44u32,
        dont_delete
    )]
    member_530: (),
    #[webapi(
        constant = "UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER",
        value = 0x8A46u32,
        dont_delete
    )]
    member_531: (),
    #[webapi(constant = "INVALID_INDEX", value = 0xFFFFFFFFu32, dont_delete)]
    member_532: (),
    #[webapi(
        constant = "MAX_VERTEX_OUTPUT_COMPONENTS",
        value = 0x9122u32,
        dont_delete
    )]
    member_533: (),
    #[webapi(
        constant = "MAX_FRAGMENT_INPUT_COMPONENTS",
        value = 0x9125u32,
        dont_delete
    )]
    member_534: (),
    #[webapi(constant = "MAX_SERVER_WAIT_TIMEOUT", value = 0x9111u32, dont_delete)]
    member_535: (),
    #[webapi(constant = "OBJECT_TYPE", value = 0x9112u32, dont_delete)]
    member_536: (),
    #[webapi(constant = "SYNC_CONDITION", value = 0x9113u32, dont_delete)]
    member_537: (),
    #[webapi(constant = "SYNC_STATUS", value = 0x9114u32, dont_delete)]
    member_538: (),
    #[webapi(constant = "SYNC_FLAGS", value = 0x9115u32, dont_delete)]
    member_539: (),
    #[webapi(constant = "SYNC_FENCE", value = 0x9116u32, dont_delete)]
    member_540: (),
    #[webapi(constant = "SYNC_GPU_COMMANDS_COMPLETE", value = 0x9117u32, dont_delete)]
    member_541: (),
    #[webapi(constant = "UNSIGNALED", value = 0x9118u32, dont_delete)]
    member_542: (),
    #[webapi(constant = "SIGNALED", value = 0x9119u32, dont_delete)]
    member_543: (),
    #[webapi(constant = "ALREADY_SIGNALED", value = 0x911Au32, dont_delete)]
    member_544: (),
    #[webapi(constant = "TIMEOUT_EXPIRED", value = 0x911Bu32, dont_delete)]
    member_545: (),
    #[webapi(constant = "CONDITION_SATISFIED", value = 0x911Cu32, dont_delete)]
    member_546: (),
    #[webapi(constant = "WAIT_FAILED", value = 0x911Du32, dont_delete)]
    member_547: (),
    #[webapi(constant = "SYNC_FLUSH_COMMANDS_BIT", value = 0x0001u32, dont_delete)]
    member_548: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_DIVISOR", value = 0x88FEu32, dont_delete)]
    member_549: (),
    #[webapi(constant = "ANY_SAMPLES_PASSED", value = 0x8C2Fu32, dont_delete)]
    member_550: (),
    #[webapi(
        constant = "ANY_SAMPLES_PASSED_CONSERVATIVE",
        value = 0x8D6Au32,
        dont_delete
    )]
    member_551: (),
    #[webapi(constant = "SAMPLER_BINDING", value = 0x8919u32, dont_delete)]
    member_552: (),
    #[webapi(constant = "RGB10_A2UI", value = 0x906Fu32, dont_delete)]
    member_553: (),
    #[webapi(constant = "INT_2_10_10_10_REV", value = 0x8D9Fu32, dont_delete)]
    member_554: (),
    #[webapi(constant = "TRANSFORM_FEEDBACK", value = 0x8E22u32, dont_delete)]
    member_555: (),
    #[webapi(constant = "TRANSFORM_FEEDBACK_PAUSED", value = 0x8E23u32, dont_delete)]
    member_556: (),
    #[webapi(constant = "TRANSFORM_FEEDBACK_ACTIVE", value = 0x8E24u32, dont_delete)]
    member_557: (),
    #[webapi(constant = "TRANSFORM_FEEDBACK_BINDING", value = 0x8E25u32, dont_delete)]
    member_558: (),
    #[webapi(constant = "TEXTURE_IMMUTABLE_FORMAT", value = 0x912Fu32, dont_delete)]
    member_559: (),
    #[webapi(constant = "MAX_ELEMENT_INDEX", value = 0x8D6Bu32, dont_delete)]
    member_560: (),
    #[webapi(constant = "TEXTURE_IMMUTABLE_LEVELS", value = 0x82DFu32, dont_delete)]
    member_561: (),
    #[webapi(constant = "TIMEOUT_IGNORED", value = -1i32, dont_delete)]
    member_562: (),
    #[webapi(
        constant = "MAX_CLIENT_WAIT_TIMEOUT_WEBGL",
        value = 0x9247u32,
        dont_delete
    )]
    member_563: (),
    #[webapi(method = "activeTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "activeTexture"))]
    member_564: (),
    #[webapi(method = "attachShader", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "attachShader"))]
    member_565: (),
    #[webapi(method = "beginQuery", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_566: (),
    #[webapi(method = "beginTransformFeedback", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_567: (),
    #[webapi(method = "bindAttribLocation", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindAttribLocation"))]
    member_568: (),
    #[webapi(method = "bindBufferBase", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindBufferBase"))]
    member_569: (),
    #[webapi(method = "bindBufferRange", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindBufferRange"))]
    member_570: (),
    #[webapi(method = "bindRenderbuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindRenderbuffer"))]
    member_571: (),
    #[webapi(method = "bindSampler", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindSampler"))]
    member_572: (),
    #[webapi(method = "bindTransformFeedback", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindTransformFeedback"))]
    member_573: (),
    #[webapi(method = "bindVertexArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindVertexArray"))]
    member_574: (),
    #[webapi(method = "blendColor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendColor"))]
    member_575: (),
    #[webapi(method = "blendEquation", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendEquation"))]
    member_576: (),
    #[webapi(method = "blendEquationSeparate", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendEquationSeparate"))]
    member_577: (),
    #[webapi(method = "blendFunc", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendFunc"))]
    member_578: (),
    #[webapi(method = "blendFuncSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendFuncSeparate"))]
    member_579: (),
    #[webapi(method = "blitFramebuffer", length = 10, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_580: (),
    #[webapi(method = "bufferData", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bufferData"))]
    member_581: (),
    #[webapi(method = "bufferSubData", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_582: (),
    #[webapi(method = "checkFramebufferStatus", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "checkFramebufferStatus"))]
    member_583: (),
    #[webapi(method = "clientWaitSync", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_584: (),
    #[webapi(method = "compileShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "compileShader"))]
    member_585: (),
    #[webapi(method = "compressedTexImage2D", length = 7, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_586: (),
    #[webapi(method = "compressedTexImage3D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_587: (),
    #[webapi(method = "compressedTexSubImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_588: (),
    #[webapi(method = "compressedTexSubImage3D", length = 10, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_589: (),
    #[webapi(method = "copyBufferSubData", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_590: (),
    #[webapi(method = "copyTexImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_591: (),
    #[webapi(method = "copyTexSubImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_592: (),
    #[webapi(method = "copyTexSubImage3D", length = 9, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_593: (),
    #[webapi(method = "createBuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createBuffer"))]
    member_594: (),
    #[webapi(method = "createFramebuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createFramebuffer"))]
    member_595: (),
    #[webapi(method = "createProgram", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createProgram"))]
    member_596: (),
    #[webapi(method = "createQuery", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createQuery"))]
    member_597: (),
    #[webapi(method = "createRenderbuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createRenderbuffer"))]
    member_598: (),
    #[webapi(method = "createSampler", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createSampler"))]
    member_599: (),
    #[webapi(method = "createShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createShader"))]
    member_600: (),
    #[webapi(method = "createTexture", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createTexture"))]
    member_601: (),
    #[webapi(method = "createTransformFeedback", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createTransformFeedback"))]
    member_602: (),
    #[webapi(method = "createVertexArray", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createVertexArray"))]
    member_603: (),
    #[webapi(method = "cullFace", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "cullFace"))]
    member_604: (),
    #[webapi(method = "deleteBuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteBuffer"))]
    member_605: (),
    #[webapi(method = "deleteFramebuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteFramebuffer"))]
    member_606: (),
    #[webapi(method = "deleteProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteProgram"))]
    member_607: (),
    #[webapi(method = "deleteQuery", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteQuery"))]
    member_608: (),
    #[webapi(method = "deleteRenderbuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteRenderbuffer"))]
    member_609: (),
    #[webapi(method = "deleteSampler", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteSampler"))]
    member_610: (),
    #[webapi(method = "deleteShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteShader"))]
    member_611: (),
    #[webapi(method = "deleteSync", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteSync"))]
    member_612: (),
    #[webapi(method = "deleteTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteTexture"))]
    member_613: (),
    #[webapi(method = "deleteTransformFeedback", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteTransformFeedback"))]
    member_614: (),
    #[webapi(method = "deleteVertexArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteVertexArray"))]
    member_615: (),
    #[webapi(method = "depthFunc", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthFunc"))]
    member_616: (),
    #[webapi(method = "depthMask", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthMask"))]
    member_617: (),
    #[webapi(method = "depthRange", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthRange"))]
    member_618: (),
    #[webapi(method = "detachShader", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "detachShader"))]
    member_619: (),
    #[webapi(method = "disable", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "disable"))]
    member_620: (),
    #[webapi(method = "drawArraysInstanced", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawArraysInstanced"))]
    member_621: (),
    #[webapi(method = "drawElementsInstanced", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawElementsInstanced"))]
    member_622: (),
    #[webapi(method = "drawRangeElements", length = 6, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawRangeElements"))]
    member_623: (),
    #[webapi(method = "enable", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "enable"))]
    member_624: (),
    #[webapi(method = "endQuery", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_625: (),
    #[webapi(method = "endTransformFeedback", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_626: (),
    #[webapi(method = "fenceSync", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "fenceSync"))]
    member_627: (),
    #[webapi(method = "finish", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_628: (),
    #[webapi(method = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_629: (),
    #[webapi(method = "framebufferRenderbuffer", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "framebufferRenderbuffer"))]
    member_630: (),
    #[webapi(method = "framebufferTexture2D", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "framebufferTexture2D"))]
    member_631: (),
    #[webapi(method = "framebufferTextureLayer", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_632: (),
    #[webapi(method = "frontFace", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "frontFace"))]
    member_633: (),
    #[webapi(method = "generateMipmap", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_634: (),
    #[webapi(method = "getActiveAttrib", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getActiveAttrib"))]
    member_635: (),
    #[webapi(method = "getActiveUniform", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getActiveUniform"))]
    member_636: (),
    #[webapi(method = "getActiveUniformBlockName", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_637: (),
    #[webapi(method = "getActiveUniformBlockParameter", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_638: (),
    #[webapi(method = "getActiveUniforms", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_639: (),
    #[webapi(method = "getAttachedShaders", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getAttachedShaders"))]
    member_640: (),
    #[webapi(method = "getAttribLocation", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getAttribLocation"))]
    member_641: (),
    #[webapi(method = "getBufferParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getBufferParameter"))]
    member_642: (),
    #[webapi(method = "getBufferSubData", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_643: (),
    #[webapi(method = "getContextAttributes", length = 0, callback = webgl_get_context_attributes_callback)]
    member_644: (),
    #[webapi(method = "getError", length = 0, callback = webgl_get_error_callback)]
    member_645: (),
    #[webapi(method = "getExtension", length = 1, callback = webgl2_get_extension_callback)]
    member_646: (),
    #[webapi(method = "getFragDataLocation", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_647: (),
    #[webapi(method = "getFramebufferAttachmentParameter", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getFramebufferAttachmentParameter"))]
    member_648: (),
    #[webapi(method = "getIndexedParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getIndexedParameter"))]
    member_649: (),
    #[webapi(method = "getInternalformatParameter", length = 3, callback = webgl2_get_internalformat_parameter_callback)]
    member_650: (),
    #[webapi(method = "getParameter", length = 1, callback = webgl2_get_parameter_callback)]
    member_651: (),
    #[webapi(method = "getProgramInfoLog", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getProgramInfoLog"))]
    member_652: (),
    #[webapi(method = "getProgramParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getProgramParameter"))]
    member_653: (),
    #[webapi(method = "getQuery", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_654: (),
    #[webapi(method = "getQueryParameter", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_655: (),
    #[webapi(method = "getRenderbufferParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getRenderbufferParameter"))]
    member_656: (),
    #[webapi(method = "getSamplerParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getSamplerParameter"))]
    member_657: (),
    #[webapi(method = "getShaderInfoLog", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderInfoLog"))]
    member_658: (),
    #[webapi(method = "getShaderParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderParameter"))]
    member_659: (),
    #[webapi(method = "getShaderPrecisionFormat", length = 2, callback = webgl2_get_shader_precision_format_callback)]
    member_660: (),
    #[webapi(method = "getShaderSource", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderSource"))]
    member_661: (),
    #[webapi(method = "getSupportedExtensions", length = 0, callback = webgl2_get_supported_extensions_callback)]
    member_662: (),
    #[webapi(method = "getSyncParameter", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_663: (),
    #[webapi(method = "getTexParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getTexParameter"))]
    member_664: (),
    #[webapi(method = "getTransformFeedbackVarying", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_665: (),
    #[webapi(method = "getUniform", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getUniform"))]
    member_666: (),
    #[webapi(method = "getUniformBlockIndex", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getUniformBlockIndex"))]
    member_667: (),
    #[webapi(method = "getUniformIndices", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_668: (),
    #[webapi(method = "getUniformLocation", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getUniformLocation"))]
    member_669: (),
    #[webapi(method = "getVertexAttrib", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getVertexAttrib"))]
    member_670: (),
    #[webapi(method = "getVertexAttribOffset", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getVertexAttribOffset"))]
    member_671: (),
    #[webapi(method = "hint", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "hint"))]
    member_672: (),
    #[webapi(method = "invalidateFramebuffer", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_673: (),
    #[webapi(method = "invalidateSubFramebuffer", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_674: (),
    #[webapi(method = "isBuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isBuffer"))]
    member_675: (),
    #[webapi(method = "isContextLost", length = 0, callback = webgl_is_context_lost_callback)]
    member_676: (),
    #[webapi(method = "isEnabled", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isEnabled"))]
    member_677: (),
    #[webapi(method = "isFramebuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isFramebuffer"))]
    member_678: (),
    #[webapi(method = "isProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isProgram"))]
    member_679: (),
    #[webapi(method = "isQuery", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isQuery"))]
    member_680: (),
    #[webapi(method = "isRenderbuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isRenderbuffer"))]
    member_681: (),
    #[webapi(method = "isSampler", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isSampler"))]
    member_682: (),
    #[webapi(method = "isShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isShader"))]
    member_683: (),
    #[webapi(method = "isSync", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isSync"))]
    member_684: (),
    #[webapi(method = "isTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isTexture"))]
    member_685: (),
    #[webapi(method = "isTransformFeedback", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isTransformFeedback"))]
    member_686: (),
    #[webapi(method = "isVertexArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isVertexArray"))]
    member_687: (),
    #[webapi(method = "lineWidth", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "lineWidth"))]
    member_688: (),
    #[webapi(method = "linkProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "linkProgram"))]
    member_689: (),
    #[webapi(method = "pauseTransformFeedback", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_690: (),
    #[webapi(method = "pixelStorei", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "pixelStorei"))]
    member_691: (),
    #[webapi(method = "polygonOffset", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "polygonOffset"))]
    member_692: (),
    #[webapi(method = "readBuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "readBuffer"))]
    member_693: (),
    #[webapi(method = "readPixels", length = 7, callback = crate::context_bootstrap::media_file_template::webgl_read_pixels_callback)]
    member_694: (),
    #[webapi(method = "renderbufferStorage", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "renderbufferStorage"))]
    member_695: (),
    #[webapi(method = "renderbufferStorageMultisample", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_696: (),
    #[webapi(method = "resumeTransformFeedback", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_697: (),
    #[webapi(method = "sampleCoverage", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "sampleCoverage"))]
    member_698: (),
    #[webapi(method = "samplerParameterf", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "samplerParameterf"))]
    member_699: (),
    #[webapi(method = "samplerParameteri", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "samplerParameteri"))]
    member_700: (),
    #[webapi(method = "shaderSource", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "shaderSource"))]
    member_701: (),
    #[webapi(method = "stencilFunc", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilFunc"))]
    member_702: (),
    #[webapi(method = "stencilFuncSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilFuncSeparate"))]
    member_703: (),
    #[webapi(method = "stencilMask", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilMask"))]
    member_704: (),
    #[webapi(method = "stencilMaskSeparate", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilMaskSeparate"))]
    member_705: (),
    #[webapi(method = "stencilOp", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilOp"))]
    member_706: (),
    #[webapi(method = "stencilOpSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilOpSeparate"))]
    member_707: (),
    #[webapi(method = "texImage2D", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_708: (),
    #[webapi(method = "texImage3D", length = 10, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_709: (),
    #[webapi(method = "texParameterf", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "texParameterf"))]
    member_710: (),
    #[webapi(method = "texParameteri", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "texParameteri"))]
    member_711: (),
    #[webapi(method = "texStorage2D", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_712: (),
    #[webapi(method = "texStorage3D", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_713: (),
    #[webapi(method = "texSubImage2D", length = 7, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_714: (),
    #[webapi(method = "texSubImage3D", length = 11, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_715: (),
    #[webapi(method = "transformFeedbackVaryings", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_716: (),
    #[webapi(method = "uniform1ui", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1ui"))]
    member_717: (),
    #[webapi(method = "uniform2ui", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2ui"))]
    member_718: (),
    #[webapi(method = "uniform3ui", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3ui"))]
    member_719: (),
    #[webapi(method = "uniform4ui", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4ui"))]
    member_720: (),
    #[webapi(method = "uniformBlockBinding", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_721: (),
    #[webapi(method = "useProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "useProgram"))]
    member_722: (),
    #[webapi(method = "validateProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "validateProgram"))]
    member_723: (),
    #[webapi(method = "vertexAttribDivisor", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttribDivisor"))]
    member_724: (),
    #[webapi(method = "vertexAttribI4i", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_725: (),
    #[webapi(method = "vertexAttribI4ui", length = 5, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_726: (),
    #[webapi(method = "vertexAttribIPointer", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttribIPointer"))]
    member_727: (),
    #[webapi(method = "waitSync", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_728: (),
    #[webapi(method = "bindBuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindBuffer"))]
    member_729: (),
    #[webapi(method = "bindFramebuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindFramebuffer"))]
    member_730: (),
    #[webapi(method = "bindTexture", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindTexture"))]
    member_731: (),
    #[webapi(method = "clear", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clear"))]
    member_732: (),
    #[webapi(method = "clearBufferfi", length = 4, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_733: (),
    #[webapi(method = "clearBufferfv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_734: (),
    #[webapi(method = "clearBufferiv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_735: (),
    #[webapi(method = "clearBufferuiv", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_736: (),
    #[webapi(method = "clearColor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearColor"))]
    member_737: (),
    #[webapi(method = "clearDepth", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearDepth"))]
    member_738: (),
    #[webapi(method = "clearStencil", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearStencil"))]
    member_739: (),
    #[webapi(method = "colorMask", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "colorMask"))]
    member_740: (),
    #[webapi(method = "disableVertexAttribArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "disableVertexAttribArray"))]
    member_741: (),
    #[webapi(method = "drawArrays", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawArrays"))]
    member_742: (),
    #[webapi(method = "drawBuffers", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_743: (),
    #[webapi(method = "drawElements", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "drawElements"))]
    member_744: (),
    #[webapi(method = "enableVertexAttribArray", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "enableVertexAttribArray"))]
    member_745: (),
    #[webapi(method = "scissor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "scissor"))]
    member_746: (),
    #[webapi(method = "uniform1f", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1f"))]
    member_747: (),
    #[webapi(method = "uniform1fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1fv"))]
    member_748: (),
    #[webapi(method = "uniform1i", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1i"))]
    member_749: (),
    #[webapi(method = "uniform1iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1iv"))]
    member_750: (),
    #[webapi(method = "uniform1uiv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform1uiv"))]
    member_751: (),
    #[webapi(method = "uniform2f", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2f"))]
    member_752: (),
    #[webapi(method = "uniform2fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2fv"))]
    member_753: (),
    #[webapi(method = "uniform2i", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2i"))]
    member_754: (),
    #[webapi(method = "uniform2iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2iv"))]
    member_755: (),
    #[webapi(method = "uniform2uiv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform2uiv"))]
    member_756: (),
    #[webapi(method = "uniform3f", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3f"))]
    member_757: (),
    #[webapi(method = "uniform3fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3fv"))]
    member_758: (),
    #[webapi(method = "uniform3i", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3i"))]
    member_759: (),
    #[webapi(method = "uniform3iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3iv"))]
    member_760: (),
    #[webapi(method = "uniform3uiv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform3uiv"))]
    member_761: (),
    #[webapi(method = "uniform4f", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4f"))]
    member_762: (),
    #[webapi(method = "uniform4fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4fv"))]
    member_763: (),
    #[webapi(method = "uniform4i", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4i"))]
    member_764: (),
    #[webapi(method = "uniform4iv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4iv"))]
    member_765: (),
    #[webapi(method = "uniform4uiv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniform4uiv"))]
    member_766: (),
    #[webapi(method = "uniformMatrix2fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix2fv"))]
    member_767: (),
    #[webapi(method = "uniformMatrix2x3fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix2x3fv"))]
    member_768: (),
    #[webapi(method = "uniformMatrix2x4fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix2x4fv"))]
    member_769: (),
    #[webapi(method = "uniformMatrix3fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix3fv"))]
    member_770: (),
    #[webapi(method = "uniformMatrix3x2fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix3x2fv"))]
    member_771: (),
    #[webapi(method = "uniformMatrix3x4fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix3x4fv"))]
    member_772: (),
    #[webapi(method = "uniformMatrix4fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix4fv"))]
    member_773: (),
    #[webapi(method = "uniformMatrix4x2fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix4x2fv"))]
    member_774: (),
    #[webapi(method = "uniformMatrix4x3fv", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "uniformMatrix4x3fv"))]
    member_775: (),
    #[webapi(method = "vertexAttrib1f", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib1f"))]
    member_776: (),
    #[webapi(method = "vertexAttrib1fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib1fv"))]
    member_777: (),
    #[webapi(method = "vertexAttrib2f", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib2f"))]
    member_778: (),
    #[webapi(method = "vertexAttrib2fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib2fv"))]
    member_779: (),
    #[webapi(method = "vertexAttrib3f", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib3f"))]
    member_780: (),
    #[webapi(method = "vertexAttrib3fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib3fv"))]
    member_781: (),
    #[webapi(method = "vertexAttrib4f", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib4f"))]
    member_782: (),
    #[webapi(method = "vertexAttrib4fv", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttrib4fv"))]
    member_783: (),
    #[webapi(method = "vertexAttribI4iv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_784: (),
    #[webapi(method = "vertexAttribI4uiv", length = 2, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_785: (),
    #[webapi(method = "vertexAttribPointer", length = 6, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "vertexAttribPointer"))]
    member_786: (),
    #[webapi(method = "viewport", length = 4, callback = webgl_viewport_callback)]
    member_787: (),
    #[webapi(accessor_property = "drawingBufferFormat", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_788: (),
    #[webapi(method = "drawingBufferStorage", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"))]
    member_789: (),
    #[webapi(method = "makeXRCompatible", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGL2RenderingContext"), returns_promise)]
    member_790: (),
}
