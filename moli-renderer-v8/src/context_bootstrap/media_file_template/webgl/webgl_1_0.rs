// 固定安装顺序来自既有已验收表；这里只声明成员，不在 Realm 中重排。
use super::*;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::WebGLRenderingContext, enumerable)]
pub(super) struct WebGl1Part0 {
    #[webapi(accessor_property = "canvas", getter = crate::context_bootstrap::canvas::webgl_canvas_getter_callback)]
    member_0: (),
    #[webapi(accessor_property = "drawingBufferWidth", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_1: (),
    #[webapi(accessor_property = "drawingBufferHeight", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_2: (),
    #[webapi(accessor_property = "drawingBufferColorSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_3: (),
    #[webapi(accessor_property = "unpackColorSpace", getter = crate::context_bootstrap::bulk_surface::bulk_getter_callback, setter = crate::context_bootstrap::bulk_surface::bulk_setter_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_4: (),
    #[webapi(constant = "DEPTH_BUFFER_BIT", value = 0x0100u32, dont_delete)]
    member_5: (),
    #[webapi(constant = "STENCIL_BUFFER_BIT", value = 0x0400u32, dont_delete)]
    member_6: (),
    #[webapi(constant = "COLOR_BUFFER_BIT", value = 0x4000u32, dont_delete)]
    member_7: (),
    #[webapi(constant = "POINTS", value = 0u32, dont_delete)]
    member_8: (),
    #[webapi(constant = "LINES", value = 0x0001u32, dont_delete)]
    member_9: (),
    #[webapi(constant = "LINE_LOOP", value = 0x0002u32, dont_delete)]
    member_10: (),
    #[webapi(constant = "LINE_STRIP", value = 0x0003u32, dont_delete)]
    member_11: (),
    #[webapi(constant = "TRIANGLES", value = 0x0004u32, dont_delete)]
    member_12: (),
    #[webapi(constant = "TRIANGLE_STRIP", value = 0x0005u32, dont_delete)]
    member_13: (),
    #[webapi(constant = "TRIANGLE_FAN", value = 0x0006u32, dont_delete)]
    member_14: (),
    #[webapi(constant = "ZERO", value = 0u32, dont_delete)]
    member_15: (),
    #[webapi(constant = "ONE", value = 0x0001u32, dont_delete)]
    member_16: (),
    #[webapi(constant = "SRC_COLOR", value = 0x0300u32, dont_delete)]
    member_17: (),
    #[webapi(constant = "ONE_MINUS_SRC_COLOR", value = 0x0301u32, dont_delete)]
    member_18: (),
    #[webapi(constant = "SRC_ALPHA", value = 0x0302u32, dont_delete)]
    member_19: (),
    #[webapi(constant = "ONE_MINUS_SRC_ALPHA", value = 0x0303u32, dont_delete)]
    member_20: (),
    #[webapi(constant = "DST_ALPHA", value = 0x0304u32, dont_delete)]
    member_21: (),
    #[webapi(constant = "ONE_MINUS_DST_ALPHA", value = 0x0305u32, dont_delete)]
    member_22: (),
    #[webapi(constant = "DST_COLOR", value = 0x0306u32, dont_delete)]
    member_23: (),
    #[webapi(constant = "ONE_MINUS_DST_COLOR", value = 0x0307u32, dont_delete)]
    member_24: (),
    #[webapi(constant = "SRC_ALPHA_SATURATE", value = 0x0308u32, dont_delete)]
    member_25: (),
    #[webapi(constant = "FUNC_ADD", value = 0x8006u32, dont_delete)]
    member_26: (),
    #[webapi(constant = "BLEND_EQUATION", value = 0x8009u32, dont_delete)]
    member_27: (),
    #[webapi(constant = "BLEND_EQUATION_RGB", value = 0x8009u32, dont_delete)]
    member_28: (),
    #[webapi(constant = "BLEND_EQUATION_ALPHA", value = 0x883Du32, dont_delete)]
    member_29: (),
    #[webapi(constant = "FUNC_SUBTRACT", value = 0x800Au32, dont_delete)]
    member_30: (),
    #[webapi(constant = "FUNC_REVERSE_SUBTRACT", value = 0x800Bu32, dont_delete)]
    member_31: (),
    #[webapi(constant = "BLEND_DST_RGB", value = 0x80C8u32, dont_delete)]
    member_32: (),
    #[webapi(constant = "BLEND_SRC_RGB", value = 0x80C9u32, dont_delete)]
    member_33: (),
    #[webapi(constant = "BLEND_DST_ALPHA", value = 0x80CAu32, dont_delete)]
    member_34: (),
    #[webapi(constant = "BLEND_SRC_ALPHA", value = 0x80CBu32, dont_delete)]
    member_35: (),
    #[webapi(constant = "CONSTANT_COLOR", value = 0x8001u32, dont_delete)]
    member_36: (),
    #[webapi(constant = "ONE_MINUS_CONSTANT_COLOR", value = 0x8002u32, dont_delete)]
    member_37: (),
    #[webapi(constant = "CONSTANT_ALPHA", value = 0x8003u32, dont_delete)]
    member_38: (),
    #[webapi(constant = "ONE_MINUS_CONSTANT_ALPHA", value = 0x8004u32, dont_delete)]
    member_39: (),
    #[webapi(constant = "BLEND_COLOR", value = 0x8005u32, dont_delete)]
    member_40: (),
    #[webapi(constant = "ARRAY_BUFFER", value = 0x8892u32, dont_delete)]
    member_41: (),
    #[webapi(constant = "ELEMENT_ARRAY_BUFFER", value = 0x8893u32, dont_delete)]
    member_42: (),
    #[webapi(constant = "ARRAY_BUFFER_BINDING", value = 0x8894u32, dont_delete)]
    member_43: (),
    #[webapi(constant = "ELEMENT_ARRAY_BUFFER_BINDING", value = 0x8895u32, dont_delete)]
    member_44: (),
    #[webapi(constant = "STREAM_DRAW", value = 0x88E0u32, dont_delete)]
    member_45: (),
    #[webapi(constant = "STATIC_DRAW", value = 0x88E4u32, dont_delete)]
    member_46: (),
    #[webapi(constant = "DYNAMIC_DRAW", value = 0x88E8u32, dont_delete)]
    member_47: (),
    #[webapi(constant = "BUFFER_SIZE", value = 0x8764u32, dont_delete)]
    member_48: (),
    #[webapi(constant = "BUFFER_USAGE", value = 0x8765u32, dont_delete)]
    member_49: (),
    #[webapi(constant = "CURRENT_VERTEX_ATTRIB", value = 0x8626u32, dont_delete)]
    member_50: (),
    #[webapi(constant = "FRONT", value = 0x0404u32, dont_delete)]
    member_51: (),
    #[webapi(constant = "BACK", value = 0x0405u32, dont_delete)]
    member_52: (),
    #[webapi(constant = "FRONT_AND_BACK", value = 0x0408u32, dont_delete)]
    member_53: (),
    #[webapi(constant = "TEXTURE_2D", value = 0x0DE1u32, dont_delete)]
    member_54: (),
    #[webapi(constant = "CULL_FACE", value = 0x0B44u32, dont_delete)]
    member_55: (),
    #[webapi(constant = "BLEND", value = 0x0BE2u32, dont_delete)]
    member_56: (),
    #[webapi(constant = "DITHER", value = 0x0BD0u32, dont_delete)]
    member_57: (),
    #[webapi(constant = "STENCIL_TEST", value = 0x0B90u32, dont_delete)]
    member_58: (),
    #[webapi(constant = "DEPTH_TEST", value = 0x0B71u32, dont_delete)]
    member_59: (),
    #[webapi(constant = "SCISSOR_TEST", value = 0x0C11u32, dont_delete)]
    member_60: (),
    #[webapi(constant = "POLYGON_OFFSET_FILL", value = 0x8037u32, dont_delete)]
    member_61: (),
    #[webapi(constant = "SAMPLE_ALPHA_TO_COVERAGE", value = 0x809Eu32, dont_delete)]
    member_62: (),
    #[webapi(constant = "SAMPLE_COVERAGE", value = 0x80A0u32, dont_delete)]
    member_63: (),
    #[webapi(constant = "NO_ERROR", value = 0u32, dont_delete)]
    member_64: (),
    #[webapi(constant = "INVALID_ENUM", value = 0x0500u32, dont_delete)]
    member_65: (),
    #[webapi(constant = "INVALID_VALUE", value = 0x0501u32, dont_delete)]
    member_66: (),
    #[webapi(constant = "INVALID_OPERATION", value = 0x0502u32, dont_delete)]
    member_67: (),
    #[webapi(constant = "OUT_OF_MEMORY", value = 0x0505u32, dont_delete)]
    member_68: (),
    #[webapi(constant = "CW", value = 0x0900u32, dont_delete)]
    member_69: (),
    #[webapi(constant = "CCW", value = 0x0901u32, dont_delete)]
    member_70: (),
    #[webapi(constant = "LINE_WIDTH", value = 0x0B21u32, dont_delete)]
    member_71: (),
    #[webapi(constant = "ALIASED_POINT_SIZE_RANGE", value = 0x846Du32, dont_delete)]
    member_72: (),
    #[webapi(constant = "ALIASED_LINE_WIDTH_RANGE", value = 0x846Eu32, dont_delete)]
    member_73: (),
    #[webapi(constant = "CULL_FACE_MODE", value = 0x0B45u32, dont_delete)]
    member_74: (),
    #[webapi(constant = "FRONT_FACE", value = 0x0B46u32, dont_delete)]
    member_75: (),
    #[webapi(constant = "DEPTH_RANGE", value = 0x0B70u32, dont_delete)]
    member_76: (),
    #[webapi(constant = "DEPTH_WRITEMASK", value = 0x0B72u32, dont_delete)]
    member_77: (),
    #[webapi(constant = "DEPTH_CLEAR_VALUE", value = 0x0B73u32, dont_delete)]
    member_78: (),
    #[webapi(constant = "DEPTH_FUNC", value = 0x0B74u32, dont_delete)]
    member_79: (),
    #[webapi(constant = "STENCIL_CLEAR_VALUE", value = 0x0B91u32, dont_delete)]
    member_80: (),
    #[webapi(constant = "STENCIL_FUNC", value = 0x0B92u32, dont_delete)]
    member_81: (),
    #[webapi(constant = "STENCIL_FAIL", value = 0x0B94u32, dont_delete)]
    member_82: (),
    #[webapi(constant = "STENCIL_PASS_DEPTH_FAIL", value = 0x0B95u32, dont_delete)]
    member_83: (),
    #[webapi(constant = "STENCIL_PASS_DEPTH_PASS", value = 0x0B96u32, dont_delete)]
    member_84: (),
    #[webapi(constant = "STENCIL_REF", value = 0x0B97u32, dont_delete)]
    member_85: (),
    #[webapi(constant = "STENCIL_VALUE_MASK", value = 0x0B93u32, dont_delete)]
    member_86: (),
    #[webapi(constant = "STENCIL_WRITEMASK", value = 0x0B98u32, dont_delete)]
    member_87: (),
    #[webapi(constant = "STENCIL_BACK_FUNC", value = 0x8800u32, dont_delete)]
    member_88: (),
    #[webapi(constant = "STENCIL_BACK_FAIL", value = 0x8801u32, dont_delete)]
    member_89: (),
    #[webapi(constant = "STENCIL_BACK_PASS_DEPTH_FAIL", value = 0x8802u32, dont_delete)]
    member_90: (),
    #[webapi(constant = "STENCIL_BACK_PASS_DEPTH_PASS", value = 0x8803u32, dont_delete)]
    member_91: (),
    #[webapi(constant = "STENCIL_BACK_REF", value = 0x8CA3u32, dont_delete)]
    member_92: (),
    #[webapi(constant = "STENCIL_BACK_VALUE_MASK", value = 0x8CA4u32, dont_delete)]
    member_93: (),
    #[webapi(constant = "STENCIL_BACK_WRITEMASK", value = 0x8CA5u32, dont_delete)]
    member_94: (),
    #[webapi(constant = "VIEWPORT", value = 0x0BA2u32, dont_delete)]
    member_95: (),
    #[webapi(constant = "SCISSOR_BOX", value = 0x0C10u32, dont_delete)]
    member_96: (),
    #[webapi(constant = "COLOR_CLEAR_VALUE", value = 0x0C22u32, dont_delete)]
    member_97: (),
    #[webapi(constant = "COLOR_WRITEMASK", value = 0x0C23u32, dont_delete)]
    member_98: (),
    #[webapi(constant = "UNPACK_ALIGNMENT", value = 0x0CF5u32, dont_delete)]
    member_99: (),
    #[webapi(constant = "PACK_ALIGNMENT", value = 0x0D05u32, dont_delete)]
    member_100: (),
    #[webapi(constant = "MAX_TEXTURE_SIZE", value = 0x0D33u32, dont_delete)]
    member_101: (),
    #[webapi(constant = "MAX_VIEWPORT_DIMS", value = 0x0D3Au32, dont_delete)]
    member_102: (),
    #[webapi(constant = "SUBPIXEL_BITS", value = 0x0D50u32, dont_delete)]
    member_103: (),
    #[webapi(constant = "RED_BITS", value = 0x0D52u32, dont_delete)]
    member_104: (),
    #[webapi(constant = "GREEN_BITS", value = 0x0D53u32, dont_delete)]
    member_105: (),
    #[webapi(constant = "BLUE_BITS", value = 0x0D54u32, dont_delete)]
    member_106: (),
    #[webapi(constant = "ALPHA_BITS", value = 0x0D55u32, dont_delete)]
    member_107: (),
    #[webapi(constant = "DEPTH_BITS", value = 0x0D56u32, dont_delete)]
    member_108: (),
    #[webapi(constant = "STENCIL_BITS", value = 0x0D57u32, dont_delete)]
    member_109: (),
    #[webapi(constant = "POLYGON_OFFSET_UNITS", value = 0x2A00u32, dont_delete)]
    member_110: (),
    #[webapi(constant = "POLYGON_OFFSET_FACTOR", value = 0x8038u32, dont_delete)]
    member_111: (),
    #[webapi(constant = "TEXTURE_BINDING_2D", value = 0x8069u32, dont_delete)]
    member_112: (),
    #[webapi(constant = "SAMPLE_BUFFERS", value = 0x80A8u32, dont_delete)]
    member_113: (),
    #[webapi(constant = "SAMPLES", value = 0x80A9u32, dont_delete)]
    member_114: (),
    #[webapi(constant = "SAMPLE_COVERAGE_VALUE", value = 0x80AAu32, dont_delete)]
    member_115: (),
    #[webapi(constant = "SAMPLE_COVERAGE_INVERT", value = 0x80ABu32, dont_delete)]
    member_116: (),
    #[webapi(constant = "COMPRESSED_TEXTURE_FORMATS", value = 0x86A3u32, dont_delete)]
    member_117: (),
    #[webapi(constant = "DONT_CARE", value = 0x1100u32, dont_delete)]
    member_118: (),
    #[webapi(constant = "FASTEST", value = 0x1101u32, dont_delete)]
    member_119: (),
    #[webapi(constant = "NICEST", value = 0x1102u32, dont_delete)]
    member_120: (),
    #[webapi(constant = "GENERATE_MIPMAP_HINT", value = 0x8192u32, dont_delete)]
    member_121: (),
    #[webapi(constant = "BYTE", value = 0x1400u32, dont_delete)]
    member_122: (),
    #[webapi(constant = "UNSIGNED_BYTE", value = 0x1401u32, dont_delete)]
    member_123: (),
    #[webapi(constant = "SHORT", value = 0x1402u32, dont_delete)]
    member_124: (),
    #[webapi(constant = "UNSIGNED_SHORT", value = 0x1403u32, dont_delete)]
    member_125: (),
    #[webapi(constant = "INT", value = 0x1404u32, dont_delete)]
    member_126: (),
    #[webapi(constant = "UNSIGNED_INT", value = 0x1405u32, dont_delete)]
    member_127: (),
    #[webapi(constant = "FLOAT", value = 0x1406u32, dont_delete)]
    member_128: (),
    #[webapi(constant = "DEPTH_COMPONENT", value = 0x1902u32, dont_delete)]
    member_129: (),
    #[webapi(constant = "ALPHA", value = 0x1906u32, dont_delete)]
    member_130: (),
    #[webapi(constant = "RGB", value = 0x1907u32, dont_delete)]
    member_131: (),
    #[webapi(constant = "RGBA", value = 0x1908u32, dont_delete)]
    member_132: (),
    #[webapi(constant = "LUMINANCE", value = 0x1909u32, dont_delete)]
    member_133: (),
    #[webapi(constant = "LUMINANCE_ALPHA", value = 0x190Au32, dont_delete)]
    member_134: (),
    #[webapi(constant = "UNSIGNED_SHORT_4_4_4_4", value = 0x8033u32, dont_delete)]
    member_135: (),
    #[webapi(constant = "UNSIGNED_SHORT_5_5_5_1", value = 0x8034u32, dont_delete)]
    member_136: (),
    #[webapi(constant = "UNSIGNED_SHORT_5_6_5", value = 0x8363u32, dont_delete)]
    member_137: (),
    #[webapi(constant = "FRAGMENT_SHADER", value = 0x8B30u32, dont_delete)]
    member_138: (),
    #[webapi(constant = "VERTEX_SHADER", value = 0x8B31u32, dont_delete)]
    member_139: (),
    #[webapi(constant = "MAX_VERTEX_ATTRIBS", value = 0x8869u32, dont_delete)]
    member_140: (),
    #[webapi(
        constant = "MAX_VERTEX_UNIFORM_VECTORS",
        value = 0x8DFBu32,
        dont_delete
    )]
    member_141: (),
    #[webapi(constant = "MAX_VARYING_VECTORS", value = 0x8DFCu32, dont_delete)]
    member_142: (),
    #[webapi(
        constant = "MAX_COMBINED_TEXTURE_IMAGE_UNITS",
        value = 0x8B4Du32,
        dont_delete
    )]
    member_143: (),
    #[webapi(
        constant = "MAX_VERTEX_TEXTURE_IMAGE_UNITS",
        value = 0x8B4Cu32,
        dont_delete
    )]
    member_144: (),
    #[webapi(constant = "MAX_TEXTURE_IMAGE_UNITS", value = 0x8872u32, dont_delete)]
    member_145: (),
    #[webapi(
        constant = "MAX_FRAGMENT_UNIFORM_VECTORS",
        value = 0x8DFDu32,
        dont_delete
    )]
    member_146: (),
    #[webapi(constant = "SHADER_TYPE", value = 0x8B4Fu32, dont_delete)]
    member_147: (),
    #[webapi(constant = "DELETE_STATUS", value = 0x8B80u32, dont_delete)]
    member_148: (),
    #[webapi(constant = "LINK_STATUS", value = 0x8B82u32, dont_delete)]
    member_149: (),
    #[webapi(constant = "VALIDATE_STATUS", value = 0x8B83u32, dont_delete)]
    member_150: (),
    #[webapi(constant = "ATTACHED_SHADERS", value = 0x8B85u32, dont_delete)]
    member_151: (),
    #[webapi(constant = "ACTIVE_UNIFORMS", value = 0x8B86u32, dont_delete)]
    member_152: (),
    #[webapi(constant = "ACTIVE_ATTRIBUTES", value = 0x8B89u32, dont_delete)]
    member_153: (),
    #[webapi(constant = "SHADING_LANGUAGE_VERSION", value = 0x8B8Cu32, dont_delete)]
    member_154: (),
    #[webapi(constant = "CURRENT_PROGRAM", value = 0x8B8Du32, dont_delete)]
    member_155: (),
    #[webapi(constant = "NEVER", value = 0x0200u32, dont_delete)]
    member_156: (),
    #[webapi(constant = "LESS", value = 0x0201u32, dont_delete)]
    member_157: (),
    #[webapi(constant = "EQUAL", value = 0x0202u32, dont_delete)]
    member_158: (),
    #[webapi(constant = "LEQUAL", value = 0x0203u32, dont_delete)]
    member_159: (),
    #[webapi(constant = "GREATER", value = 0x0204u32, dont_delete)]
    member_160: (),
    #[webapi(constant = "NOTEQUAL", value = 0x0205u32, dont_delete)]
    member_161: (),
    #[webapi(constant = "GEQUAL", value = 0x0206u32, dont_delete)]
    member_162: (),
    #[webapi(constant = "ALWAYS", value = 0x0207u32, dont_delete)]
    member_163: (),
    #[webapi(constant = "KEEP", value = 0x1E00u32, dont_delete)]
    member_164: (),
    #[webapi(constant = "REPLACE", value = 0x1E01u32, dont_delete)]
    member_165: (),
    #[webapi(constant = "INCR", value = 0x1E02u32, dont_delete)]
    member_166: (),
    #[webapi(constant = "DECR", value = 0x1E03u32, dont_delete)]
    member_167: (),
    #[webapi(constant = "INVERT", value = 0x150Au32, dont_delete)]
    member_168: (),
    #[webapi(constant = "INCR_WRAP", value = 0x8507u32, dont_delete)]
    member_169: (),
    #[webapi(constant = "DECR_WRAP", value = 0x8508u32, dont_delete)]
    member_170: (),
    #[webapi(constant = "VENDOR", value = 0x1F00u32, dont_delete)]
    member_171: (),
    #[webapi(constant = "RENDERER", value = 0x1F01u32, dont_delete)]
    member_172: (),
    #[webapi(constant = "VERSION", value = 0x1F02u32, dont_delete)]
    member_173: (),
    #[webapi(constant = "NEAREST", value = 0x2600u32, dont_delete)]
    member_174: (),
    #[webapi(constant = "LINEAR", value = 0x2601u32, dont_delete)]
    member_175: (),
    #[webapi(constant = "NEAREST_MIPMAP_NEAREST", value = 0x2700u32, dont_delete)]
    member_176: (),
    #[webapi(constant = "LINEAR_MIPMAP_NEAREST", value = 0x2701u32, dont_delete)]
    member_177: (),
    #[webapi(constant = "NEAREST_MIPMAP_LINEAR", value = 0x2702u32, dont_delete)]
    member_178: (),
    #[webapi(constant = "LINEAR_MIPMAP_LINEAR", value = 0x2703u32, dont_delete)]
    member_179: (),
    #[webapi(constant = "TEXTURE_MAG_FILTER", value = 0x2800u32, dont_delete)]
    member_180: (),
    #[webapi(constant = "TEXTURE_MIN_FILTER", value = 0x2801u32, dont_delete)]
    member_181: (),
    #[webapi(constant = "TEXTURE_WRAP_S", value = 0x2802u32, dont_delete)]
    member_182: (),
    #[webapi(constant = "TEXTURE_WRAP_T", value = 0x2803u32, dont_delete)]
    member_183: (),
    #[webapi(constant = "TEXTURE", value = 0x1702u32, dont_delete)]
    member_184: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP", value = 0x8513u32, dont_delete)]
    member_185: (),
    #[webapi(constant = "TEXTURE_BINDING_CUBE_MAP", value = 0x8514u32, dont_delete)]
    member_186: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_POSITIVE_X", value = 0x8515u32, dont_delete)]
    member_187: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_NEGATIVE_X", value = 0x8516u32, dont_delete)]
    member_188: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_POSITIVE_Y", value = 0x8517u32, dont_delete)]
    member_189: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_NEGATIVE_Y", value = 0x8518u32, dont_delete)]
    member_190: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_POSITIVE_Z", value = 0x8519u32, dont_delete)]
    member_191: (),
    #[webapi(constant = "TEXTURE_CUBE_MAP_NEGATIVE_Z", value = 0x851Au32, dont_delete)]
    member_192: (),
    #[webapi(constant = "MAX_CUBE_MAP_TEXTURE_SIZE", value = 0x851Cu32, dont_delete)]
    member_193: (),
    #[webapi(constant = "TEXTURE0", value = 0x84C0u32, dont_delete)]
    member_194: (),
    #[webapi(constant = "TEXTURE1", value = 0x84C1u32, dont_delete)]
    member_195: (),
    #[webapi(constant = "TEXTURE2", value = 0x84C2u32, dont_delete)]
    member_196: (),
    #[webapi(constant = "TEXTURE3", value = 0x84C3u32, dont_delete)]
    member_197: (),
    #[webapi(constant = "TEXTURE4", value = 0x84C4u32, dont_delete)]
    member_198: (),
    #[webapi(constant = "TEXTURE5", value = 0x84C5u32, dont_delete)]
    member_199: (),
    #[webapi(constant = "TEXTURE6", value = 0x84C6u32, dont_delete)]
    member_200: (),
    #[webapi(constant = "TEXTURE7", value = 0x84C7u32, dont_delete)]
    member_201: (),
    #[webapi(constant = "TEXTURE8", value = 0x84C8u32, dont_delete)]
    member_202: (),
    #[webapi(constant = "TEXTURE9", value = 0x84C9u32, dont_delete)]
    member_203: (),
    #[webapi(constant = "TEXTURE10", value = 0x84CAu32, dont_delete)]
    member_204: (),
    #[webapi(constant = "TEXTURE11", value = 0x84CBu32, dont_delete)]
    member_205: (),
    #[webapi(constant = "TEXTURE12", value = 0x84CCu32, dont_delete)]
    member_206: (),
    #[webapi(constant = "TEXTURE13", value = 0x84CDu32, dont_delete)]
    member_207: (),
    #[webapi(constant = "TEXTURE14", value = 0x84CEu32, dont_delete)]
    member_208: (),
    #[webapi(constant = "TEXTURE15", value = 0x84CFu32, dont_delete)]
    member_209: (),
    #[webapi(constant = "TEXTURE16", value = 0x84D0u32, dont_delete)]
    member_210: (),
    #[webapi(constant = "TEXTURE17", value = 0x84D1u32, dont_delete)]
    member_211: (),
    #[webapi(constant = "TEXTURE18", value = 0x84D2u32, dont_delete)]
    member_212: (),
    #[webapi(constant = "TEXTURE19", value = 0x84D3u32, dont_delete)]
    member_213: (),
    #[webapi(constant = "TEXTURE20", value = 0x84D4u32, dont_delete)]
    member_214: (),
    #[webapi(constant = "TEXTURE21", value = 0x84D5u32, dont_delete)]
    member_215: (),
    #[webapi(constant = "TEXTURE22", value = 0x84D6u32, dont_delete)]
    member_216: (),
    #[webapi(constant = "TEXTURE23", value = 0x84D7u32, dont_delete)]
    member_217: (),
    #[webapi(constant = "TEXTURE24", value = 0x84D8u32, dont_delete)]
    member_218: (),
    #[webapi(constant = "TEXTURE25", value = 0x84D9u32, dont_delete)]
    member_219: (),
    #[webapi(constant = "TEXTURE26", value = 0x84DAu32, dont_delete)]
    member_220: (),
    #[webapi(constant = "TEXTURE27", value = 0x84DBu32, dont_delete)]
    member_221: (),
    #[webapi(constant = "TEXTURE28", value = 0x84DCu32, dont_delete)]
    member_222: (),
    #[webapi(constant = "TEXTURE29", value = 0x84DDu32, dont_delete)]
    member_223: (),
    #[webapi(constant = "TEXTURE30", value = 0x84DEu32, dont_delete)]
    member_224: (),
    #[webapi(constant = "TEXTURE31", value = 0x84DFu32, dont_delete)]
    member_225: (),
    #[webapi(constant = "ACTIVE_TEXTURE", value = 0x84E0u32, dont_delete)]
    member_226: (),
    #[webapi(constant = "REPEAT", value = 0x2901u32, dont_delete)]
    member_227: (),
    #[webapi(constant = "CLAMP_TO_EDGE", value = 0x812Fu32, dont_delete)]
    member_228: (),
    #[webapi(constant = "MIRRORED_REPEAT", value = 0x8370u32, dont_delete)]
    member_229: (),
    #[webapi(constant = "FLOAT_VEC2", value = 0x8B50u32, dont_delete)]
    member_230: (),
    #[webapi(constant = "FLOAT_VEC3", value = 0x8B51u32, dont_delete)]
    member_231: (),
    #[webapi(constant = "FLOAT_VEC4", value = 0x8B52u32, dont_delete)]
    member_232: (),
    #[webapi(constant = "INT_VEC2", value = 0x8B53u32, dont_delete)]
    member_233: (),
    #[webapi(constant = "INT_VEC3", value = 0x8B54u32, dont_delete)]
    member_234: (),
    #[webapi(constant = "INT_VEC4", value = 0x8B55u32, dont_delete)]
    member_235: (),
    #[webapi(constant = "BOOL", value = 0x8B56u32, dont_delete)]
    member_236: (),
    #[webapi(constant = "BOOL_VEC2", value = 0x8B57u32, dont_delete)]
    member_237: (),
    #[webapi(constant = "BOOL_VEC3", value = 0x8B58u32, dont_delete)]
    member_238: (),
    #[webapi(constant = "BOOL_VEC4", value = 0x8B59u32, dont_delete)]
    member_239: (),
    #[webapi(constant = "FLOAT_MAT2", value = 0x8B5Au32, dont_delete)]
    member_240: (),
    #[webapi(constant = "FLOAT_MAT3", value = 0x8B5Bu32, dont_delete)]
    member_241: (),
    #[webapi(constant = "FLOAT_MAT4", value = 0x8B5Cu32, dont_delete)]
    member_242: (),
    #[webapi(constant = "SAMPLER_2D", value = 0x8B5Eu32, dont_delete)]
    member_243: (),
    #[webapi(constant = "SAMPLER_CUBE", value = 0x8B60u32, dont_delete)]
    member_244: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_ENABLED", value = 0x8622u32, dont_delete)]
    member_245: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_SIZE", value = 0x8623u32, dont_delete)]
    member_246: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_STRIDE", value = 0x8624u32, dont_delete)]
    member_247: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_TYPE", value = 0x8625u32, dont_delete)]
    member_248: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_NORMALIZED", value = 0x886Au32, dont_delete)]
    member_249: (),
    #[webapi(constant = "VERTEX_ATTRIB_ARRAY_POINTER", value = 0x8645u32, dont_delete)]
    member_250: (),
    #[webapi(
        constant = "VERTEX_ATTRIB_ARRAY_BUFFER_BINDING",
        value = 0x889Fu32,
        dont_delete
    )]
    member_251: (),
    #[webapi(constant = "IMPLEMENTATION_COLOR_READ_TYPE", value = 0x8B9Au32, dont_delete)]
    member_252: (),
    #[webapi(
        constant = "IMPLEMENTATION_COLOR_READ_FORMAT",
        value = 0x8B9Bu32,
        dont_delete
    )]
    member_253: (),
    #[webapi(constant = "COMPILE_STATUS", value = 0x8B81u32, dont_delete)]
    member_254: (),
    #[webapi(constant = "LOW_FLOAT", value = 0x8DF0u32, dont_delete)]
    member_255: (),
    #[webapi(constant = "MEDIUM_FLOAT", value = 0x8DF1u32, dont_delete)]
    member_256: (),
    #[webapi(constant = "HIGH_FLOAT", value = 0x8DF2u32, dont_delete)]
    member_257: (),
    #[webapi(constant = "LOW_INT", value = 0x8DF3u32, dont_delete)]
    member_258: (),
    #[webapi(constant = "MEDIUM_INT", value = 0x8DF4u32, dont_delete)]
    member_259: (),
    #[webapi(constant = "HIGH_INT", value = 0x8DF5u32, dont_delete)]
    member_260: (),
    #[webapi(constant = "FRAMEBUFFER", value = 0x8D40u32, dont_delete)]
    member_261: (),
    #[webapi(constant = "RENDERBUFFER", value = 0x8D41u32, dont_delete)]
    member_262: (),
    #[webapi(constant = "RGBA4", value = 0x8056u32, dont_delete)]
    member_263: (),
    #[webapi(constant = "RGB5_A1", value = 0x8057u32, dont_delete)]
    member_264: (),
    #[webapi(constant = "RGB565", value = 0x8D62u32, dont_delete)]
    member_265: (),
    #[webapi(constant = "DEPTH_COMPONENT16", value = 0x81A5u32, dont_delete)]
    member_266: (),
    #[webapi(constant = "STENCIL_INDEX8", value = 0x8D48u32, dont_delete)]
    member_267: (),
    #[webapi(constant = "DEPTH_STENCIL", value = 0x84F9u32, dont_delete)]
    member_268: (),
    #[webapi(constant = "RENDERBUFFER_WIDTH", value = 0x8D42u32, dont_delete)]
    member_269: (),
    #[webapi(constant = "RENDERBUFFER_HEIGHT", value = 0x8D43u32, dont_delete)]
    member_270: (),
    #[webapi(constant = "RENDERBUFFER_INTERNAL_FORMAT", value = 0x8D44u32, dont_delete)]
    member_271: (),
    #[webapi(constant = "RENDERBUFFER_RED_SIZE", value = 0x8D50u32, dont_delete)]
    member_272: (),
    #[webapi(constant = "RENDERBUFFER_GREEN_SIZE", value = 0x8D51u32, dont_delete)]
    member_273: (),
    #[webapi(constant = "RENDERBUFFER_BLUE_SIZE", value = 0x8D52u32, dont_delete)]
    member_274: (),
    #[webapi(constant = "RENDERBUFFER_ALPHA_SIZE", value = 0x8D53u32, dont_delete)]
    member_275: (),
    #[webapi(constant = "RENDERBUFFER_DEPTH_SIZE", value = 0x8D54u32, dont_delete)]
    member_276: (),
    #[webapi(constant = "RENDERBUFFER_STENCIL_SIZE", value = 0x8D55u32, dont_delete)]
    member_277: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE",
        value = 0x8CD0u32,
        dont_delete
    )]
    member_278: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_OBJECT_NAME",
        value = 0x8CD1u32,
        dont_delete
    )]
    member_279: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_TEXTURE_LEVEL",
        value = 0x8CD2u32,
        dont_delete
    )]
    member_280: (),
    #[webapi(
        constant = "FRAMEBUFFER_ATTACHMENT_TEXTURE_CUBE_MAP_FACE",
        value = 0x8CD3u32,
        dont_delete
    )]
    member_281: (),
    #[webapi(constant = "COLOR_ATTACHMENT0", value = 0x8CE0u32, dont_delete)]
    member_282: (),
    #[webapi(constant = "DEPTH_ATTACHMENT", value = 0x8D00u32, dont_delete)]
    member_283: (),
    #[webapi(constant = "STENCIL_ATTACHMENT", value = 0x8D20u32, dont_delete)]
    member_284: (),
    #[webapi(constant = "DEPTH_STENCIL_ATTACHMENT", value = 0x821Au32, dont_delete)]
    member_285: (),
    #[webapi(constant = "NONE", value = 0u32, dont_delete)]
    member_286: (),
    #[webapi(constant = "FRAMEBUFFER_COMPLETE", value = 0x8CD5u32, dont_delete)]
    member_287: (),
    #[webapi(
        constant = "FRAMEBUFFER_INCOMPLETE_ATTACHMENT",
        value = 0x8CD6u32,
        dont_delete
    )]
    member_288: (),
    #[webapi(
        constant = "FRAMEBUFFER_INCOMPLETE_MISSING_ATTACHMENT",
        value = 0x8CD7u32,
        dont_delete
    )]
    member_289: (),
    #[webapi(
        constant = "FRAMEBUFFER_INCOMPLETE_DIMENSIONS",
        value = 0x8CD9u32,
        dont_delete
    )]
    member_290: (),
    #[webapi(constant = "FRAMEBUFFER_UNSUPPORTED", value = 0x8CDDu32, dont_delete)]
    member_291: (),
    #[webapi(constant = "FRAMEBUFFER_BINDING", value = 0x8CA6u32, dont_delete)]
    member_292: (),
    #[webapi(constant = "RENDERBUFFER_BINDING", value = 0x8CA7u32, dont_delete)]
    member_293: (),
    #[webapi(constant = "MAX_RENDERBUFFER_SIZE", value = 0x84E8u32, dont_delete)]
    member_294: (),
    #[webapi(constant = "INVALID_FRAMEBUFFER_OPERATION", value = 0x0506u32, dont_delete)]
    member_295: (),
    #[webapi(constant = "UNPACK_FLIP_Y_WEBGL", value = 0x9240u32, dont_delete)]
    member_296: (),
    #[webapi(constant = "UNPACK_PREMULTIPLY_ALPHA_WEBGL", value = 0x9241u32, dont_delete)]
    member_297: (),
    #[webapi(constant = "CONTEXT_LOST_WEBGL", value = 0x9242u32, dont_delete)]
    member_298: (),
    #[webapi(
        constant = "UNPACK_COLORSPACE_CONVERSION_WEBGL",
        value = 0x9243u32,
        dont_delete
    )]
    member_299: (),
    #[webapi(constant = "BROWSER_DEFAULT_WEBGL", value = 0x9244u32, dont_delete)]
    member_300: (),
    #[webapi(method = "activeTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "activeTexture"))]
    member_301: (),
    #[webapi(method = "attachShader", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "attachShader"))]
    member_302: (),
    #[webapi(method = "bindAttribLocation", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindAttribLocation"))]
    member_303: (),
    #[webapi(method = "bindRenderbuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindRenderbuffer"))]
    member_304: (),
    #[webapi(method = "blendColor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendColor"))]
    member_305: (),
    #[webapi(method = "blendEquation", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendEquation"))]
    member_306: (),
    #[webapi(method = "blendEquationSeparate", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendEquationSeparate"))]
    member_307: (),
    #[webapi(method = "blendFunc", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendFunc"))]
    member_308: (),
    #[webapi(method = "blendFuncSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "blendFuncSeparate"))]
    member_309: (),
    #[webapi(method = "bufferData", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bufferData"))]
    member_310: (),
    #[webapi(method = "bufferSubData", length = 3, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_311: (),
    #[webapi(method = "checkFramebufferStatus", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "checkFramebufferStatus"))]
    member_312: (),
    #[webapi(method = "compileShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "compileShader"))]
    member_313: (),
    #[webapi(method = "compressedTexImage2D", length = 7, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_314: (),
    #[webapi(method = "compressedTexSubImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_315: (),
    #[webapi(method = "copyTexImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_316: (),
    #[webapi(method = "copyTexSubImage2D", length = 8, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_317: (),
    #[webapi(method = "createBuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createBuffer"))]
    member_318: (),
    #[webapi(method = "createFramebuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createFramebuffer"))]
    member_319: (),
    #[webapi(method = "createProgram", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createProgram"))]
    member_320: (),
    #[webapi(method = "createRenderbuffer", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createRenderbuffer"))]
    member_321: (),
    #[webapi(method = "createShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createShader"))]
    member_322: (),
    #[webapi(method = "createTexture", length = 0, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "createTexture"))]
    member_323: (),
    #[webapi(method = "cullFace", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "cullFace"))]
    member_324: (),
    #[webapi(method = "deleteBuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteBuffer"))]
    member_325: (),
    #[webapi(method = "deleteFramebuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteFramebuffer"))]
    member_326: (),
    #[webapi(method = "deleteProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteProgram"))]
    member_327: (),
    #[webapi(method = "deleteRenderbuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteRenderbuffer"))]
    member_328: (),
    #[webapi(method = "deleteShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteShader"))]
    member_329: (),
    #[webapi(method = "deleteTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "deleteTexture"))]
    member_330: (),
    #[webapi(method = "depthFunc", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthFunc"))]
    member_331: (),
    #[webapi(method = "depthMask", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthMask"))]
    member_332: (),
    #[webapi(method = "depthRange", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "depthRange"))]
    member_333: (),
    #[webapi(method = "detachShader", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "detachShader"))]
    member_334: (),
    #[webapi(method = "disable", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "disable"))]
    member_335: (),
    #[webapi(method = "enable", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "enable"))]
    member_336: (),
    #[webapi(method = "finish", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_337: (),
    #[webapi(method = "flush", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_338: (),
    #[webapi(method = "framebufferRenderbuffer", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "framebufferRenderbuffer"))]
    member_339: (),
    #[webapi(method = "framebufferTexture2D", length = 5, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "framebufferTexture2D"))]
    member_340: (),
    #[webapi(method = "frontFace", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "frontFace"))]
    member_341: (),
    #[webapi(method = "generateMipmap", length = 1, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_342: (),
    #[webapi(method = "getActiveAttrib", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getActiveAttrib"))]
    member_343: (),
    #[webapi(method = "getActiveUniform", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getActiveUniform"))]
    member_344: (),
    #[webapi(method = "getAttachedShaders", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getAttachedShaders"))]
    member_345: (),
    #[webapi(method = "getAttribLocation", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getAttribLocation"))]
    member_346: (),
    #[webapi(method = "getBufferParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getBufferParameter"))]
    member_347: (),
    #[webapi(method = "getContextAttributes", length = 0, callback = webgl_get_context_attributes_callback)]
    member_348: (),
    #[webapi(method = "getError", length = 0, callback = webgl_get_error_callback)]
    member_349: (),
    #[webapi(method = "getExtension", length = 1, callback = webgl_get_extension_callback)]
    member_350: (),
    #[webapi(method = "getFramebufferAttachmentParameter", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getFramebufferAttachmentParameter"))]
    member_351: (),
    #[webapi(method = "getParameter", length = 1, callback = webgl_get_parameter_callback)]
    member_352: (),
    #[webapi(method = "getProgramInfoLog", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getProgramInfoLog"))]
    member_353: (),
    #[webapi(method = "getProgramParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getProgramParameter"))]
    member_354: (),
    #[webapi(method = "getRenderbufferParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getRenderbufferParameter"))]
    member_355: (),
    #[webapi(method = "getShaderInfoLog", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderInfoLog"))]
    member_356: (),
    #[webapi(method = "getShaderParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderParameter"))]
    member_357: (),
    #[webapi(method = "getShaderPrecisionFormat", length = 2, callback = webgl_get_shader_precision_format_callback)]
    member_358: (),
    #[webapi(method = "getShaderSource", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getShaderSource"))]
    member_359: (),
    #[webapi(method = "getSupportedExtensions", length = 0, callback = webgl_get_supported_extensions_callback)]
    member_360: (),
    #[webapi(method = "getTexParameter", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getTexParameter"))]
    member_361: (),
    #[webapi(method = "getUniform", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getUniform"))]
    member_362: (),
    #[webapi(method = "getUniformLocation", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getUniformLocation"))]
    member_363: (),
    #[webapi(method = "getVertexAttrib", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getVertexAttrib"))]
    member_364: (),
    #[webapi(method = "getVertexAttribOffset", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "getVertexAttribOffset"))]
    member_365: (),
    #[webapi(method = "hint", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "hint"))]
    member_366: (),
    #[webapi(method = "isBuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isBuffer"))]
    member_367: (),
    #[webapi(method = "isContextLost", length = 0, callback = webgl_is_context_lost_callback)]
    member_368: (),
    #[webapi(method = "isEnabled", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isEnabled"))]
    member_369: (),
    #[webapi(method = "isFramebuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isFramebuffer"))]
    member_370: (),
    #[webapi(method = "isProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isProgram"))]
    member_371: (),
    #[webapi(method = "isRenderbuffer", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isRenderbuffer"))]
    member_372: (),
    #[webapi(method = "isShader", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isShader"))]
    member_373: (),
    #[webapi(method = "isTexture", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "isTexture"))]
    member_374: (),
    #[webapi(method = "lineWidth", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "lineWidth"))]
    member_375: (),
    #[webapi(method = "linkProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "linkProgram"))]
    member_376: (),
    #[webapi(method = "pixelStorei", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "pixelStorei"))]
    member_377: (),
    #[webapi(method = "polygonOffset", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "polygonOffset"))]
    member_378: (),
    #[webapi(method = "readPixels", length = 7, callback = crate::context_bootstrap::media_file_template::webgl_read_pixels_callback)]
    member_379: (),
    #[webapi(method = "renderbufferStorage", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "renderbufferStorage"))]
    member_380: (),
    #[webapi(method = "sampleCoverage", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "sampleCoverage"))]
    member_381: (),
    #[webapi(method = "shaderSource", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "shaderSource"))]
    member_382: (),
    #[webapi(method = "stencilFunc", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilFunc"))]
    member_383: (),
    #[webapi(method = "stencilFuncSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilFuncSeparate"))]
    member_384: (),
    #[webapi(method = "stencilMask", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilMask"))]
    member_385: (),
    #[webapi(method = "stencilMaskSeparate", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilMaskSeparate"))]
    member_386: (),
    #[webapi(method = "stencilOp", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilOp"))]
    member_387: (),
    #[webapi(method = "stencilOpSeparate", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "stencilOpSeparate"))]
    member_388: (),
    #[webapi(method = "texImage2D", length = 6, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_389: (),
    #[webapi(method = "texParameterf", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "texParameterf"))]
    member_390: (),
    #[webapi(method = "texParameteri", length = 3, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "texParameteri"))]
    member_391: (),
    #[webapi(method = "texSubImage2D", length = 7, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "WebGLRenderingContext"))]
    member_392: (),
    #[webapi(method = "useProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "useProgram"))]
    member_393: (),
    #[webapi(method = "validateProgram", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "validateProgram"))]
    member_394: (),
    #[webapi(method = "bindBuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindBuffer"))]
    member_395: (),
    #[webapi(method = "bindFramebuffer", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindFramebuffer"))]
    member_396: (),
    #[webapi(method = "bindTexture", length = 2, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "bindTexture"))]
    member_397: (),
    #[webapi(method = "clear", length = 1, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clear"))]
    member_398: (),
    #[webapi(method = "clearColor", length = 4, callback = crate::context_bootstrap::canvas::webgl_state_method_callback, data = crate::context_bootstrap::canvas::webgl_method_data(scope, "clearColor"))]
    member_399: (),
}
