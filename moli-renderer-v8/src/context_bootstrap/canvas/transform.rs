//! WebIDL conversion and DOMMatrix2DInit alias validation for Canvas transforms.

use crate::{util::throw_type_error, webidl};

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "DOMMatrix2DInit")]
struct TransformInit {
    a: Option<f64>,
    b: Option<f64>,
    c: Option<f64>,
    d: Option<f64>,
    e: Option<f64>,
    f: Option<f64>,
    m11: Option<f64>,
    m12: Option<f64>,
    m21: Option<f64>,
    m22: Option<f64>,
    m41: Option<f64>,
    m42: Option<f64>,
}

/// `DOMMatrixInit` 自己的成员；画布变换只用来校验，不参与计算。
#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "DOMMatrixInit")]
struct TransformInit3d {
    #[webidl(name = "is2D")]
    is_2d: Option<bool>,
    m13: Option<f64>,
    m14: Option<f64>,
    m23: Option<f64>,
    m24: Option<f64>,
    m31: Option<f64>,
    m32: Option<f64>,
    m33: Option<f64>,
    m34: Option<f64>,
    m43: Option<f64>,
    m44: Option<f64>,
}

impl TransformInit3d {
    /// 声明为二维却带有三维分量。
    fn contradicts_2d(&self) -> bool {
        let zero = [self.m13, self.m14, self.m23, self.m24, self.m31, self.m32, self.m34, self.m43];
        self.is_2d == Some(true)
            && (zero.into_iter().flatten().any(|value| value != 0.0) || [self.m33, self.m44].into_iter().flatten().any(|value| value != 1.0))
    }
}

pub(super) fn transform_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    prefix: &'static str,
) -> Option<[f64; 6]> {
    if args.length() < 6 {
        throw_type_error(scope, &format!("6 arguments required, but only {} present.", args.length()));
        return None;
    }
    let mut values = [0.0; 6];
    for (index, value) in values.iter_mut().enumerate() {
        match webidl::argument::<webidl::UnrestrictedDouble>(
            scope,
            args,
            index as i32,
            webidl::Context::argument(prefix, index + 1),
        ) {
            Ok(parsed) => *value = parsed.0,
            Err(error) => {
                webidl::throw_error(scope, &error);
                return None;
            }
        }
    }
    Some(values)
}

pub(super) fn set_transform_arguments<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
) -> Option<[f64; 6]> {
    const PREFIX: &str = "CanvasRenderingContext2D.setTransform";
    if args.length() >= 6 {
        return transform_arguments(scope, args, PREFIX);
    }
    transform_init(scope, args.get(0), PREFIX)
}

/// `CanvasPattern.setTransform()`。画布不真实绘制，参数校验后不再使用。
pub(in crate::context_bootstrap) fn canvas_pattern_set_transform_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, _rv: v8::ReturnValue<'s, v8::Value>) {
    let _ = transform_init(scope, args.get(0), "CanvasPattern.setTransform");
}

/// 解析变换字典：画布上下文按 `DOMMatrixInit`，其余按 `DOMMatrix2DInit`；缺省为单位矩阵，别名冲突或转换失败已抛出异常时返回 None。
pub(super) fn transform_init<'s>(scope: &mut v8::PinScope<'s, '_>, value: v8::Local<'s, v8::Value>, prefix: &'static str) -> Option<[f64; 6]> {
    // `setTransform` 声明的参数是 `DOMMatrixInit`，只有成员按 `DOMMatrix2DInit` 报错。
    if prefix.ends_with(".setTransform") && !value.is_null_or_undefined() && !value.is_object() {
        let dictionary = if prefix.starts_with("CanvasPattern") { "DOMMatrix2DInit" } else { "DOMMatrixInit" };
        throw_type_error(scope, &format!("The provided value is not of type '{dictionary}'."));
        return None;
    }
    let init = match webidl::parse_dictionary::<TransformInit>(
        scope,
        value,
        webidl::Context::argument(prefix, 1),
    ) {
        Ok(init) => init.unwrap_or_default(),
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    let is_context = prefix.starts_with("CanvasRenderingContext2D");
    let init_3d = if is_context {
        match webidl::parse_dictionary::<TransformInit3d>(scope, value, webidl::Context::argument(prefix, 1)) {
            Ok(init) => init.unwrap_or_default(),
            Err(error) => {
                webidl::throw_error(scope, &error);
                return None;
            }
        }
    } else {
        TransformInit3d::default()
    };
    let pairs = [
        (init.a, init.m11, 1.0),
        (init.b, init.m12, 0.0),
        (init.c, init.m21, 0.0),
        (init.d, init.m22, 1.0),
        (init.e, init.m41, 0.0),
        (init.f, init.m42, 0.0),
    ];
    let mut values = [0.0; 6];
    for (value, (alias, component, default)) in values.iter_mut().zip(pairs) {
        if let (Some(a), Some(b)) = (alias, component)
            && a != b
            && !(a.is_nan() && b.is_nan())
        {
            throw_type_error(scope, "Property mismatch on matrix initialization.");
            return None;
        }
        *value = alias.or(component).unwrap_or(default);
    }
    if init_3d.contradicts_2d() {
        throw_type_error(scope, "The is2D member is set to true but the input matrix is a 3d matrix.");
        return None;
    }
    Some(values)
}
