pub(crate) fn install_request_bindings(
    scope: &mut v8::PinScope<'_, '_, ()>,
    template: v8::Local<'_, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    RequestSlotAccessorsPrefixDeclaration::initialize_prototype_template(scope, prototype);
    install_response_body_methods(scope, prototype, true);
    RequestSlotAccessorsSuffixDeclaration::initialize_prototype_template(scope, prototype);
    crate::network_host::response::install_request_body_tail_methods(scope, prototype);
}

pub(crate) fn install_response_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    ResponseTemplateMethodsDeclaration::initialize_template(scope, template);
    let prototype = template.prototype_template(scope);
    ResponseSlotAccessorsDeclaration::initialize_prototype_template(scope, prototype);
    install_response_body_methods(scope, prototype, false);
}

const BODY_STREAM_CONSUMER_RUNTIME_SOURCE: &str = r#"
(() => {
  function uint8ArrayChunkBytes(chunk) {
    if (Object.prototype.toString.call(chunk) !== "[object Uint8Array]") {
      throw new TypeError("ReadableStream body chunks must be Uint8Array");
    }
    return chunk;
  }

  async function consumeReadableStreamBody(stream, kind, mimeType, onChunk) {
    const reader = stream.getReader();
    const chunks = [];
    let total = 0;
    try {
      for (;;) {
        const result = await reader.read();
        if (result.done) break;
        const chunk = uint8ArrayChunkBytes(result.value);
        if (typeof onChunk === "function") onChunk(chunk);
        chunks.push(chunk);
        total += chunk.byteLength;
      }
    } finally {
      try {
        reader.releaseLock();
      } catch (_) {}
    }

    const bytes = new Uint8Array(total);
    let offset = 0;
    for (const chunk of chunks) {
      bytes.set(chunk, offset);
      offset += chunk.byteLength;
    }

    if (kind === "arrayBuffer") return bytes.buffer;
    if (kind === "bytes") return bytes;
    if (kind === "text") return new TextDecoder().decode(bytes);
    if (kind === "json") return JSON.parse(new TextDecoder().decode(bytes));
    if (kind === "blob") return new Blob([bytes], { type: mimeType || "" });
    if (kind === "formData") {
      return new Response(bytes, {
        headers: [["Content-Type", mimeType || ""]]
      }).formData();
    }
    throw new TypeError("Unsupported body consumption kind");
  }

  function teeReadableStreamBody(stream) {
    if (typeof stream.tee === "function") {
      return stream.tee();
    }

    const reader = stream.getReader();
    const controllers = [null, null];
    let reading = false;
    let closed = false;
    let errored = false;
    let storedError;

    function closeAll() {
      if (closed) return;
      closed = true;
      for (const controller of controllers) {
        if (controller) controller.close();
      }
    }

    function errorAll(error) {
      if (errored) return;
      errored = true;
      storedError = error;
      for (const controller of controllers) {
        if (controller && typeof controller.error === "function") {
          controller.error(error);
        }
      }
    }

    function pump() {
      if (reading || closed || errored || !controllers[0] || !controllers[1]) return;
      reading = true;
      reader.read().then(
        result => {
          reading = false;
          if (result.done) {
            closeAll();
            return;
          }
          try {
            controllers[0].enqueue(result.value);
            controllers[1].enqueue(result.value);
          } catch (error) {
            errorAll(error);
            return;
          }
          if (controllers[0].desiredSize > 0 || controllers[1].desiredSize > 0) {
            pump();
          }
        },
        error => {
          reading = false;
          errorAll(error);
        }
      );
    }

    function branch(index) {
      return new ReadableStream({
        start(controller) {
          controllers[index] = controller;
          if (errored) {
            if (typeof controller.error === "function") controller.error(storedError);
          } else if (closed) {
            controller.close();
          } else {
            pump();
          }
        },
        pull() {
          pump();
        },
        cancel() {}
      });
    }

    return [branch(0), branch(1)];
  }

  return { consumeReadableStreamBody, teeReadableStreamBody };
})();
"#;

pub(crate) fn initialize_fetch_realm_helpers(
    scope: &mut v8::PinScope<'_, '_>,
) -> anyhow::Result<()> {
    install_body_stream_consumer_runtime(scope)
}

fn install_body_stream_consumer_runtime(scope: &mut v8::PinScope<'_, '_>) -> anyhow::Result<()> {
    let Some(source) = v8_string(scope, BODY_STREAM_CONSUMER_RUNTIME_SOURCE) else {
        anyhow::bail!("failed to allocate Fetch body stream consumer runtime source");
    };
    let script = v8::Script::compile(scope, source, None)
        .ok_or_else(|| anyhow::anyhow!("failed to compile Fetch body stream consumer runtime"))?;
    let value = moli_trace::internal_script(|| crate::script_execution::execute_compiled_script(scope, script))
        .ok_or_else(|| anyhow::anyhow!("failed to run Fetch body stream consumer runtime"))?;
    let helpers = v8::Local::<v8::Object>::try_from(value)
        .map_err(|_| anyhow::anyhow!("Fetch body stream consumer runtime returned a non-object"))?;
    let Some(consumer) = helpers
        .get(scope, v8str(scope, "consumeReadableStreamBody").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        anyhow::bail!("Fetch body consumer helper was missing");
    };
    let Some(tee) = helpers
        .get(scope, v8str(scope, "teeReadableStreamBody").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    else {
        anyhow::bail!("Fetch body tee helper was missing");
    };
    let global = scope.get_current_context().global(scope);
    crate::util::set_private_value(scope, global, crate::network_host::BODY_STREAM_CONSUMER_SLOT, consumer.into());
    crate::util::set_private_value(scope, global, crate::network_host::BODY_STREAM_TEE_SLOT, tee.into());
    Ok(())
}

fn body_already_used<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> bool {
    if is_response_slot(slot) {
        return response_slot_bool(scope, object, slot)
            || body_stream_is_disturbed(scope, object, RESPONSE_BODY_SLOT, true);
    }
    request_slot_bool(scope, object, slot)
        || body_stream_is_disturbed(scope, object, REQUEST_BODY_SLOT, false)
}

fn body_stream_is_disturbed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    body_slot: &'static str,
    response: bool,
) -> bool {
    let body = if response {
        response_slot_object(scope, object, body_slot)
    } else {
        request_slot_object(scope, object, body_slot)
    };
    body.is_some_and(|stream| readable_stream_disturbed(scope, stream))
}

fn is_response_slot(slot: &str) -> bool {
    matches!(
        slot,
        RESPONSE_TYPE_SLOT
            | RESPONSE_URL_SLOT
            | RESPONSE_INTERNAL_URL_SLOT
            | RESPONSE_REDIRECTED_SLOT
            | RESPONSE_STATUS_SLOT
            | RESPONSE_OK_SLOT
            | RESPONSE_STATUS_TEXT_SLOT
            | RESPONSE_HEADERS_SLOT
            | RESPONSE_BODY_SLOT
            | RESPONSE_BODY_USED_SLOT
    )
}
