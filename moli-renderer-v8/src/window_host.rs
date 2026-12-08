//! 按职责拆分的Window原生入口；include保持原有模块作用域与回调可见性。
include!("window_host/imports.rs");
include!("window_host/event_callbacks.rs");
include!("window_host/timers.rs");
include!("window_host/geometry.rs");
include!("window_host/messages.rs");
include!("window_host/helpers.rs");
