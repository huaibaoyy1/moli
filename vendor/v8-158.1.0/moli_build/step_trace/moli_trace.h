// Copyright 2026 The Moli Authors.
//
// Contract between the patched V8 (see apply.py) and the embedder's trace
// writer. Only archives built by build-v8-trace.yml define these symbols.
#ifndef MOLI_STEP_TRACE_H_
#define MOLI_STEP_TRACE_H_

#include <stdint.h>

#include "v8-isolate.h"
#include "v8-local-handle.h"
#include "v8-value.h"

extern "C" {

enum MoliTraceKind : int32_t {
  kMoliTraceEnter = 1,  // values: receiver, arguments...
  kMoliTraceExit = 2,   // accumulator: return value
  kMoliTraceStep = 3,   // values: register inputs; accumulator: value left by
                        // the previously executed bytecode of the same frame
};

// Borrowed for the duration of one callback. A null Local marks a value that
// JavaScript cannot observe, such as the hole.
struct MoliTraceEvent {
  int32_t kind;
  int32_t script_id;
  int32_t line;    // One-based, 0 when unknown.
  int32_t column;  // One-based, 0 when unknown.
  uintptr_t frame;  // Callee frames have lower addresses than their callers.
  const char* function_name;
  const char* script_name;  // Empty for eval and host snippets.
  const char* op;           // Bytecode name, or null for enter/exit.
  const char* detail;       // Property, global or runtime name, may be null.
  const v8::Local<v8::Value>* values;
  int32_t value_count;
  int32_t is_construct;
  int32_t is_plain_move;  // The bytecode only copies a value around.
  int32_t reads_accumulator;   // `accumulator` is an input of `op`.
  int32_t writes_accumulator;  // The next step event carries the result.
  v8::Local<v8::Value> accumulator;
};

typedef void (*MoliTraceCallback)(v8::Isolate*, const MoliTraceEvent*);
// Returns nonzero when the steps of this function should be reported. Asked
// once per function.
typedef int (*MoliTraceFilter)(const char* script_name,
                               const char* function_name, int32_t line,
                               int32_t column);

// Must be called before any isolate exists. `steps` enables bytecode events;
// enter/exit events additionally need the --trace V8 flag.
void moli_v8_set_trace(MoliTraceCallback callback, MoliTraceFilter filter,
                       int steps);
}

#endif  // MOLI_STEP_TRACE_H_
