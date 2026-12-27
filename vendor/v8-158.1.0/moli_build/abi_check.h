// Compile every bridge against V8's libc++ ABI, including register returns for smart pointers.
#include <memory>
#if !defined(__clang__) || __clang_major__ < 21
#error "Moli Linux V8 bridges require Clang 21 or newer"
#endif
#if _LIBCPP_ABI_VERSION != 2 || !defined(_LIBCPP_ABI_ENABLE_SHARED_PTR_TRIVIAL_ABI) || !defined(_LIBCPP_ABI_ENABLE_UNIQUE_PTR_TRIVIAL_ABI)
#error "Moli bridges must match the prebuilt V8 libc++ ABI2 trivial smart-pointer calling convention"
#endif
static_assert(std::is_same_v<std::shared_ptr<void>, std::__Cr::shared_ptr<void>>);
