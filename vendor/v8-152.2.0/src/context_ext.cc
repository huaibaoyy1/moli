// Copyright 2026 the Moli authors. MIT license.

#include "support.h"
#include "v8-context.h"
#include "v8-isolate.h"
#include "v8-template.h"

using namespace support;

// The private key stores trusted embedder policy; no script getter is invoked.
static v8::Local<v8::Private> SharedBufferPolicyKey(v8::Isolate* isolate) {
  return v8::Private::ForApi(isolate, v8::String::NewFromUtf8Literal(isolate, "moli.sharedBufferPolicy"));
}

// Unknown contexts stay disabled; policy is installed before running user code.
static bool SharedBufferEnabled(v8::Local<v8::Context> context) {
  v8::Local<v8::Value> value;
  return context->Global()->GetPrivate(context, SharedBufferPolicyKey(v8::Isolate::GetCurrent())).ToLocal(&value) && value->IsTrue();
}

static_assert(sizeof(v8::Context::BackupIncumbentScope) ==
                  sizeof(size_t) * 3,
              "BackupIncumbentScope size mismatch");

extern "C" {

// enabled is the native isolation decision; installs V8's own constructor once.
void v8__Context__InstallSharedArrayBuffer(const v8::Context& self, bool enabled) {
  auto context = ptr_to_local(&self);
  auto* isolate = v8::Isolate::GetCurrent();
  v8::HandleScope handles(isolate);
  v8::Context::Scope entered(context);
  context->Global()->SetPrivate(context, SharedBufferPolicyKey(isolate), v8::Boolean::New(isolate, enabled)).Check();
  isolate->SetSharedArrayBufferConstructorEnabledCallback(SharedBufferEnabled);
  isolate->InstallConditionalFeatures(context);
}

const v8::FunctionTemplate* v8__FunctionTemplate__NewWithCache(
    v8::Isolate* isolate, v8::FunctionCallback callback,
    const v8::Private& cache_property) {
  return local_to_ptr(v8::FunctionTemplate::NewWithCache(
      isolate, callback, ptr_to_local(&cache_property)));
}

void v8__FunctionTemplate__SetAcceptAnyReceiver(
    const v8::FunctionTemplate& self, bool value) {
  ptr_to_local(&self)->SetAcceptAnyReceiver(value);
}

void v8__Context__BackupIncumbentScope__CONSTRUCT(
    uninit_t<v8::Context::BackupIncumbentScope>* buf,
    const v8::Context& context) {
  construct_in_place<v8::Context::BackupIncumbentScope>(buf,
                                                        ptr_to_local(&context));
}

void v8__Context__BackupIncumbentScope__DESTRUCT(
    v8::Context::BackupIncumbentScope* self) {
  self->~BackupIncumbentScope();
}

void v8__Context__DetachGlobal(const v8::Context& self) {
  ptr_to_local(&self)->DetachGlobal();
}

const v8::Context* v8__Isolate__GetIncumbentContext(v8::Isolate* isolate) {
  return local_to_ptr(isolate->GetIncumbentContext());
}

void v8__Isolate__SetFailedAccessCheckCallbackFunction(
    v8::Isolate* isolate, v8::FailedAccessCheckCallback callback) {
  isolate->SetFailedAccessCheckCallbackFunction(callback);
}

}  // extern "C"
