//! 为Linux本地桥接固定与V8预编译包一致的libc++头文件及ABI，防止智能指针的调用约定错位。

use std::{env, fs, path::PathBuf, process::Command};

const HEADERS_SHA: &str = "b8d51baed6910c1045ee5da4b9e8247e349d0a0ed232dbf2ea1248bbac54e6f8";
const CONFIG_SHA: &str = "6ccc9356c94257b4694289716b9b79ba23d6c65192a6c59987ed0c238b0df521";

/// build为本地桥接编译器；返回空，源码包缺失/非Clang或ABI不符时构建失败；仅Linux自定义libc++分支生效，不额外链接宿主stdc++。
pub(super) fn configure(build: &mut cc::Build) {
  if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") || env::var_os("CARGO_FEATURE_USE_CUSTOM_LIBCXX").is_none() { return; }
  assert!(build.get_compiler().is_like_clang(), "Moli Linux V8 bridges require Clang 21+; set CXX=clang++-22 (not g++), matching the pinned libc++ ABI");
  let headers = unpack("libcxx-headers.tar.gz", HEADERS_SHA);
  let config = unpack("libcxx-config.tar.gz", CONFIG_SHA);
  let guard = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory is required")).join("moli_build/abi_check.h");
  build.std("c++23").cpp_link_stdlib(None).flag("-nostdinc++").flag("-isystem").flag(headers.to_str().expect("libc++ header path must be UTF-8")).include(config).flag("-include").flag(guard.to_str().expect("ABI guard path must be UTF-8"));
  build.define("_LIBCPP_DISABLE_VISIBILITY_ANNOTATIONS", None).define("_LIBCPP_INSTRUMENTED_WITH_ASAN", "0").define("_LIBCPP_HARDENING_MODE", "_LIBCPP_HARDENING_MODE_EXTENSIVE");
}

/// name/sha为仓库内固定源码包及内容树摘要；返回完整解包目录；Python校验或写入错误终止，成功标记最后写入以允许中断后重试。
fn unpack(name: &str, sha: &str) -> PathBuf {
  let root = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build output directory is required")).join(format!("moli-cxx-{name}-{}", &sha[..12]));
  let ready = root.join(".ready");
  if ready.is_file() { return root; }
  fs::create_dir_all(&root).expect("cannot create pinned libc++ header directory");
  // 头文件随源码提交，不依赖构建机访问Google；校验完整源码树后才提取，不增加运行时IO。
  let inputs = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory is required")).join("moli_build");
  let archive = inputs.join(name);
  let script = inputs.join("unpack_headers.py");
  let status = Command::new(super::python()).arg(script).arg(&archive).arg(&root).arg(sha).status().expect("Python 3 is required to validate pinned libc++ headers");
  assert!(status.success(), "cannot unpack pinned libc++ headers: {name}");
  fs::write(ready, sha).expect("cannot record completed libc++ extraction");
  root
}
