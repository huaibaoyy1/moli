#ifdef _WIN32
// Node may ship an older MSVC runtime; use its stable mutex initialization path.
#define _DISABLE_CONSTEXPR_MUTEX_CONSTRUCTOR
#endif
#include <node_api.h>
#include <uv.h>
#include <atomic>
#include <cstdint>
#include <memory>
#include <mutex>
#include <string>
#include <unordered_map>
#include <vector>
#include "../../../moli-embed/include/moli.h"
#ifdef _WIN32
#include <windows.h>
#else
#include <dlfcn.h>
#endif

constexpr size_t MaxPending = 1024;
constexpr size_t MaxRequests = 32 * 1024 * 1024;
constexpr size_t MaxResults = 64 * 1024 * 1024;

/** Retain this code module once per process; returns false on OS lookup/load failure, before any callback can outlive Worker teardown. */
static bool KeepModule() {
  static const bool kept = [] {
#ifdef _WIN32
    HMODULE module = nullptr;
    return GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, reinterpret_cast<LPCWSTR>(&KeepModule), &module) != 0;
#else
    Dl_info info{};
    return dladdr(reinterpret_cast<void*>(&KeepModule), &info) != 0 && info.dli_fname && dlopen(info.dli_fname, RTLD_NOW | RTLD_LOCAL) != nullptr;
#endif
  }();
  return kept;
}

struct State {
#ifdef _WIN32
  HMODULE library = nullptr;
#else
  void* library = nullptr;
#endif
  decltype(&moli_abi_version) version = nullptr;
  decltype(&moli_engine_new) create = nullptr;
  decltype(&moli_engine_submit) submit = nullptr;
  decltype(&moli_buffer_free) free = nullptr;
  std::string path;
  std::mutex mutex;
  napi_threadsafe_function notify = nullptr;
  napi_async_cleanup_hook_handle cleanup = nullptr;
  uv_async_t cleanup_signal{};
  bool shutting = false;
  bool released = false;
  bool finalized = false;
  bool signaled = false;
  size_t pending = 0;
  size_t native = 0;
  size_t requests = 0;
  size_t results = 0;
  std::unordered_map<uint64_t, bool> engines;
  // Keep Core resident: process-global V8 state cannot be unloaded with a Node environment.
};
using Holder = std::shared_ptr<State>;
enum class Kind { Create, Call, Close, Shutdown };
struct Work {
  Holder state;
  std::atomic<unsigned> refs{2};
  Kind kind = Kind::Call;
  uint64_t engine = 0;
  napi_deferred deferred = nullptr;
  std::string request;
  MoliBuffer result{nullptr, 0};
  size_t result_bytes = 0;
  int32_t status = 0;
  const char* error = nullptr;
};

/** Release one ownership reference; work is valid, no JS is accessed, and native buffers are freed exactly once. */
static void Release(Work* work) noexcept {
  if (work->refs.fetch_sub(1, std::memory_order_acq_rel) != 1) return;
  if (work->result.data) work->state->free(work->result);
  delete work;
}

/** Read bounded UTF-8 input into result; returns false with a pending exception for wrong types or oversized input. */
static bool ReadString(napi_env env, napi_value value, std::string& result) {
  napi_valuetype type;
  size_t length = 0;
  if (napi_typeof(env, value, &type) != napi_ok || type != napi_string) { napi_throw_type_error(env, nullptr, "Expected a string"); return false; }
  if (napi_get_value_string_utf8(env, value, nullptr, 0, &length) != napi_ok) return false;
  if (length > MaxRequests) { napi_throw_range_error(env, nullptr, "Moli request exceeds the 32 MiB limit"); return false; }
  result.resize(length + 1);
  if (napi_get_value_string_utf8(env, value, result.data(), result.size(), &length) != napi_ok) return false;
  result.resize(length);
  return true;
}

/** Resolve one ABI symbol from state; returns null for a missing symbol and never crosses either V8 runtime. */
static void* Symbol(State& state, const char* name) {
#ifdef _WIN32
  return reinterpret_cast<void*>(GetProcAddress(state.library, name));
#else
  return dlsym(state.library, name);
#endif
}

/** Reject a live deferred with UTF-8 bytes; returns no value, and must only run on the owning Node thread. */
static void Reject(napi_env env, napi_deferred deferred, const char* text, size_t length = NAPI_AUTO_LENGTH) {
  napi_value message, error;
  if (napi_create_string_utf8(env, text, length, &message) == napi_ok && napi_create_error(env, nullptr, message, &error) == napi_ok) napi_reject_deferred(env, deferred, error);
}

/** Retire one completion slot; returns whether the loop may be unreferenced, and does not access Node from native threads. */
static bool Retire(Work* work) noexcept {
  std::lock_guard<std::mutex> lock(work->state->mutex);
  work->state->requests -= work->request.size();
  work->state->results -= work->result_bytes;
  return --work->state->pending == 0 && !work->state->shutting;
}

/** Notify Node once all native and queued ownership is gone; never block or use an already-finalized TSFN during Worker teardown. */
static void FinishShutdown(const Holder& state) noexcept {
  bool signal = false;
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    if (state->cleanup && state->finalized && !state->signaled && state->native == 0 && state->pending == 0 && state->engines.empty()) { state->signaled = true; signal = true; }
  }
  if (signal) uv_async_send(&state->cleanup_signal);
}

/** Settle or discard a queued result; env may be null during teardown, when only native ownership is released. */
static void OnNode(napi_env env, napi_value, void*, void* data) {
  auto work = static_cast<Work*>(data);
  auto state = work->state;
  bool shutting;
  { std::lock_guard<std::mutex> lock(state->mutex); shutting = state->shutting; }
  if (env && !shutting) {
    if (work->error) Reject(env, work->deferred, work->error);
    else if (work->status != 0) Reject(env, work->deferred, work->result.data ? reinterpret_cast<const char*>(work->result.data) : "Moli native operation failed", work->result.data ? work->result.len : NAPI_AUTO_LENGTH);
    else {
      napi_value value;
      napi_status status = work->kind == Kind::Create ? napi_create_bigint_uint64(env, work->engine, &value) : napi_create_string_utf8(env, work->result.data ? reinterpret_cast<const char*>(work->result.data) : "", work->result.len, &value);
      if (status == napi_ok) napi_resolve_deferred(env, work->deferred, value);
      else Reject(env, work->deferred, "Cannot create Moli result");
    }
  }
  if (Retire(work) && env) napi_unref_threadsafe_function(env, state->notify);
  Release(work);
  FinishShutdown(state);
}

static void Shutdown(const Holder& state, uint64_t engine) noexcept;

/** Accept exactly one Core completion; owns buffer, never blocks or calls JS, and forwards late-created engines into teardown. */
static void Done(void* context, uint64_t engine, int32_t status, MoliBuffer buffer) noexcept {
  auto work = static_cast<Work*>(context);
  auto state = work->state;
  work->engine = engine;
  work->status = status;
  work->result = buffer;
  bool queued = false;
  bool late = false;
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    if (work->kind == Kind::Create && status == 0 && engine) { state->engines.emplace(engine, false); late = state->shutting; }
    if ((work->kind == Kind::Close && status == 0) || work->kind == Kind::Shutdown) state->engines.erase(engine);
    bool closing = state->shutting || work->kind == Kind::Shutdown;
    if (!closing && buffer.len <= MaxResults - state->results) { state->results += buffer.len; work->result_bytes = buffer.len; }
    else if (!closing) work->error = "Moli completed results exceed the 64 MiB limit";
    if (work->error && work->result.data) { state->free(work->result); work->result = {nullptr, 0}; }
    // Finalization uses this same lock: the TSFN pointer cannot disappear during a native push.
    if (!closing && !state->finalized) queued = napi_call_threadsafe_function(state->notify, work, napi_tsfn_nonblocking) == napi_ok;
  }
  if (late) Shutdown(state, engine);
  if (!queued) { Retire(work); Release(work); }
  { std::lock_guard<std::mutex> lock(state->mutex); --state->native; }
  FinishShutdown(state);
}

/** Submit teardown without ordinary queue limits; unknown handles are already exited, and accepted requests finish after owner join. */
static void Shutdown(const Holder& state, uint64_t engine) noexcept {
  auto work = new Work;
  work->state = state;
  work->kind = Kind::Shutdown;
  work->engine = engine;
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    auto entry = state->engines.find(engine);
    if (entry == state->engines.end() || entry->second) { delete work; return; }
    entry->second = true;
    ++state->pending;
    ++state->native;
  }
  constexpr char request[] = "{\"op\":\"shutdownEngine\"}";
  MoliBuffer error{nullptr, 0};
  int32_t status = state->submit(engine, reinterpret_cast<const uint8_t*>(request), sizeof(request) - 1, Done, work, &error);
  if (status != 0) Done(work, engine, status, error);
  Release(work);
}

/** Load and validate ABI2; returns undefined, throws on a mismatched library, and only runs on the owning Node thread. */
static napi_value Load(napi_env env, napi_callback_info info) {
  size_t count = 1;
  napi_value args[1];
  void* data = nullptr;
  napi_get_cb_info(env, info, &count, args, nullptr, &data);
  if (count != 1) { napi_throw_type_error(env, nullptr, "Expected an absolute library path"); return nullptr; }
  std::string path;
  if (!ReadString(env, args[0], path)) return nullptr;
  auto state = *static_cast<Holder*>(data);
  std::lock_guard<std::mutex> lock(state->mutex);
  if (state->shutting) { napi_throw_error(env, nullptr, "Node environment is closing"); return nullptr; }
  if (state->library) {
    if (state->path != path) { napi_throw_error(env, nullptr, "A different Moli library is already loaded"); return nullptr; }
  } else {
#ifdef _WIN32
    int size = MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path.data(), static_cast<int>(path.size()), nullptr, 0);
    std::wstring wide(size > 0 ? size : 0, L'\0');
    if (size > 0) MultiByteToWideChar(CP_UTF8, MB_ERR_INVALID_CHARS, path.data(), static_cast<int>(path.size()), wide.data(), size);
    state->library = size > 0 ? LoadLibraryW(wide.c_str()) : nullptr;
#else
    state->library = dlopen(path.c_str(), RTLD_NOW | RTLD_LOCAL);
#endif
    if (!state->library) { napi_throw_error(env, nullptr, "Cannot load Moli library; verify libraryPath and its native dependencies"); return nullptr; }
    state->version = reinterpret_cast<decltype(state->version)>(Symbol(*state, "moli_abi_version"));
    state->create = reinterpret_cast<decltype(state->create)>(Symbol(*state, "moli_engine_new"));
    state->submit = reinterpret_cast<decltype(state->submit)>(Symbol(*state, "moli_engine_submit"));
    state->free = reinterpret_cast<decltype(state->free)>(Symbol(*state, "moli_buffer_free"));
    if (!state->version || !state->create || !state->submit || !state->free || state->version() != 2) {
#ifdef _WIN32
      FreeLibrary(state->library);
#else
      dlclose(state->library);
#endif
      state->library = nullptr;
      napi_throw_error(env, nullptr, "Unsupported Moli ABI; expected version 2");
      return nullptr;
    }
    state->path = path;
  }
  napi_value value;
  napi_get_undefined(env, &value);
  return value;
}

/** Reserve bounded pending input before Core can complete; returns false with a rejected Promise on capacity or lifecycle errors. */
static bool Reserve(napi_env env, Work* work) {
  auto state = work->state;
  const char* error = nullptr;
  bool ref = false;
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    if (!state->library || state->shutting) error = "Moli library is unavailable";
    else if (work->kind != Kind::Create && state->engines.find(work->engine) == state->engines.end()) error = "Moli engine is unavailable";
    else if (state->pending >= MaxPending || work->request.size() > MaxRequests - state->requests) error = "Moli pending requests exceed the 1024 requests or 32 MiB limit";
    else { ref = state->pending++ == 0; ++state->native; state->requests += work->request.size(); }
  }
  if (error) { Reject(env, work->deferred, error); return false; }
  if (ref) napi_ref_threadsafe_function(env, state->notify);
  return true;
}

/** Complete a refused submission immediately; Core promises no later callback, so both reserved work references remain ours. */
static void Refused(napi_env env, Work* work, int32_t status, MoliBuffer error) {
  work->status = status;
  work->result = error;
  { std::lock_guard<std::mutex> lock(work->state->mutex); --work->state->native; }
  OnNode(env, nullptr, nullptr, work);
}

/** Start one owner asynchronously; returns Promise<BigInt>, and rejects startup/queue errors without occupying a libuv worker. */
static napi_value Create(napi_env env, napi_callback_info info) {
  void* data = nullptr;
  napi_get_cb_info(env, info, nullptr, nullptr, nullptr, &data);
  auto work = new Work;
  work->state = *static_cast<Holder*>(data);
  work->kind = Kind::Create;
  napi_value promise;
  if (napi_create_promise(env, &work->deferred, &promise) != napi_ok) { delete work; return nullptr; }
  if (!Reserve(env, work)) { delete work; return promise; }
  MoliBuffer error{nullptr, 0};
  int32_t status = work->state->create(Done, work, &error);
  if (status != 0) Refused(env, work, status, error);
  Release(work);
  return promise;
}

/** Submit JSON to an existing owner; returns a result-string Promise, and validates handles/input before asynchronous native execution. */
static napi_value Call(napi_env env, napi_callback_info info) {
  size_t count = 2;
  napi_value args[2];
  void* data = nullptr;
  napi_get_cb_info(env, info, &count, args, nullptr, &data);
  uint64_t id = 0;
  bool lossless = false;
  if (count != 2 || napi_get_value_bigint_uint64(env, args[0], &id, &lossless) != napi_ok || !lossless) { napi_throw_type_error(env, nullptr, "Expected an engine handle and a JSON string"); return nullptr; }
  auto work = new Work;
  work->state = *static_cast<Holder*>(data);
  work->engine = id;
  if (!ReadString(env, args[1], work->request)) { delete work; return nullptr; }
  if (work->request == "{\"op\":\"closeEngine\"}") work->kind = Kind::Close;
  napi_value promise;
  if (napi_create_promise(env, &work->deferred, &promise) != napi_ok) { delete work; return nullptr; }
  if (!Reserve(env, work)) { delete work; return promise; }
  MoliBuffer error{nullptr, 0};
  int32_t status = work->state->submit(id, reinterpret_cast<const uint8_t*>(work->request.data()), work->request.size(), Done, work, &error);
  if (status != 0) Refused(env, work, status, error);
  Release(work);
  return promise;
}

/** Begin asynchronous environment cleanup; hook remains registered until all owners exit and the TSFN drains native results. */
static void Cleanup(napi_async_cleanup_hook_handle handle, void* data) {
  auto state = *static_cast<Holder*>(data);
  uv_ref(reinterpret_cast<uv_handle_t*>(&state->cleanup_signal));
  std::vector<uint64_t> engines;
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    state->shutting = true;
    state->cleanup = handle;
    for (const auto& entry : state->engines) engines.push_back(entry.first);
  }
  for (uint64_t engine : engines) Shutdown(state, engine);
  {
    std::lock_guard<std::mutex> lock(state->mutex);
    if (!state->finalized && !state->released) { state->released = true; napi_release_threadsafe_function(state->notify, napi_tsfn_abort); }
  }
  FinishShutdown(state);
}

/** Release the environment after the OS async handle closes; all owners/results have finished, so no late producer can touch the loop. */
static void CleanupClosed(uv_handle_t* handle) {
  std::unique_ptr<Holder> holder(static_cast<Holder*>(handle->data));
  if ((*holder)->cleanup) napi_remove_async_cleanup_hook((*holder)->cleanup);
}

/** Finish asynchronous teardown on Node's thread; the native callback only sends this unreferenced per-environment handle. */
static void CleanupReady(uv_async_t* signal) {
  uv_close(reinterpret_cast<uv_handle_t*>(signal), CleanupClosed);
}

/** Mark TSFN invalid before Node drains its null-env queue; async cleanup retains state independently of this finalizer. */
static void Finalize(napi_env, void* data, void*) {
  auto state = *static_cast<Holder*>(data);
  { std::lock_guard<std::mutex> lock(state->mutex); state->finalized = true; }
  if (!state->cleanup) uv_close(reinterpret_cast<uv_handle_t*>(&state->cleanup_signal), CleanupClosed);
  else FinishShutdown(state);
}

/** Install one shared notification channel per environment; returns exports or a pending Node error, with no background wait thread. */
static napi_value Init(napi_env env, napi_value exports) {
  if (!KeepModule()) { napi_throw_error(env, nullptr, "Cannot retain Moli addon for native completion callbacks"); return nullptr; }
  auto holder = new Holder(std::make_shared<State>());
  uv_loop_t* loop = nullptr;
  if (napi_get_uv_event_loop(env, &loop) != napi_ok || uv_async_init(loop, &(*holder)->cleanup_signal, CleanupReady) != 0) { delete holder; napi_throw_error(env, nullptr, "Cannot initialize Moli cleanup notification"); return nullptr; }
  (*holder)->cleanup_signal.data = holder;
  uv_unref(reinterpret_cast<uv_handle_t*>(&(*holder)->cleanup_signal));
  napi_value name;
  napi_create_string_utf8(env, "moli.engine.complete", NAPI_AUTO_LENGTH, &name);
  // Reserved work slots and retained-byte limits bound the queue without a second racing queue limit.
  if (napi_create_threadsafe_function(env, nullptr, nullptr, name, 0, 1, holder, Finalize, nullptr, OnNode, &(*holder)->notify) != napi_ok) { uv_close(reinterpret_cast<uv_handle_t*>(&(*holder)->cleanup_signal), CleanupClosed); return nullptr; }
  napi_unref_threadsafe_function(env, (*holder)->notify);
  if (napi_add_async_cleanup_hook(env, Cleanup, holder, nullptr) != napi_ok) { napi_release_threadsafe_function((*holder)->notify, napi_tsfn_abort); return nullptr; }
  napi_property_descriptor properties[] = {
    {"load", nullptr, Load, nullptr, nullptr, nullptr, napi_default, holder},
    {"createEngine", nullptr, Create, nullptr, nullptr, nullptr, napi_default, holder},
    {"call", nullptr, Call, nullptr, nullptr, nullptr, napi_default, holder}
  };
  napi_define_properties(env, exports, 3, properties);
  return exports;
}
NAPI_MODULE(NODE_GYP_MODULE_NAME, Init)
