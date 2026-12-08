use crate::web_api_interfaces;
use moli_crypto::fill_secure_random;
use moli_storage_service::{
    DirectoryEntry, EntryKind, FileSnapshotIdentity, Opfs, OpfsBucketKey, OpfsError, OpfsPath,
    OpfsResult, OpfsSyncAccessHandleId, OpfsWritableId, SharedStorageService, StorageBucketId,
    StorageBucketLocator, StorageOpfsMutationLease, StorageOpfsSyncAccessLease,
    StorageOpfsWritableLease, StorageService, StorageServiceTaskError, SyncAccessMode,
    WritableCommand, WritableMode,
};
use moli_webapi_declare::{ObjectLiteralDeclaration, WebApiFunctionTemplate, WebApiObject};
use serde::{Deserialize, Serialize};
use uuid::Builder as UuidBuilder;

use super::storage_buckets::{
    StorageBucketQuotaOwner, current_storage_bucket_storage_key,
    storage_bucket_quota_owner_for_locator, with_storage_bucket_store_entry,
};
use super::stream_adapter::{
    initialize_writable_stream_object, rejected_promise_value, set_resolved_promise,
    writable_stream_locked, writable_stream_write_internal,
};
use crate::{
    blob,
    context_bootstrap::file_api::build_file_object,
    dom::native::SelectedFile,
    opfs_owner_tasks::{
        OpfsDirectoryIteratorDescriptor, OpfsDirectoryIteratorNextAction,
        OpfsDirectoryIteratorRegistry, OpfsDirectoryIteratorSettlement, OpfsHandleAccessContext,
        OpfsHandlePathState, OpfsHandleRegistry,
    },
    opfs_task_result::{OpfsGetFileTaskResult, OpfsReadFileResult, OpfsTaskResult},
    util::{
        context_host_ptr_from_global_bridge, get_private_value,
        materialize_hidden_function_template_prototype, set_private_value, throw_type_error,
        v8_string, v8str,
    },
    webidl,
};

const FILE_SYSTEM_HANDLE_STATE_SLOT: &str = "__moliFileSystemHandleState";
const FILE_SYSTEM_HANDLE_ID_SLOT: &str = "__moliFileSystemHandleId";
const FILE_SYSTEM_ITERATOR_ID_SLOT: &str = "__moliFileSystemIteratorId";
const FILE_SYSTEM_ITERATOR_PROTOTYPE_SLOT: &str = "__moliFileSystemIteratorPrototype";
const FILE_SYSTEM_WRITABLE_MODE_SLOT: &str = "__moliFileSystemWritableMode";
const FILE_SYSTEM_WRITABLE_SINK_STATE_SLOT: &str = "__moliFileSystemWritableSinkState";
const FILE_SYSTEM_FILE_SNAPSHOT_STATE_SLOT: &str = "__moliFileSystemFileSnapshotState";
const FILE_SYSTEM_SYNC_ACCESS_STATE_SLOT: &str = "__moliFileSystemSyncAccessState";
const FILE_SYSTEM_SYNC_ACCESS_CLOSED_SLOT: &str = "__moliFileSystemSyncAccessClosed";
const MAX_SYNC_ACCESS_FILE_OFFSET: u64 = i64::MAX as u64;
const MAX_SYNC_ACCESS_WRITE_SIZE: usize = i32::MAX as usize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileSystemHandleState {
    locator: StorageBucketLocator,
    path: Vec<String>,
    kind: EntryKind,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileSystemFileSnapshotState {
    locator: StorageBucketLocator,
    path: Vec<String>,
    entry_id: u64,
    version_id: u64,
}

/// Trusted renderer-side attachment for structured-cloning an OPFS handle.
///
/// This value never enters the JavaScript wire bytes. Every runtime clone uses
/// the same origin-bound capability model: the receiver must be same-origin
/// and attached to the same storage service/profile, while the original
/// locator is preserved even when its full storage key differs from the
/// receiver's ambient key.
#[derive(Clone, Debug)]
pub(crate) struct FileSystemHandleClonePayload {
    source_origin: String,
    storage_service: std::sync::Weak<StorageService>,
    locator: StorageBucketLocator,
    path: OpfsPath,
    kind: EntryKind,
}

/// Trusted runtime-clone attachment for an OPFS-backed `File` snapshot.
///
/// Bytes and ordinary File metadata remain in the Blob clone payload. This
/// attachment carries only the backing namespace identity and a weak identity
/// for the partition service which authorized it, so a receiving realm in the
/// same partition can retain invalidation semantics without exposing host
/// paths to script or extending the partition lifetime.
#[derive(Clone, Debug)]
pub(crate) struct FileSystemFileSnapshotClonePayload {
    state: FileSystemFileSnapshotState,
    storage_service: std::sync::Weak<StorageService>,
}

/// Storage-key-relative metadata persisted as an IndexedDB external object.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct FileSystemHandleDurablePayload {
    pub(crate) bucket_id: Option<u64>,
    pub(crate) path: Vec<String>,
    pub(crate) kind: EntryKind,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileSystemWritableSinkState {
    locator: StorageBucketLocator,
    writer_id: u64,
    #[serde(default)]
    access_id: Option<u32>,
}

impl FileSystemWritableSinkState {
    fn writer_id(&self) -> Option<OpfsWritableId> {
        OpfsWritableId::from_raw(self.writer_id)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileSystemSyncAccessHandleState {
    locator: StorageBucketLocator,
    handle_id: u64,
    mode: String,
    #[serde(default)]
    access_id: Option<u32>,
}

impl FileSystemSyncAccessHandleState {
    fn handle_id(&self) -> Option<OpfsSyncAccessHandleId> {
        OpfsSyncAccessHandleId::from_raw(self.handle_id)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "FileSystemWritableFileStreamMode", rename_all = "lowercase")]
enum FileSystemWritableMode {
    Exclusive,
    #[default]
    Siloed,
}

impl FileSystemWritableMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Exclusive => "exclusive",
            Self::Siloed => "siloed",
        }
    }
}

impl From<FileSystemWritableMode> for WritableMode {
    fn from(value: FileSystemWritableMode) -> Self {
        match value {
            FileSystemWritableMode::Exclusive => Self::Exclusive,
            FileSystemWritableMode::Siloed => Self::Siloed,
        }
    }
}

impl From<WritableMode> for FileSystemWritableMode {
    fn from(value: WritableMode) -> Self {
        match value {
            WritableMode::Exclusive => Self::Exclusive,
            WritableMode::Siloed => Self::Siloed,
        }
    }
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "FileSystemCreateWritableOptions")]
struct FileSystemCreateWritableOptions {
    #[webidl(name = "keepExistingData", default = false)]
    keep_existing_data: bool,
    #[webidl(
        converter = "enum",
        default = FileSystemWritableMode::Siloed
    )]
    mode: FileSystemWritableMode,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "FileSystemSyncAccessHandleMode", rename_all = "kebab-case")]
enum FileSystemSyncAccessHandleMode {
    InPlace,
    ReadOnly,
    #[default]
    Readwrite,
    ReadwriteUnsafe,
}

impl FileSystemSyncAccessHandleMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::InPlace => "in-place",
            Self::ReadOnly => "read-only",
            Self::Readwrite => "readwrite",
            Self::ReadwriteUnsafe => "readwrite-unsafe",
        }
    }
}

impl From<FileSystemSyncAccessHandleMode> for SyncAccessMode {
    fn from(value: FileSystemSyncAccessHandleMode) -> Self {
        match value {
            FileSystemSyncAccessHandleMode::InPlace | FileSystemSyncAccessHandleMode::Readwrite => {
                Self::Readwrite
            }
            FileSystemSyncAccessHandleMode::ReadOnly => Self::ReadOnly,
            FileSystemSyncAccessHandleMode::ReadwriteUnsafe => Self::ReadwriteUnsafe,
        }
    }
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "FileSystemCreateSyncAccessHandleOptions")]
struct FileSystemCreateSyncAccessHandleOptions {
    #[webidl(
        converter = "enum",
        default = FileSystemSyncAccessHandleMode::Readwrite
    )]
    mode: FileSystemSyncAccessHandleMode,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "FileSystemPermissionMode", rename_all = "lowercase")]
enum FileSystemPermissionMode {
    #[default]
    Read,
    Readwrite,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "FileSystemHandlePermissionDescriptor")]
struct FileSystemHandlePermissionDescriptor {
    #[webidl(converter = "enum", default = FileSystemPermissionMode::Read)]
    mode: FileSystemPermissionMode,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "FileSystemReadWriteOptions")]
struct FileSystemReadWriteOptions {
    #[webidl(converter = "enforce_range_unsigned_long_long")]
    at: Option<u64>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "FileSystemSyncAccessHandle.truncate")]
struct FileSystemSyncAccessHandleTruncateArgs {
    #[webidl(required, converter = "enforce_range_unsigned_long_long")]
    size: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, webidl::WebIdlEnum)]
#[webidl(name = "WriteCommandType", rename_all = "lowercase")]
enum FileSystemWriteCommandType {
    Write,
    Seek,
    Truncate,
}

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "WriteParams")]
struct FileSystemWriteParams<'s> {
    #[webidl(name = "type", required, converter = "enum")]
    command_type: FileSystemWriteCommandType,
    #[webidl(nullable)]
    size: Option<u64>,
    #[webidl(nullable)]
    position: Option<u64>,
    #[webidl(converter = "raw")]
    data: Option<v8::Local<'s, v8::Value>>,
}

impl FileSystemHandleState {
    fn new(locator: StorageBucketLocator, path: &OpfsPath, kind: EntryKind) -> Self {
        Self {
            locator,
            path: path.components().to_vec(),
            kind,
        }
    }

    fn opfs_path(&self) -> Result<OpfsPath, OpfsError> {
        OpfsPath::from_components(self.path.clone())
    }
}

impl FileSystemFileSnapshotState {
    fn new(locator: StorageBucketLocator, path: &OpfsPath, identity: FileSnapshotIdentity) -> Self {
        Self {
            locator,
            path: path.components().to_vec(),
            entry_id: identity.entry_id(),
            version_id: identity.version_id(),
        }
    }

    fn opfs_path(&self) -> Result<OpfsPath, OpfsError> {
        OpfsPath::from_components(self.path.clone())
    }

    fn identity(&self) -> Option<FileSnapshotIdentity> {
        FileSnapshotIdentity::from_raw(self.entry_id, self.version_id)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum IteratorMode {
    Entries,
    Keys,
    Values,
}

impl IteratorMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Entries => "entries",
            Self::Keys => "keys",
            Self::Values => "values",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "entries" => Some(Self::Entries),
            "keys" => Some(Self::Keys),
            "values" => Some(Self::Values),
            _ => None,
        }
    }
}

enum HandleAccessError {
    Security,
    InvalidState,
    Stale,
    Backend(OpfsError),
}

type OpfsHandleAccess = Option<OpfsHandleAccessContext>;

enum OpfsCompletionSink {
    Page(crate::page_task_queue::RendererPageOpfsTaskProducer),
    Worker {
        task_id: u64,
        sender: tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerOpfsCompletion>,
    },
}

impl OpfsCompletionSink {
    /// Consume the exact terminal capability.
    ///
    /// A Page capability already contains its task identity. Worker identity
    /// stays local to the Worker transport and is valid for that worker state's
    /// lifetime.
    fn send(self, result: OpfsTaskResult) {
        match self {
            Self::Page(sender) => {
                let _ = sender.send(result);
            }
            Self::Worker { task_id, sender } => {
                let _ = sender.send(crate::worker::WorkerOpfsCompletion { task_id, result });
            }
        }
    }
}

/// Synchronous rollback authority retained outside the asynchronous terminal
/// closure. It says which owner accepted the pending entry; it cannot publish a
/// completion and carries no scheduler route.
enum RegisteredOpfsTaskCancellation {
    Page {
        task_id: crate::page_task_queue::RendererPageOpfsTaskId,
    },
    Worker {
        task_id: u64,
    },
}

struct RegisteredOpfsTask {
    cancellation: RegisteredOpfsTaskCancellation,
    completion: OpfsCompletionSink,
}

impl RegisteredOpfsTask {
    fn page(
        task_id: crate::page_task_queue::RendererPageOpfsTaskId,
        completion: crate::page_task_queue::RendererPageOpfsTaskProducer,
    ) -> Self {
        Self {
            cancellation: RegisteredOpfsTaskCancellation::Page { task_id },
            completion: OpfsCompletionSink::Page(completion),
        }
    }

    fn worker(
        task_id: u64,
        sender: tokio::sync::mpsc::UnboundedSender<crate::worker::WorkerOpfsCompletion>,
    ) -> Self {
        Self {
            cancellation: RegisteredOpfsTaskCancellation::Worker { task_id },
            completion: OpfsCompletionSink::Worker { task_id, sender },
        }
    }

    fn into_parts(self) -> (RegisteredOpfsTaskCancellation, OpfsCompletionSink) {
        (self.cancellation, self.completion)
    }
}

fn register_opfs_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: StorageBucketLocator,
    handle_access: OpfsHandleAccess,
) -> Option<RegisteredOpfsTask> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let (task_id, sender) =
            // SAFETY: registration runs synchronously in the current live V8
            // context and stores only a Global resolver plus owner tokens.
            unsafe { &mut *host_ptr }.register_pending_opfs_task(
                scope,
                resolver,
                locator,
                handle_access,
            )?;
        return Some(RegisteredOpfsTask::page(task_id, sender));
    }
    let (task_id, sender) =
        crate::worker::register_worker_opfs_task(scope, resolver, locator, handle_access)?;
    Some(RegisteredOpfsTask::worker(task_id, sender))
}

fn register_opfs_iterator_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    iterator: v8::Local<'s, v8::Object>,
    locator: StorageBucketLocator,
    registry: OpfsDirectoryIteratorRegistry,
    iterator_id: u32,
    handle_access: OpfsHandleAccess,
) -> Option<RegisteredOpfsTask> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let (task_id, sender) =
            // SAFETY: registration runs synchronously in the current live V8
            // context. Iterator resolvers stay in the context-owned registry.
            unsafe { &mut *host_ptr }.register_pending_opfs_iterator_task(
                scope,
                locator,
                registry,
                iterator_id,
                v8::Global::new(scope, iterator),
                handle_access,
            )?;
        return Some(RegisteredOpfsTask::page(task_id, sender));
    }
    let (task_id, sender) = crate::worker::register_worker_opfs_iterator_task(
        scope,
        locator,
        registry,
        iterator_id,
        v8::Global::new(scope, iterator),
        handle_access,
    )?;
    Some(RegisteredOpfsTask::worker(task_id, sender))
}

fn register_opfs_move_task<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    handle: v8::Local<'s, v8::Object>,
    mutation: crate::opfs_owner_tasks::OpfsHandleMutationGuard,
    locator: StorageBucketLocator,
    handle_access: OpfsHandleAccess,
) -> Option<RegisteredOpfsTask> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        let (task_id, sender) =
            // SAFETY: registration runs synchronously in the current live V8
            // context and stores only context-owned Global handles and tokens.
            unsafe { &mut *host_ptr }
                .register_pending_opfs_move_task(
                    scope,
                    resolver,
                    handle,
                    mutation,
                    locator,
                    handle_access,
                )?;
        return Some(RegisteredOpfsTask::page(task_id, sender));
    }
    let (task_id, sender) = crate::worker::register_worker_opfs_move_task(
        scope,
        resolver,
        handle,
        mutation,
        locator,
        handle_access,
    )?;
    Some(RegisteredOpfsTask::worker(task_id, sender))
}

fn current_opfs_handle_registry(scope: &mut v8::PinScope<'_, '_>) -> Option<OpfsHandleRegistry> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        // SAFETY: the current global bridge owns this live context host.
        return unsafe { &*host_ptr }.opfs_handle_registry();
    }
    crate::worker::worker_opfs_handle_registry(scope)
}

fn ensure_current_opfs_handle_registry(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<OpfsHandleRegistry> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        // SAFETY: the current global bridge owns this live context host and the
        // callback runs on its renderer sequence.
        return Some(unsafe { &mut *host_ptr }.ensure_opfs_handle_registry());
    }
    crate::worker::ensure_worker_opfs_handle_registry(scope)
}

fn current_opfs_directory_iterator_registry(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<OpfsDirectoryIteratorRegistry> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        // SAFETY: the current global bridge owns this live context host.
        return unsafe { &*host_ptr }.opfs_directory_iterator_registry();
    }
    crate::worker::worker_opfs_directory_iterator_registry(scope)
}

fn ensure_current_opfs_directory_iterator_registry(
    scope: &mut v8::PinScope<'_, '_>,
) -> Option<OpfsDirectoryIteratorRegistry> {
    if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
        // SAFETY: the current global bridge owns this live context host and the
        // callback runs on its renderer sequence.
        return Some(unsafe { &mut *host_ptr }.ensure_opfs_directory_iterator_registry());
    }
    crate::worker::ensure_worker_opfs_directory_iterator_registry(scope)
}

fn cancel_registered_opfs_task(
    scope: &mut v8::PinScope<'_, '_>,
    cancellation: RegisteredOpfsTaskCancellation,
) {
    match cancellation {
        RegisteredOpfsTaskCancellation::Page { task_id } => {
            if let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) {
                // SAFETY: cancellation occurs synchronously in the same callback
                // that registered the task, before control returns to V8.
                let cancelled = unsafe { &mut *host_ptr }.cancel_pending_opfs_task(task_id);
                assert!(
                    cancelled,
                    "a synchronous OPFS dispatch failure must cancel its exact pending task"
                );
            }
        }
        RegisteredOpfsTaskCancellation::Worker { task_id } => {
            crate::worker::cancel_worker_opfs_task(scope, task_id);
        }
    }
}

fn dispatch_opfs_task<'s, T, Operation, Wrap>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: StorageBucketLocator,
    service: SharedStorageService,
    handle_access: OpfsHandleAccess,
    operation: Operation,
    wrap: Wrap,
) where
    T: Send + 'static,
    Operation: FnOnce(&Opfs) -> OpfsResult<T> + Send + 'static,
    Wrap: FnOnce(Result<OpfsResult<T>, StorageServiceTaskError>) -> OpfsTaskResult + Send + 'static,
{
    let Some(registered) =
        register_opfs_task(scope, resolver, locator.clone(), handle_access.clone())
    else {
        let result = Ok(service.with_opfs(operation));
        settle_opfs_task_result(
            scope,
            resolver,
            &locator,
            handle_access.as_ref(),
            wrap(result),
        );
        return;
    };

    let (cancellation, completion_sink) = registered.into_parts();
    let dispatch = service.dispatch_opfs(operation, move |result| {
        completion_sink.send(wrap(result));
    });
    if dispatch.is_err() {
        cancel_registered_opfs_task(scope, cancellation);
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to dispatch the OPFS operation to the storage owner.",
        );
    }
}

fn opfs_quota_owner(
    scope: &mut v8::PinScope<'_, '_>,
    locator: &StorageBucketLocator,
) -> Result<Option<StorageBucketQuotaOwner>, HandleAccessError> {
    storage_bucket_quota_owner_for_locator(scope, locator)
        .map(Some)
        .ok_or(HandleAccessError::InvalidState)
}

fn opfs_max_usage(owner: &StorageBucketQuotaOwner) -> OpfsResult<u64> {
    owner.max_opfs_usage().map_err(|_| OpfsError::InvalidState)
}

fn with_opfs_quota_mutation<T>(
    service: &SharedStorageService,
    locator: &StorageBucketLocator,
    fallback_quota: u64,
    quota_owner: Option<StorageBucketQuotaOwner>,
    operation: impl FnOnce(&Opfs, u64) -> OpfsResult<T>,
) -> OpfsResult<T> {
    if let Some(owner) = quota_owner {
        service.with_opfs_quota_commit(locator, move |opfs| {
            let max_usage = opfs_max_usage(&owner)?;
            operation(opfs, max_usage)
        })
    } else {
        service.with_opfs(|opfs| operation(opfs, fallback_quota))
    }
}

fn dispatch_opfs_quota_mutation_task<'s, T, Operation, Wrap>(
    scope: &mut v8::PinScope<'s, '_>,
    resolver: v8::Local<'s, v8::PromiseResolver>,
    locator: StorageBucketLocator,
    service: SharedStorageService,
    fallback_quota: u64,
    quota_owner: Option<StorageBucketQuotaOwner>,
    handle_access: OpfsHandleAccess,
    operation: Operation,
    wrap: Wrap,
) where
    T: Send + 'static,
    Operation: FnOnce(&Opfs, u64) -> OpfsResult<T> + Send + 'static,
    Wrap: FnOnce(Result<OpfsResult<T>, StorageServiceTaskError>) -> OpfsTaskResult + Send + 'static,
{
    let Some(registered) =
        register_opfs_task(scope, resolver, locator.clone(), handle_access.clone())
    else {
        let result = Ok(with_opfs_quota_mutation(
            &service,
            &locator,
            fallback_quota,
            quota_owner,
            operation,
        ));
        settle_opfs_task_result(
            scope,
            resolver,
            &locator,
            handle_access.as_ref(),
            wrap(result),
        );
        return;
    };

    let (cancellation, completion_sink) = registered.into_parts();
    let dispatch = if let Some(owner) = quota_owner {
        service.dispatch_opfs_quota_commit(
            locator,
            move |opfs| {
                let max_usage = opfs_max_usage(&owner)?;
                operation(opfs, max_usage)
            },
            move |result| {
                completion_sink.send(wrap(result));
            },
        )
    } else {
        service.dispatch_opfs(
            move |opfs| operation(opfs, fallback_quota),
            move |result| {
                completion_sink.send(wrap(result));
            },
        )
    };
    if dispatch.is_err() {
        cancel_registered_opfs_task(scope, cancellation);
        reject_dom_exception(
            scope,
            resolver,
            "UnknownError",
            "Failed to dispatch the OPFS mutation to the storage owner.",
        );
    }
}

