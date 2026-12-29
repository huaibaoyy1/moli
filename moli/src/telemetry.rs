use tracing_subscriber::{EnvFilter, filter::LevelFilter};

const DEFAULT_LOG_LEVEL: LevelFilter = LevelFilter::INFO;
const FIRST_PARTY_TARGET_PREFIX: &str = "moli";

fn first_party_filter(log_level: &str) -> EnvFilter {
    let level = log_level
        .parse::<LevelFilter>()
        .unwrap_or(DEFAULT_LOG_LEVEL);
    EnvFilter::new(format!("off,{FIRST_PARTY_TARGET_PREFIX}={level}"))
}

/// 开发版原生接口日志的去向：每行一条 JSON，单个文件满 200000 行换下一个。
#[cfg(debug_assertions)]
mod webidl_file {
    use std::{
        fs::File,
        io::{self, BufWriter, Write},
        sync::Mutex,
    };

    const LINES_PER_FILE: u64 = 200_000;

    struct TraceFile { prefix: String, part: u32, lines: u64, file: BufWriter<File> }

    static FILE: Mutex<Option<TraceFile>> = Mutex::new(None);

    fn create(prefix: &str, part: u32) -> io::Result<BufWriter<File>> { Ok(BufWriter::new(File::create(format!("{prefix}-{part:03}.log"))?)) }

    /// 建立第一个日志文件；`prefix` 是不含分片号的路径。
    pub fn open(prefix: String) -> io::Result<()> {
        let file = create(&prefix, 1)?;
        *FILE.lock().unwrap_or_else(|error| error.into_inner()) = Some(TraceFile { prefix, part: 1, lines: 0, file });
        Ok(())
    }

    /// 写入一条记录并立即落盘，进程被结束时不丢已完成的调用；写入失败只停止记录，不影响网页。
    pub fn write(fields: &str) {
        let mut guard = FILE.lock().unwrap_or_else(|error| error.into_inner());
        let Some(state) = guard.as_mut() else { return; };
        if append(state, fields).is_err() { *guard = None; }
    }

    fn append(state: &mut TraceFile, fields: &str) -> io::Result<()> {
        if state.lines >= LINES_PER_FILE {
            state.part += 1;
            state.file = create(&state.prefix, state.part)?;
            state.lines = 0;
        }
        writeln!(state.file, "{{{fields}}}")?;
        state.lines += 1;
        state.file.flush()
    }
}

/// 日志相关启动参数。`calls` 与 `steps` 只在用 `step-trace` 编译的开发版 exe 中有效。
#[cfg_attr(not(debug_assertions), allow(dead_code))]
pub struct TraceOptions<'a> {
    pub webidl: bool,
    pub stack: &'a str,
    pub calls: bool,
    pub steps: &'a str,
}

/// 打开开发日志。必须早于 V8 初始化；日志文件建立失败时返回错误，避免跑完才发现没有记录。
#[cfg(debug_assertions)]
fn start_trace(options: &TraceOptions<'_>) -> anyhow::Result<()> {
    use anyhow::Context as _;
    use std::time::{SystemTime, UNIX_EPOCH};

    if !options.webidl && !options.calls && options.steps.is_empty() { return Ok(()); }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
    // 用相对路径：逐步日志由 C++ 打开文件，Windows 上绝对路径含中文会打不开。
    let prefix = |kind: &str| format!("moli-{kind}-{stamp}");
    if options.webidl { moli_trace::configure_webidl_trace(true, options.stack); }
    #[cfg(feature = "step-trace")]
    if options.calls || !options.steps.is_empty() {
        // 原生接口、函数进出和逐步记录写进同一份文件，先后顺序才对得上。
        v8::step_trace::configure(&prefix("steps"), options.steps).context("step trace arguments contain NUL")?;
        moli_trace::enable_slow_trace();
        moli_trace::set_webidl_sink(v8::step_trace::write_native);
        moli_trace::set_value_describer(v8::step_trace::describe);
        moli_trace::set_pause_hook(v8::step_trace::pause);
        moli_trace::set_claim_hook(v8::step_trace::claim_function);
        if options.webidl { v8::step_trace::watch_functions(); }
        return Ok(());
    }
    webidl_file::open(prefix("webidl")).context("failed to create the WebIDL trace file")?;
    moli_trace::set_webidl_sink(webidl_file::write);
    Ok(())
}

/// 发布构建没有开发日志。
#[cfg(not(debug_assertions))]
fn start_trace(_: &TraceOptions<'_>) -> anyhow::Result<()> { Ok(()) }

/// 初始化普通日志与开发日志；必须在创建浏览器运行时之前调用一次。
pub fn init(log_filter: &str, trace: &TraceOptions<'_>) -> anyhow::Result<()> {
    // Rust crate targets use underscores, and EnvFilter target directives match
    // prefixes, so this includes every moli workspace crate but no dependency.
    let filter = first_party_filter(log_filter);
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_target(false)
        .with_writer(std::io::stderr)
        .log_internal_errors(false)
        .try_init();
    start_trace(trace)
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
