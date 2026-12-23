// Copyright 2026 the Moli authors. MIT license.

#include <atomic>

#include "support.h"
#include "v8-exception.h"
#include "v8-isolate.h"
#include "v8-template.h"

using namespace support;

namespace {

// Rust receives the message fields one by one: ExceptionPropagationMessage is
// a C++ class passed by value and has no stable FFI layout.
using PropagationCallback = void (*)(v8::Local<v8::Object> exception,
                                     v8::Local<v8::String> interface_name,
                                     v8::Local<v8::String> property_name,
                                     uint32_t exception_context);

// The process installs exactly one callback; every isolate shares it.
std::atomic<PropagationCallback> propagation_callback{nullptr};

void OnExceptionPropagation(v8::ExceptionPropagationMessage message) {
  PropagationCallback callback = propagation_callback.load();
  if (callback == nullptr) return;
  callback(message.GetException(), message.GetInterfaceName(),
           message.GetPropertyName(),
           static_cast<uint32_t>(message.GetExceptionContext()));
}

}  // namespace

extern "C" {

void v8__Isolate__SetExceptionPropagationCallback(
    v8::Isolate* isolate, PropagationCallback callback) {
  propagation_callback.store(callback);
  isolate->SetExceptionPropagationCallback(OnExceptionPropagation);
}

void v8__FunctionTemplate__SetInterfaceContext(const v8::FunctionTemplate& self,
                                               const v8::String& interface_name,
                                               uint32_t exception_context) {
  auto function = ptr_to_local(&self);
  function->SetInterfaceName(ptr_to_local(&interface_name));
  function->SetExceptionContext(
      static_cast<v8::ExceptionContext>(exception_context));
}

}  // extern "C"
