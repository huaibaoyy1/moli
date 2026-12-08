//! Shared page and protocol value types for Moli.
//!
//! This crate holds renderer-neutral data structures such as navigation
//! responses, script execution reports, subresource records, and frame
//! snapshots that are shared by the facade, renderer, and CDP crates.
mod file_checksum;
pub use file_checksum::{FileChecksumEventKind, FileChecksumFound, FileChecksumUnsupported, NativeFileChecksumSink, NativeFileChecksumObserver, FileChecksumFoundNotice};

include!("types/imports.rs");
include!("types/dom.rs");
include!("types/navigation.rs");
include!("types/scripts.rs");
include!("types/network.rs");
include!("types/resources.rs");
include!("types/runtime.rs");
include!("types/execution.rs");
include!("types/tests.rs");
