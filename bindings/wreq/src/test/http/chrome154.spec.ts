import assert from "node:assert";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { constants, createSecureServer, type Http2SecureServer, type ServerHttp2Stream } from "node:http2";
import { type AddressInfo, createServer } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, describe, test } from "node:test";
import { createSession, RequestError, type RequestInit, websocket, fetch as wreqFetch } from "../../wreq.js";

const certs = new URL("../helpers/certs/", import.meta.url);
const directory = mkdtempSync(join(tmpdir(), "wreq-emulation-"));
let server: Http2SecureServer;
let base: string;

/** 发一次 HTTP/2 请求，返回服务器收到的头（含伪头，按线上顺序）。 */
async function sent(init: RequestInit = {}): Promise<[string, string][]> {
  const response = await wreqFetch(`${base}/`, { insecure: true, timeout: 10_000, ...init });
  return response.json<[string, string][]>();
}

/** 取一次 ClientHello 里的 supported_groups（去掉 GREASE）。 */
async function helloGroups(init: RequestInit = {}): Promise<number[]> {
  let resolve: (hello: Buffer) => void;
  const received = new Promise<Buffer>((done) => {
    resolve = done;
  });
  const raw = createServer((socket) => {
    let data = Buffer.alloc(0);
    socket.on("error", () => {});
    socket.on("data", (chunk: Buffer) => {
      data = Buffer.concat([data, chunk]);
      if (data.length >= 5 && data.length >= 5 + data.readUInt16BE(3)) {
        resolve(data);
        socket.destroy();
      }
    });
  });
  await new Promise<void>((done) => raw.listen(0, "127.0.0.1", done));
  try {
    const { port } = raw.address() as AddressInfo;
    await assert.rejects(wreqFetch(`https://127.0.0.1:${port}/`, { ...init, timeout: 10_000 }));
    const hello = await received;
    let at = 5 + 4 + 2 + 32;
    at += 1 + (hello[at] as number);
    at += 2 + hello.readUInt16BE(at);
    at += 1 + (hello[at] as number);
    at += 2;
    while (hello.readUInt16BE(at) !== 10) at += 4 + hello.readUInt16BE(at + 2);
    const groups: number[] = [];
    for (let i = 0; i < hello.readUInt16BE(at + 4); i += 2) groups.push(hello.readUInt16BE(at + 6 + i));
    return groups.filter((group) => (group & 0x0f0f) !== 0x0a0a);
  } finally {
    raw.close();
  }
}

describe("Chrome 154 指纹", () => {
  before(async () => {
    server = createSecureServer({
      key: readFileSync(new URL("self-signed.key", certs)),
      cert: readFileSync(new URL("self-signed.crt", certs)),
    });
    server.on("stream", (stream: ServerHttp2Stream, requestHeaders, _flags, raw) => {
      const truncated = /^\/truncated\/(\d+)$/.exec(String(requestHeaders[":path"]));
      if (truncated) {
        stream.on("error", () => {});
        // waitForTrailers 让 Node 不自动发 END_STREAM，客户端只会收到 RST_STREAM(NO_ERROR)。
        stream.respond({ ":status": 200, "content-length": Number(truncated[1]) }, { waitForTrailers: true });
        stream.write(Buffer.alloc(5000));
        setTimeout(() => stream.close(constants.NGHTTP2_NO_ERROR), 60);
        return;
      }
      const pairs: [string, string][] = [];
      for (let i = 0; i < raw.length; i += 2) pairs.push([raw[i] as string, raw[i + 1] as string]);
      stream.on("error", () => {});
      const respond = () => {
        stream.respond({ ":status": 200 });
        stream.end(JSON.stringify(pairs));
      };
      if (requestHeaders[":path"] === "/slow") setTimeout(respond, 1_500);
      else respond();
    });
    await new Promise<void>((done) => server.listen(0, "127.0.0.1", done));
    base = `https://127.0.0.1:${(server.address() as AddressInfo).port}`;
  });

  after(() => {
    server.close();
    rmSync(directory, { recursive: true, force: true });
  });

  // 以下期望值逐项抄自真 Chrome 154（Linux）的 HTTP/2 抓包。
  const userAgent =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/154.0.0.0 Safari/537.36";
  const brands = '"Chromium";v="154", "Google Chrome";v="154", "Not A(Brand";v="99"';

  test("默认请求与地址栏打开页面一致", async () => {
    assert.deepStrictEqual(await sent({ os: "linux" }), [
      [":method", "GET"],
      [":authority", base.slice(8)],
      [":scheme", "https"],
      [":path", "/"],
      ["sec-ch-ua", brands],
      ["sec-ch-ua-mobile", "?0"],
      ["sec-ch-ua-platform", '"Linux"'],
      ["upgrade-insecure-requests", "1"],
      ["user-agent", userAgent],
      [
        "accept",
        "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7",
      ],
      ["sec-fetch-site", "none"],
      ["sec-fetch-mode", "navigate"],
      ["sec-fetch-user", "?1"],
      ["sec-fetch-dest", "document"],
      ["accept-encoding", "gzip, deflate, br, zstd"],
      ["accept-language", "en-US,en;q=0.9"],
      ["priority", "u=0, i"],
    ]);
  });

  test("resourceType: fetch 与页面内 fetch POST 一致", async () => {
    const headers = await sent({
      os: "linux",
      resourceType: "fetch",
      method: "POST",
      body: "{}\n",
      headers: { "Content-Type": "application/json", Origin: base, Referer: `${base}/` },
    });
    assert.deepStrictEqual(headers.slice(4), [
      ["content-length", "3"],
      ["sec-ch-ua-platform", '"Linux"'],
      ["user-agent", userAgent],
      ["sec-ch-ua", brands],
      ["content-type", "application/json"],
      ["sec-ch-ua-mobile", "?0"],
      ["accept", "*/*"],
      ["origin", base],
      ["sec-fetch-site", "same-origin"],
      ["sec-fetch-mode", "cors"],
      ["sec-fetch-dest", "empty"],
      ["referer", `${base}/`],
      ["accept-encoding", "gzip, deflate, br, zstd"],
      ["accept-language", "en-US,en;q=0.9"],
      ["priority", "u=1, i"],
    ]);
  });

  test("自定义头的穿插顺序与真 Chrome 逐项一致", async () => {
    // 真 Chrome 154 对随机头名的抓包；没有 xhr 字段表示两种接口顺序相同。
    const cases = JSON.parse(readFileSync(new URL("../helpers/chrome-header-order.json", import.meta.url), "utf8")) as {
      method: string;
      headers: [string, string][];
      fetch: string;
      xhr?: string;
    }[];
    const session = await createSession({ insecure: true });
    try {
      for (const { method, headers, fetch, xhr } of cases) {
        for (const resourceType of ["fetch", "xhr"] as const) {
          const post = method === "POST";
          const response = await session.fetch(`${base}/`, {
            method,
            resourceType,
            headers: [...headers, ...(post ? [["Origin", base]] : []), ["Referer", `${base}/`]] as [string, string][],
            ...(post ? { body: "{}" } : {}),
          });
          const pairs = await response.json<[string, string][]>();
          const order = pairs.map(([name]) => name).filter((name) => !name.startsWith(":"));
          assert.strictEqual(order.join(" "), resourceType === "xhr" ? (xhr ?? fetch) : fetch, JSON.stringify(headers));
        }
      }
    } finally {
      await session.close();
    }
  });

  test("Range 与条件头按 Chrome 的做法改写相关默认值", async () => {
    const values = async (headers: Record<string, string>) => new Map(await sent({ resourceType: "fetch", headers }));
    const range = await values({ Range: "bytes=0-1" });
    assert.strictEqual(range.get("accept-encoding"), "identity");
    assert.strictEqual(range.has("cache-control"), false);
    assert.strictEqual((await values({ "If-None-Match": '"a"' })).get("cache-control"), "max-age=0");
    assert.strictEqual((await values({ "If-None-Match": '"a"', "Cache-Control": "no-store" })).get("cache-control"), "no-store");
  });

  test("resourceType: fetch 与 xhr 拒绝非 Chromium 预设", async () => {
    await assert.rejects(sent({ browser: "firefox", resourceType: "fetch" }), /require a Chrome/);
    await assert.rejects(sent({ browser: "firefox", resourceType: "xhr" }), /require a Chrome/);
  });

  test("外部配置只改写出的 TLS 字段，直接传对象与读文件结果相同", async () => {
    const config = { schemaVersion: 1, base: "chrome_154", tls: { curvesList: "X25519:P-256" } } as const;
    const file = join(directory, "profile.json");
    writeFileSync(file, JSON.stringify(config));

    assert.deepStrictEqual(await helloGroups(), [0x11ec, 29, 23, 24]);
    assert.deepStrictEqual(await helloGroups({ emulation: config }), [29, 23]);
    assert.deepStrictEqual(await helloGroups({ emulation: { file } }), [29, 23]);
  });

  test("chromeVersion 同时改写 User-Agent 与 sec-ch-ua", async () => {
    const headers = new Map(await sent({ emulation: { chromeVersion: 157 } }));
    assert.match(headers.get("user-agent") ?? "", /Windows NT 10\.0.* Chrome\/157\.0\.0\.0 /);
    assert.match(headers.get("sec-ch-ua") ?? "", /"Google Chrome";v="157"/);
    assert.doesNotMatch(headers.get("sec-ch-ua") ?? "", /154/);
  });

  test("WebSocket 握手与真 Chrome 一致，不带打开页面用的头", async () => {
    let resolve: (request: string) => void;
    const received = new Promise<string>((done) => {
      resolve = done;
    });
    const raw = createServer((socket) => {
      let text = "";
      socket.on("error", () => {});
      socket.on("data", (chunk: Buffer) => {
        text += chunk.toString("latin1");
        if (text.includes("\r\n\r\n")) {
          resolve(text);
          socket.destroy();
        }
      });
    });
    await new Promise<void>((done) => raw.listen(0, "127.0.0.1", done));
    const { port } = raw.address() as AddressInfo;
    try {
      const headers = { Origin: `http://localhost:${port}`, Cookie: "a=1" };
      await assert.rejects(websocket(`ws://localhost:${port}/ws`, { os: "linux", headers }));
      const lines = (await received).split("\r\n").filter(Boolean);
      assert.deepStrictEqual(
        lines.map((line) => line.replace(/^(Sec-WebSocket-Key): .+/, "$1")),
        [
          "GET /ws HTTP/1.1",
          `Host: localhost:${port}`,
          "Connection: Upgrade",
          "Pragma: no-cache",
          "Cache-Control: no-cache",
          `User-Agent: ${userAgent}`,
          "Upgrade: websocket",
          `Origin: http://localhost:${port}`,
          "Sec-WebSocket-Version: 13",
          "Accept-Encoding: gzip, deflate, br, zstd",
          "Accept-Language: en-US,en;q=0.9",
          "Cookie: a=1",
          "Sec-WebSocket-Key",
        ],
      );
    } finally {
      raw.close();
    }
  });

  test("155 起页面请求的 Accept 含 image/jxl，页面内请求不变", async () => {
    const accept = async (init: RequestInit) => new Map(await sent(init)).get("accept");
    const chrome159 =
      "text/html,application/xhtml+xml,application/xml;q=0.9,image/jxl,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7";
    assert.strictEqual(await accept({ emulation: { chromeVersion: 159 } }), chrome159);
    assert.strictEqual(await accept({ emulation: { chromeVersion: 159 }, resourceType: "fetch" }), "*/*");
    assert.doesNotMatch((await accept({ emulation: { chromeVersion: 154 } })) ?? "", /jxl/);
  });

  test("冷启动并发只建一条 HTTP/2 连接，慢响应不拖住其他请求", async () => {
    let connections = 0;
    const count = () => {
      connections += 1;
    };
    server.on("connection", count);
    const session = await createSession({ insecure: true });
    try {
      const slow = session.fetch(`${base}/slow`, { timeout: 10_000 });
      const started = Date.now();
      await Promise.all(Array.from({ length: 50 }, async () => (await session.fetch(`${base}/`)).text()));
      assert.ok(Date.now() - started < 1_000, "并发请求不应等待首个请求的响应");
      await (await slow).text();
      assert.strictEqual(connections, 1);
    } finally {
      server.off("connection", count);
      await session.close();
    }
  });

  test("服务器以 NO_ERROR 中断未发完的响应时报错，不返回残缺数据", async () => {
    // 小响应走整块读取，大响应走流式读取，两条路径都要核对。
    for (const size of [9_000, 9_000_000]) {
      await assert.rejects(async () => {
        const response = await wreqFetch(`${base}/truncated/${size}`, { insecure: true, timeout: 10_000 });
        await response.arrayBuffer();
      }, /ended early: received 5000 of/);
    }
  });

  test("写错的外部配置直接报错，不会悄悄沿用默认指纹", async () => {
    const broken = join(directory, "broken.json");
    writeFileSync(broken, "{");
    const typo = join(directory, "typo.json");
    writeFileSync(typo, JSON.stringify({ schemaVersion: 1, base: "chrome_154", tls: { curveList: "X25519" } }));

    await assert.rejects(sent({ emulation: { file: broken } }), RequestError);
    await assert.rejects(sent({ emulation: { file: join(directory, "missing.json") } }), RequestError);
    await assert.rejects(sent({ emulation: { file: typo } }), /curveList/);
    await assert.rejects(sent({ emulation: { tls: { curvesList: "X25519" } } }), /schemaVersion/);
    await assert.rejects(sent({ browser: "chrome_142", emulation: { schemaVersion: 1, base: "chrome_154" } }), /conflicts/);
  });
});
