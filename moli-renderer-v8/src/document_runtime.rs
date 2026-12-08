include!("document_runtime/imports.rs");
include!("document_runtime/state.rs");
include!("document_runtime/access.rs");
#[cfg(test)]
#[path = "document_runtime/tests.rs"]
mod tests;
