//! 按输入职责拆分；include保留既有词法作用域、私有方法及cfg边界。
include!("input_dispatch/helpers.rs");
include!("input_dispatch/mouse.rs");
include!("input_dispatch/touch.rs");
include!("input_dispatch/keyboard.rs");
