//! 固定长度、非共享的 `BufferSource`（WebIDL 不带 `[AllowShared]`/`[AllowResizable]` 的 BufferSource），对应上游 `38d1425b89`。
//!
//! 与 [`crate::BufferSource`] 的区别：转换时只保存 V8 对象引用、不复制字节，等使用方的算法真正读取时再用
//! [`NonSharedBufferSource::to_vec`] 复制。这样后续参数转换（例如 Blob 构造里后面 part 的 `toString`、options 的 getter）
//! 修改或转移了前面的 buffer，读到的是读取时的内容，与浏览器一致。

use crate::{Context, WebIdlConverter, WebIdlError};

/// 值不满足“非共享、固定长度”时的报错正文，合法时返回 None；`view_kind` 是 IDL 里的视图类型名，联合类型写 `ArrayBufferView`。
pub fn fixed_buffer_error(value: v8::Local<'_, v8::Value>, view_kind: &str) -> Option<String> {
    if value.is_shared_array_buffer() { return Some("Failed to convert value to 'ArrayBuffer'.".to_owned()); }
    let (store, kind) = if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) { (view.get_backing_store()?, view_kind) }
        else { (v8::Local::<v8::ArrayBuffer>::try_from(value).ok()?.get_backing_store(), "ArrayBuffer") };
    let problem = if store.is_shared() { "shared" } else if store.is_resizable_by_user_javascript() { "resizable" } else { return None };
    Some(format!("The provided {kind} value must not be {problem}."))
}

/// 已通过 WebIDL 转换、尚未读取的非共享固定长度 buffer。
pub enum NonSharedBufferSource<'s> {
    /// `ArrayBuffer` 本身。
    Buffer(v8::Local<'s, v8::ArrayBuffer>),
    /// 任意 `ArrayBufferView`（TypedArray 或 DataView）。
    View(v8::Local<'s, v8::ArrayBufferView>),
}

impl<'s> WebIdlConverter<'s> for NonSharedBufferSource<'s> {
    type Options = ();

    /// 只接受 ArrayBuffer 与 ArrayBufferView；SharedArrayBuffer、共享内存上的视图、可变长 buffer 抛 TypeError。
    /// 不调用页面 getter，也不复制字节。
    ///
    /// shortcut: 可变长判断读 BackingStore；已转移（detached）的可变长 ArrayBuffer 换成了固定长度的空存储，会被当作合法空 buffer
    /// 接受（Chrome 抛 TypeError）。vendor 补上 `ArrayBuffer::is_resizable_by_user_javascript` 时改为按对象判断。
    fn convert(
        _scope: &mut v8::PinScope<'s, '_>,
        value: v8::Local<'s, v8::Value>,
        context: Context,
        _options: &Self::Options,
    ) -> Result<Self, WebIdlError> {
        if let Some(message) = fixed_buffer_error(value, "ArrayBufferView") { return Err(WebIdlError::custom_message(message)); }
        if let Ok(view) = v8::Local::<v8::ArrayBufferView>::try_from(value) {
            return Ok(Self::View(view));
        }
        if let Ok(buffer) = v8::Local::<v8::ArrayBuffer>::try_from(value) {
            return Ok(Self::Buffer(buffer));
        }
        Err(WebIdlError::cannot_convert(context, "BufferSource"))
    }
}

impl NonSharedBufferSource<'_> {
    /// 复制当前字节。应在使用方算法真正读取时调用；buffer 已被转移时返回空数组。
    pub fn to_vec(&self, scope: &mut v8::PinScope<'_, '_>) -> Vec<u8> {
        let view = match self {
            Self::View(view) => *view,
            Self::Buffer(buffer) => match v8::Uint8Array::new(scope, *buffer, 0, buffer.byte_length()) {
                Some(view) => view.into(),
                None => return Vec::new(),
            },
        };
        let mut bytes = vec![0; view.byte_length()];
        let written = view.copy_contents(&mut bytes);
        bytes.truncate(written);
        bytes
    }
}
