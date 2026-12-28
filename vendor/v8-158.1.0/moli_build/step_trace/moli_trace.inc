// ---- Moli step trace: appended to src/runtime/runtime-trace.cc ----

extern uint8_t moli_trace_steps;

namespace {

MoliTraceCallback moli_trace_callback = nullptr;
MoliTraceFilter moli_trace_filter = nullptr;

struct MoliStepInfo {
  interpreter::Bytecode bytecode = interpreter::Bytecode::kIllegal;
  int line = 0;
  int column = 0;
  int prefix = 0;  // Size of the scaling prefix in front of the bytecode.
  bool plain_move = false;
  bool has_detail = false;
  std::string detail;
};

struct MoliFunctionInfo {
  std::string name;
  std::string script;
  int script_id = 0;
  int line = 0;
  int column = 0;
  int bytecode_length = 0;
  bool steps_known = false;
  bool steps_enabled = false;
  std::unordered_map<int, MoliStepInfo> steps;
};

using MoliFunctionKey = std::tuple<Isolate*, int, int>;
using MoliFunctionTable =
    std::map<MoliFunctionKey, std::unique_ptr<MoliFunctionInfo>>;

// Isolates never migrate between threads while a script runs, so one table per
// thread needs no locking. It is leaked on purpose: this is a debugging build.
MoliFunctionTable* MoliFunctions() {
  static thread_local MoliFunctionTable* table = nullptr;
  if (table == nullptr) table = new MoliFunctionTable();
  return table;
}

std::string MoliToString(Tagged<Object> value) {
  if (!IsString(value)) return std::string();
  return std::string(Cast<String>(value)->ToCString().get());
}

bool MoliPositionInfo(DirectHandle<Script> script, int position, int* line,
                      int* column) {
  Script::PositionInfo info;
  if (position < 0 || !Script::GetPositionInfo(script, position, &info)) {
    return false;
  }
  *line = info.line + 1;
  *column = info.column + 1;
  return true;
}

MoliFunctionInfo* MoliGetFunction(Isolate* isolate,
                                  DirectHandle<SharedFunctionInfo> shared) {
  Tagged<Object> maybe_script = shared->script(kAcquireLoad);
  if (!IsScript(maybe_script)) return nullptr;
  DirectHandle<Script> script(Cast<Script>(maybe_script), isolate);
  std::unique_ptr<MoliFunctionInfo>& slot = (*MoliFunctions())[MoliFunctionKey(
      isolate, script->id(), shared->StartPosition())];
  if (!slot) {
    slot = std::make_unique<MoliFunctionInfo>();
    slot->name = shared->DebugNameCStr().get();
    slot->script = MoliToString(script->GetNameOrSourceURL());
    slot->script_id = script->id();
    MoliPositionInfo(script, shared->StartPosition(), &slot->line,
                     &slot->column);
  }
  return slot.get();
}

bool MoliIsPlainMove(interpreter::Bytecode bytecode) {
  using interpreter::Bytecode;
  if (interpreter::Bytecodes::IsAnyStar(bytecode)) return true;
  switch (bytecode) {
    case Bytecode::kLdaZero:
    case Bytecode::kLdaSmi:
    case Bytecode::kLdaUndefined:
    case Bytecode::kLdaNull:
    case Bytecode::kLdaTheHole:
    case Bytecode::kLdaTrue:
    case Bytecode::kLdaFalse:
    case Bytecode::kLdaConstant:
    case Bytecode::kLdar:
    case Bytecode::kMov:
    case Bytecode::kPushContext:
    case Bytecode::kPopContext:
    case Bytecode::kJump:
    case Bytecode::kJumpConstant:
    case Bytecode::kJumpLoop:
      return true;
    default:
      return false;
  }
}

void MoliFillSteps(Isolate* isolate, MoliFunctionInfo* function,
                   DirectHandle<SharedFunctionInfo> shared,
                   Handle<BytecodeArray> bytecode_array) {
  using interpreter::Bytecode;
  using interpreter::Bytecodes;
  using interpreter::OperandType;
  function->steps_known = true;
  function->bytecode_length = static_cast<int>(bytecode_array->length());
  function->steps.clear();
  function->steps_enabled =
      moli_trace_filter == nullptr ||
      moli_trace_filter(function->script.c_str(), function->name.c_str(),
                        function->line, function->column) != 0;
  if (!function->steps_enabled) return;

  DirectHandle<Script> script(Cast<Script>(shared->script(kAcquireLoad)),
                              isolate);
  std::vector<std::pair<int, int>> positions;
  if (bytecode_array->HasSourcePositionTable()) {
    Handle<TrustedByteArray> table(bytecode_array->SourcePositionTable(),
                                   isolate);
    for (SourcePositionTableIterator it(table); !it.done(); it.Advance()) {
      positions.emplace_back(it.code_offset(),
                             it.source_position().ScriptOffset());
    }
  }

  size_t next_position = 0;
  int line = function->line;
  int column = function->column;
  for (interpreter::BytecodeArrayIterator it(bytecode_array); !it.done();
       it.Advance()) {
    while (next_position < positions.size() &&
           positions[next_position].first <= it.current_offset()) {
      MoliPositionInfo(script, positions[next_position].second, &line, &column);
      next_position++;
    }
    MoliStepInfo step;
    step.bytecode = it.current_bytecode();
    step.line = line;
    step.column = column;
    step.plain_move = MoliIsPlainMove(step.bytecode);
    int operand_count = Bytecodes::NumberOfOperands(step.bytecode);
    for (int i = 0; i < operand_count && !step.has_detail; i++) {
      OperandType type = Bytecodes::GetOperandType(step.bytecode, i);
      if (type == OperandType::kConstantPoolIndex && !step.plain_move) {
        Handle<Object> constant = it.GetConstantForOperand(i, isolate);
        if (IsString(*constant)) {
          step.detail = MoliToString(*constant);
          step.has_detail = true;
        }
      } else if (type == OperandType::kRuntimeId) {
        const Runtime::Function* runtime =
            Runtime::FunctionForId(it.GetRuntimeIdOperand(i));
        step.detail = runtime->name;
        step.has_detail = true;
        if (runtime->function_id == Runtime::kTraceEnter ||
            runtime->function_id == Runtime::kTraceExit) {
          step.plain_move = true;
        }
      }
    }
    if (step.bytecode == Bytecode::kTestTypeOf) {
      step.detail = interpreter::TestTypeOfFlags::ToString(
          interpreter::TestTypeOfFlags::Decode(
              static_cast<uint8_t>(it.GetFlag8Operand(0))));
      step.has_detail = true;
    }
    // Handlers of widened bytecodes see the offset behind the scaling prefix.
    step.prefix =
        it.current_operand_scale() == interpreter::OperandScale::kSingle ? 0
                                                                        : 1;
    function->steps.emplace(it.current_offset() + step.prefix,
                            std::move(step));
  }
}

v8::Local<v8::Value> MoliToLocal(Isolate* isolate, Tagged<Object> value) {
  if (!IsSmi(value) &&
      (IsAnyHole(value) || !(IsPrimitive(value) || IsJSReceiver(value)))) {
    return v8::Local<v8::Value>();
  }
  return Utils::ToLocal(handle(value, isolate));
}

MoliTraceEvent MoliNewEvent(MoliTraceKind kind,
                            const MoliFunctionInfo* function,
                            Address frame) {
  MoliTraceEvent event = {};
  event.kind = kind;
  event.script_id = function->script_id;
  event.line = function->line;
  event.column = function->column;
  event.frame = frame;
  event.function_name = function->name.c_str();
  event.script_name = function->script.c_str();
  return event;
}

void MoliTraceStep(Isolate* isolate, Handle<BytecodeArray> bytecode_array,
                   int offset, Handle<Object> accumulator) {
  JavaScriptStackFrameIterator frames(isolate);
  if (frames.done() || !frames.frame()->is_unoptimized()) return;
  UnoptimizedJSFrame* frame =
      reinterpret_cast<UnoptimizedJSFrame*>(frames.frame());
  DirectHandle<SharedFunctionInfo> shared(frame->function()->shared(), isolate);
  MoliFunctionInfo* function = MoliGetFunction(isolate, shared);
  if (function == nullptr) return;
  // An address can be reused by a later isolate; the length exposes most of
  // those stale entries.
  if (!function->steps_known ||
      function->bytecode_length != static_cast<int>(bytecode_array->length())) {
    MoliFillSteps(isolate, function, shared, bytecode_array);
  }
  if (!function->steps_enabled) return;
  auto found = function->steps.find(offset);
  if (found == function->steps.end()) return;
  const MoliStepInfo& step = found->second;

  std::vector<v8::Local<v8::Value>> values;
  if (!step.plain_move) {
    // Register operands have to be decoded again because their values belong
    // to this activation.
    interpreter::BytecodeArrayIterator it(bytecode_array,
                                          offset - step.prefix);
    int operand_count =
        interpreter::Bytecodes::NumberOfOperands(it.current_bytecode());
    if (it.current_bytecode() == step.bytecode) {
      for (int i = 0; i < operand_count; i++) {
        interpreter::OperandType type =
            interpreter::Bytecodes::GetOperandType(it.current_bytecode(), i);
        if (!interpreter::Bytecodes::IsRegisterInputOperandType(type)) continue;
        int first = it.GetRegisterOperand(i).index();
        int range = static_cast<int>(it.GetRegisterOperandRange(i));
        for (int r = first; r < first + range; r++) {
          values.push_back(
              MoliToLocal(isolate, frame->ReadInterpreterRegister(r)));
        }
      }
    }
  }

  MoliTraceEvent event = MoliNewEvent(kMoliTraceStep, function, frame->fp());
  event.line = step.line;
  event.column = step.column;
  event.op = interpreter::Bytecodes::ToString(step.bytecode);
  event.detail = step.has_detail ? step.detail.c_str() : nullptr;
  event.values = values.data();
  event.value_count = static_cast<int32_t>(values.size());
  event.is_plain_move = step.plain_move;
  event.reads_accumulator =
      interpreter::Bytecodes::ReadsAccumulator(step.bytecode);
  event.writes_accumulator =
      interpreter::Bytecodes::WritesAccumulator(step.bytecode);
  event.accumulator = MoliToLocal(isolate, *accumulator);
  moli_trace_callback(reinterpret_cast<v8::Isolate*>(isolate), &event);
}

}  // namespace

bool MoliTraceEnterExit(Isolate* isolate, bool enter,
                        Tagged<Object> raw_result);

bool MoliTraceEnterExit(Isolate* isolate, bool enter,
                        Tagged<Object> raw_result) {
  if (moli_trace_callback == nullptr) return false;
  HandleScope scope(isolate);
  Handle<Object> result(raw_result, isolate);
  JavaScriptStackFrameIterator frames(isolate);
  if (frames.done()) return true;
  JavaScriptFrame* frame = frames.frame();
  DirectHandle<SharedFunctionInfo> shared(frame->function()->shared(), isolate);
  MoliFunctionInfo* function = MoliGetFunction(isolate, shared);
  if (function == nullptr) return true;
  MoliTraceEvent event = MoliNewEvent(
      enter ? kMoliTraceEnter : kMoliTraceExit, function, frame->fp());
  std::vector<v8::Local<v8::Value>> values;
  if (enter) {
    values.push_back(MoliToLocal(isolate, frame->receiver()));
    int count = static_cast<int>(frame->ComputeParametersCount());
    for (int i = 0; i < count; i++) {
      values.push_back(MoliToLocal(isolate, frame->GetParameter(i)));
    }
    event.is_construct = frame->IsConstructor();
  } else {
    event.accumulator = MoliToLocal(isolate, *result);
  }
  event.values = values.data();
  event.value_count = static_cast<int32_t>(values.size());
  moli_trace_callback(reinterpret_cast<v8::Isolate*>(isolate), &event);
  return true;
}
