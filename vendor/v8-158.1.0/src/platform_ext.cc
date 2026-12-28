// Copyright 2026 the Moli authors. MIT license.
// Date is routed per entered isolate; all allocation, GC and task clocks stay real.
#include "v8.h"
#include <cmath>
#include <memory>
#ifdef _WIN32
#include <windows.h>
#else
#include <mutex>
#endif
#include <unordered_map>
extern "C" v8::Platform* v8__Platform__NewCustomPlatform(int, bool, bool, bool, void*);
namespace {
#ifdef _WIN32
// SRWLOCK avoids std::mutex's newer MSVC-header constructor requiring a newer host redistributable.
SRWLOCK wrappers_mutex=SRWLOCK_INIT;
class WrapperGuard {
 public:
  explicit WrapperGuard(SRWLOCK& lock):lock_(lock) { AcquireSRWLockExclusive(&lock_); }
  ~WrapperGuard() { ReleaseSRWLockExclusive(&lock_); }
 private:
  SRWLOCK& lock_;
};
#else
// Leaked on purpose: process exit runs static destructors while renderer threads may still drop isolates.
std::mutex& wrappers_mutex=*new std::mutex;
using WrapperGuard=std::lock_guard<std::mutex>;
#endif
// Leaked on purpose for the same exit race; a destroyed table made late isolate teardown fault in find().
std::unordered_map<v8::Platform*, v8::Platform*>& wrappers=*new std::unordered_map<v8::Platform*, v8::Platform*>;
class ClockPlatform final : public v8::Platform {
 public:
  ClockPlatform(std::unique_ptr<v8::Platform> inner, double (*clock)(void*)) : inner_(std::move(inner)), clock_(clock) {
    WrapperGuard lock(wrappers_mutex); wrappers.emplace(this, inner_.get());
  }
  ~ClockPlatform() override { WrapperGuard lock(wrappers_mutex); wrappers.erase(this); }
  v8::PageAllocator* GetPageAllocator() override { return inner_->GetPageAllocator(); }
  v8::ThreadIsolatedAllocator* GetThreadIsolatedAllocator() override { return inner_->GetThreadIsolatedAllocator(); }
  size_t GetZeroSegmentSize() override { return inner_->GetZeroSegmentSize(); }
  void OnCriticalMemoryPressure() override { inner_->OnCriticalMemoryPressure(); }
  int NumberOfWorkerThreads() override { return inner_->NumberOfWorkerThreads(); }
  std::shared_ptr<v8::TaskRunner> GetForegroundTaskRunner(v8::Isolate* isolate, v8::TaskPriority priority) override { return inner_->GetForegroundTaskRunner(isolate, priority); }
  bool IdleTasksEnabled(v8::Isolate* isolate) override { return inner_->IdleTasksEnabled(isolate); }
  std::unique_ptr<v8::ScopedBoostablePriority> CreateBoostablePriorityScope() override { return inner_->CreateBoostablePriorityScope(); }
  std::unique_ptr<v8::ScopedBlockingCall> CreateBlockingScope(v8::BlockingType type) override { return inner_->CreateBlockingScope(type); }
  double MonotonicallyIncreasingTime() override { return inner_->MonotonicallyIncreasingTime(); }
  // The callback already clamps to 5us like gin::TimeClamper. Temporal uses a per-context callback instead.
  double CurrentClockTimeMillis() override { return std::floor(CurrentClockTimeMillisecondsHighResolution()); }
  int64_t CurrentClockTimeMilliseconds() override { return static_cast<int64_t>(CurrentClockTimeMillis()); }
  double CurrentClockTimeMillisecondsHighResolution() override { double value=clock_(v8::Isolate::GetCurrent()); return std::isfinite(value) ? value : inner_->CurrentClockTimeMillisecondsHighResolution(); }
  StackTracePrinter GetStackTracePrinter() override { return inner_->GetStackTracePrinter(); }
  v8::TracingController* GetTracingController() override { return inner_->GetTracingController(); }
  void DumpWithoutCrashing() override { inner_->DumpWithoutCrashing(); }
  v8::HighAllocationThroughputObserver* GetHighAllocationThroughputObserver() override { return inner_->GetHighAllocationThroughputObserver(); }
 protected:
  std::unique_ptr<v8::JobHandle> CreateJobImpl(v8::TaskPriority priority, std::unique_ptr<v8::JobTask> task, const v8::SourceLocation& location) override { return inner_->CreateJob(priority,std::move(task),location); }
  void PostTaskOnWorkerThreadImpl(v8::TaskPriority priority, std::unique_ptr<v8::Task> task, const v8::SourceLocation& location) override { inner_->PostTaskOnWorkerThread(priority,std::move(task),location); }
  void PostDelayedTaskOnWorkerThreadImpl(v8::TaskPriority priority, std::unique_ptr<v8::Task> task, double delay, const v8::SourceLocation& location) override { inner_->PostDelayedTaskOnWorkerThread(priority,std::move(task),delay,location); }
 private:
  std::unique_ptr<v8::Platform> inner_;
  double (*clock_)(void*);
};
}
extern "C" v8::Platform* v8__Platform__NewClockPlatform(int threads, bool idle, bool unprotected, void* context, double (*clock)(void*)) { return new ClockPlatform(std::unique_ptr<v8::Platform>(v8__Platform__NewCustomPlatform(threads,idle,unprotected,false,context)),clock); }
// Public libplatform helpers cast to DefaultPlatform internally: unwrap at every Rust bridge call.
extern "C" v8::Platform* v8__Platform__UnwrapClockPlatform(v8::Platform* platform) { WrapperGuard lock(wrappers_mutex); auto entry=wrappers.find(platform); return entry==wrappers.end() ? platform : entry->second; }
extern "C" void* v8__Platform__CurrentIsolate() { return v8::Isolate::GetCurrent(); }
