import assert from 'node:assert/strict';
import test from 'node:test';
import { spawnSync } from 'node:child_process';
import { mkdirSync, writeFileSync, copyFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));

/** 用实际生产guard验证Cargo缓存；参数为guard所在crate，返回空；调用失败或缓存/发布隔离失效时断言失败，仅编译无依赖小fixture。 */
function cacheContract(crate) {
  const dir = resolve(root, 'target/build-contract/cache-guards', crate);
  mkdirSync(resolve(dir, 'src'), { recursive: true });
  writeFileSync(resolve(dir, 'Cargo.toml'), `[package]\nname="cache-guard-${crate}"\nversion="0.0.0"\nedition="2024"\n[workspace]\n[features]\ndevtools-protocol=[]\nmemory-diagnostics=[]\n[profile.quick-dev]\ninherits="dev"\ndebug=0\nincremental=true\n`);
  writeFileSync(resolve(dir, 'build.rs'), `include!(${JSON.stringify(resolve(root, crate, 'build.rs'))});\n`);
  writeFileSync(resolve(dir, 'src/lib.rs'), '//! 无依赖构建合同占位，不加载浏览器运行时。\n');
  if (crate === 'moli-embed') copyFileSync(resolve(root, crate, 'exports.def'), resolve(dir, 'exports.def'));
  const build = (profile, caller, feature) => spawnSync('cargo', ['build', '--offline', '--manifest-path', resolve(dir, 'Cargo.toml'), '--profile', profile, '--message-format=json', ...(feature ? ['--features', feature] : [])], { cwd: dir, encoding: 'utf8', timeout: 30000, maxBuffer: 1024 * 1024, env: { ...process.env, CARGO_TARGET_DIR: resolve(dir, 'target'), PROFILE: caller } });
  const first = build('quick-dev', 'caller-a');
  assert.equal(first.status, 0, first.stdout + first.stderr);
  const second = build('quick-dev', 'caller-b');
  assert.equal(second.status, 0, second.stdout + second.stderr);
  const artifact = second.stdout.split(/\r?\n/).filter(Boolean).map(line => JSON.parse(line)).find(value => value.reason === 'compiler-artifact' && value.target.kind.includes('lib'));
  assert.equal(artifact?.fresh, true, '调用者PROFILE改变不应让Cargo自身profile未变的guard重跑');
  const release = build('release', 'caller-b');
  assert.equal(release.status === 0, crate !== 'moli', release.stdout + release.stderr);
  if (crate !== 'moli') {
    const rejected = build('release', 'caller-b', crate === 'moli-embed' ? 'memory-diagnostics' : 'devtools-protocol');
    assert.notEqual(rejected.status, 0, '真实feature变化必须重新检查并拒绝release开发能力');
    assert.match(rejected.stderr, /release .* must exclude/);
  }
}

for (const crate of ['moli', 'moli-embed', 'moli-page-types', 'moli-renderer-v8']) {
  test(`${crate} 构建guard的Cargo缓存与发布隔离`, () => cacheContract(crate));
}

/** 参数为模式/目标；返回真实BAT dry-run结果，进程启动失败抛错；仅使用固定测试参数，不启动Cargo编译。 */
function plan(mode, target) {
  const command = `call "${resolve(root, 'build-windows.bat')}" "${mode}" "${target}" --dry-run`;
  const result = spawnSync(process.env.ComSpec ?? 'cmd.exe', ['/d', '/s', '/c', command], { cwd: root, encoding: 'utf8', windowsVerbatimArguments: true });
  assert.ifError(result.error);
  return result;
}

for (const [mode, target] of [['', ''], ['dev', 'all'], ['quick', 'exe'], ['quick-dev', 'dll']]) {
  test(`开发构建 ${mode || '默认'}/${target || '默认'} 保留选择`, { skip: process.platform !== 'win32' }, () => {
    const result = plan(mode, target);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /--profile quick-dev/);
    assert.match(result.stdout, target === 'dll' ? /-p moli-embed/ : /-p moli(?:\s|$)/);
  });
}

for (const [mode, target] of [['release', ''], ['release', 'dll'], ['--release', 'dll'], ['RELEASE', 'DLL']]) {
  test(`发布构建 ${mode}/${target || '默认'} 只选择Core`, { skip: process.platform !== 'win32' }, () => {
    const result = plan(mode, target);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.match(result.stdout, /-p moli-embed --release/);
    assert.doesNotMatch(result.stdout, /-p moli(?:\s|$)|protocol-server|raster-pdf/);
  });
}

for (const [mode, target] of [['release', 'exe'], ['release', 'all'], ['--release', 'exe'], ['RELEASE', 'ALL']]) {
  test(`发布构建拒绝 ${mode}/${target}`, { skip: process.platform !== 'win32' }, () => {
    const result = plan(mode, target);
    assert.equal(result.status, 2, result.stdout + result.stderr);
    assert.match(result.stdout, /Release only supports the Core DLL/);
    assert.doesNotMatch(result.stdout, /cargo build/);
  });
}

test('Cargo实际注册CLI guard，guard允许dev并拒绝release', () => {
  const metadata = spawnSync('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1'], { cwd: root, encoding: 'utf8', maxBuffer: 4 * 1024 * 1024 });
  assert.equal(metadata.status, 0, metadata.stderr);
  const cli = JSON.parse(metadata.stdout).packages.find(value => value.name === 'moli');
  assert(cli.targets.some(value => value.kind.includes('custom-build') && resolve(value.src_path) === resolve(root, 'moli/build.rs')));
  const outDir = resolve(root, 'target/build-contract');
  mkdirSync(outDir, { recursive: true });
  const binary = resolve(outDir, process.platform === 'win32' ? 'moli-cli-build-guard.exe' : 'moli-cli-build-guard');
  const compiled = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_cli_build_guard', resolve(root, 'moli/build.rs'), '-o', binary], { cwd: root, encoding: 'utf8' });
  assert.equal(compiled.status, 0, compiled.stderr);
  for (const profile of ['debug', 'release']) {
    const result = spawnSync(binary, [], { encoding: 'utf8', env: { ...process.env, PROFILE: profile } });
    assert.equal(result.status === 0, profile === 'debug', result.stdout + result.stderr);
    if (profile === 'release') assert.match(result.stderr, /Moli CLI is dev-only/);
  }
});


test('renderer发布构建拒绝调试与测试feature以及debug assertions', () => {
  const metadata = spawnSync('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1'], { cwd: root, encoding: 'utf8', maxBuffer: 4 * 1024 * 1024 });
  assert.equal(metadata.status, 0, metadata.stderr);
  const renderer = JSON.parse(metadata.stdout).packages.find(value => value.name === 'moli-renderer-v8');
  assert(renderer.targets.some(value => value.kind.includes('custom-build') && resolve(value.src_path) === resolve(root, 'moli-renderer-v8/build.rs')));
  const outDir = resolve(root, 'target/build-contract');
  mkdirSync(outDir, { recursive: true });
  const binary = resolve(outDir, process.platform === 'win32' ? 'moli-renderer-build-guard.exe' : 'moli-renderer-build-guard');
  const compiled = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_renderer_build_guard', resolve(root, 'moli-renderer-v8/build.rs'), '-o', binary], { cwd: root, encoding: 'utf8' });
  assert.equal(compiled.status, 0, compiled.stderr);
  const flags = ['CARGO_CFG_DEBUG_ASSERTIONS', 'CARGO_FEATURE_DEVTOOLS_PROTOCOL', 'CARGO_FEATURE_TEST_SUPPORT', 'CARGO_FEATURE_WPT_EXTENSIONS'];
  for (const profile of ['debug', 'release']) {
    for (const flag of [null, ...flags]) {
      const env = { ...process.env, PROFILE: profile };
      for (const key of flags) delete env[key];
      if (flag) env[flag] = '1';
      const result = spawnSync(binary, [], { encoding: 'utf8', env });
      assert.equal(result.status === 0, profile === 'debug' || flag === null, result.stdout + result.stderr);
      if (profile === 'release' && flag) assert.match(result.stderr, /release renderer must exclude/);
    }
  }
});


test('embed发布构建拒绝内存诊断与debug assertions', () => {
  const outDir = resolve(root, 'target/build-contract');
  mkdirSync(outDir, { recursive: true });
  const binary = resolve(outDir, process.platform === 'win32' ? 'moli-embed-build-guard.exe' : 'moli-embed-build-guard');
  const compiled = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_embed_build_guard', resolve(root, 'moli-embed/build.rs'), '-o', binary], { cwd: root, encoding: 'utf8' });
  assert.equal(compiled.status, 0, compiled.stderr);
  const flags = ['CARGO_CFG_DEBUG_ASSERTIONS', 'CARGO_FEATURE_MEMORY_DIAGNOSTICS'];
  for (const profile of ['debug', 'release']) {
    for (const flag of [null, ...flags]) {
      const env = { ...process.env, PROFILE: profile };
      for (const key of flags) delete env[key];
      if (flag) env[flag] = '1';
      const result = spawnSync(binary, [], { encoding: 'utf8', env });
      assert.equal(result.status === 0, profile === 'debug' || flag === null, result.stdout + result.stderr);
      if (profile === 'release' && flag) assert.match(result.stderr, /release embed must exclude/);
    }
  }
});

test('page-types发布构建拒绝调试与测试feature以及debug assertions', () => {
  const outDir = resolve(root, 'target/build-contract');
  mkdirSync(outDir, { recursive: true });
  const binary = resolve(outDir, process.platform === 'win32' ? 'moli-page-types-build-guard.exe' : 'moli-page-types-build-guard');
  const compiled = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_page_types_build_guard', resolve(root, 'moli-page-types/build.rs'), '-o', binary], { cwd: root, encoding: 'utf8' });
  assert.equal(compiled.status, 0, compiled.stderr);
  const flags = ['CARGO_CFG_DEBUG_ASSERTIONS', 'CARGO_FEATURE_DEVTOOLS_PROTOCOL', 'CARGO_FEATURE_TEST_SUPPORT'];
  for (const profile of ['debug', 'release']) {
    for (const flag of [null, ...flags]) {
      const env = { ...process.env, PROFILE: profile };
      for (const key of flags) delete env[key];
      if (flag) env[flag] = '1';
      const result = spawnSync(binary, [], { encoding: 'utf8', env });
      assert.equal(result.status === 0, profile === 'debug' || flag === null, result.stdout + result.stderr);
      if (profile === 'release' && flag) assert.match(result.stderr, /release page types must exclude/);
    }
  }
});


test('release MSVC白名单排除内部Rust自动导出，开发不加载白名单', { skip: process.platform !== 'win32' }, () => {
  mkdirSync(resolve(root, 'target/build-contract'), { recursive: true });
  const guard = resolve(root, 'target/build-contract/moli-embed-export-build-guard.exe');
  const builtGuard = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_embed_export_guard', resolve(root, 'moli-embed/build.rs'), '-o', guard], { encoding: 'utf8' });
  assert.equal(builtGuard.status, 0, builtGuard.stderr);
  const env = { ...process.env, CARGO_MANIFEST_DIR: resolve(root, 'moli-embed'), CARGO_CFG_TARGET_OS: 'windows', CARGO_CFG_TARGET_ENV: 'msvc' };
  delete env.CARGO_CFG_DEBUG_ASSERTIONS;
  delete env.CARGO_FEATURE_MEMORY_DIAGNOSTICS;
  for (const profile of ['debug', 'release']) {
    const result = spawnSync(guard, [], { encoding: 'utf8', env: { ...env, PROFILE: profile } });
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.includes('cargo:rustc-link-arg-cdylib=/DEF:'), profile === 'release');
  }
  const library = resolve(root, 'target/build-contract/moli-export-surface.dll');
  const compiled = spawnSync('rustc', ['--edition=2024', '--crate-name', 'moli_export_surface', '--crate-type', 'cdylib', resolve(root, 'scripts/fixtures/export-surface.rs'), '-C', 'panic=abort', '-C', `link-arg=/DEF:${resolve(root, 'moli-embed/exports.def')}`, '-o', library], { encoding: 'utf8' });
  assert.equal(compiled.status, 0, compiled.stderr);
  const exports = spawnSync('llvm-readobj', ['--coff-exports', library], { encoding: 'utf8' });
  assert.equal(exports.status, 0, exports.stderr);
  assert.deepEqual([...exports.stdout.matchAll(/^  Name: (.+)$/gm)].map(match => match[1]).sort(), ['moli_abi_version', 'moli_buffer_free', 'moli_engine_new', 'moli_engine_submit']);
});
