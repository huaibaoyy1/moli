use super::*;

const DESERIALIZATION_FEEDBACK_PAGE: &str = r#"
globalThis.transferSourceStops = 0;
globalThis.transferSourceError = null;
globalThis.transferReceiverError = null;
globalThis.transferSinkWrites = 0;
const frame = document.createElement('iframe');
frame.setAttribute('sandbox', 'allow-scripts');
const channel = new MessageChannel();
// 通过源 Realm 自己的端口发起流传输，单独验证私有传输通道的错误反馈。
channel.port1.onmessage = event => {
  if (event.data.kind === 'ready') {
    const stop = error => {
      transferSourceStops++;
      transferSourceError = {name: error.name, realm: error instanceof DOMException};
    };
    const stream = transferKind === 'readable'
      ? new ReadableStream({
          start(controller) {
            controller.enqueue(new WebAssembly.Module(new Uint8Array([0,97,115,109,1,0,0,0])));
          },
          cancel: stop
        })
      : new WritableStream({write() { transferSinkWrites++; }, abort: stop});
    channel.port1.postMessage({kind: transferKind, stream}, [stream]);
  } else if (event.data.kind === 'result') {
    transferReceiverError = event.data.error;
    channel.port1.close();
  }
};
addEventListener('message', event => {
  if (event.source === frame.contentWindow && event.data.kind === 'ready') {
    frame.contentWindow.postMessage('port', '*', [channel.port2]);
  }
});
frame.srcdoc = `<!doctype html><script>
  onmessage = event => {
    const port = event.ports[0];
    port.onmessage = ({data}) => {
      const report = error => {
        port.postMessage({kind: 'result', error: {name: error.name, realm: error instanceof DOMException}});
        port.close();
      };
      if (data.kind === 'readable') {
        const reader = data.stream.getReader();
        reader.closed.catch(() => {});
        reader.read().then(() => report({name: 'unexpected read fulfillment'}), report);
      } else {
        const writer = data.stream.getWriter();
        writer.closed.then(() => report({name: 'unexpected writer close'}), report);
        writer.write(new WebAssembly.Module(new Uint8Array([0,97,115,109,1,0,0,0]))).catch(() => {});
      }
    };
    port.postMessage({kind: 'ready'});
  };
  parent.postMessage({kind: 'ready'}, '*');
<\/script>`;
(document.body || document.documentElement || document).appendChild(frame);
"#;

/// 用 `kind` 选择可读或可写方向。对端未结清或资源未释放时断言失败。
async fn assert_transferred_stream_deserialization_feedback(kind: &str) {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://stream-deserialization-feedback.test/",
        &loader,
    );
    let registry = vm._context_host.borrow().message_port_registry();
    vm.eval(&format!(
        "globalThis.transferKind = {kind:?};\n{DESERIALIZATION_FEEDBACK_PAGE}"
    ))
    .expect("queue a sandboxed stream recipient");
    advance_page_task_executor_until_eval_equals(
        &mut vm,
        &loader,
        "JSON.stringify([transferSourceStops, transferSourceError, transferReceiverError, transferSinkWrites])",
        r#"[1,{"name":"DataCloneError","realm":true},{"name":"DataCloneError","realm":true},0]"#,
        "stream deserialization failure must settle both native realms",
    )
    .await;
    for _ in 0..32 {
        if registry.endpoint_count() == 0
            && vm
                ._context_host
                .borrow()
                .message_port_execution_context_owners_for_test()
                .is_empty()
        {
            break;
        }
        vm.run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("release failed stream transfer endpoints");
    }
    assert_eq!(registry.endpoint_count(), 0, "{kind}: native endpoint leak");
    assert!(
        vm._context_host
            .borrow()
            .message_port_execution_context_owners_for_test()
            .is_empty(),
        "{kind}: native wrapper leak"
    );
}

#[tokio::test]
async fn transferred_readable_stream_deserialization_failure_cancels_the_source() {
    assert_transferred_stream_deserialization_feedback("readable").await;
}

#[tokio::test]
async fn transferred_writable_stream_deserialization_failure_rejects_the_remote_writer() {
    assert_transferred_stream_deserialization_feedback("writable").await;
}
