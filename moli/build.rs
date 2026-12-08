/// 无参数；读取Cargo的PROFILE，开发构建返回空；release立即失败，发布须选择moli-embed及语言绑定。
/// Cargo已跟踪profile/feature，额外监听调用者同名环境会导致无效重编。
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        panic!("Moli CLI is dev-only. Build moli-embed for release.");
    }
}
