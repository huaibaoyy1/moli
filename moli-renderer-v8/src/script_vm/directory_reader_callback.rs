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

    /// 按入队顺序执行全部文件读取任务，每项之后做一次微任务检查点，返回执行数量。
    ///
    /// 只供没有页面任务调度器的单测使用；任务执行中新入队的读取也会一并执行。
    #[cfg(test)]
    pub(crate) fn drain_file_reading_tasks_for_test(&mut self) -> usize {
        let mut count = 0;
        loop {
            let next = self._context_host.borrow_mut().take_first_file_reading_task_for_test();
            let Some((target, task)) = next else { return count };
            self.with_default_context_scope(|scope, host_ptr| {
                let _ = unsafe { &mut *host_ptr }.dispatch_authorized_file_reading_task(scope, host_ptr, target, task);
                Ok::<_, anyhow::Error>(())
            })
            .expect("file reading task should run");
            self.eval("0").expect("file reading reactions should drain");
            count += 1;
        }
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
