//! `AudioData`：样本保存、格式转换与越界检查，规则与 Chrome 一致。

use super::signatures::{MISSING, Member, NULL, REQUIRED, TIMESTAMP, ZERO};
use super::*;

const FORMATS: Type = Type::Enum("AudioSampleFormat", &["u8", "s16", "s32", "f32", "u8-planar", "s16-planar", "s32-planar", "f32-planar"]);
const SIZE: Type = Type::EnforceRange("unsigned long", 0.0, 4_294_967_295.0);
const INIT: &[Member] = &[
    ("AudioDataInit", "data", Type::Any, REQUIRED), ("AudioDataInit", "format", FORMATS, REQUIRED), ("AudioDataInit", "numberOfChannels", SIZE, REQUIRED),
    ("AudioDataInit", "numberOfFrames", SIZE, REQUIRED), ("AudioDataInit", "sampleRate", Type::Float, REQUIRED), ("AudioDataInit", "timestamp", TIMESTAMP, REQUIRED), ("AudioDataInit", "transfer", Type::Sequence, MISSING),
];
const COPY_OPTIONS: &[Member] = &[
    ("AudioDataCopyToOptions", "format", FORMATS, NULL), ("AudioDataCopyToOptions", "frameCount", SIZE, NULL),
    ("AudioDataCopyToOptions", "frameOffset", SIZE, ZERO), ("AudioDataCopyToOptions", "planeIndex", SIZE, REQUIRED),
];
const NUMBERS: [&str; 5] = ["AudioData::sampleRate", "AudioData::numberOfFrames", "AudioData::numberOfChannels", "AudioData::duration", "AudioData::timestamp"];
const BYTES: &str = "AudioData::data";
const FORMAT: &str = "AudioData::format";
const BUFFER_MESSAGE: &str = "The provided value is not of type '([AllowShared] ArrayBuffer or [AllowShared] ArrayBufferView)'.";

/// 一个样本的存储类型。
#[derive(Clone, Copy, PartialEq)]
enum Sample { U8, S16, S32, F32 }

impl Sample {
    /// 拆开格式名：样本类型与是否按声道分平面。
    fn parse(format: &str) -> (Self, bool) {
        let (sample, planar) = format.strip_suffix("-planar").map_or((format, false), |sample| (sample, true));
        (match sample { "u8" => Self::U8, "s16" => Self::S16, "s32" => Self::S32, _ => Self::F32 }, planar)
    }

    fn size(self) -> usize {
        match self { Self::U8 => 1, Self::S16 => 2, Self::S32 | Self::F32 => 4 }
    }

    /// 转成 -1 到 1 的浮点；正负两侧各按自己的满幅换算；先取倒数再乘，单精度舍入与 Chrome 一致。
    fn read(self, bytes: &[u8]) -> f32 {
        let scale = |value: f32, negative: f32, positive: f32| value * (1.0 / if value < 0.0 { negative } else { positive });
        match self {
            Self::U8 => scale(f32::from(bytes[0]) - 128.0, 128.0, 127.0),
            Self::S16 => scale(f32::from(i16::from_ne_bytes([bytes[0], bytes[1]])), 32_768.0, 32_767.0),
            Self::S32 => scale(i32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f32, 2_147_483_648.0, 2_147_483_647.0),
            Self::F32 => f32::from_ne_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        }
    }

    /// 由浮点写出；超出范围取边界，小数向零截断。
    fn write(self, value: f32, output: &mut Vec<u8>) {
        let scale = |negative: f32, positive: f32| value * if value < 0.0 { negative } else { positive };
        match self {
            Self::U8 => output.push((scale(128.0, 127.0) + 128.0) as u8),
            Self::S16 => output.extend((scale(32_768.0, 32_767.0) as i16).to_ne_bytes()),
            Self::S32 => output.extend((scale(2_147_483_648.0, 2_147_483_647.0) as i32).to_ne_bytes()),
            Self::F32 => output.extend(value.to_ne_bytes()),
        }
    }
}

fn number<'s>(scope: &mut v8::PinScope<'s, '_>, value: Option<v8::Local<'s, v8::Value>>) -> Option<f64> {
    value.filter(|value| !value.is_null_or_undefined()).and_then(|value| value.number_value(scope))
}

/// `new AudioData(init)`；参数错误时异常已抛出并返回 `None`。
pub(super) fn construct<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>) -> Option<()> {
    let options = required_dictionary(scope, args.get(0), "AudioDataInit")?;
    let values = signatures::read_members(scope, Some(options), INIT)?;
    let member = |name: &str| values.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
    let data = member("data")?;
    let Some(length) = signatures::buffer_length(data) else {
        throw_type_error(scope, &format!("Failed to read the 'data' property from 'AudioDataInit': {BUFFER_MESSAGE}"));
        return None;
    };
    let format = member("format")?;
    let (sample, _) = Sample::parse(&format.to_rust_string_lossy(scope));
    let [channels, frames, rate, timestamp] = ["numberOfChannels", "numberOfFrames", "sampleRate", "timestamp"].map(|name| number(scope, member(name)).unwrap_or(0.0));
    let rate = rate.trunc();
    for (count, name) in [(channels, "numberOfChannels"), (frames, "numberOfFrames")] {
        if count == 0.0 { throw_type_error(scope, &format!("{name} must be greater than 0.")); return None; }
    }
    let unsupported = if channels > 32.0 { Some(format!("numberOfChannels exceeds supported implementation limits: {channels} vs 32.")) }
        else if !(3_000.0..=768_000.0).contains(&rate) { Some(format!("sampleRate is outside of supported implementation limits: need between 3000 and 768000, received {rate}.")) }
        else { None };
    if let Some(message) = unsupported { throw_dom_exception_value(scope, &message, "NotSupportedError"); return None; }
    let required = channels as usize * frames as usize * sample.size();
    if length < required { throw_type_error(scope, &format!("data is too small: needs {required} bytes, received {length}.")); return None; }
    let mut bytes = crate::blob::buffer_source_bytes_from_value(scope, data)?;
    bytes.truncate(required);
    if let Some(list) = member("transfer") { signatures::detach_buffers(scope, list); }
    let this = args.this();
    initialize_instance(scope, this, "AudioData");
    let store = v8::ArrayBuffer::new_backing_store_from_vec(bytes).make_shared();
    let buffer = v8::ArrayBuffer::with_backing_store(scope, &store);
    set_bulk_value(scope, this, BYTES, buffer.into());
    set_bulk_value(scope, this, FORMAT, format);
    set_numbers(scope, this, [rate, frames, channels, (frames * 1_000_000.0 / rate).trunc(), timestamp]);
    Some(())
}

/// 依次写入 [`NUMBERS`] 对应的属性。
fn set_numbers<'s>(scope: &mut v8::PinScope<'s, '_>, audio: v8::Local<'s, v8::Object>, numbers: [f64; 5]) {
    for (key, value) in NUMBERS.into_iter().zip(numbers) {
        let value = v8::Number::new(scope, value).into();
        set_bulk_value(scope, audio, key, value);
    }
}

/// 数据是否已关闭。
pub(super) fn is_closed<'s>(scope: &mut v8::PinScope<'s, '_>, audio: v8::Local<'s, v8::Object>) -> bool {
    bulk_value(scope, audio, FORMAT).is_none_or(|format| format.is_null_or_undefined())
}

/// 要复制的范围与目标格式。
struct Region { source: (Sample, bool), target: (Sample, bool), channels: usize, frames: usize, plane: usize, offset: usize, count: usize }

impl Region {
    fn channels_per_plane(&self) -> usize { if self.target.1 { 1 } else { self.channels } }
    fn byte_length(&self) -> usize { self.count * self.channels_per_plane() * self.target.0.size() }

    fn copy(&self, bytes: &[u8]) -> Vec<u8> {
        let size = self.source.0.size();
        let mut output = Vec::with_capacity(self.byte_length());
        for frame in self.offset..self.offset + self.count {
            for index in 0..self.channels_per_plane() {
                let channel = if self.target.1 { self.plane } else { index };
                let position = if self.source.1 { channel * self.frames + frame } else { frame * self.channels + channel };
                let sample = &bytes[position * size..(position + 1) * size];
                if self.source.0 == self.target.0 { output.extend_from_slice(sample); } else { self.target.0.write(self.source.0.read(sample), &mut output); }
            }
        }
        output
    }
}

/// 读取 `AudioDataCopyToOptions` 并检查范围；`closed` 是数据已关闭时的报错。
fn region<'s>(scope: &mut v8::PinScope<'s, '_>, audio: v8::Local<'s, v8::Object>, options: v8::Local<'s, v8::Value>, closed: &str) -> Option<Region> {
    let options = required_dictionary(scope, options, "AudioDataCopyToOptions")?;
    let values = signatures::read_members(scope, Some(options), COPY_OPTIONS)?;
    if is_closed(scope, audio) { throw_dom_exception_value(scope, closed, "InvalidStateError"); return None; }
    let member = |name: &str| values.iter().find(|(key, _)| *key == name).map(|(_, value)| *value);
    let source = bulk_value(scope, audio, FORMAT)?;
    let target = member("format").filter(|format| !format.is_null()).unwrap_or(source);
    let [source, target] = [source, target].map(|format| Sample::parse(&format.to_rust_string_lossy(scope)));
    let [frames, channels] = [NUMBERS[1], NUMBERS[2]].map(|key| { let value = bulk_value(scope, audio, key); number(scope, value).unwrap_or(0.0) as usize });
    let plane = number(scope, member("planeIndex"))? as usize;
    let offset = number(scope, member("frameOffset"))? as usize;
    let count = number(scope, member("frameCount")).map(|count| count as usize);
    let message = if plane >= if target.1 { channels } else { 1 } { "Invalid planeIndex.".to_owned() }
        else if offset >= frames { format!("Frame offset exceeds total frames ({offset} >= {frames}).") }
        else if let Some(count) = count.filter(|count| *count > frames - offset) { format!("Frame count exceeds available_frames frames ({count} > {}).", frames - offset) }
        else { return Some(Region { source, target, channels, frames, plane, offset, count: count.unwrap_or(frames - offset) }); };
    crate::util::throw_range_error(scope, &message);
    None
}

/// `AudioData` 的方法；出错时异常已抛出并返回 `None`。
pub(super) fn call<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, method: &str) -> Option<v8::Local<'s, v8::Value>> {
    let this = args.this();
    match method {
        "allocationSize" => {
            if !require_arguments(scope, args, 1) { return None; }
            let region = region(scope, this, args.get(0), "AudioData is closed.")?;
            return Some(v8::Number::new(scope, region.byte_length() as f64).into());
        }
        "copyTo" => {
            if !require_arguments(scope, args, 2) { return None; }
            let Some(capacity) = signatures::buffer_length(args.get(0)) else { throw_type_error(scope, BUFFER_MESSAGE); return None; };
            let region = region(scope, this, args.get(1), "Cannot copy closed AudioData.")?;
            if region.byte_length() > capacity { crate::util::throw_range_error(scope, "destination is not large enough."); return None; }
            let bytes = bulk_value(scope, this, BYTES)?;
            let bytes = crate::blob::buffer_source_bytes_from_value(scope, bytes)?;
            if !crate::context_bootstrap::opfs::copy_sync_bytes_to_buffer_source(scope, args.get(0), &region.copy(&bytes)) { return None; }
        }
        "clone" => {
            if is_closed(scope, this) { throw_dom_exception_value(scope, "Cannot clone closed AudioData.", "InvalidStateError"); return None; }
            let copy = new_instance(scope, "AudioData")?;
            for key in NUMBERS.into_iter().chain([FORMAT, BYTES]) {
                if let Some(value) = bulk_value(scope, this, key) { set_bulk_value(scope, copy, key, value); }
            }
            return Some(copy.into());
        }
        "close" => {
            let null = v8::null(scope).into();
            for key in [FORMAT, BYTES] { set_bulk_value(scope, this, key, null); }
            set_numbers(scope, this, [0.0; 5]);
        }
        _ => return None,
    }
    Some(v8::undefined(scope).into())
}
