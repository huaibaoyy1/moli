use moli_webapi_declare::v8;

mod shell_00;
mod shell_01;
mod shell_02;
mod shell_03;
mod shell_04;
mod shell_05;
mod shell_06;
mod shell_07;


/// 参数为作用域、构造器模板和接口名；调用对应源码声明，无返回值或 Rust 错误；此处不读取顺序表、不修改已生成对象。
pub(super) fn install<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    name: &str,
) {
    shell_00::install(scope, template, name);
    shell_01::install(scope, template, name);
    shell_02::install(scope, template, name);
    shell_03::install(scope, template, name);
    shell_04::install(scope, template, name);
    shell_05::install(scope, template, name);
    shell_06::install(scope, template, name);
    shell_07::install(scope, template, name);
}
