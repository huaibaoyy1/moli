impl CdpConnection {
    /// 为实际Page Target冻结后端；owner为已解析目标，返回选定值，目标失效/配置/随机失败报错；每个Target缓存一次，Context后续变更不热更新已有Page。
    pub(crate) fn resolve_canvas_backend_for_owner(&mut self, owner: &CommandOwnerScope) -> anyhow::Result<moli_browser_profile::CanvasBackend> {
        let (context_id, target_id) = self.target_owner_identity_for_owner(owner).ok_or_else(|| anyhow::anyhow!("Canvas backend requires a Page target"))?;
        let target_id = target_id.ok_or_else(|| anyhow::anyhow!("Canvas backend requires a Page target"))?;
        let context = self.browser_context_by_id_mut(&context_id).ok_or_else(|| anyhow::anyhow!("NoSuchBrowserContext"))?;
        let requested = context.default_canvas_backend();
        let target = context.page_target_mut(&target_id).ok_or_else(|| anyhow::anyhow!("NoSuchTarget"))?;
        if let Some(selected) = target.owner_state.canvas_backend { return Ok(selected); }
        let selected = moli_browser_profile::CanvasBackend::select(requested)?;
        target.owner_state.canvas_backend = Some(selected);
        Ok(selected)
    }
}
