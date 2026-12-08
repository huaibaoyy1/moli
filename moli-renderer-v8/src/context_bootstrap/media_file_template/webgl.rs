use super::*;

mod webgl_1_0;
mod webgl_1_1;
mod webgl_2_0;
mod webgl_2_1;

/// 参数 scope/template/name 为当前模板及接口名；按源码顺序安装构造器和原型成员，无返回值。
/// 不读取 Realm 对象、不重排；常量直接不可配置。V8 分配失败沿用声明层错误处理。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    let prototype = template.prototype_template(scope);
    match name {
        "WebGLRenderingContext" => {
            webgl_1_0::WebGl1Part0::initialize_template(scope, template);
            webgl_1_1::WebGl1Part1::initialize_template(scope, template);
            webgl_1_0::WebGl1Part0::initialize_prototype_template(scope, prototype);
            webgl_1_1::WebGl1Part1::initialize_prototype_template(scope, prototype);
        }
        "WebGL2RenderingContext" => {
            webgl_2_0::WebGl2Part0::initialize_template(scope, template);
            webgl_2_1::WebGl2Part1::initialize_template(scope, template);
            webgl_2_0::WebGl2Part0::initialize_prototype_template(scope, prototype);
            webgl_2_1::WebGl2Part1::initialize_prototype_template(scope, prototype);
        }
        _ => unreachable!("WebGL template installer only accepts WebGL1/2"),
    }
}
