/**
 * 搜索独立候选并通过标准 Worker 消息返回命中值。
 * @param {number} start 闭区间起点。
 * @param {number} end 闭区间终点。
 * @param {number} ends 低位掩码。
 * @param {string} width 补零模板。
 * @param {number} first1 低位十六进制宽度。
 * @param {number} first2 高位偏移。
 * @param {string} temp 固定前缀。
 * @param {number} timing 示例保留的耗时参数。
 * @param {string} target 目标 SHA-256。
 * @returns {Promise<void>} 发送命中候选或未命中的false后结束。
 * @throws {Error} 摘要计算失败时由 Worker 错误事件报告。
 */
(async function(start, end, ends, width, first1, first2, temp, timing, target) {
  for (let z = BigInt(start); z <= BigInt(end); z += 1n) {
    const high = (BigInt(first2) + (z >> BigInt(first1 * 4))).toString(16);
    const low = (z & BigInt(ends)).toString(16);
    const zeros = Math.min(Math.max(first1 - low.length, 0), width.length);
    const candidate = temp + high + width.slice(width.length - zeros) + low;
    const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(candidate)));
    const hex = Array.from(digest, byte => byte.toString(16).padStart(2, '0')).join('');
    if (hex === target.toLowerCase()) { self.postMessage(candidate); return; }
  }
  self.postMessage(false);
}).apply(null, [0, 32768, 4095, "000", 3, 1, "prefix", 1.0, "c2cd675bd9babe964d348148c32a19a148eb5aad3596a05c487baab2fb817350"]);
