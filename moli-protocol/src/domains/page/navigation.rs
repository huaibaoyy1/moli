// 保留原有词法命名空间和 pub(super) 合同，按导航职责拆分实现而不扩张内部可见性。
include!("navigation/types.rs");
include!("navigation/dispatch.rs");
include!("navigation/loading.rs");
include!("navigation/completion.rs");
