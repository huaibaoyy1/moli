use std::{
    fs::{File, OpenOptions},
    io::{self, Write},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{SystemTime, UNIX_EPOCH},
};
use tracing::Metadata;
use tracing_subscriber::{EnvFilter, filter::LevelFilter, fmt::MakeWriter};

const DEFAULT_LOG_LEVEL: LevelFilter = LevelFilter::INFO;
const FIRST_PARTY_TARGET_PREFIX: &str = "moli";

fn first_party_filter(log_level: &str) -> EnvFilter {
    let level = log_level
        .parse::<LevelFilter>()
        .unwrap_or(DEFAULT_LOG_LEVEL);
    EnvFilter::new(format!("off,{FIRST_PARTY_TARGET_PREFIX}={level}"))
}

const WEBIDL_TRACE_TARGET: &str = "moli_webidl_trace";
const WEBIDL_TRACE_LINES: u64 = 200_000;

struct TraceFileState { file: File, lines: u64, part: u32, stamp: u128, dir: PathBuf }

#[derive(Clone)]
struct RoutingWriter { state: Arc<Mutex<Option<TraceFileState>>> }

struct TraceFileWriter { state: Arc<Mutex<Option<TraceFileState>>> }

fn trace_file_state() -> io::Result<TraceFileState> {
    let dir = std::env::current_dir()?;
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    let path = dir.join(format!("moli-webidl-{stamp}-001.log"));
    Ok(TraceFileState { file: OpenOptions::new().create(true).append(true).open(path)?, lines: 0, part: 1, stamp, dir })
}

fn rotate_trace_file(state: &mut TraceFileState) -> io::Result<()> {
    state.part = state.part.saturating_add(1);
    let path = state.dir.join(format!("moli-webidl-{}-{:03}.log", state.stamp, state.part));
    state.file = OpenOptions::new().create(true).append(true).open(path)?;
    state.lines = 0;
    Ok(())
}

impl Write for TraceFileWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let mut guard = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let state = guard.as_mut().ok_or_else(|| io::Error::other("WebIDL trace file is unavailable"))?;
        let mut offset = 0;
        while offset < buffer.len() {
            if state.lines >= WEBIDL_TRACE_LINES { rotate_trace_file(state)?; }
            let end = buffer[offset..].iter().position(|byte| *byte == b'\n').map_or(buffer.len(), |index| offset + index + 1);
            state.file.write_all(&buffer[offset..end])?;
            state.lines += buffer[offset..end].iter().filter(|byte| **byte == b'\n').count() as u64;
            offset = end;
        }
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> { Ok(()) }
}

impl<'writer> MakeWriter<'writer> for RoutingWriter {
    type Writer = Box<dyn Write + Send>;

    fn make_writer(&'writer self) -> Self::Writer { Box::new(io::stderr()) }

    fn make_writer_for(&'writer self, metadata: &Metadata<'_>) -> Self::Writer {
        if metadata.target() == WEBIDL_TRACE_TARGET { Box::new(TraceFileWriter { state: Arc::clone(&self.state) }) } else { Box::new(io::stderr()) }
    }
}

pub fn init(log_filter: &str, webidl_trace: bool, webidl_trace_stack: &str) {
    // Rust crate targets use underscores, and EnvFilter target directives match
    // prefixes, so this includes every moli workspace crate but no dependency.
    let filter = first_party_filter(log_filter);

    if webidl_trace { moli_trace::configure_webidl_trace(true, webidl_trace_stack); }
    let writer = if webidl_trace { RoutingWriter { state: Arc::new(Mutex::new(trace_file_state().ok())) } } else { RoutingWriter { state: Arc::new(Mutex::new(None)) } };
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_target(false)
        .with_writer(writer)
        .log_internal_errors(false)
        .try_init();
}

#[cfg(test)]
mod tests {
    use std::{
        io::{self, Write},
        sync::Arc,
    };

    use parking_lot::Mutex;
    use tracing_subscriber::fmt::MakeWriter;

    use super::first_party_filter;

    #[derive(Clone, Default)]
    struct SharedWriter(Arc<Mutex<Vec<u8>>>);

    struct SharedWriterGuard(Arc<Mutex<Vec<u8>>>);

    impl Write for SharedWriterGuard {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            self.0.lock().extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl<'writer> MakeWriter<'writer> for SharedWriter {
        type Writer = SharedWriterGuard;

        fn make_writer(&'writer self) -> Self::Writer {
            SharedWriterGuard(Arc::clone(&self.0))
        }
    }

    impl SharedWriter {
        fn output(&self) -> String {
            String::from_utf8(self.0.lock().clone()).unwrap()
        }
    }

    #[test]
    fn first_party_filter_excludes_dependency_and_lower_level_logs() {
        let writer = SharedWriter::default();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_target(true)
            .with_writer(writer.clone())
            .with_env_filter(first_party_filter("info"))
            .finish();

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(target: "moli_parser", "first-party-info");
            tracing::debug!(target: "moli_parser", "first-party-debug");
            tracing::warn!(target: "html5ever::tree_builder", "dependency-warning");
        });

        let output = writer.output();
        assert!(output.contains("first-party-info"));
        assert!(!output.contains("first-party-debug"));
        assert!(!output.contains("dependency-warning"));
    }

    #[test]
    fn non_level_filter_falls_back_to_first_party_info() {
        let writer = SharedWriter::default();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_target(true)
            .with_writer(writer.clone())
            .with_env_filter(first_party_filter("info,dependency=trace"))
            .finish();

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(target: "moli", "fallback-info");
            tracing::warn!(target: "dependency", "dependency-warning");
        });

        let output = writer.output();
        assert!(output.contains("fallback-info"));
        assert!(!output.contains("dependency-warning"));
    }

    #[test]
    fn broken_diagnostic_writer_does_not_panic() {
        const CHILD: &str = "MOLI_TEST_BROKEN_DIAGNOSTIC_SINK";
        if std::env::var_os(CHILD).is_some() {
            super::init("error", false, "top");
            tracing::error!("the diagnostic receiver has already exited");
            return;
        }
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "telemetry::tests::broken_diagnostic_writer_does_not_panic",
                "--nocapture",
            ])
            .env(CHILD, "1")
            .stdout(std::process::Stdio::null())
            .stderr(writer)
            .status()
            .unwrap();
        assert!(
            status.success(),
            "logging to a closed diagnostic pipe terminated the process: {status}"
        );
    }
}
