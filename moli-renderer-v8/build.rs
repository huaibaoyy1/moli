/// 无参数；读取Cargo的profile和feature并设置编译边界；正常构建无返回值，release混入开发能力时失败，禁止用all-features生成发布库。
/// Cargo已跟踪profile/feature，额外监听调用者同名环境会导致无效重编。
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("PROFILE").as_deref() != Ok("release") { return; }
    for key in ["CARGO_CFG_DEBUG_ASSERTIONS", "CARGO_FEATURE_DEVTOOLS_PROTOCOL", "CARGO_FEATURE_TEST_SUPPORT", "CARGO_FEATURE_WPT_EXTENSIONS"] {
        assert!(std::env::var_os(key).is_none(), "release renderer must exclude devtools, testing, diagnostics and debug assertions: {key}");
    }
}
