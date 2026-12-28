fn clang_resource_dir(clang_bin: &Path) -> Result<String, String> {
  let output = Command::new(clang_bin)
    .arg("-print-resource-dir")
    .output()
    .map_err(|error| {
      format!("could not run {}: {error}", clang_bin.display())
    })?;
  if !output.status.success() {
    return Err(format!(
      "{} exited with {}",
      clang_bin.display(),
      output.status
    ));
  }
  let resource_dir = String::from_utf8(output.stdout).map_err(|error| {
    format!("{} returned non-UTF-8 output: {error}", clang_bin.display())
  })?;
  let resource_dir = resource_dir.trim();
  if resource_dir.is_empty() {
    return Err(format!(
      "{} returned an empty resource directory",
      clang_bin.display()
    ));
  }
  Ok(resource_dir.to_string())
}

/// 无参数；配置V8及本地桥接构建；返回空，下载/编译错误终止构建；源码与预编译入口必须使用同一桥接配置。
fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-changed=moli_build");
  // The upstream binding and every Moli-owned bridge live under `src`. Watch
  // the directory so adding or removing an `_ext.cc` file cannot drift from
  // the compiler inputs discovered below.
  println!("cargo:rerun-if-changed=src");
  let moli_v8_ext_sources = moli_v8_ext_sources();

  // These are all the environment variables that we check. This is
  // probably more than what is needed, but missing an important
  // variable can lead to broken links when switching rusty_v8
  // versions.
  let envs = vec![
    "CCACHE",
    "CLANG_BASE_PATH",
    "CXXSTDLIB",
    "DENO_TRYBUILD",
    "DOCS_RS",
    "GN",
    "GN_ARGS",
    "HOST",
    "LIBCLANG_PATH",
    "MOLI_ANDROID_V8_CXX",
    "MOLI_ANDROID_V8_DEFINES",
    "MOLI_ANDROID_V8_SOURCE",
    "MOLI_ANDROID_V8_SYSROOT",
    "MOLI_ANDROID_V8_TARGET",
    "MOLIO_IOS_V8_CXX",
    "MOLIO_IOS_V8_DEFINES",
    "MOLIO_IOS_V8_SOURCE",
    "MOLI_OHOS_V8_CXX",
    "MOLI_OHOS_V8_SOURCE",
    "NINJA",
    "OHOS_SDK_NATIVE",
    "OUT_DIR",
    "RUSTY_V8_ARCHIVE",
    "RUSTY_V8_ARCHIVE_SHA256",
    "RUSTY_V8_BINDGEN_RESOURCE_DIR",
    "RUSTY_V8_GLIBC_PREFIX",
    "RUSTY_V8_MIRROR",
    "RUSTY_V8_MIRROR_TAG",
    "RUSTY_V8_MIRROR_FALLBACK",
    "RUSTY_V8_MUSL_SYSROOT",
    "RUSTY_V8_SKIP_DOWNLOAD",
    "RUSTY_V8_SRC_BINDING_PATH",
    "RUSTY_V8_SRC_BINDING_URL",
    "SCCACHE",
    "V8_FORCE_DEBUG",
    "V8_FROM_SOURCE",
    "PYTHON",
    "DISABLE_CLANG",
    "EXTRA_GN_ARGS",
    "PRINT_GN_ARGS",
    "CARGO_ENCODED_RUSTFLAGS",
  ];
  for env in envs {
    println!("cargo:rerun-if-env-changed={env}");
  }

  // Detect if trybuild tests are being compiled.
  let is_trybuild = env::var_os("DENO_TRYBUILD").is_some();

  // Don't build V8 if "cargo doc" is being run. This is to support docs.rs.
  let is_cargo_doc = env::var_os("DOCS_RS").is_some();

  // Early exit
  if is_cargo_doc {
    print_prebuilt_src_binding_path();
    return;
  }

  if is_arm64_ios() {
    require_ios_artifacts();
  }

  print_link_flags();

  // Don't attempt rebuild but link
  if is_trybuild {
    println!(
      "cargo:rustc-env=RUSTY_V8_SRC_BINDING_PATH={}",
      env::var("RUSTY_V8_SRC_BINDING_PATH").unwrap()
    );
    return;
  }

  let is_asan = if let Some(rustflags) = env::var_os("CARGO_ENCODED_RUSTFLAGS")
  {
    let rustflags = rustflags.to_string_lossy();
    rustflags.find("-Z sanitizer=address").is_some()
      || rustflags.find("-Zsanitizer=address").is_some()
  } else {
    false
  };

  // Cargo likes to run multiple build scripts at once sometimes.
  // Nothing that follows is safe to run multiple times at once,
  // because we store everything in a parent directory of OUT_DIR.
  let _lockfile = acquire_lock();

  check_multi_cage_config();

  // Build from source
  if env_bool("V8_FROM_SOURCE") {
    ensure_full_source_build_layout();

    if is_asan && env::var_os("OPT_LEVEL").unwrap_or_default() == "0" {
      panic!(
        "v8 crate cannot be compiled with OPT_LEVEL=0 and ASAN.\nTry `[profile.dev.package.v8] opt-level = 1`.\nAborting before miscompilations cause issues."
      );
    }

    // cargo publish doesn't like pyc files.
    unsafe {
      env::set_var("PYTHONDONTWRITEBYTECODE", "1");
    }

    build_v8(is_asan);
    build_binding();
    build_moli_v8_ext(&moli_v8_ext_sources);

    return;
  }

  print_prebuilt_src_binding_path();

  download_static_lib_binaries();
  build_moli_v8_ext(&moli_v8_ext_sources);
}

fn is_arm64_ios() -> bool {
  matches!(
    env::var("TARGET").as_deref(),
    Ok("aarch64-apple-ios" | "aarch64-apple-ios-sim")
  )
}

fn require_ios_artifacts() {
  assert!(
    env::var_os("CARGO_FEATURE_V8_ENABLE_POINTER_COMPRESSION").is_some(),
    "arm64 iOS requires the v8_enable_pointer_compression Cargo feature"
  );
  assert!(
    !env_bool("V8_FROM_SOURCE") && !env_bool("RUSTY_V8_SKIP_DOWNLOAD"),
    "Build the pinned arm64 iOS V8 with client/molio-ios/build-v8.sh first"
  );
  for feature in ["V8_ENABLE_SANDBOX", "V8_ENABLE_V8_CHECKS"] {
    assert!(
      env::var_os(format!("CARGO_FEATURE_{feature}")).is_none(),
      "arm64 iOS V8 artifacts require {feature} disabled"
    );
  }
  let required_file = |key: &str| {
    let path = PathBuf::from(env::var_os(key).unwrap_or_else(|| {
      panic!("{key} must point to a self-built arm64 iOS V8 artifact")
    }));
    assert!(
      path.is_absolute() && path.is_file(),
      "{key}: invalid file {path:?}"
    );
    println!("cargo:rerun-if-changed={}", path.display());
    path
  };
  let archive = required_file("RUSTY_V8_ARCHIVE");
  required_file("RUSTY_V8_SRC_BINDING_PATH");
  let sha = pinned_archive_sha256().expect("arm64 iOS requires RUSTY_V8_ARCHIVE_SHA256");
  verify_pinned_source(&archive, Some(&sha)).expect("arm64 iOS archive SHA-256 verification failed");
}

/// 逐步日志只供开发版 exe 使用：要求自编的 V8 静态库，并拒绝进入优化发布构建。
fn step_trace_enabled() -> bool {
  if env::var_os("CARGO_FEATURE_STEP_TRACE").is_none() {
    return false;
  }
  assert!(
    env::var("PROFILE").as_deref() == Ok("debug"),
    "the step_trace feature is for development builds only"
  );
  assert!(
    env::var_os("RUSTY_V8_ARCHIVE").is_some(),
    "the step_trace feature needs RUSTY_V8_ARCHIVE from build-v8-trace.yml"
  );
  true
}

fn moli_v8_ext_sources() -> Vec<PathBuf> {
  let mut sources = fs::read_dir("src")
    .expect("vendored V8 src directory must exist")
    .map(|entry| entry.expect("vendored V8 src entry must be readable").path())
    .filter(|path| {
      path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
          name.ends_with("_ext.cc")
            && (name != "step_trace_ext.cc" || step_trace_enabled())
        })
    })
    .collect::<Vec<_>>();
  sources.sort();
  assert!(
    !sources.is_empty(),
    "vendored V8 must contain local *_ext.cc bridge sources"
  );
  sources
}

fn ensure_full_source_build_layout() {
  let required_paths = [
    "BUILD.gn",
    "build/config/BUILDCONFIG.gn",
    "buildtools",
    "third_party",
    "tools/get_bindgen_args.py",
    "tools/clang/scripts/update.py",
    "v8/BUILD.gn",
    "v8/src/objects/module.cc",
    "v8/src/interpreter/interpreter-generator.cc",
    "v8/src/compiler/bytecode-graph-builder.cc",
    "v8/src/wasm/wasm-objects.h",
  ];
  let missing = required_paths
    .iter()
    .filter(|path| !Path::new(path).exists())
    .copied()
    .collect::<Vec<_>>();
  if !missing.is_empty() {
    panic!(
      "V8_FROM_SOURCE=1 requires a full upstream rusty_v8 source-build layout. \
This Moli checkout contains the slim prebuilt-only vendor tree. Missing \
required path(s): {}. Restore the full rusty_v8/V8 source tree before using \
V8_FROM_SOURCE=1, or provide a matching custom RUSTY_V8_ARCHIVE.",
      missing.join(", ")
    );
  }
}

fn acquire_lock() -> LockFile {
  let root = env::current_dir().unwrap();
  let out_dir = env::var_os("OUT_DIR").unwrap();
  let lockfilepath = root
    .join(out_dir)
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .join("v8.fslock");
  let mut lockfile = LockFile::open(&lockfilepath)
    .expect("Couldn't open lib download lockfile.");
  lockfile.lock_with_pid().expect("Couldn't get lock");
  println!("lockfile: {lockfilepath:?}");
  lockfile
}

fn build_binding() {
  // Bindgen needs Clang 21.1+ for V8's libc++ builtin type traits.
  if env::var("LIBCLANG_PATH").is_err() {
    eprintln!("Warning: LIBCLANG_PATH not set. Bindgen requires Clang 21.1+.");
    eprintln!("Set LIBCLANG_PATH to your Clang 21 installation:");
    eprintln!("  Linux:  export LIBCLANG_PATH=/usr/lib/llvm-21/lib");
    eprintln!("  macOS:  export LIBCLANG_PATH=$(brew --prefix llvm)/lib");
    eprintln!(
      "  Windows: set LIBCLANG_PATH to the directory containing libclang.dll"
    );
  }

  let output = Command::new(python())
    .arg("./tools/get_bindgen_args.py")
    .arg("--gn-out")
    .arg(build_dir().join("gn_out"))
    .output()
    .unwrap();
  let args = String::from_utf8(output.stdout).unwrap();
  let args = args.split('\0').collect::<Vec<_>>();

  // Filter out V8's custom libc++ and module args from GN, we'll add them back
  // manually with correct ordering for bindgen
  let filtered_args: Vec<&str> = args
    .iter()
    .filter(|arg| {
      !arg.starts_with("-fmodule")
        && !arg.starts_with("-fno-implicit-module")
        && !arg.starts_with("-Xclang")
        && !arg.contains("DUSE_LIBCXX_MODULES")
        && !arg.contains("-nostdinc++")
        && !arg.contains("-isystem")
        && !arg.contains("libc++")
    })
    .copied()
    .collect();

  // Use V8's custom libc++ headers (requires Clang 21.1+ libclang via
  // LIBCLANG_PATH)
  // IMPORTANT: libc++ headers must come before clang builtins
  let mut clang_args = vec![
    "-x".to_string(),
    "c++".to_string(),
    "-std=c++20".to_string(),
    "-nostdinc++".to_string(),
    "-Iv8/include".to_string(),
    "-I.".to_string(),
    "-isystembuildtools/third_party/libc++".to_string(),
    "-isystemthird_party/libc++/src/include".to_string(),
    "-isystemthird_party/libc++abi/src/include".to_string(),
    // libc++ now defines std::aligned_union with a recursive variadic union
    // that bindgen can't lay out ("Not an item" panic). Nothing we bind uses
    // it, so skip that header by defining its include guard.
    "-D_LIBCPP___TYPE_TRAITS_ALIGNED_UNION_H".to_string(),
  ];

  let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
  if target_os == "macos" {
    let output = Command::new("xcrun")
      .args(["--show-sdk-path"])
      .output()
      .unwrap();
    let sdk_path = String::from_utf8(output.stdout).unwrap();
    clang_args.push("-isysroot".to_string());
    clang_args.push(sdk_path.trim().to_string());
  } else if target_os == "linux" {
    // Add clang resource directory for builtin headers (stddef.h, etc)
    let resource_dir = env::var("RUSTY_V8_BINDGEN_RESOURCE_DIR").ok();
    if resource_dir.is_none()
      && let Ok(libclang_path) = env::var("LIBCLANG_PATH")
    {
      let clang_dir = PathBuf::from(&libclang_path)
        .parent()
        .unwrap()
        .to_path_buf();
      let clang_bin = clang_dir.join("bin/clang");
      if let Ok(output) =
        Command::new(clang_bin).arg("-print-resource-dir").output()
      {
        let resource_dir = String::from_utf8(output.stdout).unwrap();
        clang_args.push(format!("-isystem{}/include", resource_dir.trim()));
      }
    }
    // Add target libc headers for Linux cross-builds. bindgen already targets
    // Cargo's triple (from $TARGET), but target headers may not be installed in
    // the host's search paths.
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let musl_sysroot = env::var("RUSTY_V8_MUSL_SYSROOT").ok();
    let glibc_prefix = env::var("RUSTY_V8_GLIBC_PREFIX").ok();
    clang_args.extend(explicit_linux_bindgen_args(
      &target_env,
      resource_dir.as_deref(),
      musl_sysroot.as_deref(),
      glibc_prefix.as_deref(),
    ));
  } else if target_os == "windows" {
    // libclang otherwise discovers the runner's system Clang resource
    // directory, which may not match the pinned Chromium libclang.
    if let Ok(libclang_path) = env::var("LIBCLANG_PATH") {
      let libclang_path = PathBuf::from(libclang_path);
      if let Some(clang_dir) = libclang_path.parent() {
        let clang_bin = clang_dir.join("bin/clang-cl.exe");
        match clang_resource_dir(&clang_bin) {
          Ok(resource_dir) => {
            println!("clang_resource_dir (from LIBCLANG_PATH) {resource_dir}");
            clang_args.push(format!("-resource-dir={resource_dir}"));
          }
          Err(error) => println!(
            "cargo:warning=Skipping Clang resource directory override: {error}"
          ),
        }
      } else {
        println!(
          "cargo:warning=Skipping Clang resource directory override: \
           LIBCLANG_PATH has no parent directory"
        );
      }
    }
  } else if target_os == "ios" {
    // iOS: point bindgen at the iOS (device) or iOS-simulator SDK and set the
    // matching clang target triple so the V8 headers parse correctly.
    let target_triple = env::var("TARGET").unwrap();
    let is_sim = target_triple.ends_with("-sim")
      || target_triple.starts_with("x86_64-apple-ios");
    let sdk = if is_sim {
      "iphonesimulator"
    } else {
      "iphoneos"
    };
    let output = Command::new("xcrun")
      .args(["--sdk", sdk, "--show-sdk-path"])
      .output()
      .unwrap();
    let sdk_path = String::from_utf8(output.stdout).unwrap();
    clang_args.push("-isysroot".to_string());
    clang_args.push(sdk_path.trim().to_string());
    let clang_target = if is_sim {
      "arm64-apple-ios-simulator"
    } else {
      "arm64-apple-ios"
    };
    clang_args.push(format!("--target={clang_target}"));
  }

  let bindings = bindgen::Builder::default()
    .header("src/binding.hpp")
    .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
    .clang_args(clang_args)
    .clang_args(filtered_args)
    .generate_cstr(true)
    .rustified_enum(".*UseCounterFeature")
    .rustified_enum(".*ModuleImportPhase")
    .rustified_enum(".*Intercepted")
    .bitfield_enum(".*GCType")
    .bitfield_enum(".*GCCallbackFlags")
    .allowlist_item("v8__.*")
    .allowlist_item("cppgc__.*")
    .allowlist_item("RustObj")
    .allowlist_item("memory_span_t")
    .allowlist_item("const_memory_span_t")
    .allowlist_item("ExternalConstOneByteStringResource")
    .blocklist_item("cppgc.*Visitor")
    .blocklist_item("RustObj.*Trace")
    .generate()
    .expect("Unable to generate bindings");

  let out_path = build_dir().join("gn_out").join("src_binding.rs");
  println!(
    "cargo:rustc-env=RUSTY_V8_SRC_BINDING_PATH={}",
    out_path.display()
  );
  bindings
    .write_to_file(out_path)
    .expect("Couldn't write bindings!");
}

/// sources为本地C++桥接源文件；返回空，编译器/ABI/编译错误终止；必须匹配静态V8的标准库，禁止跨ABI传递智能指针。
fn build_moli_v8_ext(sources: &[PathBuf]) {
  let mut build = cc::Build::new();
  // OwnedBuffer::as_span() in v8-wasm.h calls unique_ptr::get() in a
  // constexpr function. Bookworm's libstdc++ 12 needs C++23 for that.
  let linux = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux");
  build
    .cpp(true)
    .warnings(false)
    .include(".")
    .include("v8/include")
    .std(if linux { "c++23" } else { "c++20" })
    .flag_if_supported("-w");
  if env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("ohos") {
    configure_ohos_moli_v8_ext(&mut build);
  }
  if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
    // V8's Windows build and public headers require Clang intrinsics such as
    // `__builtin_frame_address`. clang-cl preserves the MSVC ABI used by the
    // prebuilt archive while compiling Moli's local extension translation
    // units with the same compiler family as upstream V8.
    build.prefer_clang_cl_over_msvc(true);
  }
  if inspector_archive_uses_custom_libcxx() {
    build.define("MOLI_V8_CUSTOM_LIBCXX", None);
  }
  // These definitions change V8's public header ABI and must match the
  // prebuilt archive (or the GN configuration used for a source build).
  if env::var("CARGO_FEATURE_V8_ENABLE_POINTER_COMPRESSION").is_ok() {
    let cage = if multi_cage_requested() {
      "V8_COMPRESS_POINTERS_IN_MULTIPLE_CAGES"
    } else {
      "V8_COMPRESS_POINTERS_IN_SHARED_CAGE"
    };
    build
      .define("V8_COMPRESS_POINTERS", None)
      .define(cage, None)
      .define("V8_31BIT_SMIS_ON_64BIT_ARCH", None);
  }
  if env::var("CARGO_FEATURE_V8_ENABLE_SANDBOX").is_ok() {
    build.define("V8_ENABLE_SANDBOX", None);
  }
  if env::var("CARGO_FEATURE_V8_ENABLE_V8_CHECKS").is_ok() {
    build.define("V8_ENABLE_CHECKS", None);
  }
  if is_arm64_ios() {
    // The GN archive uses Chromium's libc++ ABI. Compile our extension TUs
    // with the same headers and defines, including APIs that return STL types.
    let source = PathBuf::from(
      env::var_os("MOLIO_IOS_V8_SOURCE").expect("missing matching V8 source checkout"),
    );
    let defines = PathBuf::from(
      env::var_os("MOLIO_IOS_V8_DEFINES").expect("missing V8 target defines"),
    );
    build.compiler(env::var_os("MOLIO_IOS_V8_CXX").expect("missing V8 C++ toolchain"));
    configure_chromium_libcxx(&mut build, source, defines);
  }
  if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
    let source = PathBuf::from(
      env::var_os("MOLI_ANDROID_V8_SOURCE").expect("missing Android V8 checkout"),
    );
    let defines = PathBuf::from(
      env::var_os("MOLI_ANDROID_V8_DEFINES").expect("missing Android V8 defines"),
    );
    build
      .compiler(env::var_os("MOLI_ANDROID_V8_CXX").expect("missing V8 C++ toolchain"))
      .flag(env::var("MOLI_ANDROID_V8_TARGET").expect("missing Android Clang target"))
      .flag("--sysroot")
      .flag(env::var_os("MOLI_ANDROID_V8_SYSROOT").expect("missing NDK sysroot"));
    configure_chromium_libcxx(&mut build, source, defines);
  }
  moli_cxx::configure(&mut build);
  let compiler = build.get_compiler();
  if compiler.is_like_msvc() && !compiler.is_like_clang_cl() {
    build.flag("/Zc:__cplusplus");
  }
  for source in sources {
    build.file(source);
  }
  build.compile("rusty_v8_moli_ext");
}

fn configure_chromium_libcxx(build: &mut cc::Build, source: PathBuf, defines: PathBuf) {
  println!("cargo:rerun-if-changed={}", defines.display());
  build.std("c++23").flag("-nostdinc++");
  for include in [
    "buildtools/third_party/libc++",
    "third_party/libc++/src/include",
    "third_party/libc++abi/src/include",
  ] {
    let path = source.join(include);
    assert!(path.is_dir(), "missing V8 C++ headers: {}", path.display());
    build.flag("-isystem").flag(path.as_os_str());
  }
  let defines = fs::read_to_string(defines).expect("read V8 target defines");
  for line in defines.lines() {
    match line {
      "V8_COMPRESS_POINTERS" | "V8_COMPRESS_POINTERS_IN_SHARED_CAGE"
      | "V8_31BIT_SMIS_ON_64BIT_ARCH" => {}
      _ => {
        let (name, value) = line
          .split_once('=')
          .map_or((line, None), |(name, value)| (name, Some(value)));
        build.define(name, value);
      }
    }
  }
}

fn configure_ohos_moli_v8_ext(build: &mut cc::Build) {
  let sdk = PathBuf::from(env::var_os("OHOS_SDK_NATIVE").expect(
    "OHOS_SDK_NATIVE must point to the native SDK (see scripts/build-ohos-arm64.sh)",
  ));
  let source = PathBuf::from(env::var_os("MOLI_OHOS_V8_SOURCE").expect(
    "MOLI_OHOS_V8_SOURCE must contain the matching rusty_v8 sources (see scripts/build-ohos-arm64.sh)",
  ));
  let compiler = env::var_os("MOLI_OHOS_V8_CXX").unwrap_or_else(|| "clang++".into());
  // The ARM64 musl archive includes Chromium's libc++ with its own ABI namespace.
  build
    .compiler(compiler)
    .cpp_link_stdlib(None)
    .flag("--sysroot")
    .flag(sdk.join("sysroot"))
    .flag("-nostdinc++")
    .include(source.join("buildtools/third_party/libc++"))
    .include(source.join("third_party/libc++/src/include"))
    .include(source.join("third_party/libc++abi/src/include"))
    .define("__MUSL__", None)
    .define("_LIBCPP_DISABLE_VISIBILITY_ANNOTATIONS", None)
    .define("_LIBCPP_HARDENING_MODE", Some("_LIBCPP_HARDENING_MODE_NONE"));

  // Rust links with -nodefaultlibs. V8's instruction cache flush needs
  // __clear_cache from the SDK's compiler-rt archive.
  let target = env::var("TARGET").unwrap();
  let output = Command::new(sdk.join("llvm/bin").join(format!("{target}-clang")))
    .arg("-print-libgcc-file-name")
    .output()
    .expect("query OHOS compiler-rt path");
  assert!(output.status.success(), "query OHOS compiler-rt path");
  let path = String::from_utf8(output.stdout).expect("OHOS compiler-rt path");
  let archive = Path::new(path.trim());
  assert!(archive.is_file(), "missing OHOS compiler-rt archive: {archive:?}");
  println!("cargo:rustc-link-search=native={}", archive.parent().unwrap().display());
  println!("cargo:rustc-link-lib=static:+verbatim={}", archive.file_name().unwrap().display());
}

/// Builds the explicit Linux header-search arguments for bindgen.
///
/// An explicit Clang resource directory uses `-resource-dir` so Clang resolves
/// the complete builtin resource layout. The auto-discovery path only adds the
/// discovered `include` directory because it is supplementing libclang's
/// existing resource setup.
///
/// Musl receives `--sysroot` because its input is a complete sysroot. A GNU
/// cross prefix instead stores target headers directly under `<prefix>/include`;
/// treating it as a sysroot would make Clang search `<prefix>/usr/include`.
/// bindgen supplies the Clang target from Cargo's `TARGET` environment variable.
fn explicit_linux_bindgen_args(
  target_env: &str,
  resource_dir: Option<&str>,
  musl_sysroot: Option<&str>,
  glibc_prefix: Option<&str>,
) -> Vec<String> {
  let mut args = Vec::new();
  if let Some(resource_dir) = resource_dir {
    args.push(format!("-resource-dir={resource_dir}"));
  }

  match target_env {
    "musl" => {
      if let Some(sysroot) = musl_sysroot {
        args.push(format!("--sysroot={sysroot}"));
      }
    }
    "gnu" => {
      if let Some(prefix) = glibc_prefix {
        args.push(format!("-isystem{prefix}/include"));
      }
    }
    _ => {}
  }
  args
}

fn build_v8(is_asan: bool) {
  unsafe {
    env::set_var("DEPOT_TOOLS_WIN_TOOLCHAIN", "0");
  }

  if need_gn_ninja_download() {
    download_ninja_gn_binaries();
  }

  download_rust_toolchain();
  download_gcs_dep("third_party/llvm-libclang");

  // `#[cfg(...)]` attributes don't work as expected from build.rs -- they refer to the configuration
  // of the host system which the build.rs script will be running on. In short, `cfg!(target_<os/arch>)`
  // is actually the host os/arch instead of target os/arch while cross compiling. Instead, Environment variables
  // are the officially approach to get the target os/arch in build.rs.
  let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
  let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
  // On windows, rustc cannot link with a V8 debug build.
  let mut gn_args = if is_debug() && target_os != "windows" {
    // Note: When building for Android aarch64-qemu, use release instead of debug.
    vec!["is_debug=true".to_string()]
  } else {
    vec!["is_debug=false".to_string()]
  };
  if is_asan {
    gn_args.push("is_asan=true".to_string());
  }
  gn_args.push(format!(
    "use_custom_libcxx={}",
    env::var("CARGO_FEATURE_USE_CUSTOM_LIBCXX").is_ok()
  ));

  let extra_args = {
    if env::var("CARGO_FEATURE_V8_ENABLE_SANDBOX").is_ok() {
      vec![
        // Enable pointer compression (along with its dependencies)
        "v8_enable_sandbox=true",
        "v8_enable_external_code_space=true", // Needed for sandbox
        "v8_enable_pointer_compression=true",
        // Note that sandbox requires shared_ro_heap and verify_heap
        // to be true/default
      ]
    } else {
      let mut opts = vec![
        // Disable sandbox
        "v8_enable_sandbox=false",
      ];

      if env::var("CARGO_FEATURE_V8_ENABLE_POINTER_COMPRESSION").is_ok() {
        opts.push("v8_enable_pointer_compression=true");
      } else {
        opts.push("v8_enable_pointer_compression=false");
      }

      if multi_cage_requested() {
        // Give each isolate group its own pointer compression cage, which is
        // what `v8::IsolateGroup::CanCreateNewGroups()` reports on. V8 turns
        // `v8_enable_partition_alloc` and `v8_enable_external_code_space` off
        // by themselves in this mode; both of their defaults are derived from
        // the shared cage flag.
        opts.push("v8_enable_pointer_compression_shared_cage=false");
      }

      opts
    }
  };

  for arg in extra_args {
    gn_args.push(arg.to_string());
  }

  gn_args.push(format!(
    "v8_enable_v8_checks={}",
    env::var("CARGO_FEATURE_V8_ENABLE_V8_CHECKS").is_ok()
  ));

  // Fix GN's host_cpu detection when using x86_64 bins on Apple Silicon
  if cfg!(target_os = "macos") && cfg!(target_arch = "aarch64") {
    gn_args.push("host_cpu=\"arm64\"".to_string());
  }

  if env::var_os("DISABLE_CLANG").is_some() {
    gn_args.push("is_clang=false".into());
    // -gline-tables-only is Clang-only
    gn_args.push("line_tables_only=false".into());
  } else if let Some(clang_base_path) = find_compatible_system_clang() {
    println!("clang_base_path (system): {}", clang_base_path.display());
    gn_args.push(format!("clang_base_path={clang_base_path:?}"));
    gn_args.push("treat_warnings_as_errors=false".to_string());
  } else {
    println!("using Chromium's clang");
    let clang_base_path = clang_download();
    gn_args.push(format!("clang_base_path={clang_base_path:?}"));

    if target_os == "android" && target_arch == "aarch64" {
      gn_args.push("treat_warnings_as_errors=false".to_string());
    }
  }

  if let Some(p) = env::var_os("SCCACHE") {
    cc_wrapper(&mut gn_args, Path::new(&p));
  } else if let Ok(p) = which("sccache") {
    cc_wrapper(&mut gn_args, &p);
  } else if let Some(p) = env::var_os("CCACHE") {
    cc_wrapper(&mut gn_args, Path::new(&p));
  } else if let Ok(p) = which("ccache") {
    cc_wrapper(&mut gn_args, &p);
  } else {
    println!("cargo:warning=Not using sccache or ccache");
  }

  // Forward caller-provided GN args verbatim.
  let gn_args_env = env::var("GN_ARGS").unwrap_or_default();
  if !gn_args_env.trim().is_empty() {
    gn_args.push(gn_args_env.clone());
  }

  // rusty_v8 ships a single static archive that downstream crates may link
  // into a shared library (cdylib). On Linux, V8's default "local-exec" TLS
  // model emits R_X86_64_TPOFF32 relocations against thread-locals such as
  // `g_current_isolate_`, which lld refuses to place in a `-shared` object,
  // so any cdylib that links the archive fails to link. Enabling this V8 GN
  // arg routes the `V8_TLS_USED_IN_LIBRARY` define into both `internal_config`
  // and the `features` config, switching V8 to the shared-library-safe TLS
  // path (local-dynamic model + out-of-line accessor) uniformly across V8's
  // own sources and rusty_v8's bindings.
  if target_os == "linux"
    && !gn_args_env.contains("v8_monolithic_for_shared_library")
  {
    gn_args.push("v8_monolithic_for_shared_library=true".to_string());
  }
  // cross-compilation setup
  if target_arch == "aarch64" {
    gn_args.push(r#"target_cpu="arm64""#.to_string());
    if target_os == "linux" {
      gn_args.push("use_sysroot=true".to_string());
      maybe_install_sysroot("arm64");
      maybe_install_sysroot("amd64");
    }
  }
  // Without this, GN defaults target_cpu to host_cpu, which the Apple Silicon
  // block above pins to "arm64". An x86_64 macOS build hosted on arm64 (as CI
  // does, to stay on the free standard runner) would then silently produce an
  // arm64 V8 for an x86_64 Rust target. On an x86_64 host this matches GN's
  // own default and is a no-op.
  if target_arch == "x86_64" {
    gn_args.push(r#"target_cpu="x64""#.to_string());
  }
  if target_arch == "arm" {
    gn_args.push(r#"target_cpu="arm""#.to_string());
    gn_args.push(r#"v8_target_cpu="arm""#.to_string());
    gn_args.push("use_sysroot=true".to_string());
    maybe_install_sysroot("i386");
    maybe_install_sysroot("arm");
  }
  if target_arch == "riscv64" {
    gn_args.push(r#"target_cpu="riscv64""#.to_string());
    // Cross compiling needs to set v8_target_cpu
    gn_args.push(r#"v8_target_cpu="riscv64""#.to_string());
    if target_os == "linux" {
      gn_args.push("use_sysroot=true".to_string());
      maybe_install_sysroot("riscv64");
      maybe_install_sysroot("amd64");
    }
  }

  // musl libc. V8's build targets glibc by default; the vendored build config
  // grows a target-scoped `use_musl` arg (see //build/config/rust.gni,
  // sysroot.gni, c++/BUILD.gn, toolchain/*). The final librusty_v8.a is a
  // static archive of musl-compiled objects (never linked here), so the target
  // toolchain needs only musl headers -- the executable build tools (torque,
  // mksnapshot, code generators) are built with a separate glibc toolchain so
  // they link and run on the (glibc) build host.
  let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
  if target_env == "musl" && target_os == "linux" {
    gn_args.push("use_musl=true".to_string());
    // V8-as-a-library has no glib dependency; skip it so a musl target_sysroot
    // doesn't send pkg-config looking for glib inside the sysroot.
    gn_args.push("use_glib=false".to_string());
    // Build libstd + V8's internal Rust crates from source for the musl triple;
    // V8's vendored Rust toolchain only ships a glibc host std.
    gn_args.push("rust_prebuilt_stdlib=false".to_string());
    // Some V8 sources have glibc-only code paths (e.g. execinfo-based
    // backtraces in stack_trace_posix.cc) whose helpers are unused on musl,
    // tripping -Werror,-Wunused-const-variable. Like the iOS/Android cross
    // builds, don't treat warnings as errors here.
    gn_args.push("treat_warnings_as_errors=false".to_string());

    match target_arch.as_str() {
      "x86_64" => {
        // Host cpu == target cpu, so V8 would build the executable build tools
        // with the (musl) default toolchain. Force the host and snapshot
        // toolchains to a dedicated glibc toolchain so those tools stay glibc.
        let glibc = "//build/toolchain/linux:clang_x64_glibc";
        gn_args.push(format!("host_toolchain=\"{glibc}\""));
        gn_args.push(format!("v8_snapshot_toolchain=\"{glibc}\""));
        // That glibc toolchain builds against the amd64 sysroot, same as the
        // host side of the aarch64/riscv64 cross builds.
        maybe_install_sysroot("amd64");
      }
      "aarch64" => {
        // Cross build (x64 host -> arm64 target). The host (clang_x64) and
        // snapshot (clang_x64_v8_arm64) toolchains are already non-default, so
        // the target-scoped `use_musl` guard keeps them glibc automatically --
        // no toolchain overrides needed. target_cpu and the amd64/arm64
        // sysroots are set by the aarch64 cross-compilation block above.
      }
      other => panic!(
        "musl builds are only supported for x86_64 and aarch64 (got {other})"
      ),
    }

    // Cross-compiling on a glibc host needs a musl sysroot for the target's
    // headers/libs. Native musl builds (e.g. on Alpine) can leave this unset.
    if let Ok(sysroot) = env::var("RUSTY_V8_MUSL_SYSROOT") {
      gn_args.push(format!("target_sysroot=\"{sysroot}\""));
    }
  }

  let target_triple = env::var("TARGET").unwrap();
  // check if the target triple describes a non-native environment
  if target_triple != env::var("HOST").unwrap() && target_os == "android" {
    let arch = if target_arch == "x86_64" {
      "x64"
    } else if target_arch == "aarch64" {
      "arm64"
    } else {
      "unknown"
    };
    if target_arch == "x86_64" {
      maybe_install_sysroot("amd64");
    }
    gn_args.push(format!(r#"v8_target_cpu="{arch}""#).to_string());
    gn_args.push(format!(r#"target_cpu="{arch}""#).to_string());
    gn_args.push(r#"target_os="android""#.to_string());
    gn_args.push("treat_warnings_as_errors=false".to_string());
    gn_args.push("use_sysroot=true".to_string());

    // NDK 23 and above removes libgcc entirely.
    // https://github.com/rust-lang/rust/pull/85806
    if !Path::new("./third_party/android_ndk/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang++").exists() {
        assert!(Command::new("curl")
        .arg("-L")
        .arg("-o").arg("./third_party/android-ndk-r26c-linux.zip")
        .arg("https://dl.google.com/android/repository/android-ndk-r26c-linux.zip")
        .status()
        .unwrap()
        .success());

        assert!(Command::new("unzip")
        .arg("-d").arg("./third_party/")
        .arg("-o")
        .arg("-q")
        .arg("./third_party/android-ndk-r26c-linux.zip")
        .status()
        .unwrap()
        .success());

        fs::rename("./third_party/android-ndk-r26c", "./third_party/android_ndk").unwrap();
        fs::remove_file("./third_party/android-ndk-r26c-linux.zip").unwrap();
      }
    static CHROMIUM_URI: &str = "https://chromium.googlesource.com";
    maybe_clone_repo(
      "./third_party/android_platform",
      &format!("{CHROMIUM_URI}/chromium/src/third_party/android_platform.git",),
    );
    maybe_clone_repo(
      "./third_party/catapult",
      &format!("{CHROMIUM_URI}/catapult.git"),
    );
  }

  // iOS / iOS-simulator. iOS denies the JIT entitlement to non-WebKit apps, so
  // a device build must be jitless -- which in turn requires V8's optimizing
  // tiers (Sparkplug/Maglev/Turbofan) and WebAssembly to be disabled. The
  // simulator runs on the host and could keep the JIT, but WebAssembly is
  // disabled there too because Torque can't generate the Wasm builtins in this
  // configuration. `target_cpu="arm64"` is already set above for aarch64.
  // Pass an explicit `target_os="ios"` in GN_ARGS to fully override this.
  if target_os == "ios" && !gn_args_env.contains(r#"target_os="ios""#) {
    let is_sim = target_triple.ends_with("-sim")
      || target_triple.starts_with("x86_64-apple-ios");
    gn_args.push(r#"target_os="ios""#.to_string());
    gn_args.push(format!(
      r#"target_environment="{}""#,
      if is_sim { "simulator" } else { "device" }
    ));
    gn_args.push(r#"ios_deployment_target="14.0""#.to_string());
    gn_args.push("ios_enable_code_signing=false".to_string());
    gn_args.push("treat_warnings_as_errors=false".to_string());
    gn_args.push("v8_enable_webassembly=false".to_string());
    if !is_sim {
      // Device: no JIT permitted -> jitless build, all tiers off.
      gn_args.push("v8_jitless=true".to_string());
      gn_args.push("v8_enable_sparkplug=false".to_string());
      gn_args.push("v8_enable_maglev=false".to_string());
      gn_args.push("v8_enable_turbofan=false".to_string());
    }
  }

  if target_triple.starts_with("i686-") {
    gn_args.push(r#"target_cpu="x86""#.to_string());
  }

  let gn_out = run_gn_gen(&gn_args);
  assert!(gn_out.exists());
  assert!(gn_out.join("args.gn").exists());
  if env_bool("PRINT_GN_ARGS") {
    print_gn_args(&gn_out);
  }
  build("rusty_v8", None);
}

fn print_gn_args(gn_out_dir: &Path) {
  assert!(
    Command::new(gn())
      .arg(format!("--script-executable={}", python()))
      .arg("args")
      .arg(gn_out_dir)
      .arg("--list")
      .status()
      .unwrap()
      .success()
  );
}

fn maybe_clone_repo(dest: &str, repo: &str) {
  if !Path::new(&dest).exists() {
    assert!(
      Command::new("git")
        .arg("clone")
        .arg("--depth=1")
        .arg(repo)
        .arg(dest)
        .status()
        .unwrap()
        .success()
    );
  }
}

fn maybe_install_sysroot(arch: &str) {
  let sysroot_path = format!("build/linux/debian_sid_{arch}-sysroot");
  if !PathBuf::from(sysroot_path).is_dir() {
    assert!(
      Command::new(python())
        .arg("./build/linux/sysroot_scripts/install-sysroot.py")
        .arg(format!("--arch={arch}"))
        .status()
        .unwrap()
        .success()
    );
  }
}

fn download_ninja_gn_binaries() {
  let target_dir = build_dir().join("ninja_gn_binaries");

  let gn = target_dir.join("gn").join("gn");
  let ninja = target_dir.join("ninja").join("ninja");
  #[cfg(windows)]
  let gn = gn.with_extension("exe");
  #[cfg(windows)]
  let ninja = ninja.with_extension("exe");

  if !gn.exists() || !ninja.exists() {
    assert!(
      Command::new(python())
        .arg("./tools/ninja_gn_binaries.py")
        .arg("--dir")
        .arg(&target_dir)
        .status()
        .unwrap()
        .success()
    );
  }
  assert!(gn.exists());
  assert!(ninja.exists());
  unsafe {
    env::set_var("GN", gn);
  }
  if env::var("NINJA").is_err() {
    unsafe {
      env::set_var("NINJA", ninja);
    }
  }
}

fn download_rust_toolchain() {
  assert!(
    Command::new(python())
      .arg("./tools/rust_toolchain.py")
      .status()
      .unwrap()
      .success()
  );
}

/// Downloads a GCS dependency listed in V8's DEPS, such as the libclang
/// Python bindings that V8's metagen step needs.
fn download_gcs_dep(dir: &str) {
  assert!(
    Command::new(python())
      .arg("./tools/rust_toolchain.py")
      .arg(dir)
      .status()
      .unwrap()
      .success()
  );
}
