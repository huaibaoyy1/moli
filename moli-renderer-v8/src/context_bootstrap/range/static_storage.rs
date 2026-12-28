use super::*;
use crate::native_bridge::RangeBoundarySide;
use crate::util::{get_private_value, set_private_value};
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiObject;

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::AbstractRange)]
struct StaticRangeBoundaryStorageDeclaration<'scope> {
    #[webapi(slot = STATIC_RANGE_START_CONTAINER_STORAGE_KEY)]
    start_container: v8::Local<'scope, v8::Object>,
    #[webapi(slot = STATIC_RANGE_START_OFFSET_STORAGE_KEY)]
    start_offset: f64,
    #[webapi(slot = STATIC_RANGE_END_CONTAINER_STORAGE_KEY)]
    end_container: v8::Local<'scope, v8::Object>,
    #[webapi(slot = STATIC_RANGE_END_OFFSET_STORAGE_KEY)]
    end_offset: f64,
}

/// 初始化 StaticRange 的不可变边界及具体原生身份；参数为工厂对象、起止容器和偏移，无返回值；接口注册失败视为内部错误。仅从已转换和校验的构造器输入调用，不能只保留 AbstractRange 基类身份。
pub(in crate::context_bootstrap) fn initialize_static_range_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    range: v8::Local<'s, v8::Object>,
    start_container: v8::Local<'s, v8::Object>,
    start_offset: u32,
    end_container: v8::Local<'s, v8::Object>,
    end_offset: u32,
) {
    StaticRangeBoundaryStorageDeclaration::new(
        start_container,
        start_offset as f64,
        end_container,
        end_offset as f64,
    )
    .initialize(scope, range)
    .expect("StaticRange boundary declaration should initialize object");
    web_api_interfaces::StaticRange::DESCRIPTOR.initialize(scope, range).expect("StaticRange interface should initialize");
}

/// `createValueRange()` 的结果：文本控件内部的一段，边界是值的 UTF-16 下标。
pub(crate) fn new_opaque_range<'s>(scope: &mut v8::PinScope<'s, '_>, control: v8::Local<'s, v8::Object>, start: u32, end: u32) -> Option<v8::Local<'s, v8::Object>> {
    let range = crate::context_bootstrap::constructors::data_objects::new_interface_object(scope, "OpaqueRange")?;
    StaticRangeBoundaryStorageDeclaration::new(control, f64::from(start), control, f64::from(end)).initialize(scope, range).ok()?;
    web_api_interfaces::initialize(scope, range, "OpaqueRange").ok()?;
    Some(range)
}

pub(in crate::context_bootstrap) fn set_static_range_boundary<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    range: v8::Local<'s, v8::Object>,
    side: RangeBoundarySide,
    container: v8::Local<'s, v8::Object>,
    offset: u32,
) {
    set_private_value(
        scope,
        range,
        static_range_container_key_for_boundary_side(side),
        container.into(),
    );
    set_static_range_boundary_offset(scope, range, side, offset);
}

pub(in crate::context_bootstrap) fn static_range_boundary_container_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    range: v8::Local<'s, v8::Object>,
    side: RangeBoundarySide,
) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(
        scope,
        range,
        static_range_container_key_for_boundary_side(side),
    )
    .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

pub(in crate::context_bootstrap) fn static_range_boundary_offset<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    range: v8::Local<'s, v8::Object>,
    side: RangeBoundarySide,
) -> f64 {
    get_private_value(
        scope,
        range,
        static_range_offset_key_for_boundary_side(side),
    )
    .and_then(|value| value.number_value(scope))
    .unwrap_or(0.0)
}

fn set_static_range_boundary_offset<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    range: v8::Local<'s, v8::Object>,
    side: RangeBoundarySide,
    offset: u32,
) {
    let value = v8::Number::new(scope, offset as f64);
    set_private_value(
        scope,
        range,
        static_range_offset_key_for_boundary_side(side),
        value.into(),
    );
}

fn static_range_container_key_for_boundary_side(side: RangeBoundarySide) -> &'static str {
    match side {
        RangeBoundarySide::Start => STATIC_RANGE_START_CONTAINER_STORAGE_KEY,
        RangeBoundarySide::End => STATIC_RANGE_END_CONTAINER_STORAGE_KEY,
    }
}

fn static_range_offset_key_for_boundary_side(side: RangeBoundarySide) -> &'static str {
    match side {
        RangeBoundarySide::Start => STATIC_RANGE_START_OFFSET_STORAGE_KEY,
        RangeBoundarySide::End => STATIC_RANGE_END_OFFSET_STORAGE_KEY,
    }
}
