import assert from 'node:assert/strict';
import {execFile} from 'node:child_process';
import {createHash} from 'node:crypto';
import {createReadStream} from 'node:fs';
import {readFile, writeFile} from 'node:fs/promises';
import {createServer} from 'node:http';
import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const exe = resolve(process.env.MOLI_EXE ?? resolve(root, 'target/quick-dev/moli.exe'));
const fixture = resolve(root, 'moli-layout/tests/fixtures/cjk-mouse-events.js');
const source = await readFile(fixture, 'utf8');
const hash = createHash('sha256');
for await (const chunk of createReadStream(exe)) hash.update(chunk);
const exeHash = hash.digest('hex');
const outputIndex = process.argv.indexOf('--output');
if (outputIndex >= 0) assert(process.argv[outputIndex + 1], '--output 需要文件路径');
const output = outputIndex >= 0 ? resolve(process.argv[outputIndex + 1]) : null;
const server = createServer((_request, response) => { response.setHeader('content-type', 'text/html; charset=utf-8'); response.end('<!doctype html><title>ICU regression</title><body></body>'); });
await new Promise((done, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', done); });
const url = `http://127.0.0.1:${server.address().port}/`;
const probe = `${source}
JSON.stringify((()=>{
    const boxes = [...document.querySelectorAll('.test-box')];
    const sizes = boxes.map(box=>{const rect=box.getBoundingClientRect();return [rect.width,rect.height];});
    const extra = document.createElement('p');
    extra.style.cssText = 'width:180px;font-size:16px';
    document.body.appendChild(extra);
    const samples = ['中文文本测试', '日本語のテスト', 'สวัสดีครับ'];
    const heights = samples.map(text=>{extra.textContent=text;return extra.getBoundingClientRect().height;});
    return {count:boxes.length,texts:boxes.map(box=>box.textContent),sizes,samples,heights};
})())`;

/** 在独立Moli进程执行用户DOM脚本并强制多文种布局；参数为页面URL和完整脚本，返回退出码及原始输出，启动/写入失败拒绝；使用真实超时且只关闭本回归创建的资源。 */
function run(url, source) {
    return new Promise((done, fail) => {
        const args = ['fetch', url, '--http-no-proxy', '*', '--layout', '--wait', 'load', '--timeout', '15000', '--eval-file', '-'];
        const child = execFile(exe, args, {cwd:root, timeout:30000, windowsHide:true}, (error, stdout, stderr) => done({exit:child.exitCode, error:error?.message, stdout, stderr}));
        child.stdin.on('error', fail);
        child.stdin.end(source);
    });
}

try {
    const result = await run(url, probe);
    const warnings = result.stderr.match(/ICU4X data error: No segmentation model[^\r\n]*/g) ?? [];
    const report = {collectedAt:new Date().toISOString(), node:process.version, exe, exeHash, fixture, sourceHash:createHash('sha256').update(source).digest('hex'), command:['fetch', url, '--http-no-proxy', '*', '--layout', '--wait', 'load', '--timeout', '15000', '--eval-file', '-'], ...result, warningCount:warnings.length, warnings};
    if (output) await writeFile(output, JSON.stringify(report, null, 2));
    assert.equal(result.exit, 0, result.error ?? result.stderr);
    const value = JSON.parse(result.stdout);
    assert.equal(value.count, 3);
    assert.deepEqual(value.texts, ['测试区域 1', '测试区域 2', '测试区域 3']);
    assert(value.sizes.every(([width,height])=>Number.isFinite(width)&&width>0&&height===60), '用户测试方块必须实际参与布局');
    assert(value.heights.every(height=>Number.isFinite(height)&&height>0), '多文种文本必须实际参与布局');
    assert.equal(warnings.length, 0, warnings.join('\n'));
    console.log(JSON.stringify({passed:true, exeHash, boxes:value.count, samples:value.samples, warningCount:warnings.length, output}));
} finally {
    server.closeAllConnections();
    await new Promise(done => server.close(done));
}
