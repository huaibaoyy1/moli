#include <node_api.h>
#include <windows.h>
#include <psapi.h>
#include <cstdint>

struct HeapRecord {
  HANDLE handle = nullptr;
  uint64_t busy = 0, free = 0, overhead = 0, committed = 0, uncommitted = 0, ranges = 0, entries = 0;
  DWORD error = 0;
  bool locked = false, complete = false;
};

struct VirtualRecord { uint64_t private_bytes = 0, image_bytes = 0, mapped_bytes = 0, other_bytes = 0, regions = 0; DWORD error = 0; bool complete = false; };

// Enumerate metadata only, outside all heap locks; committed private ranges also include allocators invisible to HeapWalk.
static VirtualRecord ReadVirtualMemory() {
  VirtualRecord result;
  SYSTEM_INFO system{};
  GetNativeSystemInfo(&system);
  uintptr_t address = reinterpret_cast<uintptr_t>(system.lpMinimumApplicationAddress);
  uintptr_t maximum = reinterpret_cast<uintptr_t>(system.lpMaximumApplicationAddress);
  while (address <= maximum) {
    MEMORY_BASIC_INFORMATION region{};
    if (!VirtualQuery(reinterpret_cast<const void*>(address), &region, sizeof(region))) { result.error = GetLastError(); return result; }
    ++result.regions;
    if (region.State == MEM_COMMIT) {
      if (region.Type == MEM_PRIVATE) result.private_bytes += region.RegionSize;
      else if (region.Type == MEM_IMAGE) result.image_bytes += region.RegionSize;
      else if (region.Type == MEM_MAPPED) result.mapped_bytes += region.RegionSize;
      else result.other_bytes += region.RegionSize;
    }
    uintptr_t next = reinterpret_cast<uintptr_t>(region.BaseAddress) + region.RegionSize;
    if (next <= address) { result.error = ERROR_ARITHMETIC_OVERFLOW; return result; }
    address = next;
  }
  result.complete = true;
  return result;
}

// Read one Windows heap while locked; no allocation, formatting, or Node API call may occur inside this region.
static void ReadHeap(HeapRecord& record) {
  SetLastError(ERROR_SUCCESS);
  if (!HeapLock(record.handle)) { record.error = GetLastError(); return; }
  record.locked = true;
  PROCESS_HEAP_ENTRY entry{};
  while (HeapWalk(record.handle, &entry)) {
    ++record.entries;
    if (entry.wFlags & PROCESS_HEAP_ENTRY_BUSY) { record.busy += entry.cbData; record.overhead += entry.cbOverhead; }
    else if (entry.wFlags & PROCESS_HEAP_REGION) { record.committed += entry.Region.dwCommittedSize; record.uncommitted += entry.Region.dwUnCommittedSize; }
    else if (entry.wFlags & PROCESS_HEAP_UNCOMMITTED_RANGE) record.ranges += entry.cbData;
    else record.free += entry.cbData;
  }
  record.error = GetLastError();
  record.complete = record.error == ERROR_NO_MORE_ITEMS;
  HeapUnlock(record.handle);
}

// Set a numeric diagnostic property outside all heap locks; values are byte counts, not allocator ownership proofs.
static void Number(napi_env env, napi_value object, const char* key, uint64_t number) {
  napi_value value;
  napi_create_double(env, static_cast<double>(number), &value);
  napi_set_named_property(env, object, key, value);
}

static void Boolean(napi_env env, napi_value object, const char* key, bool boolean) {
  napi_value value;
  napi_get_boolean(env, boolean, &value);
  napi_set_named_property(env, object, key, value);
}

// Snapshot process counters and up to 128 Windows heaps; unsupported walks retain their error and partial counts.
static napi_value Snapshot(napi_env env, napi_callback_info) {
  constexpr DWORD capacity = 128;
  HANDLE handles[capacity]{};
  HeapRecord heaps[capacity]{};
  SetLastError(ERROR_SUCCESS);
  DWORD available = GetProcessHeaps(capacity, handles);
  DWORD enumeration_error = available ? ERROR_SUCCESS : GetLastError();
  DWORD count = available < capacity ? available : capacity;
  for (DWORD i = 0; i < count; ++i) { heaps[i].handle = handles[i]; ReadHeap(heaps[i]); }
  VirtualRecord virtual_memory = ReadVirtualMemory();
  PROCESS_MEMORY_COUNTERS_EX memory{};
  memory.cb = sizeof(memory);
  SetLastError(ERROR_SUCCESS);
  bool memory_ok = GetProcessMemoryInfo(GetCurrentProcess(), reinterpret_cast<PROCESS_MEMORY_COUNTERS*>(&memory), sizeof(memory)) != FALSE;
  DWORD memory_error = memory_ok ? ERROR_SUCCESS : GetLastError();
  napi_value result, array;
  napi_create_object(env, &result);
  napi_create_array_with_length(env, count, &array);
  Number(env, result, "processId", GetCurrentProcessId());
  Number(env, result, "workingSetBytes", memory.WorkingSetSize);
  Number(env, result, "privateBytes", memory.PrivateUsage);
  Boolean(env, result, "memoryCountersAvailable", memory_ok);
  Number(env, result, "memoryCountersError", memory_error);
  Number(env, result, "virtualCommittedPrivateBytes", virtual_memory.private_bytes);
  Number(env, result, "virtualCommittedImageBytes", virtual_memory.image_bytes);
  Number(env, result, "virtualCommittedMappedBytes", virtual_memory.mapped_bytes);
  Number(env, result, "virtualCommittedOtherBytes", virtual_memory.other_bytes);
  Number(env, result, "virtualRegions", virtual_memory.regions);
  Number(env, result, "virtualQueryError", virtual_memory.error);
  Boolean(env, result, "virtualQueryComplete", virtual_memory.complete);
  Number(env, result, "availableHeaps", available);
  Number(env, result, "enumeratedHeaps", count);
  Boolean(env, result, "truncated", available > capacity);
  Number(env, result, "enumerationError", enumeration_error);
  uint64_t busy = 0, free = 0, committed = 0, uncommitted = 0;
  bool complete = enumeration_error == ERROR_SUCCESS && available <= capacity;
  for (DWORD i = 0; i < count; ++i) {
    const auto& heap = heaps[i];
    napi_value item, address;
    napi_create_object(env, &item);
    napi_create_bigint_uint64(env, reinterpret_cast<uintptr_t>(heap.handle), &address);
    napi_value text;
    napi_coerce_to_string(env, address, &text);
    napi_set_named_property(env, item, "handle", text);
    Number(env, item, "busyBytes", heap.busy);
    Number(env, item, "freeBlockBytes", heap.free);
    Number(env, item, "busyOverheadBytes", heap.overhead);
    Number(env, item, "committedRegionBytes", heap.committed);
    Number(env, item, "uncommittedRegionBytes", heap.uncommitted);
    Number(env, item, "uncommittedRangeBytes", heap.ranges);
    Number(env, item, "entries", heap.entries);
    Number(env, item, "lastError", heap.error);
    Boolean(env, item, "locked", heap.locked);
    Boolean(env, item, "complete", heap.complete);
    napi_set_element(env, array, i, item);
    busy += heap.busy; free += heap.free; committed += heap.committed; uncommitted += heap.uncommitted;
    complete = complete && heap.complete;
  }
  napi_set_named_property(env, result, "heaps", array);
  Number(env, result, "busyBytes", busy);
  Number(env, result, "freeBlockBytes", free);
  Number(env, result, "committedRegionBytes", committed);
  Number(env, result, "uncommittedRegionBytes", uncommitted);
  Boolean(env, result, "heapWalkComplete", complete);
  return result;
}

// Explicit diagnostic experiment only: ask Windows to decommit reusable LFH caches without trimming the working set.
static napi_value OptimizeFreeHeap(napi_env env, napi_callback_info) {
  HEAP_OPTIMIZE_RESOURCES_INFORMATION information{HEAP_OPTIMIZE_RESOURCES_CURRENT_VERSION, 0};
  LARGE_INTEGER start{}, end{}, frequency{};
  QueryPerformanceFrequency(&frequency);
  QueryPerformanceCounter(&start);
  SetLastError(ERROR_SUCCESS);
  bool success = HeapSetInformation(nullptr, HeapOptimizeResources, &information, sizeof(information)) != FALSE;
  DWORD error = success ? ERROR_SUCCESS : GetLastError();
  QueryPerformanceCounter(&end);
  napi_value result, elapsed;
  napi_create_object(env, &result);
  Boolean(env, result, "success", success);
  Number(env, result, "lastError", error);
  napi_create_double(env, frequency.QuadPart ? static_cast<double>(end.QuadPart - start.QuadPart) * 1000.0 / frequency.QuadPart : 0, &elapsed);
  napi_set_named_property(env, result, "elapsedMs", elapsed);
  return result;
}

static napi_value Init(napi_env env, napi_value exports) {
  napi_property_descriptor properties[] = {
    {"snapshot", nullptr, Snapshot, nullptr, nullptr, nullptr, napi_default, nullptr},
    {"optimizeFreeHeap", nullptr, OptimizeFreeHeap, nullptr, nullptr, nullptr, napi_default, nullptr}
  };
  napi_define_properties(env, exports, 2, properties);
  return exports;
}
NAPI_MODULE(NODE_GYP_MODULE_NAME, Init)
