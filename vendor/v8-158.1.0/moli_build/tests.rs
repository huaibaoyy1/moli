#[cfg(test)]
mod test {
  use super::*;

  const MOCK_GRAPH: &str = r#"
digraph ninja {
rankdir="LR"
node [fontsize=10, shape=box, height=0.25]
edge [fontsize=10]
"0x7fc3c040c210" [label="default"]
"0x7fc3c040a7f0" -> "0x7fc3c040c210" [label=" phony"]
"0x7fc3c040a7f0" [label="obj/default.stamp"]
"0x7fc3c040a790" [label="stamp", shape=ellipse]
"0x7fc3c040a790" -> "0x7fc3c040a7f0"
"0x7fc3c040a6c0" -> "0x7fc3c040a790" [arrowhead=none]
"0x7fc3c040a8a0" -> "0x7fc3c040a790" [arrowhead=none]
"0x7fc3c040a920" -> "0x7fc3c040a790" [arrowhead=none]
"0x7fc3c040a6c0" [label="obj/count_bytes.stamp"]
"0x7fc3c040a4d0" -> "0x7fc3c040a6c0" [label=" stamp"]
"0x7fc3c040a4d0" [label="gen/output.txt"]
"0x7fc3c040a400" [label="___count_bytes___build_toolchain_mac_clang_x64__rule", shape=ellipse]
"0x7fc3c040a400" -> "0x7fc3c040a4d0"
"0x7fc3c040a580" -> "0x7fc3c040a400" [arrowhead=none]
"0x7fc3c040a620" -> "0x7fc3c040a400" [arrowhead=none]
"0x7fc3c040a580" [label="../../../example/src/count_bytes.py"]
"0x7fc3c040a620" [label="../../../example/src/input.txt"]
"0x7fc3c040a8a0" [label="foo"]
"0x7fc3c040b5e0" [label="link", shape=ellipse]
"0x7fc3c040b5e0" -> "0x7fc3c040a8a0"
"0x7fc3c040b5e0" -> "0x7fc3c040b6d0"
"0x7fc3c040b5e0" -> "0x7fc3c040b780"
"0x7fc3c040b5e0" -> "0x7fc3c040b820"
"0x7fc3c040b020" -> "0x7fc3c040b5e0" [arrowhead=none]
"0x7fc3c040a920" -> "0x7fc3c040b5e0" [arrowhead=none]
"0x7fc3c040b020" [label="obj/foo/foo.o"]
"0x7fc3c040b0d0" -> "0x7fc3c040b020" [label=" cxx"]
"0x7fc3c040b0d0" [label="../../../example/src/foo.cc"]
"0x7fc3c040a920" [label="obj/libhello.a"]
"0x7fc3c040be00" -> "0x7fc3c040a920" [label=" alink"]
"0x7fc3c040be00" [label="obj/hello/hello.o"]
"0x7fc3c040beb0" -> "0x7fc3c040be00" [label=" cxx"]
"0x7fc3c040beb0" [label="../../../example/src/hello.cc"]
}
  "#;

  #[test]
  fn test_parse_ninja_graph() {
    let files = parse_ninja_graph(MOCK_GRAPH);
    assert!(files.contains("../../../example/src/input.txt"));
    assert!(files.contains("../../../example/src/count_bytes.py"));
    assert!(!files.contains("obj/hello/hello.o"));
  }

  #[test]
  fn test_clang_resource_dir_missing_executable() {
    let clang_bin = env::temp_dir()
      .join(format!("rusty_v8_missing_clang_{}", std::process::id()));
    assert!(clang_resource_dir(&clang_bin).is_err());
  }

  const TEST_VARS: UrlVars = UrlVars {
    tag: "v139.0.0",
    version: "140.0.0",
    target: "x86_64-unknown-linux-gnu",
    profile: "release",
    features: "_ptrcomp",
    file: "librusty_v8_ptrcomp_release_x86_64-unknown-linux-gnu.a.gz",
  };

  #[test]
  fn test_resolved_tag() {
    assert_eq!(resolved_tag(None, "140.0.0"), "v140.0.0");
    // Overrides are used verbatim: no `v` is prepended.
    assert_eq!(resolved_tag(Some("nightly"), "140.0.0"), "nightly");
    assert_eq!(resolved_tag(Some("v139.0.0"), "140.0.0"), "v139.0.0");
  }

  #[test]
  fn test_expand_url_template() {
    assert_eq!(
      expand_url_template(
        "https://ex.com/{tag}/{version}/{target}/{profile}{features}/{file}",
        &TEST_VARS
      ),
      "https://ex.com/v139.0.0/140.0.0/x86_64-unknown-linux-gnu/\
       release_ptrcomp/librusty_v8_ptrcomp_release_x86_64-unknown-linux-gnu.a.gz"
    );
  }

  #[test]
  fn test_candidate_urls_no_mirror() {
    assert_eq!(
      candidate_urls(None, false, &TEST_VARS),
      vec![format!(
        "{DEFAULT_ARTIFACT_BASE}/v139.0.0/{}",
        TEST_VARS.file
      )]
    );
  }

  #[test]
  fn test_candidate_urls_http_mirror() {
    // A remote base mirror keeps the `{base}/{tag}/{file}` layout and fails
    // closed: no flat layout for remote mirrors, no upstream fallback.
    assert_eq!(
      candidate_urls(Some("https://mirror.example"), false, &TEST_VARS),
      vec![format!(
        "https://mirror.example/v139.0.0/{}",
        TEST_VARS.file
      )]
    );
  }

  #[test]
  fn test_candidate_urls_filesystem_mirror() {
    // Filesystem mirrors additionally try the flat `{base}/{file}` layout.
    assert_eq!(
      candidate_urls(Some("/opt/cache"), false, &TEST_VARS),
      vec![
        format!("/opt/cache/v139.0.0/{}", TEST_VARS.file),
        format!("/opt/cache/{}", TEST_VARS.file),
      ]
    );
  }

  #[test]
  fn test_candidate_urls_template_mirror() {
    // A template mirror is used verbatim after substitution; no tag/flat
    // variants are derived from it.
    assert_eq!(
      candidate_urls(
        Some("https://mirror.example/artifacts/{version}/{file}"),
        false,
        &TEST_VARS
      ),
      vec![format!(
        "https://mirror.example/artifacts/140.0.0/{}",
        TEST_VARS.file
      )]
    );
  }

  #[test]
  fn test_archive_urls_file() {
    // A non-directory value is used verbatim, whether it exists or not.
    assert_eq!(
      archive_urls("/path/to/custom_archive.a.gz", "lib.a.gz", "lib.a"),
      vec!["/path/to/custom_archive.a.gz".to_string()]
    );
    assert_eq!(
      archive_urls("https://ex.com/lib.a.gz", "lib.a.gz", "lib.a"),
      vec!["https://ex.com/lib.a.gz".to_string()]
    );
  }

  #[test]
  fn test_archive_urls_directory() {
    // A directory is searched for the expected artifact filename, gzipped
    // first, then plain.
    let dir = env::temp_dir()
      .join(format!("rusty_v8_archive_dir_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(
      archive_urls(dir.to_str().unwrap(), "lib.a.gz", "lib.a"),
      vec![
        dir.join("lib.a.gz").to_string_lossy().into_owned(),
        dir.join("lib.a").to_string_lossy().into_owned(),
      ]
    );
    fs::remove_dir_all(&dir).unwrap();
  }

  #[test]
  fn test_resolve_binding_source_precedence() {
    // RUSTY_V8_SRC_BINDING_PATH wins over RUSTY_V8_SRC_BINDING_URL.
    assert_eq!(
      resolve_binding_source(
        Some("/gen/binding.rs".into()),
        Some("https://ex.com/binding.rs".into())
      ),
      BindingSource::Path("/gen/binding.rs".into())
    );
    assert_eq!(
      resolve_binding_source(None, Some("https://ex.com/binding.rs".into())),
      BindingSource::Url("https://ex.com/binding.rs".into())
    );
    assert_eq!(
      resolve_binding_source(None, None),
      BindingSource::Candidates
    );
    // A set-but-empty URL counts as unset.
    assert_eq!(
      resolve_binding_source(None, Some(String::new())),
      BindingSource::Candidates
    );
  }

  #[test]
  fn test_cache_key_derivation() {
    // The cargo-home cache file name is the escaped `<tag>/<file>` key, so
    // it does not depend on which mirror served the bytes.
    assert_eq!(
      replace_non_alphanumeric(
        "v139.0.0/librusty_v8_release_aarch64-apple-darwin.a.gz"
      ),
      "v139_0_0_librusty_v8_release_aarch64_apple_darwin_a_gz"
    );
  }

  #[test]
  fn test_sha256_vectors() {
    // FIPS 180-4 test vectors.
    assert_eq!(
      sha256_hex(b""),
      "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
      sha256_hex(b"abc"),
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
      sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
      "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
      sha256_hex(&[b'a'; 1_000_000]),
      "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
  }

  #[test]
  fn test_sha256_streaming_updates() {
    // Odd-sized updates must produce the same digest as a single one: this
    // exercises the partial-block carry logic across block boundaries.
    let data = [b'a'; 1_000_000];
    for chunk_size in [1, 37, 63, 64, 65, 999] {
      let mut hasher = Sha256::new();
      for chunk in data.chunks(chunk_size) {
        hasher.update(chunk);
      }
      assert_eq!(
        hasher.finish_hex(),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
        "chunk size {chunk_size}"
      );
    }
  }

  #[test]
  fn test_verify_pinned_source() {
    let path = env::temp_dir()
      .join(format!("rusty_v8_pinned_source_{}", std::process::id()));
    fs::write(&path, b"abc").unwrap();
    let good =
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    // No pin: everything passes. Matching pin (any case): passes.
    assert!(verify_pinned_source(&path, None).is_ok());
    assert!(verify_pinned_source(&path, Some(good)).is_ok());
    assert!(
      verify_pinned_source(&path, Some(good.to_uppercase().as_str())).is_ok()
    );
    // Wrong pin: fails.
    assert!(verify_pinned_source(&path, Some(&"0".repeat(64))).is_err());
    fs::remove_file(&path).unwrap();
  }

  #[test]
  fn test_checksum_read_write() {
    let path = env::temp_dir()
      .join(format!("rusty_v8_checksum_{}.sum", std::process::id()));

    // Legacy format: the bare source URL, as written by older builds.
    fs::write(&path, "https://ex.com/lib.a.gz").unwrap();
    let legacy = read_checksum(&path).unwrap();
    assert_eq!(legacy.url, "https://ex.com/lib.a.gz");
    assert_eq!(legacy.archive_sha256, None);
    assert_eq!(legacy.sha256, None);

    // Current format round-trips.
    write_checksum(
      &path,
      &ArtifactChecksum {
        url: "https://ex.com/lib.a.gz".to_string(),
        archive_sha256: Some("aa".repeat(32)),
        sha256: Some("bb".repeat(32)),
      },
    );
    let current = read_checksum(&path).unwrap();
    assert_eq!(current.url, "https://ex.com/lib.a.gz");
    assert_eq!(current.archive_sha256, Some("aa".repeat(32)));
    assert_eq!(current.sha256, Some("bb".repeat(32)));

    fs::remove_file(&path).unwrap();
  }

  #[test]
  fn test_verify_recorded_artifact() {
    let path =
      env::temp_dir().join(format!("rusty_v8_recorded_{}", std::process::id()));
    fs::write(&path, b"abc").unwrap();
    let abc_hash =
      "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    // A matching recorded hash allows reuse; a mismatch forces a re-fetch.
    let record = |sha256: Option<String>| ArtifactChecksum {
      url: "https://ex.com/lib.a.gz".to_string(),
      archive_sha256: None,
      sha256,
    };
    assert!(verify_recorded_artifact(
      &path,
      &record(Some(abc_hash.to_string())),
      None
    ));
    assert!(!verify_recorded_artifact(
      &path,
      &record(Some("00".repeat(32))),
      None
    ));

    // A legacy record without a hash forces a re-fetch: the on-disk bytes
    // are not adopted as truth, so pre-existing corruption cannot be
    // grandfathered in.
    assert!(!verify_recorded_artifact(&path, &record(None), None));

    // A pinned archive hash cannot be checked against a record without one.
    assert!(!verify_recorded_artifact(
      &path,
      &record(Some(abc_hash.to_string())),
      Some(&"0".repeat(64))
    ));

    fs::remove_file(&path).unwrap();
    let _ = fs::remove_file(static_checksum_path(&path));
  }

  #[test]
  fn test_candidate_urls_mirror_fallback() {
    // RUSTY_V8_MIRROR_FALLBACK=1 appends the upstream release after the
    // mirror entries.
    assert_eq!(
      candidate_urls(Some("/opt/cache"), true, &TEST_VARS),
      vec![
        format!("/opt/cache/v139.0.0/{}", TEST_VARS.file),
        format!("/opt/cache/{}", TEST_VARS.file),
        format!("{DEFAULT_ARTIFACT_BASE}/v139.0.0/{}", TEST_VARS.file),
      ]
    );
    // Without a mirror the flag changes nothing: upstream is the only
    // candidate either way.
    assert_eq!(
      candidate_urls(None, true, &TEST_VARS),
      candidate_urls(None, false, &TEST_VARS)
    );
  }

  #[test]
  fn test_explicit_linux_bindgen_args_for_glibc_cross_compile() {
    assert_eq!(
      explicit_linux_bindgen_args(
        "gnu",
        Some("/opt/llvm/lib/clang/21"),
        None,
        Some("/opt/aarch64-linux-gnu"),
      ),
      vec![
        "-resource-dir=/opt/llvm/lib/clang/21",
        "-isystem/opt/aarch64-linux-gnu/include",
      ]
    );
  }

  #[test]
  fn test_explicit_linux_bindgen_args_keep_libc_inputs_target_scoped() {
    assert_eq!(
      explicit_linux_bindgen_args(
        "musl",
        Some("/opt/llvm/lib/clang/21"),
        Some("/opt/musl-sysroot"),
        Some("/opt/glibc-prefix"),
      ),
      vec![
        "-resource-dir=/opt/llvm/lib/clang/21",
        "--sysroot=/opt/musl-sysroot",
      ]
    );
    assert!(
      explicit_linux_bindgen_args(
        "uclibc",
        None,
        Some("/opt/musl-sysroot"),
        Some("/opt/glibc-prefix"),
      )
      .is_empty()
    );
  }

  #[test]
  fn test_explicit_linux_bindgen_args_for_resource_dir_only() {
    assert_eq!(
      explicit_linux_bindgen_args(
        "gnu",
        Some("/opt/llvm/lib/clang/21"),
        None,
        None,
      ),
      vec!["-resource-dir=/opt/llvm/lib/clang/21"]
    );
  }
}
