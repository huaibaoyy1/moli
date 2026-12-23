use super::*;
use tokio::net::TcpStream;

// Keep responses under the test's control: a source import must settle even
// while the evaluation graph's dependency response is withheld.
pub(super) struct ModuleSourceServer {
    pub(super) url: String,
    requests: tokio::sync::mpsc::UnboundedReceiver<(String, TcpStream)>,
    task: JoinHandle<()>,
}

impl ModuleSourceServer {
    pub(super) async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (sender, requests) = tokio::sync::mpsc::unbounded_channel();
        let task = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let head = read_http_request_head(&mut stream).await.unwrap();
                let path = head
                    .lines()
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .nth(1)
                    .unwrap();
                if sender.send((path.to_owned(), stream)).is_err() {
                    break;
                }
            }
        });
        Self {
            url,
            requests,
            task,
        }
    }

    pub(super) fn worker(&self, source: String, kind: WorkerScriptKind) -> WorkerTestHandle {
        self.worker_at(source, kind, "main.js")
    }

    pub(super) fn worker_at(
        &self,
        source: String,
        kind: WorkerScriptKind,
        name: &str,
    ) -> WorkerTestHandle {
        spawn_worker_with_request_client_and_kind(
            source,
            format!("{}/worker/{name}", self.url),
            worker_test_request_client(),
            kind,
        )
    }

    pub(super) async fn request(&mut self, path: &str) -> TcpStream {
        let (actual, stream) = timeout(TIMEOUT, self.requests.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(actual, path);
        stream
    }

    pub(super) async fn respond(&mut self, path: &str, status: &str, mime: &str, body: &str) {
        Self::write(self.request(path).await, status, mime, body).await;
    }

    pub(super) async fn respond_bytes(
        &mut self,
        path: &str,
        status: &str,
        mime: &str,
        body: &[u8],
    ) {
        Self::write_bytes(self.request(path).await, status, mime, body).await;
    }

    async fn write(stream: TcpStream, status: &str, mime: &str, body: &str) {
        Self::write_bytes(stream, status, mime, body.as_bytes()).await;
    }

    async fn write_bytes(mut stream: TcpStream, status: &str, mime: &str, body: &[u8]) {
        // 模块映射的重试与复用用例不应依赖 HTTP 缓存。
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes()).await.unwrap();
        stream.write_all(body).await.unwrap();
    }

    async fn wasm(&mut self) {
        self.respond(
            "/worker/worker.wasm",
            "200 OK",
            "application/wasm",
            &worker_wasm_import_pm_body(),
        )
        .await;
    }

    pub(super) fn assert_no_more_requests(&mut self) {
        assert!(self.requests.try_recv().is_err(), "unexpected module fetch");
    }
}

impl Drop for ModuleSourceServer {
    fn drop(&mut self) {
        self.task.abort();
    }
}

#[tokio::test]
async fn worker_source_imports_do_not_load_wasm_dependencies() {
    ensure_v8();
    for (kind, static_import) in [
        (WorkerScriptKind::Module, true),
        (WorkerScriptKind::Module, false),
        (WorkerScriptKind::Classic, false),
    ] {
        let mut server = ModuleSourceServer::start().await;
        let (prefix, source) = if static_import {
            ("import source wasm from './worker.wasm';", "")
        } else {
            ("", "const wasm = await import.source('./worker.wasm');")
        };
        let mut handle = server.worker(format!(r#"
            {prefix}
            (async () => {{
                {source}
                let value;
                new WebAssembly.Instance(wasm, {{ "./worker-helper.js": {{ pm: v => value = v }} }});
                const again = await import.source('./worker.wasm');
                postMessage([wasm instanceof WebAssembly.Module, value, wasm === again]);
            }})().catch(e => postMessage({{error: e.name}}));
        "#), kind);
        server.wasm().await;
        assert_eq!(recv_post_json(&mut handle).await, "[true,42,true]");
        handle.terminate_and_join();
        server.assert_no_more_requests();
    }
}

#[tokio::test]
async fn worker_source_import_allows_later_evaluation_of_cached_wasm() {
    ensure_v8();
    let mut server = ModuleSourceServer::start().await;
    let mut handle = server.worker(r#"
        (async () => {
            const source = await import.source('./worker.wasm');
            const first = await import('./worker.wasm');
            const second = await import('./worker.wasm');
            const again = await import.source('./worker.wasm');
            postMessage([source === again, first === second, self.evaluationValue, self.evaluations]);
        })().catch(e => postMessage({error: e.name}));
    "#.into(), WorkerScriptKind::Module);
    server.wasm().await;
    server.respond("/worker/worker-helper.js", "200 OK", "text/javascript",
        "self.evaluations = (self.evaluations || 0) + 1; export function pm(v) { self.evaluationValue = v; }").await;
    assert_eq!(recv_post_json(&mut handle).await, "[true,true,42,1]");
    handle.terminate_and_join();
    server.assert_no_more_requests();
}

#[tokio::test]
async fn worker_concurrent_source_imports_do_not_wait_for_evaluation_dependencies() {
    ensure_v8();
    for order in ["source-first", "evaluation-first", "late-source"] {
        let mut server = ModuleSourceServer::start().await;
        let start = match order {
            "source-first" => "const source = loadSource(); const evaluation = loadEvaluation();",
            "evaluation-first" => {
                "const evaluation = loadEvaluation(); const source = loadSource();"
            }
            _ => {
                "const evaluation = loadEvaluation(); await new Promise(r => onmessage = r); const source = loadSource();"
            }
        };
        let mut handle = server.worker(format!(r#"
            (async () => {{
                const loadSource = () => Promise.all([
                    import.source('./worker.wasm'), import.source('./worker.wasm')
                ]).then(([a, b]) => {{
                    postMessage(['source', a === b, a instanceof WebAssembly.Module]);
                    return a;
                }});
                const loadEvaluation = () => Promise.all([
                    import('./worker.wasm'), import('./worker.wasm')
                ]).then(([a, b]) => a === b);
                {start}
                const [wasm, sameNamespace] = await Promise.all([source, evaluation]);
                postMessage([sameNamespace, self.evaluationValue, wasm === await import.source('./worker.wasm')]);
            }})().catch(e => postMessage({{error: e.name}}));
        "#), WorkerScriptKind::Module);
        server.wasm().await;
        let dependency = server.request("/worker/worker-helper.js").await;
        if order == "late-source" {
            handle.post_message(serialize_test_string("load source"));
        }
        assert_eq!(
            recv_post_json(&mut handle).await,
            r#"["source",true,true]"#,
            "{order}"
        );
        ModuleSourceServer::write(
            dependency,
            "200 OK",
            "text/javascript",
            "export function pm(v) { self.evaluationValue = v; }",
        )
        .await;
        assert_eq!(
            recv_post_json(&mut handle).await,
            "[true,42,true]",
            "{order}"
        );
        handle.terminate_and_join();
        server.assert_no_more_requests();
    }
}

#[tokio::test]
async fn worker_source_import_survives_concurrent_evaluation_graph_failure() {
    ensure_v8();
    for (status, body, expected_error) in [
        ("404 Not Found", "missing", "TypeError"),
        ("200 OK", "export function {", "SyntaxError"),
        (
            "200 OK",
            "export function pm() {} throw new Error('evaluation failed');",
            "Error",
        ),
    ] {
        for source_first in [true, false] {
            let mut server = ModuleSourceServer::start().await;
            let start = if source_first {
                "const source = import.source('./worker.wasm'); const evaluation = loadEvaluation();"
            } else {
                "const evaluation = loadEvaluation(); const source = import.source('./worker.wasm');"
            };
            let mut handle = server.worker(format!(r#"
                (async () => {{
                    const loadEvaluation = () => import('./worker.wasm').then(() => 'unexpected', e => e.name);
                    {start}
                    const [wasm, error] = await Promise.all([source, evaluation]);
                    let value;
                    new WebAssembly.Instance(wasm, {{ './worker-helper.js': {{ pm: v => value = v }} }});
                    postMessage([error, value, wasm === await import.source('./worker.wasm')]);
                }})().catch(e => postMessage({{error: e.name}}));
            "#), WorkerScriptKind::Module);
            server.wasm().await;
            server
                .respond("/worker/worker-helper.js", status, "text/javascript", body)
                .await;
            assert_eq!(
                recv_post_json(&mut handle).await,
                format!(r#"["{expected_error}",42,true]"#)
            );
            handle.terminate_and_join();
            server.assert_no_more_requests();
        }
    }
}

#[tokio::test]
async fn worker_source_import_can_reuse_wasm_after_failed_evaluation_loading() {
    ensure_v8();
    let mut server = ModuleSourceServer::start().await;
    let mut handle = server.worker(
        r#"
        (async () => {
            const error = await import('./worker.wasm').then(() => 'unexpected', e => e.name);
            const wasm = await import.source('./worker.wasm');
            let value;
            new WebAssembly.Instance(wasm, { './worker-helper.js': { pm: v => value = v } });
            postMessage([error, value]);
        })().catch(e => postMessage({error: e.name}));
    "#
        .into(),
        WorkerScriptKind::Module,
    );
    server.wasm().await;
    server
        .respond(
            "/worker/worker-helper.js",
            "404 Not Found",
            "text/javascript",
            "missing",
        )
        .await;
    assert_eq!(recv_post_json(&mut handle).await, r#"["TypeError",42]"#);
    handle.terminate_and_join();
    server.assert_no_more_requests();
}

#[tokio::test]
async fn worker_imports_do_not_expand_an_unrelated_failed_graph() {
    ensure_v8();
    let mut server = ModuleSourceServer::start().await;
    let mut handle = server.worker(
        r#"
        (async () => {
            const error = await import('./broken.js').then(() => 'unexpected', e => e.name);
            const wasm = await import.source('./worker.wasm');
            const { value } = await import('./clean.js');
            postMessage([error, wasm instanceof WebAssembly.Module, value]);
        })().catch(e => postMessage({error: e.name}));
    "#
        .into(),
        WorkerScriptKind::Module,
    );
    server
        .respond(
            "/worker/broken.js",
            "200 OK",
            "text/javascript",
            "import './missing.js';",
        )
        .await;
    server
        .respond(
            "/worker/missing.js",
            "404 Not Found",
            "text/javascript",
            "missing",
        )
        .await;
    server.wasm().await;
    server
        .respond(
            "/worker/clean.js",
            "200 OK",
            "text/javascript",
            "export const value = 7;",
        )
        .await;
    assert_eq!(recv_post_json(&mut handle).await, r#"["TypeError",true,7]"#);
    handle.terminate_and_join();
    server.assert_no_more_requests();
}

#[tokio::test]
async fn worker_source_and_evaluation_imports_share_root_fetch_failures() {
    ensure_v8();
    for (status, body) in [("404 Not Found", "missing"), ("200 OK", "invalid wasm")] {
        for source_first in [true, false] {
            let mut server = ModuleSourceServer::start().await;
            let imports = if source_first {
                "[import.source('./worker.wasm'), import('./worker.wasm')]"
            } else {
                "[import('./worker.wasm'), import.source('./worker.wasm')]"
            };
            let mut handle = server.worker(format!(r#"
                (async () => {{
                    const results = await Promise.allSettled({imports});
                    const again = await import.source('./worker.wasm').then(() => 'unexpected', e => e.name);
                    postMessage([results.map(r => [r.status, r.reason.name]), again]);
                }})().catch(e => postMessage({{error: e.name}}));
            "#), WorkerScriptKind::Module);
            server
                .respond("/worker/worker.wasm", status, "application/wasm", body)
                .await;
            let later = if status == "404 Not Found" {
                server.wasm().await;
                "unexpected"
            } else {
                "TypeError"
            };
            assert_eq!(
                recv_post_json(&mut handle).await,
                format!(r#"[[["rejected","TypeError"],["rejected","TypeError"]],"{later}"]"#)
            );
            handle.terminate_and_join();
            server.assert_no_more_requests();
        }
    }
}

#[tokio::test]
async fn worker_module_internal_root_rejection_reports_one_bootstrap_error() {
    ensure_v8();
    let mut worker = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            r#"
            addEventListener('unhandledrejection', () => postMessage('internal-rejection'));
            throw new Error('root-evaluation-marker');
            "#
            .into(),
            "https://module-promises.test/root.js".into(),
        )
        .with_script_kind(WorkerScriptKind::Module),
    );
    let event = timeout(TIMEOUT, worker.recv())
        .await
        .expect("root error deadline")
        .expect("bootstrap error");
    let WorkerToParentMessage::Error { message, phase, .. } = event else {
        panic!("expected bootstrap error, got {event:?}");
    };
    assert_eq!(phase, WorkerErrorPhase::Bootstrap);
    assert!(message.contains("root-evaluation-marker"), "{message}");
    worker.terminate_and_join();
}

#[tokio::test]
async fn worker_module_internal_dynamic_rejection_uses_only_the_public_import_promise() {
    ensure_v8();
    // 同时覆盖求值立即拒绝和经过顶层 await 后拒绝的边界。
    for body in [
        "throw new Error('dynamic-marker')",
        "await 0; throw new Error('dynamic-marker')",
    ] {
        let url = serde_json::to_string(&worker_data_url(body)).unwrap();
        for caught in [true, false] {
            let source = format!(r#"
                const rejections = [];
                let publicImport;
                const report = new Promise(resolve => {{
                    addEventListener('unhandledrejection', event => {{
                        const isPublic = event.promise === publicImport;
                        rejections.push([isPublic, event.reason.message]);
                        event.preventDefault();
                        if (isPublic) resolve();
                    }});
                }});
                (async () => {{
                    publicImport = import({url});
                    let reason = null;
                    if ({caught}) {{
                        try {{ await publicImport; }} catch (error) {{ reason = error.message; }}
                    }} else {{
                        await report;
                    }}
                    setTimeout(() => {{ postMessage([reason, rejections]); close(); }}, 0);
                }})();
            "#);
            let mut worker = spawn_worker(source, "https://module-promises.test/classic.js".into());
            let expected = if caught { r#"["dynamic-marker",[]]"# } else { r#"[null,[[true,"dynamic-marker"]]]"# };
            assert_eq!(recv_post_json(&mut worker).await, expected, "{body}, caught={caught}");
            worker.terminate_and_join();
        }
    }
}

#[tokio::test]
async fn worker_module_termination_during_bootstrap_does_not_report_exception() {
    ensure_v8();
    let mut worker = spawn_test_worker_with_options(
        WorkerSpawnOptions::new(
            "postMessage('entered'); while (true) {}".into(),
            "https://module-termination.test/root.js".into(),
        )
        .with_script_kind(WorkerScriptKind::Module),
    );
    assert_eq!(recv_post_json(&mut worker).await, r#""entered""#);
    let mut output = worker.take_receiver().expect("worker receiver");
    worker.terminate_and_join();
    while let Ok(event) = output.try_recv() {
        assert!(!matches!(event, WorkerToParentMessage::Error { .. }), "{event:?}");
    }
}

#[tokio::test]
async fn worker_module_dependency_load_failure_can_retry_in_the_same_graph() {
    ensure_v8();
    let mut server = ModuleSourceServer::start().await;
    let mut worker = server.worker(r#"
        (async () => {
            const first = await import('./graph.mjs').catch(error => error.name);
            const second = (await import('./graph.mjs')).value;
            postMessage([first, second]);
        })().catch(error => postMessage(error.message));
    "#.into(), WorkerScriptKind::Classic);
    server.respond("/worker/graph.mjs", "200 OK", "text/javascript", "export {value} from './dep.mjs';").await;
    server.respond("/worker/dep.mjs", "404 Not Found", "text/plain", "unavailable").await;
    server.respond("/worker/dep.mjs", "200 OK", "text/javascript", "export const value = 42;").await;
    assert_eq!(recv_post_json(&mut worker).await, r#"["TypeError",42]"#);
    worker.terminate_and_join();
    server.assert_no_more_requests();
}

#[tokio::test]
async fn worker_invalid_json_blocks_evaluation_and_keeps_sibling_fetch() {
    ensure_v8();
    for later_import_joins in [false, true] {
        let mut server = ModuleSourceServer::start().await;
        let mut worker = server.worker(r#"
            self.runs = 0;
            self.stackPreparations = 0;
            Error.prepareStackTrace = () => { ++self.stackPreparations; return 'author stack'; };
            JSON.parse = () => { throw Error('author JSON.parse'); };
            (async () => {
                const capture = promise => promise.catch(error => error);
                const errors = await Promise.all([capture(import('./graph.mjs')), capture(import('./graph.mjs'))]);
                const direct = await capture(import('./bad.json', {with:{type:'json'}}));
                postMessage([runs, stackPreparations, errors[0] instanceof SyntaxError, errors[0] === errors[1], errors[0] === direct]);
                await new Promise(resolve => onmessage = resolve);
                const side = import('./side.mjs');
                postMessage('loading sibling');
                const first = await side;
                const second = await import('./side.mjs');
                postMessage([first.value, runs, first === second]);
            })().catch(error => postMessage(error.message));
        "#.into(), WorkerScriptKind::Classic);
        server.respond("/worker/graph.mjs", "200 OK", "text/javascript", "import './side.mjs'; import data from './bad.json' with {type:'json'};").await;
        let sibling = server.request("/worker/side.mjs").await;
        server.respond("/worker/bad.json", "200 OK", "application/json", "{invalid}").await;
        assert_eq!(recv_post_json(&mut worker).await, "[0,0,true,true,true]");
        // 分别覆盖无等待者时完成，以及后续 import 加入同一在途请求。
        if later_import_joins {
            worker.post_message(serialize_test_string("load sibling"));
            assert_eq!(recv_post_json(&mut worker).await, r#""loading sibling""#);
        }
        ModuleSourceServer::write(sibling, "200 OK", "text/javascript", "++self.runs; export const value = 42;").await;
        if !later_import_joins {
            worker.post_message(serialize_test_string("load sibling"));
            assert_eq!(recv_post_json(&mut worker).await, r#""loading sibling""#);
        }
        assert_eq!(recv_post_json(&mut worker).await, "[42,1,true]");
        worker.terminate_and_join();
        server.assert_no_more_requests();
    }
}
