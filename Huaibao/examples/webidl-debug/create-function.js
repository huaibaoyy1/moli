(() => {
    const { createFunction } = globalThis.huaibao.webidl;
    const checks = [];

    /** 核对当前断言；name 为失败定位，condition 为条件，失败抛出 Error。 */
    function check(name, condition) {
        if (!condition) throw new Error(name);
        checks.push(name);
    }

    /** 调用 fn 并返回捕获的异常；正常返回时得到 undefined。 */
    function thrown(fn) {
        try { fn(); } catch (error) { return error; }
    }

    const a = createFunction({ name: 'a', length: 1 }, function (...values) {
        return [this.seed, ...values];
    });
    check('原生函数文本', Function.prototype.toString.call(a) === 'function a() { [native code] }');
    check('名称和长度', a.name === 'a' && a.length === 1);
    check('元数据描述符', ['name', 'length'].every(key => {
        const { writable, enumerable, configurable } = Object.getOwnPropertyDescriptor(a, key);
        return !writable && !enumerable && configurable;
    }));
    check('函数所属 Realm', Object.getPrototypeOf(a) === Function.prototype);
    check('转发 receiver 和全部参数', a.call({ seed: 8 }, 2, 3).join() === '8,2,3');
    check('普通函数不可构造', !Object.hasOwn(a, 'prototype') && thrown(() => new a()) instanceof TypeError);

    let constructed = 0;
    const b = createFunction({ name: 'b', length: 1, mode: 'construct' }, function (value) {
        constructed++;
        this.value = value;
        return 5;
    });
    check('构造器阻止直接调用', thrown(() => b()) instanceof TypeError && constructed === 0);
    const instance = new b(9);
    check('实例及原型', instance instanceof b && instance.value === 9 && b.prototype.constructor === b);
    check('真实派生实例', new (class Child extends b {})(12).value === 12);
    check('构造器原生函数文本', Function.prototype.toString.call(b) === 'function b() { [native code] }');
    const both = createFunction({ name: 'both', mode: 'both' }, value => ({ value }));
    check('双模式和返回对象', both.length === 0 && both(2).value === 2 && new both(3).value === 3 && !(new both(4) instanceof both));

    const expected = new Error('callback marker');
    const fail = createFunction({ name: 'fail', mode: 'both' }, () => { throw expected; });
    check('调用和构造保留原异常', thrown(() => fail()) === expected && thrown(() => new fail()) === expected);
    const promise = Promise.resolve(42);
    check('保留 Promise 引用', createFunction({ name: 'result' }, () => promise)() === promise);
    check('读取配置保留原异常', thrown(() => createFunction({ get name() { throw expected; } }, () => {})) === expected);
    check('非法配置', [null, {}, { name: 1 }, { name: 'x', length: -1 }, { name: 'x', length: 1.1 },
        { name: 'x', length: NaN }, { name: 'x', length: 2147483648 }, { name: 'x', length: '1' },
        { name: 'x', mode: 'invalid' }].every(options => thrown(() => createFunction(options, () => {})) instanceof TypeError));
    check('非法回调和工厂调用', thrown(() => createFunction({ name: 'x' }, null)) instanceof TypeError &&
        thrown(() => new createFunction({ name: 'x' }, () => {})) instanceof TypeError);
    check('入口统一分组', ['webidlinstall', 'webidlcalloriginal', 'webidlrestore', 'webidlreorder', 'createFunction']
        .every(key => typeof huaibao.webidl[key] === 'function' && !Object.hasOwn(huaibao, key)));
    return JSON.stringify({ passed: true, checks });
})()
