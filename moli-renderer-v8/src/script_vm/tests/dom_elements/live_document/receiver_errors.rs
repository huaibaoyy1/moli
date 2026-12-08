use super::*;

#[test]
fn html_dom_prototype_receivers_use_browser_illegal_invocation_errors() {
    let mut vm = new_parsed_test_vm(
        "https://receiver-errors.test/",
        "<!doctype html><html><head></head><body></body></html>",
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const probe = callback => {
                try {
                  callback();
                  return "ok";
                } catch (error) {
                  return `${error.name}:${error.message}`;
                }
              };
              return [
                probe(() => HTMLButtonElement.prototype.checkValidity()),
                probe(() => Object.getOwnPropertyDescriptor(HTMLButtonElement.prototype, "disabled").get.call(HTMLButtonElement.prototype)),
                probe(() => HTMLInputElement.prototype.checkValidity()),
                probe(() => Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "disabled").get.call(HTMLInputElement.prototype)),
                probe(() => Element.prototype.getAttribute.call({}))
              ].join("|");
            })()
            "#,
        )
        .expect("prototype receiver probe should evaluate");

    assert_eq!(
        result,
        "TypeError:Illegal invocation|TypeError:Illegal invocation|\
         TypeError:Illegal invocation|TypeError:Illegal invocation|\
         TypeError:Illegal invocation"
    );
}

/// 回归同步及 Promise 成员的非法 receiver 行为，防止默认 brand check 抢先同步抛错。
///
/// 参数：无。返回值：无。
/// 错误：异常类别、拒绝文本、参数转换次数或正常 Promise 身份不符合时测试失败。
/// 注意事项：只调用非法 receiver 和已关闭的本地流，不发起网络、权限或媒体操作。
#[test]
fn webidl_promise_receivers_reject_with_browser_member_context() {
    let mut vm = new_parsed_test_vm("https://promise-receivers.test/", "<!doctype html><html><head></head><body></body></html>");
    vm.eval(r#"
globalThis.promiseReceiverFailures = [];
globalThis.promiseReceiverChecks = 0;
globalThis.promiseReceiverConversions = 0;
const badValue = { toString() { promiseReceiverConversions++; return ''; } };
const groups = [
  [Blob, ['text', 'arrayBuffer', 'bytes'], []],
  [ReadableStream, ['cancel', 'pipeTo'], []],
  [ReadableStreamDefaultReader, ['read', 'cancel'], ['closed']],
  [ReadableStreamBYOBReader, ['read', 'cancel'], ['closed']],
  [WritableStream, ['abort', 'close'], []],
  [WritableStreamDefaultWriter, ['write', 'abort', 'close'], ['closed', 'ready']],
  [Animation, [], ['ready', 'finished']],
  [FontFace, ['load'], ['loaded']],
  [FontFaceSet, ['load'], ['ready']],
  [CSSStyleSheet, ['replace'], []],
  [IDBFactory, ['databases'], []],
  [Permissions, ['query'], []],
  [MediaCapabilities, ['decodingInfo', 'encodingInfo'], []],
  [HTMLMediaElement, ['play'], []],
  [HTMLImageElement, ['decode'], []],
  [Request, ['text', 'json', 'arrayBuffer', 'blob', 'bytes', 'formData'], []],
  [Response, ['text', 'json', 'arrayBuffer', 'blob', 'bytes', 'formData'], []],
  [OffscreenCanvas, ['convertToBlob'], []],
  [WebSocketStream, [], ['opened', 'closed']],
  [CustomElementRegistry, ['whenDefined'], []],
  [ViewTransition, [], ['ready', 'finished', 'updateCallbackDone']],
  [Element, ['scroll', 'scrollTo', 'scrollBy', 'scrollIntoView'], []]
];
for (const [C, methods, getters] of groups) {
  for (const [kind, members] of [['method', methods], ['get', getters]]) {
    for (const member of members) {
      const descriptor = Object.getOwnPropertyDescriptor(C.prototype, member);
      const fn = kind === 'get' ? descriptor.get : descriptor.value;
      const expected = kind === 'get'
        ? `Failed to read the '${member}' property from '${C.name}': Illegal invocation`
        : `Failed to execute '${member}' on '${C.name}': Illegal invocation`;
      for (const receiver of [C.prototype, {}, Object.create(C.prototype), new Proxy({}, {})]) {
        try {
          const promise = Reflect.apply(fn, receiver, [badValue, badValue]);
          if (!(promise instanceof Promise)) { promiseReceiverFailures.push(`${C.name}.${member}: not Promise`); continue; }
          promise.then(
            () => promiseReceiverFailures.push(`${C.name}.${member}: resolved`),
            error => {
              promiseReceiverChecks++;
              if (!(error instanceof TypeError) || error.message !== expected) promiseReceiverFailures.push(`${C.name}.${member}: ${error}`);
            }
          );
        } catch (error) {
          promiseReceiverFailures.push(`${C.name}.${member}: synchronous ${error}`);
        }
      }
    }
  }
}
const face = new FontFace('ReceiverTest', 'local("sans-serif")');
if (face.loaded !== face.loaded) promiseReceiverFailures.push('lost FontFace Promise identity');
const stream = new ReadableStream({ start(controller) { controller.close(); } });
const reader = stream.getReader();
if (reader.closed !== reader.closed) promiseReceiverFailures.push('lost reader Promise identity');
reader.releaseLock();
"#).expect("Promise receiver probe should evaluate without synchronous rejection");
    assert_eq!(vm.eval("JSON.stringify([promiseReceiverConversions, promiseReceiverFailures])").unwrap(), "[0,[]]");
    assert_eq!(vm.eval("promiseReceiverChecks").unwrap(), "216");
}
