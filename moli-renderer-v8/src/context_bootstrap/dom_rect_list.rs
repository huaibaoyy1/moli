//! `DOMRectList`：`Element.getClientRects()` / `Range.getClientRects()` 返回的只读快照列表。
//! 与 CSSRuleList 相同，用带索引拦截器的对象承载 Web IDL 遗留平台对象语义：
//! 索引只读（描述符 writable:false、configurable:true），`delete` 返回 false，赋值被拒绝，`defineProperty` 静默忽略。

use crate::{util::get_private_value, web_api_interfaces, webidl};
use moli_webapi_declare::{DataPropertyDescriptorDeclaration, WebApiObject};

const DOM_RECT_LIST_ITEMS_SLOT: &str = "__moliDOMRectListItems";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::DOMRectList, require_prototype)]
struct DomRectListObjectDeclaration<'scope> {
    #[webapi(slot = DOM_RECT_LIST_ITEMS_SLOT)]
    items: v8::Local<'scope, v8::Array>,
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "DOMRectList.item")]
struct DomRectListItemArgs {
    #[webidl(required)]
    index: u32,
}

/// 用已构造好的 DOMRect 创建当前 Realm 的 `DOMRectList`。
/// 参数：scope 为目标 Realm 作用域；rects 为按顺序排列的 DOMRect 对象。
/// 返回：新的 DOMRectList；原型或品牌绑定失败（Realm 未暴露 DOMRectList）时返回 None。
/// 调用注意：每次调用都返回新对象（Chromium 中两次 getClientRects 不相等）；列表是快照，之后布局变化不影响它。
pub(crate) fn new_dom_rect_list<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    rects: &[v8::Local<'s, v8::Object>],
) -> Option<v8::Local<'s, v8::Object>> {
    // 与 CSSRuleList 一致每次新建模板：getClientRects 不是热路径，换取不依赖 native bridge 的模板缓存。
    let template = v8::ObjectTemplate::new(scope);
    template.set_indexed_property_handler(
        v8::IndexedPropertyHandlerConfiguration::new()
            .getter(dom_rect_list_indexed_getter)
            .setter(dom_rect_list_indexed_setter)
            .query(dom_rect_list_indexed_query)
            .deleter(dom_rect_list_indexed_deleter)
            .enumerator(dom_rect_list_indexed_enumerator)
            .definer(dom_rect_list_indexed_definer)
            .descriptor(dom_rect_list_indexed_descriptor),
    );
    let list = template.new_instance(scope)?;
    // 私有数组用 new_with_elements 填充，不经过页面可改写的 Array.prototype setter。
    let values = rects.iter().map(|rect| (*rect).into()).collect::<Vec<_>>();
    let items = v8::Array::new_with_elements(scope, &values);
    DomRectListObjectDeclaration { items }.bind_into(scope, list).ok()?;
    Some(list)
}

/// 读取 DOMRectList 的私有矩形数组；不是本模块创建的 DOMRectList 时返回 None。
fn dom_rect_list_items<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Array>> {
    get_private_value(scope, list, DOM_RECT_LIST_ITEMS_SLOT)
        .and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

fn dom_rect_list_item<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    list: v8::Local<'s, v8::Object>,
    index: u32,
) -> Option<v8::Local<'s, v8::Value>> {
    let items = dom_rect_list_items(scope, list)?;
    (index < items.length()).then(|| items.get_index(scope, index)).flatten()
}

/// `DOMRectList.prototype.length` getter。
/// 异常：receiver 不是 DOMRectList 时抛 TypeError "Illegal invocation"（声明未启用 receiver 元数据，由这里负责）。
pub(in crate::context_bootstrap) fn dom_rect_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(items) = dom_rect_list_items(scope, args.this()) else {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set_uint32(items.length());
}

/// `DOMRectList.prototype.item(index)`：越界返回 null。
/// 异常：receiver 不是 DOMRectList 时抛 TypeError "Illegal invocation"；缺少参数时按 WebIDL 抛 TypeError。
pub(in crate::context_bootstrap) fn dom_rect_list_item_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if dom_rect_list_items(scope, args.this()).is_none() {
        crate::util::throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(parsed) = webidl::parse_args::<DomRectListItemArgs>(scope, &args) else {
        return;
    };
    match dom_rect_list_item(scope, args.this(), parsed.index) {
        Some(rect) => rv.set(rect),
        None => rv.set_null(),
    }
}

fn dom_rect_list_indexed_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let Some(rect) = dom_rect_list_item(scope, args.holder(), index) else {
        return v8::Intercepted::kNo;
    };
    rv.set(rect);
    v8::Intercepted::kYes
}

fn dom_rect_list_indexed_query<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Integer>,
) -> v8::Intercepted {
    if dom_rect_list_item(scope, args.holder(), index).is_none() {
        return v8::Intercepted::kNo;
    }
    rv.set_int32(v8::PropertyAttribute::READ_ONLY.as_u32() as i32);
    v8::Intercepted::kYes
}

/// 没有索引 setter：任何索引赋值都失败，严格模式由 V8 抛 TypeError（Chromium 对越界索引同样拒绝）。
fn dom_rect_list_indexed_setter(
    _scope: &mut v8::PinScope<'_, '_>,
    _index: u32,
    _value: v8::Local<'_, v8::Value>,
    _args: v8::PropertyCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Boolean>,
) -> v8::Intercepted {
    rv.set_bool(false);
    v8::Intercepted::kYes
}

fn dom_rect_list_indexed_deleter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Boolean>,
) -> v8::Intercepted {
    if dom_rect_list_item(scope, args.holder(), index).is_none() {
        return v8::Intercepted::kNo;
    }
    rv.set_bool(false);
    v8::Intercepted::kYes
}

/// Web IDL 索引属性忽略 defineProperty，V8 报告成功，与 Chromium 绑定一致（同 CSSRuleList）。
fn dom_rect_list_indexed_definer(
    _scope: &mut v8::PinScope<'_, '_>,
    _index: u32,
    _descriptor: &v8::PropertyDescriptor,
    _args: v8::PropertyCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Boolean>,
) -> v8::Intercepted {
    rv.set_bool(true);
    v8::Intercepted::kYes
}

fn dom_rect_list_indexed_enumerator<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Array>,
) {
    let length = dom_rect_list_items(scope, args.holder()).map_or(0, |items| items.length());
    let keys = (0..length)
        .map(|index| v8::Integer::new_from_unsigned(scope, index).into())
        .collect::<Vec<_>>();
    rv.set(v8::Array::new_with_elements(scope, &keys));
}

fn dom_rect_list_indexed_descriptor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    index: u32,
    args: v8::PropertyCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) -> v8::Intercepted {
    let Some(rect) = dom_rect_list_item(scope, args.holder(), index) else {
        return v8::Intercepted::kNo;
    };
    let Ok(descriptor) = DataPropertyDescriptorDeclaration::new(rect, false, true).bind(scope) else {
        return v8::Intercepted::kNo;
    };
    rv.set(descriptor.into());
    v8::Intercepted::kYes
}
