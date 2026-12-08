//! Owns the common native thread used by the WebSocket transport.

mod config;
pub(crate) mod diagnostics;
pub(crate) mod identity;
mod owner;
use crate::websocket::CurlWebSocketConnector;
use anyhow::{Context, Result};
use crossbeam_channel::Sender;
use curl::multi::MultiWaker;
use parking_lot::Mutex;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

pub use config::CurlMultiRuntimeConfig;
pub use identity::CurlTransferId;
use owner::CurlRuntimeOwner;

#[derive(Debug)]
pub(crate) enum CurlRuntimeCommand {
    Shutdown,
}

/// Owns one native thread. Request handles cannot extend its lifetime or join it.
#[derive(Debug)]
pub struct CurlMultiRuntime {
    websocket_connector: CurlWebSocketConnector,
    shutdown_requested: Arc<AtomicBool>,
    command_tx: Sender<CurlRuntimeCommand>,
    owner_waker: MultiWaker,
    owner_handle: Mutex<Option<thread::JoinHandle<()>>>,
}

impl CurlMultiRuntime {
    pub fn new(config: CurlMultiRuntimeConfig) -> Result<Self> {
        config.validate()?;
        let (command_tx, command_rx) = crossbeam_channel::unbounded();
        let (waker_tx, waker_rx) = crossbeam_channel::bounded(1);
        let (websocket_tx, websocket_rx) = CurlWebSocketConnector::channel();
        let shutdown_requested = Arc::new(AtomicBool::new(false));
        let thread_name = config.thread_name.clone();
        let owner_shutdown = shutdown_requested.clone();
        let owner_handle = thread::Builder::new()
            .name(thread_name)
            .spawn(move || {
                CurlRuntimeOwner::run(
                    config,
                    command_rx,
                    waker_tx,
                    owner_shutdown,
                    websocket_rx,
                )
            })
            .context("failed to spawn curl multi runtime owner thread")?;
        let owner_waker = waker_rx
            .recv()
            .context("curl multi runtime owner did not publish a waker")?;
        let runtime = Self {
            websocket_connector: CurlWebSocketConnector::new(
                websocket_tx,
                owner_waker.clone(),
                shutdown_requested.clone(),
            ),
            shutdown_requested,
            command_tx,
            owner_waker,
            owner_handle: Mutex::new(Some(owner_handle)),
        };
        Ok(runtime)
    }

    pub fn shutdown(&self) {
        if !self.shutdown_requested.swap(true, Ordering::SeqCst) {
            let _ = self.command_tx.send(CurlRuntimeCommand::Shutdown);
            let _ = self.owner_waker.wakeup();
        }
        if let Some(owner_handle) = self.owner_handle.lock().take() {
            let _ = owner_handle.join();
        }
    }

    /// Creates WebSockets on this runtime's owner and Multi. The capability
    /// cannot keep the runtime alive or shut down unrelated HTTP transfers.
    pub fn websocket_connector(&self) -> CurlWebSocketConnector {
        self.websocket_connector.clone()
    }
}

impl Drop for CurlMultiRuntime {
    fn drop(&mut self) {
        self.shutdown();
    }
}
