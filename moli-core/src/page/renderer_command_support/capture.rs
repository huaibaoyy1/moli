use super::*;

impl Page {
    pub fn start_serialize_html(&self) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::SerializeDocument)
    }

    /// Publishes current layout for subsequent geometry reads without painting.
    ///
    /// This is an explicit refresh, used by CLI `fetch --layout --eval` after
    /// readiness. Ordinary script evaluation and geometry reads do not call it.
    /// When real layout is disabled, this is a no-op.
    pub async fn publish_layout_async(&mut self) -> Result<()> {
        self.dispatch_unit_page_command_async(RendererPageCommand::PublishLayout, "publish layout")
            .await
    }

    pub fn start_layout_metrics(&self) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::LayoutMetrics)
    }

    pub fn finish_layout_metrics(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererLayoutMetrics> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "layout metrics page command",
            "a layout metrics reply",
            RendererPageReply::LayoutMetrics(metrics) => Ok(metrics),
        )
    }

    pub fn start_capture_screenshot(&self) -> Result<PendingPageCommand> {
        self.start_capture_screenshot_with_request(RendererCaptureScreenshotRequest::viewport_png())
    }

    pub fn start_capture_screenshot_with_request(
        &self,
        request: RendererCaptureScreenshotRequest,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::CaptureScreenshot(request))
    }

    pub fn finish_capture_screenshot(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererCaptureScreenshotReply> {
        #[cfg(any(test, feature = "devtools-protocol"))]
        anyhow::ensure!(
            completion.renderer_agent_attachment_id() == self.renderer_agent_attachment_id(),
            "capture screenshot completed for a stale renderer attachment"
        );
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "capture screenshot page command",
            "a capture screenshot reply",
            RendererPageReply::CaptureScreenshot(result) => Ok(result),
        )
    }

    pub fn start_capture_screencast_frame(
        &self,
        request: RendererCaptureScreencastFrameRequest,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::CaptureScreencastFrame(request))
    }

    pub fn finish_capture_screencast_frame(
        &mut self,
        completion: CompletedPageCommand,
    ) -> Result<RendererCaptureScreencastFrameReply> {
        #[cfg(any(test, feature = "devtools-protocol"))]
        anyhow::ensure!(
            completion.renderer_agent_attachment_id() == self.renderer_agent_attachment_id(),
            "capture screencast frame completed for a stale renderer attachment"
        );
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "capture screencast frame page command",
            "a capture screencast frame reply",
            RendererPageReply::CaptureScreencastFrame(result) => Ok(result),
        )
    }

    pub fn start_render_page_dump(
        &self,
        options: RendererPageDumpOptions,
    ) -> Result<PendingPageCommand> {
        self.start_page_command(RendererPageCommand::RenderPageDump { options })
    }

    pub fn finish_render_page_dump(&mut self, completion: CompletedPageCommand) -> Result<String> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "render page dump page command",
            "a string reply",
            RendererPageReply::OptionalString(Some(rendered)) => Ok(rendered),
        )
    }

    pub async fn render_page_dump_async(
        &mut self,
        options: RendererPageDumpOptions,
    ) -> Result<String> {
        let pending = self.start_render_page_dump(options)?;
        let completion = pending.wait().await?;
        self.finish_render_page_dump(completion)
    }

    pub fn finish_serialize_html(&mut self, completion: CompletedPageCommand) -> Result<String> {
        let reply = self.finish_page_command(completion);
        expect_page_reply!(
            reply,
            "serialize HTML page command",
            "a serialized document reply",
            RendererPageReply::SerializedDocument { html, .. } => Ok(html),
        )
    }

    pub async fn serialize_html_async(&self) -> Result<String> {
        let pending = self.start_serialize_html()?;
        let completion = pending.wait().await?;
        let (completion, _renderer_output_predecessor) =
            completion.into_output().into_completion_and_predecessor();
        let (reply, _, _) = completion.into_parts();
        expect_page_reply!(
            reply,
            "serialize HTML page command",
            "a serialized document reply",
            RendererPageReply::SerializedDocument { html, .. } => Ok(html),
        )
    }
}
