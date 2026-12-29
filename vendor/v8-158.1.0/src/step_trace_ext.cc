// Copyright 2026 the Moli authors. MIT license.
//
// Turns the events of the tracing V8 build into JSON Lines, one file per
// isolate. Compiled only with the `step_trace` feature, which exists for the
// development executable; release artifacts never contain this file.

#include <algorithm>
#include <atomic>
#include <cinttypes>
#include <cstdio>
#include <cstdlib>
#include <map>
#include <memory>
#include <set>
#include <string>
#include <vector>

#include "moli_build/step_trace/moli_trace.h"
#include "support.h"
#include "v8-array-buffer.h"
#include "v8-container.h"
#include "v8-context.h"
#include "v8-exception.h"
#include "v8-function.h"
#include "v8-internal.h"
#include "v8-message.h"
#include "v8-object.h"
#include "v8-primitive.h"
#include "v8-template.h"
#include "v8-typed-array.h"

namespace {

constexpr int kLongString = 200;
constexpr int kLongStringPrefix = 120;
constexpr size_t kMaxHashedBytes = 1 << 20;
constexpr uint32_t kMaxSnapshotItems = 1 << 16;
// Longer results, such as data URLs, are left with their length and hash.
constexpr size_t kMaxResultSize = 4096;
constexpr int kMaxSnapshotDepth = 4;
constexpr size_t kMaxPendingPromises = 1024;

struct Frame {
  uintptr_t address = 0;
  std::string function;
  // The prologue runs a few bytecodes before the enter event arrives.
  bool entered = false;
  bool returned = false;
  bool done = false;  // The final Return bytecode has started.
  bool suspended = false;
  // The bytecode that has started but whose result is not known yet.
  bool has_pending = false;
  bool pending_writes = false;
  std::string pending;
};

struct State {
  std::FILE* file = nullptr;
  uint64_t next_line = 1;
  int next_object = 1;
  int next_realm = 1;
  int message_type = 0;  // Instance type of V8's internal message objects.
  std::vector<Frame> stack;
  // Contents that are already in the file, so that each is written once.
  std::set<std::string> known_bytes;
  std::map<int, std::string> known_objects;  // Hash of the last contents.
  std::map<int, std::string> views;  // Last described bytes of each view.
  // Promises returned by native calls whose outcome is not in the file yet.
  std::vector<v8::Global<v8::Promise>> promises;
};

std::string* output_prefix = nullptr;
std::string* step_filter = nullptr;
std::atomic<int> next_file{1};
// Nonzero while the embedder runs one of its own scripts on this thread.
thread_local int paused = 0;

struct Call {
  std::string source;    // Call site in the page, empty for engine calls.
  bool claimed = false;  // The Rust bindings report this call themselves.
};
// Native calls in progress on this thread, innermost last.
thread_local std::vector<Call>* running = nullptr;

// Reading contents may reach native data properties. Those reads are ours.
struct Quiet {
  Quiet() { paused++; }
  ~Quiet() { paused--; }
};

// One table per thread. States are leaked on purpose: the process is a
// debugging tool and the files are flushed whenever the stack unwinds.
State* StateOf(v8::Isolate* isolate) {
  static thread_local std::map<v8::Isolate*, State*>* states = nullptr;
  if (states == nullptr) states = new std::map<v8::Isolate*, State*>();
  State*& state = (*states)[isolate];
  if (state == nullptr) {
    state = new State();
    char suffix[32];
    std::snprintf(suffix, sizeof(suffix), "-%03d.jsonl", next_file++);
    state->file = std::fopen((*output_prefix + suffix).c_str(), "wb");
    if (state->file != nullptr) {
      // glibc ignores the size unless it is given a buffer.
      std::setvbuf(state->file, new char[1 << 20], _IOFBF, 1 << 20);
    }
  }
  return state;
}

void AppendEscaped(const std::string& text, std::string* out) {
  for (size_t i = 0; i < text.size(); i++) {
    unsigned char c = text[i];
    switch (c) {
      case '"': *out += "\\\""; break;
      case '\\': *out += "\\\\"; break;
      case '\n': *out += "\\n"; break;
      case '\r': *out += "\\r"; break;
      case '\t': *out += "\\t"; break;
      default:
        // An unpaired surrogate, see ToUtf8().
        if (c == 0xed && i + 2 < text.size() &&
            static_cast<unsigned char>(text[i + 1]) >= 0xa0) {
          char code[8];
          std::snprintf(code, sizeof(code), "\\ud%x%02x",
                        (text[i + 1] >> 2) & 0xf,
                        ((text[i + 1] & 3) << 6) | (text[i + 2] & 0x3f));
          *out += code;
          i += 2;
        } else if (c < 0x20) {
          char code[8];
          std::snprintf(code, sizeof(code), "\\u%04x", c);
          *out += code;
        } else {
          *out += static_cast<char>(c);
        }
    }
  }
}

void AppendJsonString(const std::string& text, std::string* out) {
  *out += '"';
  AppendEscaped(text, out);
  *out += '"';
}

void AppendField(const char* name, const std::string& text, std::string* out) {
  *out += ",\"";
  *out += name;
  *out += "\":";
  AppendJsonString(text, out);
}

// Unlike V8's own conversion this keeps unpaired surrogates, encoded as three
// bytes. Obfuscated scripts store data in such strings.
std::string ToUtf8(v8::Isolate* isolate, v8::Local<v8::Value> value) {
  v8::Local<v8::String> string;
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (value.IsEmpty() || !value->ToString(context).ToLocal(&string)) {
    return std::string();
  }
  std::vector<uint16_t> units(string->Length());
  string->WriteV2(isolate, 0, string->Length(), units.data());
  std::string text;
  text.reserve(units.size());
  for (size_t i = 0; i < units.size(); i++) {
    uint32_t c = units[i];
    if ((c & 0xfc00) == 0xd800 && i + 1 < units.size() &&
        (units[i + 1] & 0xfc00) == 0xdc00) {
      c = 0x10000 + ((c & 0x3ff) << 10) + (units[++i] & 0x3ff);
    }
    if (c < 0x80) {
      text += static_cast<char>(c);
    } else if (c < 0x800) {
      text += static_cast<char>(0xc0 | (c >> 6));
      text += static_cast<char>(0x80 | (c & 0x3f));
    } else if (c < 0x10000) {
      text += static_cast<char>(0xe0 | (c >> 12));
      text += static_cast<char>(0x80 | ((c >> 6) & 0x3f));
      text += static_cast<char>(0x80 | (c & 0x3f));
    } else {
      text += static_cast<char>(0xf0 | (c >> 18));
      text += static_cast<char>(0x80 | ((c >> 12) & 0x3f));
      text += static_cast<char>(0x80 | ((c >> 6) & 0x3f));
      text += static_cast<char>(0x80 | (c & 0x3f));
    }
  }
  return text;
}

std::string HexHash(const uint8_t* bytes, size_t length) {
  uint32_t hash = 2166136261u;
  for (size_t i = 0; i < length; i++) hash = (hash ^ bytes[i]) * 16777619u;
  char text[16];
  std::snprintf(text, sizeof(text), "#%08x", hash);
  return text;
}

std::string DescribeString(v8::Isolate* isolate, v8::Local<v8::String> value) {
  std::string text = ToUtf8(isolate, value);
  if (value->Length() <= kLongString) return '"' + text + '"';
  std::string hash =
      HexHash(reinterpret_cast<const uint8_t*>(text.data()),
              std::min(text.size(), kMaxHashedBytes));
  size_t cut = std::min<size_t>(text.size(), kLongStringPrefix);
  // Do not cut a UTF-8 sequence in half.
  while (cut > 0 && (static_cast<unsigned char>(text[cut]) & 0xc0) == 0x80) {
    cut--;
  }
  return '"' + text.substr(0, cut) + "…\" (" + std::to_string(value->Length()) +
         " chars " + hash + ")";
}

// The number is stored under a private symbol, which scripts cannot observe.
// Unlike an identity hash it is unique, and unlike a handle table it needs no
// cleanup when the isolate goes away.
int ObjectNumber(v8::Isolate* isolate, State* state,
                 v8::Local<v8::Context> context, v8::Local<v8::Object> object) {
  v8::Local<v8::Private> key = v8::Private::ForApi(
      isolate, v8::String::NewFromUtf8Literal(isolate, "moli.trace.number"));
  v8::Local<v8::Value> known;
  if (object->GetPrivate(context, key).ToLocal(&known) && known->IsInt32()) {
    return known.As<v8::Int32>()->Value();
  }
  int number = state->next_object++;
  if (object->SetPrivate(context, key, v8::Integer::New(isolate, number))
          .FromMaybe(false)) {
    return number;
  }
  return 0;
}

std::string OwnErrorMessage(v8::Isolate* isolate,
                            v8::Local<v8::Context> context,
                            v8::Local<v8::Object> error) {
  // Reads the own data property through its descriptor, so no accessor runs.
  v8::Local<v8::Value> descriptor;
  if (!error
           ->GetOwnPropertyDescriptor(
               context, v8::String::NewFromUtf8Literal(isolate, "message"))
           .ToLocal(&descriptor) ||
      !descriptor->IsObject()) {
    return std::string();
  }
  v8::Local<v8::Value> message;
  if (!descriptor.As<v8::Object>()
           ->Get(context, v8::String::NewFromUtf8Literal(isolate, "value"))
           .ToLocal(&message) ||
      !message->IsString()) {
    return std::string();
  }
  return ToUtf8(isolate, message);
}

struct Bytes {
  std::vector<uint8_t> content;  // At most kMaxHashedBytes.
  size_t size = 0;
  std::string label;  // "(<size> bytes #<hash>)"
};

// `object` must be an ArrayBuffer or a view.
Bytes BytesOf(v8::Local<v8::Object> object) {
  Bytes bytes;
  if (object->IsArrayBuffer()) {
    auto buffer = object.As<v8::ArrayBuffer>();
    bytes.size = buffer->ByteLength();
    auto data = static_cast<const uint8_t*>(buffer->Data());
    if (data != nullptr) {
      bytes.content.assign(data, data + std::min(bytes.size, kMaxHashedBytes));
    }
  } else {
    auto view = object.As<v8::ArrayBufferView>();
    bytes.size = view->ByteLength();
    bytes.content.resize(std::min(bytes.size, kMaxHashedBytes));
    bytes.content.resize(
        view->CopyContents(bytes.content.data(), bytes.content.size()));
  }
  bytes.label = '(' + std::to_string(bytes.size) + " bytes " +
                HexHash(bytes.content.data(), bytes.content.size()) + ')';
  return bytes;
}

std::string DescribeObject(v8::Isolate* isolate, State* state,
                           v8::Local<v8::Context> context,
                           v8::Local<v8::Object> object) {
  int number = ObjectNumber(isolate, state, context, object);
  std::string text = '@' + std::to_string(number) + ' ';
  if (object->IsProxy()) return text + "Proxy";
  if (object->IsFunction()) {
    v8::Local<v8::Value> name = object.As<v8::Function>()->GetDebugName();
    return text + "function " +
           (name->IsString() ? ToUtf8(isolate, name) : std::string());
  }
  text += ToUtf8(isolate, object->GetConstructorName());
  if (object->IsArray()) {
    text += '(' + std::to_string(object.As<v8::Array>()->Length()) + ')';
  } else if (object->IsArrayBufferView()) {
    std::string label = BytesOf(object).label;
    state->views[number] = label;
    text += label;
  } else if (object->IsArrayBuffer()) {
    text += BytesOf(object).label;
  } else if (object->IsNativeError()) {
    text += ": " + OwnErrorMessage(isolate, context, object);
  }
  return text;
}

bool IsInternalObject(v8::Isolate* isolate, State* state,
                      v8::Local<v8::Value> value);

std::string Describe(v8::Isolate* isolate, State* state,
                     v8::Local<v8::Context> context,
                     v8::Local<v8::Value> value) {
  if (value.IsEmpty()) return "<internal>";
  if (value->IsString()) return DescribeString(isolate, value.As<v8::String>());
  if (value->IsNumber()) {
    double number = value.As<v8::Number>()->Value();
    if (number == 0 && 1 / number < 0) return "-0";
    return ToUtf8(isolate, value);
  }
  if (value->IsBigInt()) return ToUtf8(isolate, value) + 'n';
  if (value->IsSymbol()) {
    v8::Local<v8::Value> name = value.As<v8::Symbol>()->Description(isolate);
    return "Symbol(" + (name->IsString() ? ToUtf8(isolate, name) : "") + ')';
  }
  if (value->IsObject()) {
    if (IsInternalObject(isolate, state, value)) return "<internal>";
    return DescribeObject(isolate, state, context, value.As<v8::Object>());
  }
  return ToUtf8(isolate, value);  // undefined, null, true and false.
}

template <typename T>
int InstanceType(v8::Local<T> value) {
  return v8::internal::Internals::GetInstanceType(
      v8::internal::ValueHelper::ValueAsAddress(*value));
}

// Exception handlers keep V8's internal message object in registers. It looks
// like an object to the API, but its map is read-only, so it cannot carry a
// number and scripts never see it.
bool IsInternalObject(v8::Isolate* isolate, State* state,
                      v8::Local<v8::Value> value) {
  if (value->IsExternal()) return true;
  if (state->message_type == 0) {
    v8::Local<v8::Message> message =
        v8::Exception::CreateMessage(isolate, v8::Undefined(isolate));
    state->message_type = InstanceType(message);
  }
  return InstanceType(value) == state->message_type;
}

int RealmNumber(v8::Isolate* isolate, State* state,
                v8::Local<v8::Context> context, const char* script) {
  v8::Local<v8::Private> key = v8::Private::ForApi(
      isolate, v8::String::NewFromUtf8Literal(isolate, "moli.trace.realm"));
  v8::Local<v8::Object> global = context->Global();
  v8::Local<v8::Value> known;
  if (global->GetPrivate(context, key).ToLocal(&known) && known->IsInt32()) {
    return known.As<v8::Int32>()->Value();
  }
  int number = state->next_realm++;
  (void)global->SetPrivate(context, key, v8::Integer::New(isolate, number));
  std::string line = "{\"n\":" + std::to_string(state->next_line++) +
                     ",\"k\":\"realm\",\"r\":" + std::to_string(number);
  AppendField("global", ToUtf8(isolate, global->GetConstructorName()), &line);
  AppendField("script", script == nullptr ? "" : script, &line);
  line += "}\n";
  if (state->file != nullptr) std::fputs(line.c_str(), state->file);
  return number;
}

void BeginLine(State* state, const char* kind, int realm, std::string* out) {
  *out += "{\"n\":" + std::to_string(state->next_line++) + ",\"k\":\"" + kind +
          "\",\"r\":" + std::to_string(realm) +
          ",\"d\":" + std::to_string(state->stack.size());
}

void Write(State* state, const std::string& line) {
  if (state->file == nullptr) return;
  std::fwrite(line.data(), 1, line.size(), state->file);
}

void WriteData(State* state, int realm, const std::string& fields) {
  std::string line;
  BeginLine(state, "data", realm, &line);
  Write(state, line + fields + "}\n");
}

// Writes the contents that Describe() abbreviates, so that a call can be
// repeated elsewhere from the log alone. Runs no page code: accessors are
// marked and proxies are left out.
void Snapshot(v8::Isolate* isolate, State* state,
              v8::Local<v8::Context> context, v8::Local<v8::Value> value,
              int realm, size_t limit, int depth = 0) {
  if (value.IsEmpty() || depth > kMaxSnapshotDepth) return;
  if (value->IsString()) {
    size_t length = value.As<v8::String>()->Length();
    if (length <= kLongString || length > limit) return;
    std::string label = Describe(isolate, state, context, value);
    if (!state->known_bytes.insert(label).second) return;
    std::string fields;
    AppendField("ref", label, &fields);
    AppendField("text", ToUtf8(isolate, value), &fields);
    WriteData(state, realm, fields);
    return;
  }
  if (!value->IsObject() || value->IsProxy() ||
      IsInternalObject(isolate, state, value)) {
    return;
  }
  auto object = value.As<v8::Object>();
  if (value->IsFunction()) {
    // The position equals `at` of the enter events, which tells which
    // registration a later callback belongs to.
    auto function = value.As<v8::Function>();
    int line = function->GetScriptLineNumber();
    if (line < 0) return;  // Not written in JavaScript.
    int number = ObjectNumber(isolate, state, context, object);
    std::string& known = state->known_objects[number];
    if (!known.empty()) return;
    known = "function";
    v8::Local<v8::Value> script = function->GetScriptOrigin().ResourceName();
    std::string name = !script.IsEmpty() && script->IsString()
                           ? ToUtf8(isolate, script)
                           : std::string();
    if (name.empty()) name = "eval#" + std::to_string(function->ScriptId());
    std::string fields;
    AppendField("ref", '@' + std::to_string(number), &fields);
    AppendField("type", "Function", &fields);
    AppendField("at",
                name + ':' + std::to_string(line + 1) + ':' +
                    std::to_string(function->GetScriptColumnNumber() + 1),
                &fields);
    WriteData(state, realm, fields);
    return;
  }
  if (object->IsArrayBuffer() || object->IsArrayBufferView()) {
    Bytes bytes = BytesOf(object);
    if (bytes.size > limit) return;
    if (!state->known_bytes.insert(bytes.label).second) return;
    std::string fields;
    AppendField("ref", bytes.label, &fields);
    if (bytes.content.size() < bytes.size) {
      fields += ",\"truncated\":true";
    } else {
      static const char kDigits[] = "0123456789abcdef";
      std::string hex;
      hex.reserve(bytes.size * 2);
      for (uint8_t byte : bytes.content) {
        hex += kDigits[byte >> 4];
        hex += kDigits[byte & 15];
      }
      AppendField("hex", hex, &fields);
    }
    WriteData(state, realm, fields);
    return;
  }
  bool is_array = object->IsArray();
  std::string type = ToUtf8(isolate, object->GetConstructorName());
  if (!is_array && type != "Object" && type != "ImageData") return;

  v8::Local<v8::Array> keys;
  if (!object
           ->GetOwnPropertyNames(
               context,
               static_cast<v8::PropertyFilter>(v8::ONLY_ENUMERABLE |
                                               v8::SKIP_SYMBOLS),
               v8::KeyConversionMode::kConvertToString)
           .ToLocal(&keys)) {
    return;
  }
  auto value_key = v8::String::NewFromUtf8Literal(isolate, "value");
  uint32_t count = std::min(keys->Length(), kMaxSnapshotItems);
  std::string items;
  std::vector<v8::Local<v8::Value>> children;
  for (uint32_t i = 0; i < count; i++) {
    v8::Local<v8::Value> key, descriptor, item;
    if (!keys->Get(context, i).ToLocal(&key) || !key->IsString() ||
        !object->GetOwnPropertyDescriptor(context, key.As<v8::String>())
             .ToLocal(&descriptor) ||
        !descriptor->IsObject()) {
      continue;
    }
    std::string text = "<accessor>";
    if (descriptor.As<v8::Object>()
            ->HasOwnProperty(context, value_key)
            .FromMaybe(false) &&
        descriptor.As<v8::Object>()
            ->Get(context, value_key)
            .ToLocal(&item)) {
      text = Describe(isolate, state, context, item);
      children.push_back(item);
    }
    if (!items.empty()) items += ',';
    AppendJsonString(ToUtf8(isolate, key), &items);
    items += ':';
    AppendJsonString(text, &items);
  }
  for (v8::Local<v8::Value> child : children) {
    Snapshot(isolate, state, context, child, realm, limit, depth + 1);
  }
  std::string& known =
      state->known_objects[ObjectNumber(isolate, state, context, object)];
  std::string hash = std::to_string(items.size()) +
                     HexHash(reinterpret_cast<const uint8_t*>(items.data()),
                             items.size());
  if (known == hash) return;
  known = hash;
  std::string label = Describe(isolate, state, context, value);
  std::string fields;
  AppendField("ref", label.substr(0, label.find(' ')), &fields);
  AppendField("type", type, &fields);
  if (count < keys->Length()) fields += ",\"truncated\":true";
  WriteData(state, realm, fields + ",\"props\":{" + items + '}');
}

// Reports how promises returned by native calls were settled, so that objects
// delivered through `await` and `then` can be traced to the call.
void ReportSettled(v8::Isolate* isolate, State* state,
                   v8::Local<v8::Context> context, int realm) {
  for (size_t i = 0; i < state->promises.size();) {
    v8::Local<v8::Promise> promise = state->promises[i].Get(isolate);
    if (promise->State() == v8::Promise::kPending) {
      i++;
      continue;
    }
    std::string fields;
    AppendField("ref",
                '@' + std::to_string(
                          ObjectNumber(isolate, state, context, promise)),
                &fields);
    AppendField(
        promise->State() == v8::Promise::kFulfilled ? "value" : "error",
        Describe(isolate, state, context, promise->Result()), &fields);
    // Erase first: describing never runs page code, but keep the list valid.
    state->promises.erase(state->promises.begin() + i);
    std::string line;
    BeginLine(state, "settled", realm, &line);
    Write(state, line + fields + "}\n");
  }
}

void FinishPending(State* state, Frame* frame, const std::string* result) {
  if (!frame->has_pending) return;
  frame->has_pending = false;
  if (result != nullptr && frame->pending_writes) {
    AppendField("out", *result, &frame->pending);
  }
  frame->pending += "}\n";
  Write(state, frame->pending);
}

void PopFrame(State* state, int realm) {
  Frame& frame = state->stack.back();
  FinishPending(state, &frame, nullptr);
  if (!frame.returned && !frame.suspended) {
    // The function was left by an exception or its result was not reported.
    std::string line;
    BeginLine(state, "unwind", realm, &line);
    AppendField("f", frame.function, &line);
    line += "}\n";
    Write(state, line);
  }
  state->stack.pop_back();
  if (state->stack.empty() && state->file != nullptr) std::fflush(state->file);
}

std::string Location(const MoliTraceEvent* event) {
  std::string name = event->script_name;
  if (name.empty()) name = "eval#" + std::to_string(event->script_id);
  return name + ':' + std::to_string(event->line) + ':' +
         std::to_string(event->column);
}

void OnEvent(v8::Isolate* isolate, const MoliTraceEvent* event) {
  if (paused > 0) return;
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (context.IsEmpty()) return;
  // Describing a value must neither run page code nor leave an exception.
  v8::TryCatch try_catch(isolate);
  v8::Isolate::DisallowJavascriptExecutionScope no_script(
      isolate, v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE);
  State* state = StateOf(isolate);
  int realm = RealmNumber(isolate, state, context, event->script_name);
  if (!state->promises.empty()) ReportSettled(isolate, state, context, realm);

  // Frame addresses do not compare across stack segments, so a frame that has
  // finished must go whatever its address is.
  while (!state->stack.empty() &&
         (state->stack.back().done ||
          state->stack.back().address < event->frame ||
          (state->stack.back().returned &&
           state->stack.back().address != event->frame) ||
          (state->stack.back().address == event->frame &&
           event->kind == kMoliTraceEnter && state->stack.back().entered))) {
    PopFrame(state, realm);
  }
  if (state->stack.empty() || state->stack.back().address != event->frame) {
    Frame frame;
    frame.address = event->frame;
    frame.function = event->function_name;
    state->stack.push_back(std::move(frame));
  }
  Frame& frame = state->stack.back();

  if (event->kind == kMoliTraceEnter) {
    frame.entered = true;
    std::string line;
    BeginLine(state, "enter", realm, &line);
    AppendField("f", event->function_name, &line);
    AppendField("at", Location(event), &line);
    if (event->is_construct) line += ",\"new\":true";
    for (int i = 0; i < event->value_count; i++) {
      if (i == 0) {
        line += ",\"this\":";
      } else if (i == 1) {
        line += ",\"args\":[";
      } else {
        line += ',';
      }
      AppendJsonString(Describe(isolate, state, context, event->values[i]),
                       &line);
    }
    line += event->value_count > 1 ? "]}\n" : "}\n";
    Write(state, line);
    return;
  }

  if (event->kind == kMoliTraceExit) {
    std::string result = Describe(isolate, state, context, event->accumulator);
    std::string line;
    BeginLine(state, "exit", realm, &line);
    AppendField("f", event->function_name, &line);
    AppendField("ret", result, &line);
    line += "}\n";
    Write(state, line);
    frame.returned = true;
    // The next event may be far away. Do not leave the end of the log behind.
    if (state->stack.size() == 1 && state->file != nullptr) {
      std::fflush(state->file);
    }
    return;
  }

  std::string accumulator;
  if (frame.has_pending || event->reads_accumulator) {
    accumulator = Describe(isolate, state, context, event->accumulator);
  }
  FinishPending(state, &frame, &accumulator);
  std::string op = event->op;
  if (op == "SuspendGenerator") frame.suspended = true;
  if (op == "Return") frame.done = true;
  if (event->is_plain_move) return;
  frame.pending.clear();
  BeginLine(state, "step", realm, &frame.pending);
  AppendField("at", Location(event), &frame.pending);
  AppendField("f", event->function_name, &frame.pending);
  AppendField("op", op, &frame.pending);
  if (event->detail != nullptr) {
    AppendField("name", event->detail, &frame.pending);
  }
  if (event->value_count > 0 || event->reads_accumulator) {
    frame.pending += ",\"in\":[";
    for (int i = 0; i < event->value_count; i++) {
      if (i > 0) frame.pending += ',';
      AppendJsonString(Describe(isolate, state, context, event->values[i]),
                       &frame.pending);
    }
    if (event->reads_accumulator) {
      if (event->value_count > 0) frame.pending += ',';
      AppendJsonString(accumulator, &frame.pending);
    }
    frame.pending += ']';
  }
  frame.pending_writes = event->writes_accumulator;
  frame.has_pending = true;
  if (frame.done) {
    FinishPending(state, &frame, nullptr);
    if (state->stack.size() == 1 && state->file != nullptr) {
      std::fflush(state->file);
    }
  }
}

// Filter syntax: "*" or "<script substring>[:first[-last]][@function]",
// optionally followed by "!name,name" to leave out noisy functions.
// Lines refer to where the function starts.
int WantsSteps(const char* script, const char* function, int32_t line,
               int32_t column) {
  std::string filter = *step_filter;
  size_t excluded = filter.find('!');
  if (excluded != std::string::npos) {
    std::string names = ',' + filter.substr(excluded + 1) + ',';
    if (names.find(',' + std::string(function) + ',') != std::string::npos) {
      return 0;
    }
    filter.resize(excluded);
  }
  if (filter == "*") return 1;
  size_t at = filter.rfind('@');
  if (at != std::string::npos) {
    if (filter.substr(at + 1) != function) return 0;
    filter.resize(at);
  }
  size_t colon = filter.rfind(':');
  if (colon != std::string::npos && colon + 1 < filter.size() &&
      filter.find_first_not_of("0123456789-", colon + 1) == std::string::npos) {
    const char* range = filter.c_str() + colon + 1;
    char* rest = nullptr;
    long first = std::strtol(range, &rest, 10);
    long last = *rest == '-' ? std::strtol(rest + 1, nullptr, 10) : first;
    if (line < first || line > last) return 0;
    filter.resize(colon);
  }
  return std::string(script).find(filter) != std::string::npos;
}

// The page code that is calling into native code, as `function@script:l:c`.
std::string CallSite(v8::Isolate* isolate) {
  v8::Local<v8::StackTrace> stack =
      v8::StackTrace::CurrentStackTrace(isolate, 1);
  if (stack->GetFrameCount() == 0) return std::string();
  v8::Local<v8::StackFrame> frame = stack->GetFrame(isolate, 0);
  v8::Local<v8::String> function = frame->GetFunctionName();
  v8::Local<v8::String> script = frame->GetScriptNameOrSourceURL();
  std::string source;
  if (!function.IsEmpty()) source = ToUtf8(isolate, function);
  source += '@';
  source += script.IsEmpty() || script->Length() == 0
                ? "eval#" + std::to_string(frame->GetScriptId())
                : ToUtf8(isolate, script);
  return source + ':' + std::to_string(frame->GetLineNumber()) + ':' +
         std::to_string(frame->GetColumn());
}

// Describes `value` and writes what the description abbreviates. Promises are
// remembered until they settle.
std::string DescribeFully(v8::Isolate* isolate, State* state,
                          v8::Local<v8::Context> context,
                          v8::Local<v8::Value> value, int realm,
                          size_t limit) {
  std::string text = Describe(isolate, state, context, value);
  if (value->IsPromise()) {
    if (limit > 0 && state->promises.size() < kMaxPendingPromises) {
      state->promises.emplace_back(isolate, value.As<v8::Promise>());
    }
  } else {
    Snapshot(isolate, state, context, value, realm, limit);
  }
  return text;
}

struct NativeCall {
  std::string operation, access, callback, receiver, source, value;
  std::vector<std::string> args;
  bool internal = false;
  bool failed = false;  // `value` is an error message.
};

// Same layout as the records of the Rust bindings.
void WriteNative(State* state, int realm, const NativeCall& call) {
  std::string line;
  BeginLine(state, "native", realm, &line);
  AppendField("event", "call", &line);
  AppendField("operation", call.operation, &line);
  AppendField("access", call.access, &line);
  AppendField("internal", call.internal ? "1" : "", &line);
  AppendField("by", "native", &line);
  AppendField("status", call.failed ? "threw" : "returned", &line);
  AppendField("source", call.source, &line);
  AppendField("callback", call.callback, &line);
  AppendField(call.failed ? "error" : "result", call.value, &line);
  AppendField("receiver", call.receiver, &line);
  line += ",\"args\":[";
  for (size_t i = 0; i < call.args.size(); i++) {
    if (i > 0) line += ',';
    AppendJsonString(call.args[i], &line);
  }
  Write(state, line + "]}\n");
  if (state->stack.empty() && state->file != nullptr) std::fflush(state->file);
}

// Reports arrays that a native call has filled, such as the output of
// readPixels(). Must run after the call itself has been written.
void ReportFilled(v8::Isolate* isolate, State* state,
                  v8::Local<v8::Context> context,
                  const v8::FunctionCallbackInfo<v8::Value>& info) {
  for (int i = 0; i < info.Length(); i++) {
    if (!info[i]->IsArrayBufferView()) continue;
    auto view = info[i].As<v8::Object>();
    int number = ObjectNumber(isolate, state, context, view);
    auto known = state->views.find(number);
    if (known == state->views.end()) continue;
    Bytes bytes = BytesOf(view);
    if (bytes.label == known->second) continue;
    known->second = bytes.label;
    int realm = RealmNumber(isolate, state, context, nullptr);
    Snapshot(isolate, state, context, view, realm, kMaxResultSize);
    std::string fields;
    AppendField("ref", '@' + std::to_string(number), &fields);
    AppendField("filled", bytes.label, &fields);
    WriteData(state, realm, fields);
  }
}

// Whether the innermost native call was made by another native call. Moli's
// implementation then runs under the same call site.
bool IsInternalCall() {
  size_t size = running == nullptr ? 0 : running->size();
  return size > 1 && !running->back().source.empty() &&
         (*running)[size - 2].source == running->back().source;
}

}  // namespace

extern "C" {

// Must run before the first isolate is created. An empty filter records only
// function calls.
void moli_step_trace_configure(const char* prefix, const char* filter) {
  output_prefix = new std::string(prefix);
  step_filter = new std::string(filter);
  moli_v8_set_trace(OnEvent, WantsSteps, step_filter->empty() ? 0 : 1);
}

// Nested calls add up; `delta` is 1 or -1.
void moli_step_trace_pause(int delta) { paused += delta; }

// Every native function runs between moli_step_trace_enter and
// moli_step_trace_leave once functions are watched.
void moli_step_trace_enter() {
  if (running == nullptr) running = new std::vector<Call>();
  Call call;
  v8::Isolate* isolate = v8::Isolate::TryGetCurrent();
  if (isolate != nullptr && paused == 0) {
    v8::HandleScope scope(isolate);
    call.source = CallSite(isolate);
  }
  running->push_back(std::move(call));
}

// The caller reports the innermost call itself. Returns whether that call was
// made by the implementation of another native function.
bool moli_step_trace_claim() {
  if (running == nullptr || running->empty()) return false;
  running->back().claimed = true;
  return IsInternalCall();
}

void moli_step_trace_leave(const char* callback, size_t length,
                           const v8::FunctionCallbackInfo<v8::Value>* info,
                           const v8::Value* exception) {
  bool internal = IsInternalCall();
  Call call = std::move(running->back());
  running->pop_back();
  v8::Isolate* isolate = v8::Isolate::TryGetCurrent();
  // Calls without a source are made by the engine, not by the page.
  if (call.source.empty() || isolate == nullptr || output_prefix == nullptr ||
      paused > 0) {
    return;
  }
  v8::HandleScope scope(isolate);
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (context.IsEmpty()) return;
  v8::TryCatch try_catch(isolate);
  Quiet quiet;
  if (call.claimed) {
    if (exception == nullptr) {
      ReportFilled(isolate, StateOf(isolate), context, *info);
    }
    return;
  }

  // The slot before the receiver holds the function template being called.
  v8::Local<v8::Object> receiver = info->This();
  auto slot = *reinterpret_cast<v8::internal::Address**>(&receiver);
  auto target = *reinterpret_cast<v8::Local<v8::Data>*>(&--slot);
  std::string name;
  v8::Local<v8::Function> function;
  if (target->IsFunctionTemplate()) {
    (void)target.As<v8::FunctionTemplate>()->GetFunction(context).ToLocal(
        &function);
  } else if (target->IsValue() && target.As<v8::Value>()->IsFunction()) {
    function = target.As<v8::Value>().As<v8::Function>();
  }
  if (!function.IsEmpty()) name = ToUtf8(isolate, function->GetName());
  NativeCall record;
  record.callback.assign(callback, length);
  record.access = "call";
  if (name.empty()) {
    name = '(' + record.callback + ')';
  } else if (name.compare(0, 4, "get ") == 0 ||
             name.compare(0, 4, "set ") == 0) {
    record.access = name.substr(0, 3);
    name = name.substr(4);
  }
  if (info->IsConstructCall() ||
      record.callback.find("constructor") != std::string::npos) {
    record.access = "construct";
    record.operation = name + ".constructor";
    record.receiver = "<called without new>";
  } else {
    record.operation =
        ToUtf8(isolate, receiver->GetConstructorName()) + '.' + name;
  }
  State* state = StateOf(isolate);
  int realm = RealmNumber(isolate, state, context, nullptr);
  // Objects cannot be numbered while an exception is on its way.
  bool pending = isolate->HasPendingException();
  auto describe = [&](v8::Local<v8::Value> value, size_t limit) {
    if (pending && value->IsObject()) return std::string("<object>");
    v8::Isolate::DisallowJavascriptExecutionScope no_script(
        isolate,
        v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE);
    return DescribeFully(isolate, state, context, value, realm, limit);
  };
  if (record.receiver.empty() || info->IsConstructCall()) {
    record.receiver = describe(receiver, 0);
  }
  for (int i = 0; i < info->Length(); i++) {
    record.args.push_back(describe((*info)[i], kMaxHashedBytes));
  }
  record.failed = exception != nullptr;
  if (record.failed) {
    record.value = ToUtf8(
        isolate, v8::Exception::CreateMessage(
                     isolate, support::ptr_to_local(exception))
                     ->Get());
    if (record.value.compare(0, 9, "Uncaught ") == 0) record.value.erase(0, 9);
  } else {
    v8::Local<v8::Value> result = info->GetReturnValue().Get();
    if (info->IsConstructCall() && !result->IsObject()) result = receiver;
    record.value = describe(result, kMaxResultSize);
  }
  record.internal = internal;
  record.source = std::move(call.source);
  WriteNative(state, realm, record);
  if (!record.failed) ReportFilled(isolate, state, context, *info);
}

// Appends a property access that an interceptor or a native data property
// handled. `name` is null for indexed properties.
void moli_step_trace_property(const char* access, const v8::Object* holder,
                              const v8::Name* name, uint32_t index,
                              const v8::Value* value) {
  v8::Isolate* isolate = v8::Isolate::TryGetCurrent();
  if (isolate == nullptr || output_prefix == nullptr || paused > 0 ||
      running == nullptr) {
    return;
  }
  v8::HandleScope scope(isolate);
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (context.IsEmpty() || isolate->HasPendingException()) return;
  v8::TryCatch try_catch(isolate);
  v8::Isolate::DisallowJavascriptExecutionScope no_script(
      isolate, v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE);
  Quiet quiet;
  NativeCall record;
  record.source = CallSite(isolate);
  record.internal = running != nullptr && !running->empty() &&
                    !record.source.empty() &&
                    running->back().source == record.source;
  State* state = StateOf(isolate);
  int realm = RealmNumber(isolate, state, context, nullptr);
  bool is_set = *access == 's';
  v8::Local<v8::Object> object = support::ptr_to_local(holder);
  std::string content =
      DescribeFully(isolate, state, context, support::ptr_to_local(value),
                    realm, is_set ? kMaxHashedBytes : kMaxResultSize);
  record.access = access;
  record.operation = ToUtf8(isolate, object->GetConstructorName()) + "[]";
  record.callback = "property";
  record.receiver = Describe(isolate, state, context, object);
  record.args.push_back(name == nullptr
                            ? std::to_string(index)
                            : Describe(isolate, state, context,
                                       support::ptr_to_local(name)));
  if (is_set) record.args.push_back(content);
  record.value = is_set ? "undefined" : content;
  WriteNative(state, realm, record);
}

// Appends a native call reported by the Rust bindings. `fields` holds already
// encoded JSON members.
void moli_step_trace_native(const char* fields, size_t length) {
  v8::Isolate* isolate = v8::Isolate::TryGetCurrent();
  if (isolate == nullptr || output_prefix == nullptr || paused > 0) return;
  v8::HandleScope scope(isolate);
  v8::Local<v8::Context> context = isolate->GetCurrentContext();
  if (context.IsEmpty()) return;
  v8::TryCatch try_catch(isolate);
  State* state = StateOf(isolate);
  std::string line;
  BeginLine(state, "native", RealmNumber(isolate, state, context, nullptr),
            &line);
  line += ',';
  line.append(fields, length);
  line += "}\n";
  Write(state, line);
  if (state->stack.empty() && state->file != nullptr) std::fflush(state->file);
}

// Describes `value` like the step log does. The caller releases the result with
// moli_step_trace_free. The text is escaped for
// JSON. What it abbreviates is written separately, long contents only when
// `full` is set.
char* moli_step_trace_describe(const v8::Value* value, bool full) {
  v8::Isolate* isolate = v8::Isolate::TryGetCurrent();
  std::string text = "<internal>";
  if (isolate != nullptr && output_prefix != nullptr) {
    v8::HandleScope scope(isolate);
    v8::TryCatch try_catch(isolate);
    v8::Isolate::DisallowJavascriptExecutionScope no_script(
        isolate,
        v8::Isolate::DisallowJavascriptExecutionScope::THROW_ON_FAILURE);
    v8::Local<v8::Context> context = isolate->GetCurrentContext();
    if (!context.IsEmpty()) {
      State* state = StateOf(isolate);
      v8::Local<v8::Value> local = support::ptr_to_local(value);
      Quiet quiet;
      text = DescribeFully(isolate, state, context, local,
                           RealmNumber(isolate, state, context, nullptr),
                           full ? kMaxHashedBytes : kMaxResultSize);
    }
  }
  std::string escaped;
  AppendEscaped(text, &escaped);
  char* copy = static_cast<char*>(std::malloc(escaped.size() + 1));
  if (copy != nullptr) std::copy_n(escaped.c_str(), escaped.size() + 1, copy);
  return copy;
}

void moli_step_trace_free(char* text) { std::free(text); }

}  // extern "C"
