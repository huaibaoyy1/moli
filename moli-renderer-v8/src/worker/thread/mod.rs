//! Worker thread — owns a V8 isolate and Tokio `LocalRuntime`, runs the
//! worker event loop, and handles message dispatch.

include!("imports.rs");
include!("state.rs");
include!("module_loading.rs");
include!("control.rs");
include!("spawn.rs");

#[cfg(all(test, feature = "renderer-heavy-tests"))]
mod tests;
