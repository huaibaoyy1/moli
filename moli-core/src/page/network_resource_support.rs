use anyhow::Result;
use url::Url;

use super::{
    CompletedPageCommand, Page, PendingPageCommand, RendererNetworkResourceLoadPreparation,
    RendererPageCommand, RendererPageReply,
};

impl Page {
    /// 参数frame_id/url为DevTools目标、两bool为缓存/凭据策略；返回前端加载准备命令，入队失败报错，不是普通Fetch入口。
    pub fn start_prepare_network_resource_load(
        &self,
        frame_id: String,
        url: Url,
        disable_cache: bool,
        include_credentials: bool,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::PrepareNetworkResourceLoad {
            frame_id,
            url,
            disable_cache,
            include_credentials,
        })
    }

    /// 参数completion为对应前端命令完成值；返回加载准备或错误；只能与start_prepare配对，保持原回复类型校验。
    pub fn finish_prepare_network_resource_load(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererNetworkResourceLoadPreparation> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "prepare DevTools network resource load",
            "a network resource load preparation",
            RendererPageReply::NetworkResourceLoadPreparation(preparation) => Ok(preparation),
        )
    }
}
