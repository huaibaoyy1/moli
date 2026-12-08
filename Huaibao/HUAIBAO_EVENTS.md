# Huaibao 事件方法手册

返回[总手册](HUAIBAO_CONTROLS.md)；完整Node启动、`page`/`baseUrl`及本地fixture见[公共启动手册](HUAIBAO_QUICKSTART.md)。下列Node表达式放在公共启动器的`try`内，或用示例运行器执行；无需自行启动浏览器。

以当前dev Core为准。页面方法同步；Node没有`page.huaibao.events`，须在`page.evaluate`内创建/派发事件并返回普通数据，不能把Event对象直接跨Node与Moli两个V8传递。例子各自独立，不依赖其他例子变量。

扩展在Rust/V8执行，标准`new Event`及`dispatchEvent()`行为保持。`isTrusted=true`只说明扩展标记的事件，不等于物理输入，也不自动授予用户激活、弹窗或剪贴板权限。需要命中/轨迹/虚拟时间时见[输入](HUAIBAO_INPUT.md)和[时钟](HUAIBAO_CLOCK.md)。

<a id="events-create"></a>
## events.create

**签名**：`huaibao.events.create(interfaceName, type, init?)`。

**参数**：前两个实参必须提供。`interfaceName`先按JS字符串转换，再验证当前Realm中可用、继承Event的接口，例如`Event`、`CustomEvent`、`MouseEvent`；不是任意全局构造器名。`type`和`init`继续使用该接口原生构造器的WebIDL转换；缺省`init`按相应事件的默认字典处理，字段默认值因接口而异。`CustomEvent.detail`缺省为`null`；基础`bubbles/cancelable/composed`缺省为`false`。不要把所有字典都当成严格primitive或统一拒绝未知键。

**返回**：同步返回当前Realm原生Event实例，`isTrusted === true`。工厂用intrinsic构造器，页面替换同名全局构造器不会接管它；其他标准原型、字段类型和receiver规则保持。它只创建事件，不派发、不查找目标、不推进时钟。

**作用域与顺序**：在目标所属页面Realm里调用，再把事件交给该Realm可访问的目标；不跨Page传递事件实例。跨Realm合法调用仍受原生品牌及owner限制，不能据此绕过同源检查。

**错误**：缺少必需实参、不是Event接口、接口当前不可用或未产生已初始化Event时抛`TypeError`；接口名字符串转换、具体初始化字典或底层构造异常原样传播。这是同步异常；Node通过`page.evaluate`得到拒绝。方法不能`new`调用。

**页面**：在已加载fixture的Console直接粘贴完整表达式；事件只存于局部变量，无监听/DOM需清理。

<!-- huaibao-example:events.create:page -->
```js
await (async () => {
  const event = huaibao.events.create('CustomEvent', 'manual-ready', {
    detail: { count: 3 }, bubbles: true, cancelable: false
  });
  return {
    type: event.type, count: event.detail.count,
    trusted: event.isTrusted, bubbles: event.bubbles,
    canceled: event.defaultPrevented
  };
})();
```

**Node**：`page.evaluate`内创建实例，只返回数值、布尔与字符串。

<!-- huaibao-example:events.create:node -->
```js
await (async () => {
  return await page.evaluate(`(() => {
    const event = huaibao.events.create('CustomEvent', 'manual-ready', {
      detail: { count: 3 }, bubbles: true, cancelable: false
    });
    return {
      type: event.type, count: event.detail.count,
      trusted: event.isTrusted, bubbles: event.bubbles,
      canceled: event.defaultPrevented
    };
  })()`);
})();
```

**预期**：两例均返回`{type:'manual-ready', count:3, trusted:true, bubbles:true, canceled:false}`。局部实例在不用后由页面GC处理，不需要宿主释放原生指针。

<a id="events-dispatch"></a>
## events.dispatch

**签名**：`huaibao.events.dispatch(target, event)`。

**参数**：`target`为当前调用可访问的原生EventTarget，例如Element、Document、Window或合法`new EventTarget()`；`event`为已初始化且当前没有正在派发的原生Event。可传本扩展创建的实例，也可传普通`new Event(...)`；后者经此扩展派发时也会标记为trusted。普通对象、伪造原型或JSON不能替代Event。

**返回**：同步布尔值。可取消事件被监听器`preventDefault()`取消时返回`false`，否则返回`true`；返回`false`不是派发异常。标准捕获/冒泡/监听与取消由现有原生派发链执行，不等待监听器返回的Promise。

**作用域与顺序**：先注册监听器，再派发；同步监听器在方法返回前执行。扩展不自动生成鼠标的over/down/up/click整条输入序列，直接派发一个`mousemove`也不自动命中元素。对同一正在派发的实例重入会失败；回调异常按运行时事件异常机制报告，不承诺当作该方法直接抛出。

**错误**：非法目标或非Event通常抛`TypeError`；未初始化或正在派发的Event抛`InvalidStateError`；owner、Realm及原生派发校验失败保留相应错误。监听器`preventDefault()`属于正常返回`false`。方法不能`new`调用。

**页面**：例子自己创建目标和监听，`finally`清理；同时展示标准事件仍为untrusted。

<!-- huaibao-example:events.dispatch:page -->
```js
await (async () => {
  const target = document.createElement('div');
  document.body.append(target);
  let observed = null;
  const handler = event => {
    observed = { type: event.type, trusted: event.isTrusted };
    event.preventDefault();
  };
  target.addEventListener('manual-cancel', handler);
  try {
    const event = new Event('manual-cancel', { cancelable: true });
    const accepted = huaibao.events.dispatch(target, event);
    const ordinary = new Event('manual-standard');
    target.dispatchEvent(ordinary);
    return { accepted, trusted: event.isTrusted,
      prevented: event.defaultPrevented, observed,
      standardTrusted: ordinary.isTrusted };
  } finally {
    target.removeEventListener('manual-cancel', handler);
    target.remove();
  }
})();
```

**Node**：所有DOM与Event操作仍在页面内，宿主不传Event实例。

<!-- huaibao-example:events.dispatch:node -->
```js
await (async () => {
  return await page.evaluate(`(() => {
    const target = document.createElement('div');
    document.body.append(target);
    let observed = null;
    const handler = event => {
      observed = { type: event.type, trusted: event.isTrusted };
      event.preventDefault();
    };
    target.addEventListener('manual-cancel', handler);
    try {
      const event = new Event('manual-cancel', { cancelable: true });
      const accepted = huaibao.events.dispatch(target, event);
      const ordinary = new Event('manual-standard');
      target.dispatchEvent(ordinary);
      return { accepted, trusted: event.isTrusted,
        prevented: event.defaultPrevented, observed,
        standardTrusted: ordinary.isTrusted };
    } finally {
      target.removeEventListener('manual-cancel', handler);
      target.remove();
    }
  })()`);
})();
```

**预期**：`accepted:false`、`trusted:true`、`prevented:true`、`observed:{type:'manual-cancel',trusted:true}`、`standardTrusted:false`。示例没有留监听器或DOM节点；事件不用后自然回收。

## 实现依据与验证范围

入口与参数：[huaibao/events.rs](../moli-renderer-v8/src/context_bootstrap/huaibao/events.rs)；目标/事件校验与trusted派发：[event_callbacks.rs](../moli-renderer-v8/src/window_host/event_callbacks.rs)。本轮逐例执行结果由手册阶段（内部历史记录：`PLAN/S-huaibao-manual.md`）记录，静态文档存在不代表示例已经验证。

早期quick/release历史结果保留在S125报告（内部历史记录：`doc/reports/API_OWNERSHIP_20261015.md`）及S126报告（内部历史记录：`doc/reports/HUAIBAO_CONTROLS_20261016.md`），不能据此声称当前release已同步最新dev行为。未运行的release、完整物理输入一致性及实时Codex浏览器对照均不在本手册示例通过结论内。

更新：2026-10-17 S137按两个方法分别补齐参数、同步返回、错误、页面/Node完整示例与清理，替换旧分组片段和过期版本表述。
