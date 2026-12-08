//! renderer 的无状态测试夹具。
//!
//! 该 crate 只提供测试用 HTTP 服务器和请求采集，不依赖 renderer、V8、Realm
//! 或页面任务队列。需要生产网络客户端的测试在调用方自行创建，避免测试夹具
//! 把生产 crate 的私有网络实现重新带回测试支持边界。

use std::net::SocketAddr;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::task::JoinHandle;
use url::Url;

/// 测试 HTTP 服务器收到的请求快照。
#[derive(Debug, Eq, PartialEq)]
pub struct CapturedHttpRequest {
    /// 请求方法。
    pub method: String,
    /// Host 头；缺失时为 `None`。
    pub host: Option<String>,
    /// 请求目标，包含路径和查询串。
    pub target: String,
    /// 按接收顺序保存的请求头。
    pub headers: Vec<(String, String)>,
    /// 请求正文。
    pub body: Vec<u8>,
}

impl CapturedHttpRequest {
    /// 按大小写不敏感的名称查找请求头。
    ///
    /// 参数是待查找的头名称；返回已采集值的借用。请求头不存在时返回
    /// `None`，不会修改快照或触发网络操作。
    pub fn header_value(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(header_name, _)| header_name.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }
}

/// 只响应预设内容并记录请求的本地 HTTP 夹具。
///
/// 夹具只负责 TCP/HTTP 读取和响应，不模拟 renderer 的任务队列、资源完成或
/// 取消语义。调用者必须在 Tokio runtime 中创建并在测试结束前调用 `finish`。
pub struct StaticHttpServer {
    address: SocketAddr,
    task: Option<JoinHandle<Vec<CapturedHttpRequest>>>,
}

impl StaticHttpServer {
    /// 创建返回固定 HTML 正文的服务器。
    ///
    /// `expected_requests` 决定服务器接收多少个请求；数量不足时 `finish` 会
    /// 等待，调用者应确保客户端请求数量与之匹配。绑定或读取本地端口失败时
    /// 直接 panic，因为这表示测试环境不可用。
    pub async fn spawn(expected_requests: usize) -> Self {
        const BODY: &str = "<!doctype html><body>child fixture</body>";
        Self::spawn_with_bodies(vec![BODY.to_owned(); expected_requests]).await
    }

    /// 创建按请求顺序返回不同正文的服务器。
    ///
    /// `response_bodies` 的长度同时决定预期请求数；响应正文按请求序号取用。
    /// 端口绑定、请求读取或响应写入失败时 panic，避免静默掩盖测试失败。
    pub async fn spawn_with_bodies(response_bodies: Vec<String>) -> Self {
        Self::spawn_with_responder(
            response_bodies.len(),
            "Content-Type: text/html; charset=utf-8\r\n",
            move |index, _| response_bodies[index].clone(),
        )
        .await
    }

    /// 创建回显请求头的 JSON 服务器。
    ///
    /// `expected_requests` 决定接收数量；响应正文包含收到的请求头，适合验证
    /// 请求上下文和顺序。服务器只监听本机随机端口。
    pub async fn spawn_echo(expected_requests: usize) -> Self {
        Self::spawn_with_responder(
            expected_requests,
            "Content-Type: application/json\r\nCache-Control: no-store\r\n",
            |_, request| serde_json::json!({ "headers": request.headers }).to_string(),
        )
        .await
    }

    /// 使用调用方响应函数创建服务器。
    ///
    /// `expected_requests` 是必须接收的请求数量，`response_headers` 是额外响应
    /// 头，`response_body` 根据序号和请求快照生成正文。响应函数必须是线程安全
    /// 且无外部生命周期借用的闭包；网络读取或写入失败会 panic。
    pub async fn spawn_with_responder(
        expected_requests: usize,
        response_headers: &'static str,
        response_body: impl Fn(usize, &CapturedHttpRequest) -> String + Send + 'static,
    ) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind static HTTP test server");
        let address = listener
            .local_addr()
            .expect("read static HTTP test server address");
        let task = tokio::spawn(async move {
            let mut requests = Vec::with_capacity(expected_requests);
            for index in 0..expected_requests {
                let (mut socket, _) = listener
                    .accept()
                    .await
                    .expect("accept static HTTP test request");
                let mut request = Vec::new();
                let mut buffer = [0_u8; 2048];
                loop {
                    let count = socket
                        .read(&mut buffer)
                        .await
                        .expect("read static HTTP test request");
                    assert_ne!(count, 0, "static HTTP test request ended before its headers");
                    request.extend_from_slice(&buffer[..count]);
                    if request.windows(4).any(|window| window == b"\r\n\r\n") {
                        break;
                    }
                }

                let header_end = request
                    .windows(4)
                    .position(|window| window == b"\r\n\r\n")
                    .expect("static HTTP request header terminator")
                    + 4;
                let request_head = String::from_utf8_lossy(&request[..header_end]).into_owned();
                let content_length = request_head
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        name.eq_ignore_ascii_case("content-length")
                            .then(|| value.trim().parse::<usize>().ok())
                            .flatten()
                    })
                    .unwrap_or(0);
                while request.len() < header_end + content_length {
                    let count = socket
                        .read(&mut buffer)
                        .await
                        .expect("read static HTTP test request body");
                    assert_ne!(count, 0, "static HTTP test request body ended early");
                    request.extend_from_slice(&buffer[..count]);
                }

                let mut lines = request_head.lines();
                let request_line = lines.next().expect("static HTTP request line");
                let method = request_line
                    .split_ascii_whitespace()
                    .next()
                    .expect("static HTTP request method")
                    .to_owned();
                let target = request_line
                    .split_ascii_whitespace()
                    .nth(1)
                    .expect("static HTTP request target")
                    .to_owned();
                let headers = lines
                    .filter_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        Some((name.to_owned(), value.trim().to_owned()))
                    })
                    .collect::<Vec<_>>();
                let host = headers
                    .iter()
                    .find(|(name, _)| name.eq_ignore_ascii_case("host"))
                    .map(|(_, value)| value.clone());
                let captured = CapturedHttpRequest {
                    method,
                    host,
                    target,
                    headers,
                    body: request[header_end..header_end + content_length].to_vec(),
                };
                let body = response_body(index, &captured);
                requests.push(captured);

                socket
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\n{response_headers}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .await
                    .expect("write static HTTP test response");
            }
            requests
        });

        Self {
            address,
            task: Some(task),
        }
    }

    /// 返回服务器根 URL。
    pub fn base_url(&self) -> Url {
        Url::parse(&format!("http://{}/", self.address)).expect("static HTTP test server base URL")
    }

    /// 构造指定 Host 和路径的本地 URL。
    pub fn url_for_host(&self, host: &str, path: &str) -> Url {
        Url::parse(&format!("http://{host}:{}{}", self.address.port(), path))
            .expect("static HTTP test server host URL")
    }

    /// 返回传给 HTTP host resolve 配置的本地映射字符串。
    pub fn resolve_entry(&self, host: &str) -> String {
        format!("{host}:{}:127.0.0.1", self.address.port())
    }

    /// 等待预期请求全部完成并返回采集快照。
    pub async fn finish(mut self) -> Vec<CapturedHttpRequest> {
        self.task
            .take()
            .expect("static HTTP test server task")
            .await
            .expect("static HTTP test server should finish")
    }

    /// 等待请求完成并只返回请求目标。
    pub async fn finish_targets(self) -> Vec<String> {
        self.finish()
            .await
            .into_iter()
            .map(|request| request.target)
            .collect()
    }
}

impl Drop for StaticHttpServer {
    fn drop(&mut self) {
        if let Some(task) = self.task.take() {
            task.abort();
        }
    }
}
