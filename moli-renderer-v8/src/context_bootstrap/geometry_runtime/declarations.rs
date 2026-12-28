const DOM_POINT_X_SLOT: &str = "__moliDomPointX";
const DOM_POINT_Y_SLOT: &str = "__moliDomPointY";
const DOM_POINT_Z_SLOT: &str = "__moliDomPointZ";
const DOM_POINT_W_SLOT: &str = "__moliDomPointW";

const DOM_MATRIX_M11_SLOT: &str = "__moliDomMatrixM11";
const DOM_MATRIX_M12_SLOT: &str = "__moliDomMatrixM12";
const DOM_MATRIX_M13_SLOT: &str = "__moliDomMatrixM13";
const DOM_MATRIX_M14_SLOT: &str = "__moliDomMatrixM14";
const DOM_MATRIX_M21_SLOT: &str = "__moliDomMatrixM21";
const DOM_MATRIX_M22_SLOT: &str = "__moliDomMatrixM22";
const DOM_MATRIX_M23_SLOT: &str = "__moliDomMatrixM23";
const DOM_MATRIX_M24_SLOT: &str = "__moliDomMatrixM24";
const DOM_MATRIX_M31_SLOT: &str = "__moliDomMatrixM31";
const DOM_MATRIX_M32_SLOT: &str = "__moliDomMatrixM32";
const DOM_MATRIX_M33_SLOT: &str = "__moliDomMatrixM33";
const DOM_MATRIX_M34_SLOT: &str = "__moliDomMatrixM34";
const DOM_MATRIX_M41_SLOT: &str = "__moliDomMatrixM41";
const DOM_MATRIX_M42_SLOT: &str = "__moliDomMatrixM42";
const DOM_MATRIX_M43_SLOT: &str = "__moliDomMatrixM43";
const DOM_MATRIX_M44_SLOT: &str = "__moliDomMatrixM44";
const DOM_MATRIX_TYPED_ARRAY_LENGTH: usize = DOM_MATRIX_COMPONENT_COUNT;

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::DOMPoint, fallback_to_string_tag = "DOMPoint")]
struct DomPointObjectDeclaration {
    #[webapi(slot = DOM_POINT_X_SLOT)]
    x: f64,
    #[webapi(slot = DOM_POINT_Y_SLOT)]
    y: f64,
    #[webapi(slot = DOM_POINT_Z_SLOT)]
    z: f64,
    #[webapi(slot = DOM_POINT_W_SLOT)]
    w: f64,
}

macro_rules! dom_matrix_object_declaration {
    ($name:ident, $interface:ident) => {
        #[derive(WebApiObject)]
        #[webapi(
                    interface = web_api_interfaces::$interface,
                    fallback_to_string_tag = <web_api_interfaces::$interface>::DESCRIPTOR.name()
                )]
        struct $name {
            #[webapi(slot = DOM_MATRIX_M11_SLOT)]
            m11: f64,
            #[webapi(slot = DOM_MATRIX_M12_SLOT)]
            m12: f64,
            #[webapi(slot = DOM_MATRIX_M13_SLOT)]
            m13: f64,
            #[webapi(slot = DOM_MATRIX_M14_SLOT)]
            m14: f64,
            #[webapi(slot = DOM_MATRIX_M21_SLOT)]
            m21: f64,
            #[webapi(slot = DOM_MATRIX_M22_SLOT)]
            m22: f64,
            #[webapi(slot = DOM_MATRIX_M23_SLOT)]
            m23: f64,
            #[webapi(slot = DOM_MATRIX_M24_SLOT)]
            m24: f64,
            #[webapi(slot = DOM_MATRIX_M31_SLOT)]
            m31: f64,
            #[webapi(slot = DOM_MATRIX_M32_SLOT)]
            m32: f64,
            #[webapi(slot = DOM_MATRIX_M33_SLOT)]
            m33: f64,
            #[webapi(slot = DOM_MATRIX_M34_SLOT)]
            m34: f64,
            #[webapi(slot = DOM_MATRIX_M41_SLOT)]
            m41: f64,
            #[webapi(slot = DOM_MATRIX_M42_SLOT)]
            m42: f64,
            #[webapi(slot = DOM_MATRIX_M43_SLOT)]
            m43: f64,
            #[webapi(slot = DOM_MATRIX_M44_SLOT)]
            m44: f64,
        }

        impl $name {
            fn from_components(components: DomMatrixComponents) -> Self {
                Self {
                    m11: components.m11,
                    m12: components.m12,
                    m13: components.m13,
                    m14: components.m14,
                    m21: components.m21,
                    m22: components.m22,
                    m23: components.m23,
                    m24: components.m24,
                    m31: components.m31,
                    m32: components.m32,
                    m33: components.m33,
                    m34: components.m34,
                    m41: components.m41,
                    m42: components.m42,
                    m43: components.m43,
                    m44: components.m44,
                }
            }

            fn identity() -> Self {
                Self::from_components(DomMatrixComponents::identity())
            }
        }
    };
}

dom_matrix_object_declaration!(DomMatrixObjectDeclaration, DOMMatrix);
dom_matrix_object_declaration!(DomMatrixReadOnlyObjectDeclaration, DOMMatrixReadOnly);

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct DomPointJsonDeclaration {
    x: f64,
    y: f64,
    z: f64,
    w: f64,
}

#[derive(WebApiObject)]
#[webapi(plain, data_properties, enumerable)]
struct DomMatrixJsonDeclaration {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
    m11: f64,
    m12: f64,
    m13: f64,
    m14: f64,
    m21: f64,
    m22: f64,
    m23: f64,
    m24: f64,
    m31: f64,
    m32: f64,
    m33: f64,
    m34: f64,
    m41: f64,
    m42: f64,
    m43: f64,
    m44: f64,
    is_2d: bool,
    is_identity: bool,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMPoint)]
struct DomPointPrototypeAccessorsDeclaration {
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        setter = dom_point_setter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    x: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        setter = dom_point_setter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    y: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        setter = dom_point_setter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    z: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        setter = dom_point_setter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    w: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMPointReadOnly)]
struct DomPointReadOnlyPrototypeDeclaration {
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        data = callback_data_index_value(scope, 0),
        enumerable
    )]
    x: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        data = callback_data_index_value(scope, 1),
        enumerable
    )]
    y: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        data = callback_data_index_value(scope, 2),
        enumerable
    )]
    z: (),
    #[webapi(
        accessor_property,
        getter = dom_point_getter_callback,
        data = callback_data_index_value(scope, 3),
        enumerable
    )]
    w: (),
    #[webapi(method = "matrixTransform", length = 0, callback = crate::context_bootstrap::bulk_surface::bulk_method_callback, data = crate::util::v8str(scope, "DOMPointReadOnly"), enumerable)]
    matrix_transform: (),
    #[webapi(method = "toJSON", enumerable, callback = dom_point_to_json_callback)]
    to_json: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMPointReadOnly, enumerable)]
struct DomPointReadOnlyConstructorDeclaration {
    #[webapi(static_method = "fromPoint", length = 0, callback = crate::context_bootstrap::constructors::data_objects::dom_point_read_only_from_point_callback)]
    from_point: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMPoint, enumerable)]
struct DomPointConstructorDeclaration {
    #[webapi(static_method = "fromPoint", length = 0, callback = dom_point_from_point_callback)]
    from_point: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMMatrixReadOnly, enumerable)]
struct DomMatrixReadOnlyPrototypeDeclaration {
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 0), enumerable)]
    a: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 1), enumerable)]
    b: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 2), enumerable)]
    c: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 3), enumerable)]
    d: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 4), enumerable)]
    e: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 5), enumerable)]
    f: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 6), enumerable)]
    m11: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 7), enumerable)]
    m12: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 8), enumerable)]
    m13: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 9), enumerable)]
    m14: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 10), enumerable)]
    m21: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 11), enumerable)]
    m22: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 12), enumerable)]
    m23: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 13), enumerable)]
    m24: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 14), enumerable)]
    m31: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 15), enumerable)]
    m32: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 16), enumerable)]
    m33: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 17), enumerable)]
    m34: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 18), enumerable)]
    m41: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 19), enumerable)]
    m42: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 20), enumerable)]
    m43: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 21), enumerable)]
    m44: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 22), enumerable)]
    is_2d: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, data = callback_data_index_value(scope, 23), enumerable)]
    is_identity: (),
    #[webapi(method = "flipX", callback = dom_matrix_flip_x_callback)]
    flip_x: (),
    #[webapi(method = "flipY", callback = dom_matrix_flip_y_callback)]
    flip_y: (),
    #[webapi(method = "inverse", callback = dom_matrix_inverse_callback)]
    inverse: (),
    #[webapi(method = "multiply", callback = dom_matrix_multiply_callback)]
    multiply: (),
    #[webapi(method = "rotate", callback = dom_matrix_rotate_callback)]
    rotate: (),
    #[webapi(method = "rotateAxisAngle", callback = dom_matrix_rotate_axis_angle_callback)]
    rotate_axis_angle: (),
    #[webapi(method = "rotateFromVector", callback = dom_matrix_rotate_from_vector_callback)]
    rotate_from_vector: (),
    #[webapi(method = "scale", callback = dom_matrix_scale_callback)]
    scale: (),
    #[webapi(method = "scale3d", callback = dom_matrix_scale_3d_callback)]
    scale_3d: (),
    #[webapi(method = "scaleNonUniform", callback = dom_matrix_scale_non_uniform_callback)]
    scale_non_uniform: (),
    #[webapi(method = "skewX", callback = dom_matrix_skew_x_callback)]
    skew_x: (),
    #[webapi(method = "skewY", callback = dom_matrix_skew_y_callback)]
    skew_y: (),
    #[webapi(method = "toFloat32Array", callback = dom_matrix_to_float32_array_callback)]
    to_float32_array: (),
    #[webapi(method = "toFloat64Array", callback = dom_matrix_to_float64_array_callback)]
    to_float64_array: (),
    #[webapi(method = "toJSON", enumerable, callback = dom_matrix_to_json_callback)]
    to_json: (),
    #[webapi(method = "transformPoint", callback = dom_matrix_transform_point_callback)]
    transform_point: (),
    #[webapi(method = "translate", callback = dom_matrix_translate_callback)]
    translate: (),
    #[webapi(method = "toString", callback = dom_matrix_to_string_callback)]
    to_string: (), 
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMMatrixReadOnly, enumerable)]
struct DomMatrixReadOnlyConstructorDeclaration {
    #[webapi(
        static_method = "fromFloat32Array",
        length = 1,
        callback = dom_matrix_readonly_from_float32_array_callback
    )]
    from_float32_array: (),
    #[webapi(
        static_method = "fromFloat64Array",
        length = 1,
        callback = dom_matrix_readonly_from_float64_array_callback
    )]
    from_float64_array: (),
    #[webapi(
        static_method = "fromMatrix",
        length = 0,
        callback = dom_matrix_readonly_from_matrix_callback
    )]
    from_matrix: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMMatrix, enumerable)]
struct DomMatrixPrototypeDeclaration {
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 0), enumerable)]
    a: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 1), enumerable)]
    b: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 2), enumerable)]
    c: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 3), enumerable)]
    d: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 4), enumerable)]
    e: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 5), enumerable)]
    f: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 6), enumerable)]
    m11: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 7), enumerable)]
    m12: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 8), enumerable)]
    m13: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 9), enumerable)]
    m14: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 10), enumerable)]
    m21: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 11), enumerable)]
    m22: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 12), enumerable)]
    m23: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 13), enumerable)]
    m24: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 14), enumerable)]
    m31: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 15), enumerable)]
    m32: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 16), enumerable)]
    m33: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 17), enumerable)]
    m34: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 18), enumerable)]
    m41: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 19), enumerable)]
    m42: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 20), enumerable)]
    m43: (),
    #[webapi(accessor_property, getter = dom_matrix_getter_callback, setter = dom_matrix_setter_callback, data = callback_data_index_value(scope, 21), enumerable)]
    m44: (),
    #[webapi(method = "invertSelf", callback = dom_matrix_invert_self_callback)]
    invert_self: (),
    #[webapi(method = "multiplySelf", callback = dom_matrix_multiply_self_callback)]
    multiply_self: (),
    #[webapi(method = "preMultiplySelf", callback = dom_matrix_pre_multiply_self_callback)]
    pre_multiply_self: (),
    #[webapi(
        method = "rotateAxisAngleSelf",
        callback = dom_matrix_rotate_axis_angle_self_callback
    )]
    rotate_axis_angle_self: (),
    #[webapi(
        method = "rotateFromVectorSelf",
        callback = dom_matrix_rotate_from_vector_self_callback
    )]
    rotate_from_vector_self: (),
    #[webapi(method = "rotateSelf", callback = dom_matrix_rotate_self_callback)]
    rotate_self: (),
    #[webapi(method = "scale3dSelf", callback = dom_matrix_scale_3d_self_callback)]
    scale_3d_self: (),
    #[webapi(method = "scaleSelf", callback = dom_matrix_scale_self_callback)]
    scale_self: (),
    #[webapi(method = "skewXSelf", callback = dom_matrix_skew_x_self_callback)]
    skew_x_self: (),
    #[webapi(method = "skewYSelf", callback = dom_matrix_skew_y_self_callback)]
    skew_y_self: (),
    #[webapi(method = "translateSelf", callback = dom_matrix_translate_self_callback)]
    translate_self: (),
    #[webapi(method = "setMatrixValue", length = 1, callback = dom_matrix_set_matrix_value_callback)]
    set_matrix_value: (), 
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::DOMMatrix, enumerable)]
struct DomMatrixConstructorDeclaration {
    #[webapi(
        static_method = "fromFloat32Array",
        length = 1,
        callback = dom_matrix_from_float32_array_callback
    )]
    from_float32_array: (),
    #[webapi(
        static_method = "fromFloat64Array",
        length = 1,
        callback = dom_matrix_from_float64_array_callback
    )]
    from_float64_array: (),
    #[webapi(
        static_method = "fromMatrix",
        length = 0,
        callback = dom_matrix_from_matrix_callback
    )]
    from_matrix: (),
}

#[derive(Clone, Copy, webidl::WebIdlDictionary)]
#[webidl(prefix = "DOMPointInit")]
pub(super) struct DomPointInit {
    // 按 WebIDL 的字母序读取。
    #[webidl(default = 1.0)]
    pub(super) w: f64,
    #[webidl(default = 0.0)]
    pub(super) x: f64,
    #[webidl(default = 0.0)]
    pub(super) y: f64,
    #[webidl(default = 0.0)]
    pub(super) z: f64,
}

impl Default for DomPointInit {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }
}
