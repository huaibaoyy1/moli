use moli_webapi_declare::v8;

mod global_surface_data_00;
mod global_surface_data_01;

#[derive(Clone, Copy)]
enum GlobalKind {
    Accessor,
    Method,
    Data,
}

#[derive(Clone, Copy)]
struct GlobalSpec {
    name: &'static str,
    enumerable: bool,
    configurable: bool,
    kind: GlobalKind,
    setter: bool,
    length: i32,
}

const SPECS: &[&[GlobalSpec]] = &[
    global_surface_data_00::SPECS,
    global_surface_data_01::SPECS,
];

/// 在已经创建的 Window global object 上补齐浏览器共有的 globalThis 成员。
///
/// # 参数
/// - `scope`：当前 V8 作用域。
/// - `global`：已经创建的 Window global object。
/// # 返回
/// 无返回值；单项 descriptor 安装失败时跳过该成员。
/// # 错误
/// 不主动抛出；V8 单项定义失败不会阻断其他成员安装。
/// # 调用注意事项
/// 必须在 realm bootstrap 期间调用，且不能覆盖已经存在的专用实现。
pub(super) fn install_on_global<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) {
    for specs in SPECS {
        for spec in *specs {
            let Some(key) = v8::String::new(scope, spec.name) else {
                continue;
            };
            if global.has_own_property(scope, key.into()).unwrap_or(false) {
                continue;
            }
            let attributes = global_attributes(*spec);
            match spec.kind {
                GlobalKind::Accessor => {
                    let configuration =
                        v8::NativeDataPropertyConfiguration::new(global_value_getter)
                            .property_attribute(attributes);
                    let configuration = if spec.setter {
                        configuration.setter(global_value_setter)
                    } else {
                        configuration
                    };
                    let _ = global.set_native_data_property_with_configuration(
                        scope,
                        key.into(),
                        configuration,
                    );
                }
                GlobalKind::Method => {
                    let Some(function) = v8::Function::builder(global_method)
                        .length(spec.length)
                        .constructor_behavior(v8::ConstructorBehavior::Throw)
                        .build(scope)
                    else {
                        continue;
                    };
                    let mut descriptor =
                        v8::PropertyDescriptor::new_from_value_writable(function.into(), true);
                    descriptor.set_enumerable(spec.enumerable);
                    descriptor.set_configurable(spec.configurable);
                    let _ = global.define_property(scope, key.into(), &descriptor);
                }
                GlobalKind::Data => {
                    let mut descriptor =
                        v8::PropertyDescriptor::new_from_value_writable(v8::null(scope).into(), true);
                    descriptor.set_enumerable(spec.enumerable);
                    descriptor.set_configurable(spec.configurable);
                    let _ = global.define_property(scope, key.into(), &descriptor);
                }
            }
        }
    }
}

fn global_attributes(spec: GlobalSpec) -> v8::PropertyAttribute {
    let mut attributes = v8::PropertyAttribute::NONE;
    if !spec.enumerable {
        attributes = attributes | v8::PropertyAttribute::DONT_ENUM;
    }
    if !spec.configurable {
        attributes = attributes | v8::PropertyAttribute::DONT_DELETE;
    }
    attributes
}

fn global_value_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    name: v8::Local<'s, v8::Name>,
    _args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if name
        .to_string(scope)
        .is_some_and(|value| value.to_rust_string_lossy(scope) == "styleMedia")
    {
        let style_media = v8::Object::new(scope);
        let type_key = v8::String::new(scope, "type").expect("styleMedia.type key");
        let type_value = v8::String::new(scope, "screen").expect("styleMedia.type value");
        let _ = style_media.define_own_property(
            scope,
            type_key.into(),
            type_value.into(),
            v8::PropertyAttribute::NONE,
        );
        rv.set(style_media.into());
        return;
    }
    if name
        .to_string(scope)
        .is_some_and(|value| value.to_rust_string_lossy(scope) == "cookieStore")
    {
        rv.set(v8::Object::new(scope).into());
        return;
    }
    rv.set(v8::undefined(scope).into());
}

fn global_value_setter<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _name: v8::Local<'s, v8::Name>,
    _value: v8::Local<'s, v8::Value>,
    _args: v8::PropertyCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, ()>,
) {
}

fn global_method<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    rv.set(v8::undefined(scope).into());
}
