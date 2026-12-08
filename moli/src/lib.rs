//! Application support crate for the Moli CLI binary.
//!
//! This crate groups CLI parsing, application configuration, telemetry setup,
//! and command wiring for the `moli` executable.

pub mod app;
pub mod cli;
pub mod config;
pub mod cookie_cache;
mod eval_output;
pub mod fetch_dump;
mod network_trace;
mod robots;
pub mod telemetry;

/// Compatibility namespace for callers that used the embedded server through
/// the `moli` support crate before it became an independent crate.
#[cfg(feature = "protocol-server")]
pub mod protocol_server {
    pub use moli_protocol_server::{ProtocolServer, ServerConfig};
}

#[cfg(feature = "protocol-server")]
pub use moli_protocol_server::runtime_thread_budget;

#[cfg(not(feature = "protocol-server"))]
pub mod runtime_thread_budget {
    /// Returns the capped Tokio worker budget used by the standalone CLI.
    ///
    /// # Returns
    /// At most four workers, or one when host parallelism cannot be read.
    pub fn tokio_runtime_thread_budget() -> usize {
        std::thread::available_parallelism()
            .map(|parallelism| parallelism.get().min(4))
            .unwrap_or(1)
    }
}
