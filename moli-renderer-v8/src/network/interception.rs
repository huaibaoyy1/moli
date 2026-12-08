//! 共享请求broker的JSON载体；规则与字节完成权均留在Rust，原生/语言包装不持有V8对象。
use std::time::Duration;
use anyhow::{Context, Result, bail, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
pub use moli_fetch::interception::{RequestBroker, InterceptionMode, InterceptedRequest, InterceptedResponse, RequestDecision};

#[derive(Debug, Clone)]
pub struct NetworkController(pub RequestBroker);
/// 参数为宿主Number形式ID；返回无损u64，非安全正整数报错；页面与JSON通道共用同一ID域。
pub fn request_id(number: f64) -> Result<u64> { ensure!(number.is_finite() && number >= 1.0 && number <= 9_007_199_254_740_991.0 && number.fract() == 0.0, "network request ID must be a positive safe integer"); Ok(number as u64) }
impl NetworkController {
    /// 参数为纯JSON控制命令；返回独立结果；字段/ID/重复完成失败，不执行JS或IO，nextRequest使用单独异步入口。
    pub fn control(&self, request: &Value) -> Result<Value> {
        match request.get("action").and_then(Value::as_str).context("network action required")? {
            "enable" => {
                let options = request.get("options").cloned().unwrap_or_else(|| json!({}));
                ensure!(options.is_object() || options.is_null(), "network options must be an object");
                let mode = match options.get("mode").map(|value| value.as_str().context("network mode must be a string")).transpose()?.unwrap_or("pause") { "pause" => InterceptionMode::Pause, "capture" => InterceptionMode::Capture, _ => bail!("network mode must be pause or capture") };
                let urls = options.get("urls").map(|value| serde_json::from_value::<Vec<String>>(value.clone())).transpose()?.unwrap_or_default();
                self.0.enable(mode, urls, Duration::from_millis(options.get("timeoutMs").map(|value| value.as_u64().context("network timeoutMs must be an integer")).transpose()?.unwrap_or(30000)))?;
                Ok(Value::Null)
            }
            "disable" => { self.0.disable(false); Ok(Value::Null) }
            "close" => { self.close(); Ok(Value::Null) }
            "state" => Ok(json!({"enabled":self.0.enabled()})),
            "startTiming" => { self.0.start_timing()?; Ok(Value::Null) }
            "getTimings" => Ok(self.timings(None)),
            "startRequestFailures" => Ok(json!(self.0.start_request_failures()?)),
            "stopRequestFailures" => { self.0.stop_request_failures(response_subscription(request)?); Ok(Value::Null) }
            "startResponses" => {
                let main_only = request.get("mainDocument").map(|value| value.as_bool().context("mainDocument must be boolean")).transpose()?.unwrap_or(false);
                Ok(json!(self.0.start_responses(main_only)?))
            }
            "publishedResponses" => Ok(json!(self.0.published_responses(response_subscription(request)?)?)),
            "stopResponses" => { self.0.stop_responses(response_subscription(request)?); Ok(Value::Null) }
            "startApproval" => { self.0.start_navigation_approval(approval_id(request)?)?; Ok(Value::Null) }
            "stopApproval" => { self.0.navigation_approval().stop(Some(approval_id(request)?)); Ok(Value::Null) }
            "decideApproval" => {
                let accepted = request.get("accepted").and_then(Value::as_bool) == Some(true);
                self.0.navigation_approval().decide(approval_id(request)?, accepted)?;
                Ok(Value::Null)
            }
            "takeRequest" => Ok(self.0.take_request()?.map(snapshot).unwrap_or(Value::Null)),
            action @ ("continue" | "abort" | "fulfill") => {
                let id = request_id(request.get("id").and_then(Value::as_f64).context("network request ID required")?)?;
                let decision = match action {
                    "continue" => RequestDecision::Continue,
                    "abort" => RequestDecision::Abort,
                    _ => {
                        let response = request.get("response").context("fulfill response required")?;
                        ensure!(response.as_object().is_some_and(|object| object.keys().all(|key| matches!(key.as_str(), "status" | "headers" | "bodyBase64"))), "unknown fulfill response field");
                        let status = response.get("status").and_then(Value::as_u64).filter(|status| (100..=599).contains(status)).context("fulfill status must be in 100..599")? as u16;
                        let fields: Vec<(String, String)> = serde_json::from_value(response.get("headers").cloned().unwrap_or_else(|| json!([])))?;
                        let mut headers = Vec::with_capacity(fields.len());
                        for (name, value) in fields { let value = moli_fetch::header_value_from_byte_string(&value)?; let name = name.parse::<http::header::HeaderName>()?; http::HeaderValue::from_bytes(&value)?; headers.push((name.to_string(), value)); }
                        let encoded = response.get("bodyBase64").map(|value| value.as_str().context("fulfill bodyBase64 must be a string")).transpose()?.unwrap_or("");
                        ensure!(encoded.len() <= 22_369_624, "fulfill body exceeds 16MiB");
                        let body = STANDARD.decode(encoded)?;
                        ensure!(body.len() <= 16 * 1024 * 1024, "fulfill body exceeds 16MiB");
                        RequestDecision::Fulfill(InterceptedResponse { status, headers, body })
                    }
                };
                self.0.decide(id, decision)?; Ok(Value::Null)
            }
            _ => bail!("unknown network action"),
        }
    }
    /// 参数为真实等待毫秒；返回独占base64快照或关闭/超时错误，调用方可跨线程等待，不借Page。
    pub fn next_request(&self, timeout_ms: u64) -> impl std::future::Future<Output = Result<Value>> + Send + 'static + use<> {
        let waiting = self.0.next_request(Duration::from_millis(timeout_ms));
        async move { ensure!((1..=3600000).contains(&timeout_ms), "nextRequest timeout must be in 1..3600000ms"); waiting.await.map(snapshot) }
    }
    /// 无参数；关闭所有原请求，无返回值/错误，语言对象销毁前必须调用，禁止自动回填。
    pub fn close(&self) { self.0.disable(true); }

    /// 获取最终失败事件；过期订阅返回 inactive，等待不阻塞 Page owner。
    pub fn next_request_failure(&self, request: &Value) -> impl std::future::Future<Output = Result<Value>> + Send + 'static + use<> {
        let waiting = response_subscription(request).map(|id| self.0.next_request_failure(id));
        async move {
            let (active, failure) = waiting?.await?;
            let event = failure.map(|row| json!({"url":row.url,"method":row.method,"resourceType":row.resource_type,"attempts":row.attempts,"retries":row.attempts - 1,"elapsedMs":row.elapsed_ms,"stage":row.stage,"reason":row.reason}));
            Ok(json!({"active":active,"event":event}))
        }
    }

    /// 等待订阅下一个完整响应；无响应、超时或停止返回空，非法代号和容量错误拒绝。
    pub fn next_response(&self, request: &Value) -> impl std::future::Future<Output = Result<Value>> + Send + 'static + use<> {
        let waiting = response_subscription(request).map(|id| self.0.next_response(id));
        async move {
            let Some(response) = waiting?.await? else { return Ok(Value::Null); };
            Ok(observed_response(response))
        }
    }

    /// 等待批准正文和注册状态；无效编号报错，已注销则返回 inactive。
    pub fn next_approval(&self, request: &Value) -> impl std::future::Future<Output = Result<Value>> + Send + 'static + use<> {
        let id = approval_id(request);
        let approval = self.0.navigation_approval();
        async move {
            let id = id?;
            let response = approval.clone().next(id).await.map(observed_response);
            Ok(json!({"active":approval.active(id),"response":response}))
        }
    }

    /// 访问只读耗时快照，origin 由调用层验证。宿主 None 能看本 Page 全部记录，页面只看已核验的源。
    pub fn timings(&self, origin: Option<&str>) -> Value {
        let snapshot = self.0.timings(origin);
        let entries: Vec<_> = snapshot.entries.into_iter().map(|row| json!({
            "id": row.id, "url": row.url, "method": row.method, "source": row.source, "state": row.state,
            "status": row.status, "bodyBytes": row.body_bytes, "startMs": row.start_ms, "queueMs": row.queue_ms,
            "headersMs": row.headers_ms, "bodyMs": row.body_ms, "totalMs": row.total_ms,
        })).collect();
        json!({"enabled":snapshot.enabled,"dropped":snapshot.dropped,"entries":entries})
    }
}

fn response_subscription(request: &Value) -> Result<u64> {
    request_id(request.get("subscription").and_then(Value::as_f64).context("response subscription ID required")?)
}

fn approval_id(request: &Value) -> Result<u64> { request_id(request.get("approval").and_then(Value::as_f64).context("main-document approval ID required")?) }

fn observed_response(response: moli_fetch::interception::ObservedResponse) -> Value {
    let headers: Vec<_> = response.headers.into_iter().map(|(name, bytes)| (name, bytes.into_iter().map(char::from).collect::<String>())).collect();
    json!({"id":response.id,"url":response.url,"status":response.status,"headers":headers,"text":response.text})
}
/// 参数为已交付请求；返回完整独立wire值，无IO/错误；header按HTTP字节字符串保留重复，正文不经UTF8。
fn snapshot(request: InterceptedRequest) -> Value {
    let headers: Vec<_> = request.headers.into_iter().map(|(name, bytes)| (name, bytes.into_iter().map(char::from).collect::<String>())).collect();
    json!({"id":request.id,"url":request.url,"method":request.method,"headers":headers,"bodyBase64":STANDARD.encode(request.body),"mode":if request.mode == InterceptionMode::Pause {"pause"} else {"capture"}})
}

#[cfg(test)]
mod tests {
    /// 无参数；断言页面Number及JSON共用ID在u32/JS安全上界不失真，非法值拒绝，不启动V8。
    #[test]
    fn request_ids_preserve_safe_integer_boundaries() { assert_eq!(super::request_id(4_294_967_296.0).unwrap(), 4_294_967_296); assert_eq!(super::request_id(9_007_199_254_740_991.0).unwrap(), 9_007_199_254_740_991); for value in [0.0, -1.0, 1.5, f64::NAN, f64::INFINITY, 9_007_199_254_740_992.0] { assert!(super::request_id(value).is_err()); } }
}
