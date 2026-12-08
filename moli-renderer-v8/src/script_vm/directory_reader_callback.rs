use anyhow::{Result, anyhow};

use super::ScriptVm;
use crate::{
    page_task_queue::{
        PageFileReadingTargetEffect, RendererPageFileReadingOwner, RendererPageFileReadingTaskId,
        RendererPageFileReadingTaskKind,
    },
    runtime::{AuthorizedCurrentPageFileReadingTask, RendererDocumentToken},
};

impl ScriptVm {
    pub(crate) fn current_pending_file_reading_owner(
        &self,
        task_id: RendererPageFileReadingTaskId,
        root_document: RendererDocumentToken,
    ) -> Option<(
        RendererPageFileReadingOwner,
        RendererPageFileReadingTaskKind,
    )> {
        let (target, kind) = self
            ._context_host
            .borrow()
            .current_pending_file_reading_task(task_id)?;
        Some((
            RendererPageFileReadingOwner::new(root_document, target),
            kind,
        ))
    }

    /// 使用 `authorization` 执行精确 Document 的读取任务。所有者缺失时返回错误。
    /// 微任务检查点与帧后续操作由 FileReading 调度器负责。
    pub(crate) fn apply_current_file_reading_body(
        &mut self,
        authorization: AuthorizedCurrentPageFileReadingTask,
    ) -> Result<PageFileReadingTargetEffect> {
        let task = authorization.into_task();
        let owner = task.owner();
        let task_id = task.task_id();
        let kind = task.kind();
        let Some(callback) = self
            ._context_host
            .borrow_mut()
            .take_pending_file_reading_task(task_id, owner.target(), kind)
        else {
            return Err(anyhow!(
                "authorized FileReading task lost its exact pending request"
            ));
        };
        self.with_default_context_scope(|scope, host_ptr| {
            Ok(
                unsafe { &mut *host_ptr }.dispatch_authorized_file_reading_task(
                    scope,
                    host_ptr,
                    owner.target(),
                    callback,
                ),
            )
        })
    }

    pub(crate) fn discard_stale_file_reading_task(
        &mut self,
        task_id: RendererPageFileReadingTaskId,
    ) -> bool {
        self.with_default_context_scope(|scope, host_ptr| {
            Ok::<_, anyhow::Error>(
                unsafe { &mut *host_ptr }.discard_pending_file_reading_task(scope, task_id),
            )
        })
        .unwrap_or(false)
    }
}
