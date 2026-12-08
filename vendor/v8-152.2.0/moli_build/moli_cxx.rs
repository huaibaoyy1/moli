//! 为Linux本地桥接固定与V8预编译包一致的libc++头文件及ABI，防止智能指针的调用约定错位。

use std::{env, fs, path::PathBuf, process::Command};

const HEADERS_URL: &str = "https://chromium.googlesource.com/external/github.com/llvm/llvm-project/libcxx/+archive/b16984ce99c702355a5b2b4c52574e82cec41fb9/include.tar.gz";
const HEADERS_SHA: &str = "b8d51baed6910c1045ee5da4b9e8247e349d0a0ed232dbf2ea1248bbac54e6f8";
const CONFIG_URL: &str = "https://chromium.googlesource.com/chromium/src/buildtools/+archive/0d8a204ff274ee12fa9ace5e3ffd8e5fbcb54926/third_party/libc++.tar.gz";
const CONFIG_SHA: &str = "6ccc9356c94257b4694289716b9b79ba23d6c65192a6c59987ed0c238b0df521";

/// build为本地桥接编译器；返回空，下载/非Clang或ABI不符时构建失败；仅Linux自定义libc++分支生效，不向宿主链接第二套C++运行库。
pub(super) fn configure(build: &mut cc::Build) {
  if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") || env::var_os("CARGO_FEATURE_USE_CUSTOM_LIBCXX").is_none() { return; }
  assert!(build.get_compiler().is_like_clang(), "Moli Linux V8 bridges require Clang 21+; set CXX=clang++-22 (not g++), matching the pinned libc++ ABI");
  let headers = unpack("headers", HEADERS_URL, HEADERS_SHA);
  let config = unpack("config", CONFIG_URL, CONFIG_SHA);
  let guard = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory is required")).join("moli_build/abi_check.h");
  build.std("c++23").cpp_link_stdlib(None).flag("-nostdinc++").flag("-isystem").flag(headers.to_str().expect("libc++ header path must be UTF-8")).include(config).flag("-include").flag(guard.to_str().expect("ABI guard path must be UTF-8"));
  build.define("_LIBCPP_DISABLE_VISIBILITY_ANNOTATIONS", None).define("_LIBCPP_INSTRUMENTED_WITH_ASAN", "0").define("_LIBCPP_HARDENING_MODE", "_LIBCPP_HARDENING_MODE_EXTENSIVE");
}

/// name/url/sha为固定源码提交及内容树摘要；返回完整解包目录；下载、Python校验或写入错误终止，成功标记最后写入以允许中断后重试。
fn unpack(name: &str, url: &str, sha: &str) -> PathBuf {
  let root = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo build output directory is required")).join(format!("moli-cxx-{name}-{}", &sha[..12]));
  let ready = root.join(".ready");
  if ready.is_file() { return root; }
  fs::create_dir_all(&root).expect("cannot create pinned libc++ header directory");
  let archive = root.with_extension("tar");
  // Gitiles的tar时间及压缩字节会变化；写入前由脚本固定验证路径/正文摘要，复用已有下载缓存且不增加运行时IO。
  super::download_artifact(&[url.to_owned()], &archive, Some(&format!("moli-cxx/{sha}")), None);
  let script = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory is required")).join("moli_build/unpack_headers.py");
  let status = Command::new(super::python()).arg(script).arg(&archive).arg(&root).arg(sha).status().expect("Python 3 is required to validate pinned libc++ headers");
  assert!(status.success(), "cannot unpack pinned libc++ headers: {name}");
  fs::write(ready, sha).expect("cannot record completed libc++ extraction");
  root
}
