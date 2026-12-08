use std::{collections::HashSet, sync::{Arc, Mutex, OnceLock, atomic::{AtomicBool, Ordering}}};

use tokio::sync::oneshot;

use crate::{Error, MAX_INPUT, SearchParams, SearchResult, search::prepare};

/// 从 Worker 文本按指定 apply 参数形式提取搜索输入；source 为完整文本，返回参数、未匹配或校验错误，不执行 JS。
pub fn parse_source(source: &str) -> Result<Option<SearchParams>, Error> {
    static PATTERN: OnceLock<regex::Regex> = OnceLock::new();
    let pattern = PATTERN.get_or_init(|| regex::Regex::new(r#"apply\(null,\s*\[\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*"([^"]*)"\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*"([^"]*)"\s*,\s*(\d+(?:\.\d+)?)\s*,\s*"([^"]*)"\s*\]\s*\)"#).unwrap());
    let Some(values) = pattern.captures(source) else { return Ok(None); };
    if source.len() > MAX_INPUT { return Err(Error::TooLarge); }
    let floor = match &values[4] { "000" => 32768, "0000" => 65536, "00000" => 1048576, "000000" => 16777216, _ => return Err(Error::UnsupportedWidth { hex_width: values[4].into(), target: values[9].into() }) };
    let number = |index: usize| values[index].parse::<i64>().map_err(|_| Error::InvalidParams("search parameter exceeds i64"));
    let params = SearchParams { hex_width: values[4].into(), first1: number(5)?, first2: number(6)?, ends: number(3)?, temp: values[7].into(), target: values[9].into(), start: 0, end: number(2)?.max(floor) };
    prepare(&params)?;
    Ok(Some(params))
}

/// 单文档的 TARGET 登记表；首次提交者拥有结果，终态键保留至文档退役，查询和计算均不访问 V8。
#[derive(Default)]
pub struct Registry {
    targets: Mutex<HashSet<[u8; 32]>>,
}

impl Registry {
    /// 提交 params；返回首次任务、重复 None 或输入/运行时错误，校验和池准备前置，登记与入队原子完成。
    pub fn submit(&self, params: SearchParams) -> Result<Option<SearchTask>, Error> {
        self.submit_to(crate::pool()?, params)
    }

    /// 已取得 runtime 后提交 params；返回一次性接收端或拒绝，独立测试复用同一实现，后台仅持纯 Rust。
    fn submit_to(&self, runtime: Arc<crate::Pool>, params: SearchParams) -> Result<Option<SearchTask>, Error> {
        let prepared = prepare(&params)?;
        let pool = runtime.search.start(&runtime.closed)?;
        let mut targets = self.targets.lock().unwrap();
        if !targets.insert(prepared.target) { return Ok(None); }
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = Arc::clone(&cancel);
        let (send, result) = oneshot::channel();
        pool.spawn(move || {
            let value = runtime.search.run(&params, &prepared, &cancelled, &runtime.closed);
            let _ = send.send(value);
        });
        Ok(Some(SearchTask { cancel, result }))
    }
}

/// 首次提交者的接收端；释放接收端会取消搜索，取消不清除文档中的 TARGET 登记。
pub struct SearchTask {
    cancel: Arc<AtomicBool>,
    result: oneshot::Receiver<Result<SearchResult, Error>>,
}

impl SearchTask {
    /// 在所属 owner 非阻塞读取结果；返回待定 None 或一次性结果，通道关闭按取消处理。
    pub fn try_result(&mut self) -> Option<Result<SearchResult, String>> {
        match self.result.try_recv() {
            Ok(result) => Some(result.map_err(|error| error.to_string())),
            Err(oneshot::error::TryRecvError::Empty) => None,
            Err(oneshot::error::TryRecvError::Closed) => Some(Err(Error::Closed.to_string())),
        }
    }

    /// 等待结果；self 为独占接收端，返回搜索汇总或取消/池错误，等待者被销毁时自动协作取消。
    pub async fn result(mut self) -> Result<SearchResult, Error> {
        (&mut self.result).await.unwrap_or(Err(Error::Closed))
    }
}

impl Drop for SearchTask {
    /// 释放任务等待权；无参数和返回值，以原子标志通知正在搜索的块停止，不等待计算线程。
    fn drop(&mut self) { self.cancel.store(true, Ordering::Release); }
}

#[cfg(test)]
mod tests;
