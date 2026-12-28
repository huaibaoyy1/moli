// setHTML 与 Sanitizer 的可见结果
self.TESTS = typeof document === 'undefined' ? [] : (() => {
  const html = (markup, options, tag = 'div') => { const box = document.createElement(tag); box.setHTML(markup, options); return box.innerHTML; };
  const link = 'java' + 'script:x()';
  return [
    ['普通标签', () => html('<b>1</b>')], ['事件属性', () => html('<b onclick="x()" title="t" id="i" class="c" data-a="1">1</b>')],
    ['脚本与框架', () => html('<p>a<script>1</' + 'script><iframe></iframe><object></object><embed></p>')],
    ['脚本链接', () => html(`<a href="${link}">1</a><a href=" ${link}">2</a><a href="/ok">3</a>`)],
    ['注释与自定义元素', () => html('<!--c--><x-y>1</x-y><template><b>2</b></template>')], ['样式与图片', () => html('<style>a{}</style><img src="/a.png"><input value="1"><form action="/a">f</form>')],
    ['SVG 与 MathML', () => html('<svg><a href="/a"><circle r="1"/></a><use href="#a"/><script>1</' + 'script></svg><math><mi>x</mi></math>')],
    ['允许列表', () => html('<b id="i"><i>7</i></b><u>8</u>', {sanitizer: {elements: ['b']}})], ['移除列表', () => html('<b id="i"><i>7</i></b><u>8</u>', {sanitizer: {removeElements: ['i'], removeAttributes: ['id']}})],
    ['替换配合允许列表', () => html('<b>1<i>7</i></b><u>8<i>9</i></u>', {sanitizer: {elements: ['b', 'i'], replaceElementsWithChildren: ['u']}})],
    ['替换配合 Sanitizer', () => { const s = new Sanitizer({elements: ['b', 'i'], replaceElementsWithChildren: ['u']}); return [html('<b>1</b><u>8<i>9</i></u>', {sanitizer: s}), JSON.stringify(s.get())]; }],
    ['替换方法', () => { const s = new Sanitizer({}); const changed = s.replaceElementWithChildren('u'); return [changed, html('<b>1</b><u>8<i>9</i></u>', {sanitizer: s}), JSON.stringify(s.get())]; }],
    ['旧名字', () => html('<b>1</b><u>8<i>9</i></u>', {sanitizer: {replaceWithChildrenElements: ['u']}})],
    ['替换为子节点', () => html('<b><i>7</i></b><u>8<i>9</i></u>', {sanitizer: {replaceElementsWithChildren: ['b', 'u']}})], ['配置放行脚本', () => html('<script>1</' + 'script><b onclick="1">2</b>', {sanitizer: {elements: ['script', 'b'], attributes: ['onclick']}})],
    ['Sanitizer 对象', () => html('<b>1</b><!--c-->', {sanitizer: new Sanitizer({comments: true})})], ['预设名', () => html('<b>1</b>', {sanitizer: 'default'})], ['错误预设', () => html('<b>1</b>', {sanitizer: 'x'})],
    ['错误选项', () => html('<b>1</b>', 1)], ['无参数', () => document.createElement('div').setHTML()], ['错误 receiver', () => Element.prototype.setHTML.call({}, 'x')], ['script 元素', () => html('var a', undefined, 'script')], ['表格上下文', () => html('<tr><td>1</td></tr>', undefined, 'table')],
    ['ShadowRoot', () => { const root = document.createElement('div').attachShadow({mode: 'open'}); root.setHTML('<b onclick="1">1</b>'); return root.innerHTML; }],
  ];
})();
