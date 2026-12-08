/// 无参数；发布时拒绝内存诊断或debug assertions；正常返回空，混入诊断则构建失败；release MSVC收敛导出表，dev不受限制。
/// Cargo已跟踪profile/feature，额外监听调用者同名环境会导致无效重编。
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=exports.def");
    if std::env::var("PROFILE").as_deref() != Ok("release") { return; }
    for key in ["CARGO_CFG_DEBUG_ASSERTIONS", "CARGO_FEATURE_MEMORY_DIAGNOSTICS"] {
        assert!(std::env::var_os(key).is_none(), "release embed must exclude memory diagnostics and debug assertions: {key}");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let file = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory is required")).join("exports.def");
        println!("cargo:rustc-link-arg-cdylib=/DEF:{}", file.display());
    }

}
