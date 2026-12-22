use super::*;
use crate::native_bridge::element::element_attribute_for_object;
use crate::util::throw_type_error;
use crate::web_api_interfaces;
use moli_webapi_declare::WebApiFunctionTemplate;

pub(in crate::native_bridge) const STATIC_COLLECTION_LENGTH_SLOT: &str =
    "__lmStaticCollectionLength";
const STATIC_COLLECTION_LENGTH_INTERNAL_FIELD: usize = 2;
pub(in crate::native_bridge::collections) const STATIC_HANDLE_COLLECTION_ID_INTERNAL_FIELD: usize =
    3;
const STATIC_HANDLE_NODE_LIST_EAGER_LIMIT: usize = 1_000;

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLOptionsCollection, enumerable)]
struct OptionsCollectionPrototypeDeclaration {
    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        symbol = "iterator"
    )]
    iterator: (),

    #[webapi(
        accessor_property,
        getter = options_collection_length_getter,
        setter = options_collection_length_setter
    )]
    length: (),

    #[webapi(
        accessor_property,
        getter = options_collection_selected_index_getter,
        setter = options_collection_selected_index_setter
    )]
    selected_index: (),

    #[webapi(method, length = 1, callback = options_collection_add_callback)]
    add: (),

    #[webapi(method, length = 1, callback = options_collection_remove_callback)]
    remove: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::RadioNodeList, enumerable)]
struct RadioNodeListPrototypeDeclaration {
    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        symbol = "iterator"
    )]
    iterator: (),

    #[webapi(
        accessor_property,
        getter = radio_node_list_value_getter,
        setter = radio_node_list_value_setter
    )]
    value: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLCollection)]
struct HtmlCollectionPrototypeMembersDeclaration {
    #[webapi(
        accessor_property,
        enumerable,
        getter = html_collection_length_getter
    )]
    length: (),

    #[webapi(
        method,
        length = 1,
        enumerable,
        callback = html_collection_item_callback
    )]
    item: (),

    #[webapi(
        method,
        length = 1,
        enumerable,
        callback = collection_named_item_callback
    )]
    named_item: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        symbol = "iterator"
    )]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::NodeList)]
struct NodeListPrototypeMembersDeclaration {
    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoEntries,
        enumerable
    )]
    entries: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoKeys,
        enumerable
    )]
    keys: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        enumerable
    )]
    values: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoForEach,
        enumerable
    )]
    for_each: (),

    #[webapi(accessor_property, enumerable, getter = node_list_length_getter)]
    length: (),

    #[webapi(method, length = 1, enumerable, callback = node_list_item_callback)]
    item: (),

    #[webapi(
        intrinsic_data_property = v8::Intrinsic::ArrayProtoValues,
        symbol = "iterator"
    )]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLFormControlsCollection)]
struct FormControlsCollectionPrototypeDeclaration {
    #[webapi(method, length = 1, enumerable, callback = collection_named_item_callback)]
    named_item: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::HTMLAllCollection, enumerable, receiver)]
struct HtmlAllCollectionPrototypeDeclaration {
    #[webapi(accessor_property, getter = html_all_length_getter)]
    length: (),
    #[webapi(method, length = 0, callback = html_all_item_callback)]
    item: (),
    #[webapi(method, length = 1, callback = html_all_named_item_callback)]
    named_item: (),
    #[webapi(intrinsic_data_property = v8::Intrinsic::ArrayProtoValues, symbol = "iterator")]
    iterator: (),
}

#[derive(crate::webidl::WebIdlArgs)]
#[webidl(prefix = "HTMLAllCollection.namedItem")]
struct HtmlAllNamedItemArgs {
    #[webidl(required)]
    name: String,
}

/// 读取两种 DDA 工厂共享的私有查找状态；scope/receiver 为作用域和实例，返回状态或 None，无新增错误，仅由已验证品牌的原型回调使用。
fn html_all_data<'s>(scope: &mut v8::PinScope<'s, '_>, receiver: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Object>> {
    get_private_value(scope, receiver, HTML_ALL_DATA_SLOT).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

/// 从原生集合状态读取长度；参数为作用域/回调/返回槽，返回长度，状态缺失抛 TypeError；DDA shell 不再保存公开 length 副本。
fn html_all_length_getter<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let items = html_all_data(scope, args.this()).and_then(|data| data.get(scope, crate::util::v8str(scope, "items").into())).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok());
    match items { Some(items) => rv.set_uint32(items.length()), None => throw_type_error(scope, "Illegal invocation") }
}

/// 按名称或下标读取 DDA 项；参数为作用域/标准参数/返回槽，返回匹配项或 null，字符串转换错误原样传播；数字与命名项不靠原型成员副本实现。
fn html_all_item_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(data) = html_all_data(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return; };
    if args.length() == 0 || args.get(0).is_undefined() { rv.set_null(); return; }
    let Some(name) = callback_arg_string(scope, &args, 0) else { return; };
    let value = if let Some(index) = array_index_property_name(&name) {
        data.get(scope, crate::util::v8str(scope, "items").into()).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok()).and_then(|items| items.get_index(scope, index))
    } else {
        html_all_named_value(scope, data, &name)
    };
    rv.set(value.filter(|value| !value.is_null_or_undefined()).unwrap_or_else(|| v8::null(scope).into()));
}

/// 按命名属性查找并保留同名多元素集合语义；参数为作用域/必需名称/返回槽，返回元素或集合或 null，参数转换抛 WebIDL 错误；品牌由声明校验。
fn html_all_named_item_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) {
    let Some(data) = html_all_data(scope, args.this()) else { throw_type_error(scope, "Illegal invocation"); return; };
    let Some(parsed) = crate::webidl::parse_args::<HtmlAllNamedItemArgs>(scope, &args) else { return; };
    rv.set(html_all_named_value(scope, data, &parsed.name).unwrap_or_else(|| v8::null(scope).into()));
}

/// 共享实时与detached工厂的命名数据，避免重建字典；scope/data/name 为作用域、私有数据和名称，返回元素/新集合或 None，无新增错误，不从公开 receiver 属性反查。
fn html_all_named_value<'s>(scope: &mut v8::PinScope<'s, '_>, data: v8::Local<'s, v8::Object>, name: &str) -> Option<v8::Local<'s, v8::Value>> {
    let named = data.get(scope, crate::util::v8str(scope, "named").into()).and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let key = v8_string(scope, name)?;
    let value = named.get(scope, key.into()).filter(|value| !value.is_null_or_undefined())?;
    if is_document_all_named_collection_value(scope, value) { build_fresh_document_all_named_collection_value(scope, value) } else { Some(value) }
}

/// Build a static NodeList wrapper from a slice of DOM handles.
pub(in crate::native_bridge) fn build_node_list_from_handles<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handles: &[DomHandle],
) -> v8::Local<'s, v8::Object> {
    if handles.len() <= STATIC_HANDLE_NODE_LIST_EAGER_LIMIT {
        let values = handles
            .iter()
            .copied()
            .map(|handle| {
                let value = wrapped_handle_value(scope, runtime_ptr, handle).unwrap_or_else(|| {
                    panic!("failed to materialize static NodeList handle `{handle:?}`")
                });
                v8::Global::new(scope, value)
            })
            .collect::<Vec<_>>();
        return build_collection_wrapper(scope, runtime_ptr, &values, CollectionKind::NodeList);
    }
    build_static_handle_node_list_wrapper(scope, runtime_ptr, handles)
}

/// Build a live NodeList or HTMLCollection wrapper for a DOM node query.
pub(in crate::native_bridge) fn build_live_collection_for_node<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    root: DomHandle,
    collection_kind: CollectionKind,
    query_kind: LiveCollectionQueryKind,
    query: Option<String>,
    include_root: bool,
) -> v8::Local<'s, v8::Object> {
    let tag_name_html_document = (query_kind == LiveCollectionQueryKind::TagName).then(|| {
        unsafe { &*runtime_ptr }
            .dom_host()
            .node_document_is_html_document(root)
            .unwrap_or(false)
    });
    build_live_collection_wrapper(
        scope,
        runtime_ptr,
        LiveCollectionDescriptor {
            collection_kind,
            query_kind,
            root,
            query,
            include_root,
            tag_name_html_document,
            resolution_cache: Default::default(),
        },
    )
}

pub(in crate::native_bridge) fn build_live_html_children_collection_for_node<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    root: DomHandle,
) -> v8::Local<'s, v8::Object> {
    build_live_collection_for_node(
        scope,
        runtime_ptr,
        root,
        CollectionKind::HtmlCollection,
        LiveCollectionQueryKind::Children,
        None,
        false,
    )
}

pub(in crate::native_bridge) fn build_live_child_node_list_for_node<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    root: DomHandle,
) -> v8::Local<'s, v8::Object> {
    build_live_collection_for_node(
        scope,
        runtime_ptr,
        root,
        CollectionKind::NodeList,
        LiveCollectionQueryKind::ChildNodes,
        None,
        false,
    )
}

/// Build a static collection (NodeList / HTMLCollection) V8 object from pre-resolved values.
pub(in crate::native_bridge) fn build_collection_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    items: &[v8::Global<v8::Value>],
    kind: CollectionKind,
) -> v8::Local<'s, v8::Object> {
    let template = {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut().collection_wrapper_template()
    };
    let wrapper = template
        .new_instance(scope)
        .expect("failed to instantiate static collection wrapper");
    let runtime_external = v8::External::new(scope, runtime_ptr as *mut c_void);
    assert!(
        wrapper.set_internal_field(0, runtime_external.into()),
        "static collection wrapper must expose its runtime field"
    );
    let kind_tag = match kind {
        CollectionKind::NodeList => -2.0,
        CollectionKind::HtmlCollection => -3.0,
        CollectionKind::FormControlsCollection => -4.0,
        CollectionKind::OptionsCollection => -5.0,
        CollectionKind::RadioNodeList => -6.0,
    };
    assert!(
        wrapper.set_internal_field(1, v8::Number::new(scope, kind_tag).into()),
        "static collection wrapper must expose its kind field"
    );
    set_collection_prototype(scope, wrapper, kind);

    let length = items.len();
    assert!(
        wrapper.set_internal_field(
            STATIC_COLLECTION_LENGTH_INTERNAL_FIELD,
            v8::Number::new(scope, length as f64).into(),
        ),
        "static collection wrapper must expose its length field"
    );
    for (index, item_global) in items.iter().enumerate() {
        let item = v8::Local::new(scope, item_global);
        assert!(
            wrapper
                .set_index(scope, index as u32, item)
                .is_some_and(|updated| updated),
            "failed to install static collection index `{index}`"
        );
        if matches!(
            kind,
            CollectionKind::HtmlCollection
                | CollectionKind::FormControlsCollection
                | CollectionKind::OptionsCollection
        ) {
            define_html_collection_named_properties(scope, wrapper, item);
        }
    }

    set_private_value(
        scope,
        wrapper,
        STATIC_COLLECTION_LENGTH_SLOT,
        v8::Number::new(scope, length as f64).into(),
    );
    wrapper
}

pub(crate) fn build_static_handle_node_list_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    handles: &[DomHandle],
) -> v8::Local<'s, v8::Object> {
    let template = {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut()
            .static_handle_node_list_wrapper_template()
    };
    let wrapper = template
        .new_instance(scope)
        .expect("failed to instantiate handle-backed static NodeList wrapper");
    let runtime_external = v8::External::new(scope, runtime_ptr as *mut c_void);
    assert!(
        wrapper.set_internal_field(0, runtime_external.into()),
        "handle-backed static NodeList must expose its runtime field"
    );
    assert!(
        wrapper.set_internal_field(1, v8::Number::new(scope, -2.0).into()),
        "handle-backed static NodeList must expose its kind field"
    );
    assert!(
        wrapper.set_internal_field(
            STATIC_COLLECTION_LENGTH_INTERNAL_FIELD,
            v8::Number::new(scope, handles.len() as f64).into(),
        ),
        "handle-backed static NodeList must expose its length field"
    );
    set_collection_prototype(scope, wrapper, CollectionKind::NodeList);

    let collections = {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut().static_handle_collection_store()
    };
    let collection_id = collections.borrow_mut().register(handles.to_vec());
    // Mutation records create short-lived snapshots frequently. Release the
    // native handle vector when its wrapper dies, without retaining the host.
    crate::v8_finalizer::track_context_owned_v8_finalizer(scope, wrapper, move || {
        collections.borrow_mut().remove(collection_id);
    });
    assert!(
        wrapper.set_internal_field(
            STATIC_HANDLE_COLLECTION_ID_INTERNAL_FIELD,
            v8::Number::new(scope, collection_id as f64).into(),
        ),
        "handle-backed static NodeList must expose its collection id field"
    );
    set_private_value(
        scope,
        wrapper,
        STATIC_COLLECTION_LENGTH_SLOT,
        v8::Number::new(scope, handles.len() as f64).into(),
    );
    wrapper
}

/// Build a live-resolving NodeList or HTMLCollection V8 object (queries DOM on each access).
pub(in crate::native_bridge) fn build_live_collection_wrapper_for_receiver<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    receiver: v8::Local<'_, v8::Object>,
    descriptor: LiveCollectionDescriptor,
) -> Option<v8::Local<'s, v8::Object>> {
    let context = receiver.get_creation_context(scope)?;
    let scope = &mut v8::ContextScope::new(scope, context);
    Some(build_live_collection_wrapper(
        scope,
        runtime_ptr,
        descriptor,
    ))
}

/// Build a live collection in the current realm, preserving that realm's cache.
pub(in crate::native_bridge) fn build_live_collection_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    descriptor: LiveCollectionDescriptor,
) -> v8::Local<'s, v8::Object> {
    {
        let host = unsafe { &mut *runtime_ptr };
        if let Some(wrapper) = host
            .native_bridge_mut()
            .cached_live_collection_wrapper(scope, &descriptor)
        {
            return wrapper;
        }
    }

    let collection_id = {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut()
            .register_live_collection(descriptor.clone())
    };
    let wrapper = instantiate_live_collection_wrapper(
        scope,
        runtime_ptr,
        collection_id,
        descriptor.collection_kind,
    );
    {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut()
            .cache_live_collection_wrapper(scope, descriptor, wrapper);
    }
    wrapper
}

fn instantiate_live_collection_wrapper<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    runtime_ptr: *mut JsContextHost,
    collection_id: u32,
    collection_kind: CollectionKind,
) -> v8::Local<'s, v8::Object> {
    let template = {
        let host = unsafe { &mut *runtime_ptr };
        host.native_bridge_mut().live_collection_wrapper_template()
    };
    let wrapper = template
        .new_instance(scope)
        .expect("failed to instantiate live collection wrapper");
    let runtime_external = v8::External::new(scope, runtime_ptr as *mut c_void);
    assert!(
        wrapper.set_internal_field(0, runtime_external.into()),
        "live collection wrapper must expose its runtime field"
    );
    assert!(
        wrapper.set_internal_field(1, v8::Number::new(scope, collection_id as f64).into()),
        "live collection wrapper must expose its descriptor id field"
    );
    set_collection_prototype(scope, wrapper, collection_kind);
    wrapper
}

fn document_all_named_collection_parts(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> Option<(*mut JsContextHost, u32)> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    let (runtime_ptr, descriptor) = live_collection_descriptor_from_object(scope, object).ok()?;
    if descriptor.collection_kind != CollectionKind::HtmlCollection
        || descriptor.query_kind != LiveCollectionQueryKind::DocumentAllNamedItems
    {
        return None;
    }
    Some((runtime_ptr, object_collection_id(scope, object).ok()?))
}

pub(in crate::native_bridge) fn is_document_all_named_collection_value(
    scope: &mut v8::PinScope<'_, '_>,
    value: v8::Local<'_, v8::Value>,
) -> bool {
    document_all_named_collection_parts(scope, value).is_some()
}

pub(in crate::native_bridge) fn build_fresh_document_all_named_collection_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<v8::Local<'s, v8::Value>> {
    let (runtime_ptr, collection_id) = document_all_named_collection_parts(scope, value)?;
    Some(
        instantiate_live_collection_wrapper(
            scope,
            runtime_ptr,
            collection_id,
            CollectionKind::HtmlCollection,
        )
        .into(),
    )
}

fn define_html_collection_named_properties(
    scope: &mut v8::PinScope<'_, '_>,
    wrapper: v8::Local<'_, v8::Object>,
    value: v8::Local<'_, v8::Value>,
) {
    let Ok(item) = v8::Local::<v8::Object>::try_from(value) else {
        return;
    };

    for attribute_name in ["id", "name"] {
        let Some(key_text) = element_attribute_for_object(scope, item, attribute_name) else {
            continue;
        };
        if key_text.is_empty() {
            continue;
        }
        let Some(key) = v8_string(scope, &key_text) else {
            continue;
        };
        if wrapper
            .get(scope, key.into())
            .is_some_and(|existing| !existing.is_null_or_undefined())
        {
            continue;
        }
        let _ =
            wrapper.define_own_property(scope, key.into(), value, v8::PropertyAttribute::DONT_ENUM);
    }
}

fn set_collection_prototype<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    wrapper: v8::Local<'s, v8::Object>,
    kind: CollectionKind,
) {
    initialize_collection_identity(scope, wrapper, kind);
    let prototype_name = collection_interface_name(kind);
    set_named_constructor_prototype(scope, wrapper, prototype_name);
}

pub(crate) fn install_collection_template_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    let prototype = template.prototype_template(scope);
    match interface_name {
        "NodeList" => {
            NodeListPrototypeMembersDeclaration::initialize_prototype_template(scope, prototype)
        }
        "HTMLCollection" => {
            HtmlCollectionPrototypeMembersDeclaration::initialize_prototype_template(
                scope, prototype,
            )
        }
        "HTMLFormControlsCollection" => {
            FormControlsCollectionPrototypeDeclaration::initialize_prototype_template(
                scope, prototype,
            )
        }
        "HTMLOptionsCollection" => {
            OptionsCollectionPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "RadioNodeList" => {
            RadioNodeListPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        "HTMLAllCollection" => {
            HtmlAllCollectionPrototypeDeclaration::initialize_prototype_template(scope, prototype)
        }
        _ => {}
    }
}

fn node_list_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    collection_length_getter_for(scope, args, rv, is_node_list_kind);
}

fn html_collection_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    collection_length_getter_for(scope, args, rv, is_html_collection_kind);
}

fn options_collection_length_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    rv: v8::ReturnValue<'_, v8::Value>,
) {
    collection_length_getter_for(scope, args, rv, |kind| {
        kind == CollectionKind::OptionsCollection
    });
}

/// 用 `accepts` 校验 `args` 的原生集合品牌，在 `scope` 中向 `rv` 写入长度，非法调用抛 TypeError。
fn collection_length_getter_for<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
    accepts: impl FnOnce(CollectionKind) -> bool,
) {
    let receiver = args.this();
    let Some(kind) = collection_kind_from_object(scope, receiver) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    if !accepts(kind) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let Some(length) = native_collection_length(scope, receiver) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(length);
}

/// 从 `scope` 中已验证品牌的 `object` 读取原生长度，状态缺失时返回 `None`，不读取公开属性。
fn native_collection_length<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Value>> {
    if let Some(length) = static_collection_length_from_internal_field(scope, object) {
        return Some(length.into());
    }
    let length = if let Ok((runtime_ptr, descriptor)) =
        live_collection_descriptor_from_object(scope, object)
    {
        descriptor.resolve(unsafe { &*runtime_ptr }).len()
    } else {
        get_private_value(scope, object, STATIC_COLLECTION_LENGTH_SLOT)
            .and_then(|value| value.number_value(scope))
            .filter(|value| value.is_finite() && *value >= 0.0)? as usize
    };
    Some(v8::Number::new(scope, length as f64).into())
}

/// 在 `scope` 中读取 `object` 工厂写入的不变长度，避免 getter 重建数值。字段缺失或类型不符时返回 `None`。
fn static_collection_length_from_internal_field<'s>(
    scope: &v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Number>> {
    let value = object.get_internal_field(scope, STATIC_COLLECTION_LENGTH_INTERNAL_FIELD)?;
    v8::Local::<v8::Number>::try_from(value).ok()
}
