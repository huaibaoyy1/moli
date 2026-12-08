//! 仅验证导出表链接规则的fixture，不能作为Core调用；真实ABI另用实际DLL验收。
/// 无参数，返回测试标量；无错误，仅用于导出名回归。
#[unsafe(no_mangle)] pub extern "C" fn moli_abi_version() -> u32 { 2 }
/// 无参数，返回测试标量；无错误，不创建引擎。
#[unsafe(no_mangle)] pub extern "C" fn moli_engine_new() -> u32 { 0 }
/// 无参数，返回测试标量；无错误，不处理任何业务请求。
#[unsafe(no_mangle)] pub extern "C" fn moli_engine_submit() -> u32 { 0 }
/// 无参数或返回值；不分配或释放内存，仅作为导出名fixture。
#[unsafe(no_mangle)] pub extern "C" fn moli_buffer_free() {}
/// 无参数，返回测试标量；无错误，发布导出表必须排除此模拟内部回调。
#[unsafe(no_mangle)] pub extern "C" fn v8_inspector__unintended_export() -> u32 { 0 }
