use crate::Context;

unsafe extern "C" {
  fn v8__Context__InstallSharedArrayBuffer(this: *const Context, enabled: bool);
}

impl Context {
  /// 按宿主可信隔离策略安装原生SAB；enabled为创建Realm时的隔离结果，无返回值或JS异常；必须在用户脚本前调用，需启用V8的per-context标志。
  pub fn install_shared_array_buffer(&self, enabled: bool) {
    unsafe { v8__Context__InstallSharedArrayBuffer(self, enabled) }
  }
}
