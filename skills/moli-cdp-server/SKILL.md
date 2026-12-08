---
name: moli-cdp-server
description: Development-only CLI tool. Start Moli's CDP server and connect Playwright, Puppeteer, or raw CDP clients. Use to run a headless-browser CDP endpoint, replace a Chromium process, attach over CDP, enable real layout and screenshot surfaces, or diagnose CDP discovery, connection, and target startup—even when Moli is not named.
---

# Run Moli's CDP Server

This skill uses the dev CLI only. Production release provides a Core dynamic library for language bindings or the C ABI, without a CLI or external protocol server. Do not apply this CLI workflow to a release DLL.

Run one Moli CDP server and connect the requested CDP client to its endpoint.
Preserve the client's existing API where Moli supports it.

## Workflow

1. Use a dev CLI built from this repository. From the repository root, build
   it with the project Rust toolchain:

   ```bash
   cargo build --locked --profile quick-dev -p moli --features protocol-server,raster-pdf
   ```

   Windows also supports `.\build-windows.bat quick`. Add `target/quick-dev`
   to `PATH`, or use `target/quick-dev/moli` (`moli.exe` on Windows) directly.
   Resolve that dev binary and run `moli --version` before continuing.
   For release integration use [the Core binding manual](../../Huaibao/RELEASE_RESOURCE_USAGE.md).

2. Start `moli serve` on the default loopback endpoint
   `http://127.0.0.1:9222`.
3. Add `--layout` when the workflow needs real element geometry, coordinate
   input, screenshots, PDFs, or screencasts. Add `--resource` only when all
   optional visual/media resources are required.
4. Probe `/json/version` before connecting the client.
5. Connect with the client's remote/attach API; do not launch a second bundled
   browser.
6. Close CDP clients cleanly, then stop the Moli server if this workflow
   owns it.

## Playwright over CDP

```js
import { chromium } from "playwright";

const browser = await chromium.connectOverCDP("http://127.0.0.1:9222");
const context = browser.contexts()[0];
const page = context.pages()[0] ?? await context.newPage();

await page.goto("https://example.com");
console.log(await page.locator("body").innerText());

await browser.close();
```

## Integration rules

- Bind to `127.0.0.1` by default. Expose another host only when the user
  explicitly needs remote access and has addressed network access controls.
- Treat Moli as a remote endpoint. Avoid Chrome launch flags and assumptions
  that require a local Chromium executable.
- Expect selected CDP coverage, not complete Chrome protocol parity. Preserve
  explicit unsupported errors.
- Use a unique port for parallel isolated runs.
- Persist state intentionally with `--profile-dir`; otherwise keep runs
  disposable.
- Pass proxy, cookie, resource, user-agent, and private-network policy to the
  Moli server, not to a nonexistent child browser process.

Read [references/protocols.md](references/protocols.md) for CDP discovery
URLs, server options, client selection, and connection troubleshooting.
