/**
 * 只为显式启用的Worker填充启动成员；使用集合避开既有名称，保持O(成员数+填充数)。
 * @param {number} target 原代码前globalThis及后四层原型的自有字符串键总数。
 * @returns {void} 不添加公开初始化入口或配置对象。
 * @throws {RangeError} 原生基数大于目标；属性安装失败透传异常，不删除已有API。
 */
(function (target) {
    "use strict";
    let count = 0;
    const names = new Set();
    for (let depth = 0, object = globalThis; depth < 5 && object !== null; depth++, object = Object.getPrototypeOf(object)) {
        const keys = Object.getOwnPropertyNames(object);
        count += keys.length;
        for (const key of keys) names.add(key);
    }
    if (count > target) throw new RangeError("workerGlobalCount target " + target + " is below native count " + count);
    for (let index = 0; count < target; index++) {
        const name = "vvv" + index;
        if (names.has(name)) continue;
        Object.defineProperty(globalThis, name, { value: function () {}, writable: true, enumerable: true, configurable: true });
        count++;
    }
})
