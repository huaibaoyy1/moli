fn prebuilt_profile() -> &'static str {
  let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
  // Use v8 in release mode unless $V8_FORCE_DEBUG=true
  // Note: we always use the release build on windows.
  if target_os != "windows" && env_bool("V8_FORCE_DEBUG") {
    "debug"
  } else {
    "release"
  }
}

fn multi_cage_requested() -> bool {
  env::var("CARGO_FEATURE_V8_ENABLE_MULTI_CAGE").is_ok()
}

/// The multi-cage configuration differs from the published `_ptrcomp` builds in
/// ways that don't show up at link time: it swaps
/// `V8_COMPRESS_POINTERS_IN_SHARED_CAGE` for
/// `V8_COMPRESS_POINTERS_IN_MULTIPLE_CAGES` and turns off partition_alloc and
/// the external code space. Nothing publishes a static library built that way,
/// so without this check enabling the feature would quietly download the shared
/// cage `_ptrcomp` library, link successfully, and leave
/// `IsolateGroup::can_create_new_groups()` returning false at run time.
fn check_multi_cage_config() {
  if !multi_cage_requested() {
    return;
  }
  assert!(
    env::var("CARGO_FEATURE_V8_ENABLE_SANDBOX").is_err(),
    "The 'v8_enable_multi_cage' and 'v8_enable_sandbox' features are mutually \
     exclusive: V8's sandbox requires a shared pointer compression cage."
  );
  // A custom archive is the other supported way to consume an experimental
  // configuration, so take the embedder's word for it if one is supplied.
  assert!(
    env_bool("V8_FROM_SOURCE") || env::var_os("RUSTY_V8_ARCHIVE").is_some(),
    "The 'v8_enable_multi_cage' feature requires building V8 from source (set \
     V8_FROM_SOURCE=1) or supplying a matching library via RUSTY_V8_ARCHIVE. \
     No prebuilt libraries are published for this configuration, and the \
     prebuilt '_ptrcomp' libraries use a shared cage, in which isolate groups \
     cannot be created."
  );
}

fn prebuilt_features_suffix() -> String {
  let mut features = String::new();
  if env::var("CARGO_FEATURE_V8_ENABLE_POINTER_COMPRESSION").is_ok() {
    features.push_str("_ptrcomp");
  }
  if env::var("CARGO_FEATURE_V8_ENABLE_SANDBOX").is_ok() {
    features.push_str("_sandbox");
  }
  features
}

fn static_lib_name(suffix: &str) -> String {
  let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
  if target_os == "windows" {
    format!("rusty_v8{suffix}.lib")
  } else {
    format!("librusty_v8{suffix}.a")
  }
}

const DEFAULT_ARTIFACT_BASE: &str =
  "https://github.com/denoland/rusty_v8/releases/download";

/// Values substituted into artifact URLs and URL templates.
struct UrlVars<'a> {
  /// Release tag path segment, e.g. `v152.0.0` (see [`resolved_tag`]).
  tag: &'a str,
  /// Raw `CARGO_PKG_VERSION`, without the `v` prefix.
  version: &'a str,
  /// The `TARGET` triple.
  target: &'a str,
  /// `release` or `debug`, from [`prebuilt_profile`].
  profile: &'a str,
  /// Feature suffix from [`prebuilt_features_suffix`].
  features: &'a str,
  /// The full artifact filename.
  file: &'a str,
}

/// The tag path segment under which prebuilt artifacts are looked up.
/// `RUSTY_V8_MIRROR_TAG` overrides the default `v{version}` verbatim (no `v`
/// is prepended), so mirrors can serve artifacts from e.g. the last published
/// tag while `Cargo.toml` carries an unpublished version.
fn resolved_tag(tag_override: Option<&str>, version: &str) -> String {
  match tag_override {
    Some(tag) => tag.to_string(),
    None => format!("v{version}"),
  }
}

/// Expand `{tag}`, `{version}`, `{target}`, `{profile}`, `{features}` and
/// `{file}` placeholders in a `RUSTY_V8_MIRROR` template.
fn expand_url_template(template: &str, vars: &UrlVars) -> String {
  template
    .replace("{tag}", vars.tag)
    .replace("{version}", vars.version)
    .replace("{target}", vars.target)
    .replace("{profile}", vars.profile)
    .replace("{features}", vars.features)
    .replace("{file}", vars.file)
}

fn is_remote_url(url: &str) -> bool {
  url.starts_with("http:") || url.starts_with("https:")
}

/// The ordered list of URLs an artifact is fetched from:
///
/// 1. The mirror, if `RUSTY_V8_MIRROR` is set. A value containing a `{`
///    placeholder is treated as a full URL template; otherwise it is a base
///    and the artifact is looked up at `{base}/{tag}/{file}`.
/// 2. For plain (non-template) filesystem mirrors only: the flat layout
///    `{base}/{file}`, so a directory of downloaded artifacts works as a
///    cache without tag subdirectories.
/// 3. The upstream GitHub release. When a mirror is configured this entry is
///    only present with `fallback` (`RUSTY_V8_MIRROR_FALLBACK=1`): a mirror
///    fails closed by default and never silently reaches the network.
fn candidate_urls(
  mirror: Option<&str>,
  fallback: bool,
  vars: &UrlVars,
) -> Vec<String> {
  let mut urls = Vec::new();
  if let Some(mirror) = mirror {
    if mirror.contains('{') {
      urls.push(expand_url_template(mirror, vars));
    } else {
      urls.push(format!("{mirror}/{}/{}", vars.tag, vars.file));
      if !is_remote_url(mirror) {
        urls.push(format!("{mirror}/{}", vars.file));
      }
    }
  }
  if mirror.is_none() || fallback {
    urls.push(format!(
      "{DEFAULT_ARTIFACT_BASE}/{}/{}",
      vars.tag, vars.file
    ));
  }
  urls
}

/// [`candidate_urls`] with all inputs read from the environment.
fn artifact_url_candidates(file: &str) -> Vec<String> {
  let version = env::var("CARGO_PKG_VERSION").unwrap();
  let tag_override = env::var("RUSTY_V8_MIRROR_TAG").ok();
  let tag = resolved_tag(tag_override.as_deref(), &version);
  let target = env::var("TARGET").unwrap();
  let features = prebuilt_features_suffix();
  let vars = UrlVars {
    tag: &tag,
    version: &version,
    target: &target,
    profile: prebuilt_profile(),
    features: &features,
    file,
  };
  let mirror = env::var("RUSTY_V8_MIRROR").ok();
  let fallback = env_bool("RUSTY_V8_MIRROR_FALLBACK");
  if mirror.is_some() && !fallback {
    println!(
      "RUSTY_V8_MIRROR is set; not falling back to {DEFAULT_ARTIFACT_BASE} \
       (set RUSTY_V8_MIRROR_FALLBACK=1 to enable)"
    );
  }
  candidate_urls(mirror.as_deref(), fallback, &vars)
}

/// Candidate locations for a `RUSTY_V8_ARCHIVE` value. A value naming an
/// existing directory is searched for the expected artifact filename
/// (gzipped first, then plain); anything else is used verbatim as a URL or
/// file path, exactly as before.
fn archive_urls(archive: &str, gz_name: &str, plain_name: &str) -> Vec<String> {
  let path = Path::new(archive);
  if path.is_dir() {
    vec![
      path.join(gz_name).to_string_lossy().into_owned(),
      path.join(plain_name).to_string_lossy().into_owned(),
    ]
  } else {
    vec![archive.to_string()]
  }
}

/// How the prebuilt src binding file is obtained.
/// `RUSTY_V8_SRC_BINDING_PATH` names a local file that is used directly (no
/// download, no copy) and wins over `RUSTY_V8_SRC_BINDING_URL`, which
/// short-circuits the mirror/upstream candidates with exactly one URL or
/// path to fetch from -- mirroring what `RUSTY_V8_ARCHIVE` does for the
/// static lib. With neither set the usual candidate list is tried.
#[derive(Debug, PartialEq)]
enum BindingSource {
  Path(String),
  Url(String),
  Candidates,
}

fn resolve_binding_source(
  path: Option<String>,
  url: Option<String>,
) -> BindingSource {
  // A set-but-empty URL counts as unset, like the boolean toggles.
  let url = url.filter(|url| !url.is_empty());
  match (path, url) {
    (Some(path), _) => BindingSource::Path(path),
    (None, Some(url)) => BindingSource::Url(url),
    (None, None) => BindingSource::Candidates,
  }
}

/// Cache key under `~/.cargo/.rusty_v8`: `<tag>/<artifact filename>`,
/// escaped with [`replace_non_alphanumeric`] to form the file name. Keying
/// on the tag and filename (rather than the full source URL) lets the cache
/// survive switching mirrors without re-downloading identical bytes.
fn artifact_cache_key(file: &str) -> String {
  let version = env::var("CARGO_PKG_VERSION").unwrap();
  let tag =
    resolved_tag(env::var("RUSTY_V8_MIRROR_TAG").ok().as_deref(), &version);
  format!("{tag}/{file}")
}

fn static_lib_path() -> PathBuf {
  static_lib_dir().join(static_lib_name(""))
}

fn static_checksum_path(path: &Path) -> PathBuf {
  let mut path = path.to_path_buf();
  path.set_extension("sum");
  path
}

fn static_lib_dir() -> PathBuf {
  build_dir().join("gn_out").join("obj")
}

fn build_dir() -> PathBuf {
  let cwd = env::current_dir().unwrap();

  // target/debug//build/rusty_v8-d9e5a424d4f96994/out/
  let out_dir = env::var_os("OUT_DIR").expect(
    "The 'OUT_DIR' environment is not set (it should be something like \
     'target/debug/rusty_v8-{hash}').",
  );
  let out_dir_abs = cwd.join(out_dir);

  // This would be `target/debug` or `target/release`
  out_dir_abs
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .parent()
    .unwrap()
    .to_path_buf()
}

fn replace_non_alphanumeric(url: &str) -> String {
  url
    .chars()
    .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
    .collect()
}

/// Minimal streaming SHA-256 (FIPS 180-4). None of the existing
/// build-dependencies expose a cryptographic hash, and content verification
/// is not worth a new dependency in a build script, so this is hand-rolled
/// and checked against the FIPS test vectors (see the unit tests).
struct Sha256 {
  state: [u32; 8],
  block: [u8; 64],
  block_len: usize,
  total_len: u64,
}

impl Sha256 {
  #[rustfmt::skip]
  const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5,
    0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3,
    0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc,
    0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
    0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
    0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5,
    0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208,
    0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
  ];

  fn new() -> Self {
    Self {
      state: [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c,
        0x1f83d9ab, 0x5be0cd19,
      ],
      block: [0; 64],
      block_len: 0,
      total_len: 0,
    }
  }

  fn update(&mut self, data: &[u8]) {
    self.total_len += data.len() as u64;
    let mut offset = 0;
    while offset < data.len() {
      let take = (64 - self.block_len).min(data.len() - offset);
      self.block[self.block_len..self.block_len + take]
        .copy_from_slice(&data[offset..offset + take]);
      self.block_len += take;
      offset += take;
      if self.block_len == 64 {
        let block = self.block;
        self.compress(&block);
        self.block_len = 0;
      }
    }
  }

  fn compress(&mut self, block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, word) in w.iter_mut().take(16).enumerate() {
      *word = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
    }
    for i in 16..64 {
      let s0 = w[i - 15].rotate_right(7)
        ^ w[i - 15].rotate_right(18)
        ^ (w[i - 15] >> 3);
      let s1 = w[i - 2].rotate_right(17)
        ^ w[i - 2].rotate_right(19)
        ^ (w[i - 2] >> 10);
      w[i] = w[i - 16]
        .wrapping_add(s0)
        .wrapping_add(w[i - 7])
        .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = self.state;
    for (&k, &wi) in Self::K.iter().zip(w.iter()) {
      let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
      let ch = (e & f) ^ (!e & g);
      let t1 = h
        .wrapping_add(s1)
        .wrapping_add(ch)
        .wrapping_add(k)
        .wrapping_add(wi);
      let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
      let maj = (a & b) ^ (a & c) ^ (b & c);
      let t2 = s0.wrapping_add(maj);
      h = g;
      g = f;
      f = e;
      e = d.wrapping_add(t1);
      d = c;
      c = b;
      b = a;
      a = t1.wrapping_add(t2);
    }
    for (s, v) in self.state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
      *s = s.wrapping_add(v);
    }
  }

  fn finish_hex(mut self) -> String {
    let bit_len = self.total_len * 8;
    self.update(&[0x80]);
    while self.block_len != 56 {
      self.update(&[0]);
    }
    self.update(&bit_len.to_be_bytes());
    self
      .state
      .iter()
      .map(|word| format!("{word:08x}"))
      .collect()
  }
}

/// One-shot [`Sha256`] over an in-memory slice; only the tests need it, the
/// build itself hashes files via [`sha256_hex_of_file`].
#[cfg(test)]
fn sha256_hex(data: &[u8]) -> String {
  let mut hasher = Sha256::new();
  hasher.update(data);
  hasher.finish_hex()
}

fn sha256_hex_of_file(path: &Path) -> Result<String, String> {
  let mut file = fs::File::open(path)
    .map_err(|e| format!("failed to open {}: {e}", path.display()))?;
  let mut hasher = Sha256::new();
  let mut buffer = [0u8; 64 * 1024];
  loop {
    let n = file
      .read(&mut buffer)
      .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    if n == 0 {
      break;
    }
    hasher.update(&buffer[..n]);
  }
  Ok(hasher.finish_hex())
}

/// What the `.sum` file next to a downloaded artifact records. Older builds
/// stored the bare source URL; current builds additionally record the
/// SHA-256 of the fetched archive bytes (as served, before decompression)
/// and of the artifact as written to disk, so a cached artifact can be
/// verified instead of trusted on the URL string alone.
struct ArtifactChecksum {
  url: String,
  archive_sha256: Option<String>,
  sha256: Option<String>,
}

fn read_checksum(path: &Path) -> Option<ArtifactChecksum> {
  let content = fs::read_to_string(path).ok()?;
  if !content.starts_with("url ") {
    // Legacy format: the file holds nothing but the source URL.
    return Some(ArtifactChecksum {
      url: content,
      archive_sha256: None,
      sha256: None,
    });
  }
  let mut url = None;
  let mut archive_sha256 = None;
  let mut sha256 = None;
  for line in content.lines() {
    if let Some(value) = line.strip_prefix("url ") {
      url = Some(value.to_string());
    } else if let Some(value) = line.strip_prefix("archive-sha256 ") {
      archive_sha256 = Some(value.to_string());
    } else if let Some(value) = line.strip_prefix("sha256 ") {
      sha256 = Some(value.to_string());
    }
  }
  Some(ArtifactChecksum {
    url: url?,
    archive_sha256,
    sha256,
  })
}

fn write_checksum(path: &Path, checksum: &ArtifactChecksum) {
  let mut content = format!("url {}\n", checksum.url);
  if let Some(hash) = &checksum.archive_sha256 {
    content.push_str(&format!("archive-sha256 {hash}\n"));
  }
  if let Some(hash) = &checksum.sha256 {
    content.push_str(&format!("sha256 {hash}\n"));
  }
  fs::write(path, content)
    .unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
}

/// The `RUSTY_V8_ARCHIVE_SHA256` pin for the static lib archive, if set.
/// The value is the SHA-256 of the archive bytes as fetched or copied,
/// before decompression -- i.e. what `sha256sum` reports on the `.gz`
/// release asset, or on the plain file when the source is not gzipped.
/// A set-but-empty variable counts as unset, like the boolean toggles.
fn pinned_archive_sha256() -> Option<String> {
  let value = env::var("RUSTY_V8_ARCHIVE_SHA256").ok()?;
  if value.is_empty() {
    return None;
  }
  if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
    panic!(
      "RUSTY_V8_ARCHIVE_SHA256 must be 64 hexadecimal characters, got {value:?}"
    );
  }
  Some(value)
}

/// With a hash pinned, check a local source archive against it before use.
fn verify_pinned_source(
  path: &Path,
  expected_sha256: Option<&str>,
) -> Result<(), String> {
  let Some(expected) = expected_sha256 else {
    return Ok(());
  };
  let actual = sha256_hex_of_file(path)?;
  if actual.eq_ignore_ascii_case(expected) {
    Ok(())
  } else {
    Err(format!(
      "SHA-256 mismatch for {}: expected {expected}, got {actual}",
      path.display()
    ))
  }
}

/// Decide whether an artifact left behind by a previous build can be reused,
/// by checking its recorded SHA-256 against the file on disk. Returns false
/// to force a re-download. Records made before hashes were kept (by older
/// versions of this script) also force a re-download: adopting the on-disk
/// bytes as truth would grandfather in pre-existing corruption forever,
/// while one fresh download records a hash actually tied to the source.
fn verify_recorded_artifact(
  filename: &Path,
  recorded: &ArtifactChecksum,
  expected_archive_sha256: Option<&str>,
) -> bool {
  // A pinned archive hash can only be checked against a recorded one;
  // records without one force a re-download so the pin is actually enforced.
  if let Some(expected) = expected_archive_sha256 {
    match &recorded.archive_sha256 {
      Some(actual) if actual.eq_ignore_ascii_case(expected) => {}
      _ => return false,
    }
  }
  match &recorded.sha256 {
    Some(recorded_hash) => {
      let actual = sha256_hex_of_file(filename).unwrap_or_default();
      if actual.eq_ignore_ascii_case(recorded_hash) {
        true
      } else {
        println!(
          "SHA-256 of {} does not match the recorded value \
           (expected {recorded_hash}, got {actual}); re-fetching",
          filename.display()
        );
        false
      }
    }
    None => {
      println!(
        "No SHA-256 recorded for {}; re-fetching",
        filename.display()
      );
      false
    }
  }
}

/// Fetch an artifact into `filename`, trying each candidate URL in order.
/// Panics with the full list of attempted URLs, and the escape hatches, if
/// every candidate fails.
fn download_artifact(
  urls: &[String],
  filename: &Path,
  cache_key: Option<&str>,
  expected_archive_sha256: Option<&str>,
) {
  if let Err(error) =
    try_download_artifact(urls, filename, cache_key, expected_archive_sha256)
  {
    panic!("{error}");
  }
}

/// Like [`download_artifact`], but returns the diagnostic instead of
/// panicking, so callers can fall back on failure (e.g.
/// `RUSTY_V8_SKIP_DOWNLOAD` reusing an existing binding).
fn try_download_artifact(
  urls: &[String],
  filename: &Path,
  cache_key: Option<&str>,
  expected_archive_sha256: Option<&str>,
) -> Result<(), String> {
  // Reuse the existing file if it was fetched from any URL we would fetch
  // from now and its content still matches the recorded hash.
  if filename.exists()
    && let Some(recorded) = read_checksum(&static_checksum_path(filename))
    && urls.contains(&recorded.url)
    && verify_recorded_artifact(filename, &recorded, expected_archive_sha256)
  {
    return Ok(());
  }

  let mut errors = Vec::new();
  for url in urls {
    println!("Trying to fetch from {url}");
    match download_file(url, filename, cache_key, expected_archive_sha256) {
      Ok(()) => return Ok(()),
      Err(error) => {
        println!("Failed to fetch from {url}: {error}");
        errors.push(format!("- {url}: {error}"));
      }
    }
  }
  // A configured mirror fails closed: mention the opt-in that would have
  // allowed falling back to the upstream release.
  let fallback_hint = if env::var("RUSTY_V8_MIRROR").is_ok()
    && !env_bool("RUSTY_V8_MIRROR_FALLBACK")
  {
    " Set RUSTY_V8_MIRROR_FALLBACK=1 to fall back to the upstream GitHub \
     release when the mirror misses."
  } else {
    ""
  };
  Err(format!(
    "Failed to fetch the V8 prebuilt artifact {}. Tried:\n{}\n\
     If no prebuilt artifact is published for your target or version, \
     compile V8 from source by setting V8_FROM_SOURCE=1. You can also point \
     the build at an artifact via RUSTY_V8_ARCHIVE (static lib), a binding \
     via RUSTY_V8_SRC_BINDING_URL or RUSTY_V8_SRC_BINDING_PATH (src binding \
     only), a mirror via RUSTY_V8_MIRROR, or another release tag via \
     RUSTY_V8_MIRROR_TAG.{fallback_hint}",
    filename.display(),
    errors.join("\n")
  ))
}

fn download_file(
  url: &str,
  filename: &Path,
  cache_key: Option<&str>,
  expected_archive_sha256: Option<&str>,
) -> Result<(), String> {
  if !is_remote_url(url) {
    verify_pinned_source(Path::new(url), expected_archive_sha256)?;
    copy_archive(url, filename)?;
    // Local copies are not recorded in the checksum file; remove any stale
    // record of a previous http(s) download so it cannot mask this copy.
    let _ = fs::remove_file(static_checksum_path(filename));
    return Ok(());
  }

  // If there is a matching file in `.cargo/.rusty_v8`, use that instead of
  // downloading. The cache is keyed on `<tag>/<artifact filename>` so it is
  // shared across mirrors; the escaped full URL is still recognized as a
  // legacy key so existing caches keep working.
  if let Ok(cargo_home) = home::cargo_home() {
    let cache_dir = cargo_home.join(".rusty_v8");
    let mut cache_paths = Vec::new();
    if let Some(key) = cache_key {
      cache_paths.push(cache_dir.join(replace_non_alphanumeric(key)));
    }
    cache_paths.push(cache_dir.join(replace_non_alphanumeric(url)));
    for path in cache_paths {
      println!("Looking for download in '{path:?}'");
      if !path.exists() {
        continue;
      }
      if let Err(error) = verify_pinned_source(&path, expected_archive_sha256) {
        // A bad cache entry should not disable this URL; fall through and
        // download it.
        println!("Ignoring cached {path:?}: {error}");
        continue;
      }
      match copy_archive(&path.to_string_lossy(), filename) {
        Ok(()) => {
          // Local copies are not recorded in the checksum file; remove any
          // stale record of a previous http(s) download.
          let _ = fs::remove_file(static_checksum_path(filename));
          return Ok(());
        }
        Err(error) => println!("Failed to copy {path:?}: {error}"),
      }
    }
  }

  let tmpfile = filename.with_extension("tmp");
  if tmpfile.exists() {
    println!("Deleting old tmpfile {}", tmpfile.display());
    fs::remove_file(&tmpfile)
      .map_err(|e| format!("failed to delete {}: {e}", tmpfile.display()))?;
  }

  // Try downloading with deno first, then python, then curl.
  println!("Downloading {url}");
  let status = which("deno").ok().and_then(|deno| {
    println!("Trying with Deno...");
    Command::new(deno)
      .arg("eval")
      .arg(
        "const [url, path] = Deno.args; \
         const resp = await fetch(url); \
         if (!resp.ok) Deno.exit(1); \
         const file = await Deno.open(path, { write: true, create: true }); \
         await resp.body.pipeTo(file.writable);",
      )
      // Note: `deno eval` runs with all permissions implicitly granted and does
      // not accept `--allow-*` flags, so passing them here makes `deno eval`
      // error out ("unexpected argument '--allow-net'") and the download
      // silently falls back to Python/curl.
      .arg("--")
      .arg(url)
      .arg(&tmpfile)
      .status()
      .ok()
      .filter(|s| s.success())
  });

  // Try downloading with python. Python is a V8 build dependency,
  // so this saves us from adding a Rust HTTP client dependency.
  let status = match status {
    Some(status) => Some(status),
    _ => {
      println!("Trying with Python...");
      let python_status = Command::new(python())
        .arg("./tools/download_file.py")
        .arg("--url")
        .arg(url)
        .arg("--filename")
        .arg(&tmpfile)
        .status();

      // Python is only a required dependency for `V8_FROM_SOURCE` builds.
      // If python is not available, try falling back to curl. A missing curl
      // binary is not fatal either; it counts as a failed download and falls
      // through to the diagnostic below.
      match python_status {
        Ok(status) if status.success() => Some(status),
        _ => {
          println!("Python downloader failed, trying with curl.");
          Command::new("curl")
            .arg("-L")
            .arg("-f")
            .arg("-s")
            .arg("-o")
            .arg(&tmpfile)
            .arg(url)
            .status()
            .ok()
        }
      }
    }
  };

  // Check the download was successful; clean up the partial download if not.
  if !status.is_some_and(|status| status.success()) {
    if tmpfile.exists() {
      let _ = fs::remove_file(&tmpfile);
    }
    return Err(
      "no downloader (deno, python, curl) could fetch the URL".to_string(),
    );
  }
  if !tmpfile.exists() {
    return Err("downloader reported success but produced no file".to_string());
  }

  // Hash the downloaded bytes (before decompression) and verify them against
  // a pinned hash, if any, before the artifact is put in place.
  let archive_sha256 = match sha256_hex_of_file(&tmpfile) {
    Ok(hash) => hash,
    Err(error) => {
      let _ = fs::remove_file(&tmpfile);
      return Err(error);
    }
  };
  if let Some(expected) = expected_archive_sha256
    && !archive_sha256.eq_ignore_ascii_case(expected)
  {
    let _ = fs::remove_file(&tmpfile);
    return Err(format!(
      "SHA-256 mismatch for {url}: expected {expected}, got {archive_sha256}"
    ));
  }

  // Move file & record the source URL and content hashes.
  if let Err(error) = copy_archive(&tmpfile.to_string_lossy(), filename) {
    let _ = fs::remove_file(&tmpfile);
    return Err(error);
  }
  fs::remove_file(&tmpfile)
    .map_err(|e| format!("failed to delete {}: {e}", tmpfile.display()))?;
  write_checksum(
    &static_checksum_path(filename),
    &ArtifactChecksum {
      url: url.to_string(),
      archive_sha256: Some(archive_sha256),
      sha256: sha256_hex_of_file(filename).ok(),
    },
  );

  assert!(filename.exists());
  assert!(static_checksum_path(filename).exists());
  assert!(!tmpfile.exists());
  Ok(())
}

fn download_static_lib_binaries() {
  let dir = static_lib_dir();
  fs::create_dir_all(&dir)
    .unwrap_or_else(|e| panic!("failed to create {}: {e}", dir.display()));
  println!("cargo:rustc-link-search={}", dir.display());

  // RUSTY_V8_SKIP_DOWNLOAD skips fetching the static library (including from
  // RUSTY_V8_ARCHIVE) so that `cargo check` and rust-analyzer can resolve the
  // crate without the prebuilt artifact. The (small) src binding file is
  // still fetched; only linking requires the static library. A library left
  // behind by a previous build is linked as usual.
  if env_bool("RUSTY_V8_SKIP_DOWNLOAD") {
    if static_lib_path().exists() {
      println!(
        "cargo:warning=RUSTY_V8_SKIP_DOWNLOAD is set; using the existing {} \
         as-is (it may be stale)",
        static_lib_path().display()
      );
      if pinned_archive_sha256().is_some() {
        println!(
          "cargo:warning=RUSTY_V8_ARCHIVE_SHA256 is not verified when \
           RUSTY_V8_SKIP_DOWNLOAD is set"
        );
      }
    } else {
      println!(
        "cargo:warning=RUSTY_V8_SKIP_DOWNLOAD is set; the V8 static library \
         was not downloaded. `cargo check` will work, but linking will fail \
         with 'could not find native static library `rusty_v8`' until this \
         is built again without RUSTY_V8_SKIP_DOWNLOAD"
      );
    }
    return;
  }

  let target = env::var("TARGET").unwrap();
  let profile = prebuilt_profile();
  let features = prebuilt_features_suffix();
  let lib_name = static_lib_name(&format!("{features}_{profile}_{target}"));
  let gz_name = format!("{lib_name}.gz");
  let expected_sha256 = pinned_archive_sha256();

  // RUSTY_V8_ARCHIVE short-circuits the mirror/upstream candidates entirely:
  // it points at exactly one archive, or at a directory to look up the
  // expected artifact filename in. The cargo-home cache is only keyed for
  // candidate URLs, not for explicit overrides.
  let (urls, cache_key) =
    if let Ok(custom_archive) = env::var("RUSTY_V8_ARCHIVE") {
      (archive_urls(&custom_archive, &gz_name, &lib_name), None)
    } else {
      (
        artifact_url_candidates(&gz_name),
        Some(artifact_cache_key(&gz_name)),
      )
    };
  println!("static lib URLs: {urls:?}");

  download_artifact(
    &urls,
    &static_lib_path(),
    cache_key.as_deref(),
    expected_sha256.as_deref(),
  );
}

fn decompress_to_writer<R, W>(input: &mut R, output: &mut W) -> io::Result<()>
where
  R: Read,
  W: Write,
{
  let mut inflate_state = InflateState::default();
  let mut input_buffer = [0; 16 * 1024];
  let mut output_buffer = [0; 16 * 1024];
  let mut input_offset = 0;

  // Skip the gzip header
  gzip_header::read_gz_header(input)?;

  loop {
    let bytes_read = input.read(&mut input_buffer[input_offset..])?;
    let bytes_avail = input_offset + bytes_read;

    let StreamResult {
      bytes_consumed,
      bytes_written,
      status,
    } = inflate(
      &mut inflate_state,
      &input_buffer[..bytes_avail],
      &mut output_buffer,
      MZFlush::None,
    );

    if status != Ok(MZStatus::Ok) && status != Ok(MZStatus::StreamEnd) {
      return Err(io::Error::other(format!("Decompression error {status:?}")));
    }

    output.write_all(&output_buffer[..bytes_written])?;

    // Move remaining bytes to the beginning of the buffer
    input_buffer.copy_within(bytes_consumed..bytes_avail, 0);
    input_offset = bytes_avail - bytes_consumed;

    if status == Ok(MZStatus::StreamEnd) {
      break; // End of decompression
    }
  }

  Ok(())
}

/// Copy the V8 archive at `url` to `filename`.
///
/// This function doesn't use [`fs::copy`] because that would
/// preserve the file attributes such as ownership and mode flags.
/// Instead, it copies the file contents to a new file.
/// This is necessary because the V8 archive could live inside a read-only
/// filesystem, and subsequent builds would fail to overwrite it.
fn copy_archive(url: &str, filename: &Path) -> Result<(), String> {
  println!("Copying {url} to {filename:?}");
  // Write to a scratch file and rename into place on success, so a source
  // that fails partway through cannot truncate a previously good artifact.
  let partfile = filename.with_extension("part");
  let result = copy_archive_to(url, &partfile).and_then(|()| {
    fs::rename(&partfile, filename).map_err(|e| {
      format!(
        "failed to rename {} to {}: {e}",
        partfile.display(),
        filename.display()
      )
    })
  });
  if result.is_err() && partfile.exists() {
    let _ = fs::remove_file(&partfile);
  }
  result
}

fn copy_archive_to(url: &str, dst_path: &Path) -> Result<(), String> {
  let mut src = fs::File::open(url)
    .map_err(|e| format!("failed to open source archive {url}: {e}"))?;
  let mut dst = fs::File::create(dst_path)
    .map_err(|e| format!("failed to create {}: {e}", dst_path.display()))?;

  // Allow both GZIP and non-GZIP downloads
  let mut header = [0; 2];
  src
    .read_exact(&mut header)
    .map_err(|e| format!("failed to read source archive {url}: {e}"))?;
  src
    .seek(io::SeekFrom::Start(0))
    .map_err(|e| format!("failed to seek source archive {url}: {e}"))?;
  if header == [0x1f, 0x8b] {
    println!("Detected GZIP archive: {url}");
    decompress_to_writer(&mut src, &mut dst).map_err(|e| {
      format!(
        "failed to decompress {url} into {}: {e}",
        dst_path.display()
      )
    })?;
  } else {
    println!("Not a GZIP archive: {url}");
    io::copy(&mut src, &mut dst).map_err(|e| {
      format!("failed to copy {url} to {}: {e}", dst_path.display())
    })?;
  }
  Ok(())
}

fn inspector_archive_uses_custom_libcxx() -> bool {
  if env_bool("V8_FROM_SOURCE") {
    let args = fs::read_to_string(build_dir().join("gn_out/args.gn"))
      .expect("read GN configuration for the Inspector client ABI");
    return args.lines().any(|line| {
      line.split_once('=').is_some_and(|(key, value)| {
        key.trim() == "use_custom_libcxx" && value.trim() == "true"
      })
    });
  }

  // The upstream release filenames do not distinguish the libc++ feature.
  // A custom archive uses the same library selection as print_link_flags.
  env::var_os("RUSTY_V8_ARCHIVE").is_none() || uses_custom_libcxx()
}

fn uses_custom_libcxx() -> bool {
  env::var_os("CARGO_FEATURE_USE_CUSTOM_LIBCXX").is_some()
    && !env::var("GN_ARGS").is_ok_and(|gn_args| {
      gn_args
        .split_whitespace()
        .any(|arg| arg == "use_custom_libcxx=false")
    })
}
