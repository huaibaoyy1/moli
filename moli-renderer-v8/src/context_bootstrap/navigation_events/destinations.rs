fn create_navigation_destination<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    href: &str,
    same_document: bool,
    index: i32,
    state: Option<v8::Local<'s, v8::Value>>,
) -> v8::Local<'s, v8::Object> {
    NavigationDestinationDeclaration::new(
        v8::String::empty(scope),
        v8::String::empty(scope),
        v8_string(scope, href).unwrap_or_else(|| v8::String::empty(scope)),
        index as f64,
        same_document,
        state.unwrap_or_else(|| v8::null(scope).into()),
    )
    .bind(scope)
    .expect("NavigationDestination declaration should bind")
}

pub(super) fn navigation_destination_for_realm<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    destination: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let destination =
        crate::util::get_private_object(scope, destination, NAVIGATION_DESTINATION_BACKING_SLOT)
            .unwrap_or(destination);
    let context = scope.get_current_context();
    if let Some(wrapper) = super::world_wrappers::get(scope, destination, context) {
        return Some(wrapper);
    }
    let wrapper = create_navigation_destination(scope, "", false, -1, None);
    set_private_value(
        scope,
        wrapper,
        NAVIGATION_DESTINATION_BACKING_SLOT,
        destination.into(),
    );
    super::world_wrappers::insert(scope, destination, wrapper);
    Some(wrapper)
}

fn create_navigation_destination_for_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigation: v8::Local<'s, v8::Object>,
    entry: v8::Local<'s, v8::Object>,
) -> v8::Local<'s, v8::Object> {
    let url = navigation_destination_entry_string_property(scope, entry, "url").unwrap_or_default();
    let owner = runtime_window_owner(scope, navigation);
    let same_document = navigation_current_entry(scope, owner)
        .is_some_and(|current| navigation_entries_share_document(scope, current, entry));
    let state =
        clone_navigation_entry_state(scope, entry).unwrap_or_else(|| v8::undefined(scope).into());
    let destination = NavigationEntryBackedDestinationDeclaration::new(
        v8_string(scope, &url).unwrap_or_else(|| v8::String::empty(scope)),
        same_document,
        entry,
        state,
    )
    .bind(scope)
    .expect("entry-backed NavigationDestination declaration should bind");
    track_navigation_destination(scope, navigation, destination);
    destination
}

pub(super) fn refresh_navigation_destination_indexes<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigation: v8::Local<'s, v8::Object>,
    history: v8::Local<'s, v8::Object>,
) {
    let Some(destinations) =
        tracked_navigation_destinations(scope, navigation)
    else {
        return;
    };
    for index in 0..destinations.length() {
        let Some(destination) = destinations
            .get_index(scope, index)
            .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        else {
            continue;
        };
        let next_index = navigation_destination_live_index(scope, history, destination);
        set_private_value(scope, destination, DESTINATION_INDEX, v8::Number::new(scope, next_index as f64).into());
    }
}

/// 仍可能随历史变化而更新序号的导航目标；存于私有槽，网页看不到。
fn tracked_navigation_destinations<'s>(scope: &mut v8::PinScope<'s, '_>, navigation: v8::Local<'s, v8::Object>) -> Option<v8::Local<'s, v8::Array>> {
    get_private_value(scope, navigation, NAVIGATION_TRACKED_DESTINATIONS_SLOT).and_then(|value| v8::Local::<v8::Array>::try_from(value).ok())
}

fn track_navigation_destination<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    navigation: v8::Local<'s, v8::Object>,
    destination: v8::Local<'s, v8::Object>,
) {
    let destinations = tracked_navigation_destinations(scope, navigation)
        .unwrap_or_else(|| {
            let destinations = v8::Array::new(scope, 0);
            set_private_value(
                scope,
                navigation,
                NAVIGATION_TRACKED_DESTINATIONS_SLOT,
                destinations.into(),
            );
            destinations
        });
    let _ = destinations.set_own_index(scope, destinations.length(), destination.into());
}

fn navigation_destination_live_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    history: v8::Local<'s, v8::Object>,
    destination: v8::Local<'s, v8::Object>,
) -> i32 {
    let Some(destination_entry) = navigation_destination_entry(scope, destination) else {
        return -1;
    };
    let Some(entries) = history_entries(scope, history) else {
        return -1;
    };
    let Some(entry) = super::history_runtime::native::entry(scope, destination_entry) else {
        return -1;
    };
    let owner = runtime_window_owner(scope, history);
    let current_entry = super::navigation_entry::navigation_current_entry(scope, owner);
    super::navigation_projection::visible_navigation_index_for_entry(
        scope,
        &entries,
        current_entry,
        &entry,
    )
    .map_or(-1, |index| index as i32)
}

fn navigation_entry_visible_index<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
) -> Option<i32> {
    let owner = runtime_window_owner(scope, entry);
    let history = super::navigation_window::window_history_for_holder(scope, owner)?;
    let entries = history_entries(scope, history)?;
    let record = super::history_runtime::native::entry(scope, entry)?;
    let current = navigation_current_entry(scope, owner);
    super::navigation_projection::visible_navigation_index_for_entry(scope, &entries, current, &record).and_then(|index| i32::try_from(index).ok())
}

fn navigation_destination_entry<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    destination: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Object>> {
    let destination = navigation_destination_backing(scope, destination);
    get_private_value(scope, destination, NAVIGATION_DESTINATION_ENTRY_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn navigation_destination_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    destination: v8::Local<'s, v8::Object>,
) -> Option<v8::Local<'s, v8::Value>> {
    let destination =
        crate::util::get_private_object(scope, destination, NAVIGATION_DESTINATION_BACKING_SLOT)
            .unwrap_or(destination);
    get_private_value(scope, destination, NAVIGATION_DESTINATION_STATE_SLOT)
        .filter(|value| !value.is_undefined())
}

fn navigation_destination_entry_is_active<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
) -> bool {
    let owner = runtime_window_owner(scope, entry);
    navigation_document_is_active(scope, owner)
}

fn navigation_destination_key_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = navigation_destination_entry_token(scope, args.this(), "key");
    rv.set(value);
}

fn navigation_destination_id_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let value = navigation_destination_entry_token(scope, args.this(), "id");
    rv.set(value);
}

fn navigation_destination_url_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let url = navigation_destination_url(scope, args.this());
    rv.set(v8_string(scope, &url).unwrap_or_else(|| v8str(scope, "")).into());
}

/// 导航目标的地址；取自历史条目或私有槽，不经过网页可改写的 `url`。
pub(in crate::context_bootstrap) fn navigation_destination_url<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>) -> String {
    let destination = navigation_destination_backing(scope, destination);
    navigation_destination_entry(scope, destination)
        .and_then(|entry| navigation_destination_entry_string_property(scope, entry, "url"))
        .or_else(|| get_private_value(scope, destination, DESTINATION_URL).map(|url| url.to_rust_string_lossy(scope)))
        .unwrap_or_default()
}

/// 导航目标是否与当前文档相同；没有记录时返回 `None`。
fn navigation_destination_same_document<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>) -> Option<bool> {
    let destination = navigation_destination_backing(scope, destination);
    get_private_value(scope, destination, DESTINATION_SAME_DOCUMENT).map(|same| same.is_true())
}

fn navigation_destination_same_document_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let destination = navigation_destination_backing(scope, args.this());
    let value = get_private_value(scope, destination, DESTINATION_SAME_DOCUMENT)
        .unwrap_or_else(|| v8::Boolean::new(scope, false).into());
    rv.set(value);
}

fn navigation_destination_entry_token<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    destination: v8::Local<'s, v8::Object>,
    property: &'static str,
) -> v8::Local<'s, v8::Value> {
    let destination = navigation_destination_backing(scope, destination);
    let Some(entry) = navigation_destination_entry(scope, destination) else {
        let slot = if property == "key" { DESTINATION_KEY } else { DESTINATION_ID };
        return get_private_value(scope, destination, slot).unwrap_or_else(|| v8str(scope, "").into());
    };
    if !navigation_destination_entry_is_active(scope, entry) {
        return v8str(scope, "").into();
    }
    navigation_destination_entry_string_property(scope, entry, property)
        .and_then(|value| v8_string(scope, &value))
        .map(v8::Local::<v8::Value>::from)
        .unwrap_or_else(|| v8str(scope, "").into())
}

fn navigation_destination_index_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let destination = navigation_destination_backing(scope, args.this());
    let index = if let Some(entry) = navigation_destination_entry(scope, destination) {
        navigation_destination_entry_is_active(scope, entry).then(|| navigation_entry_visible_index(scope, entry)).flatten().unwrap_or(-1)
    } else {
        get_private_value(scope, destination, DESTINATION_INDEX).and_then(|value| value.int32_value(scope)).unwrap_or(-1)
    };
    rv.set(v8::Number::new(scope, index as f64).into());
}

fn navigation_destination_entry_string_property<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    entry: v8::Local<'s, v8::Object>,
    key: &'static str,
) -> Option<String> {
    match key {
        "id" => navigation_entry_id_value(scope, entry),
        "key" => navigation_entry_key_value(scope, entry),
        "url" => navigation_entry_url_value(scope, entry),
        _ => None,
    }
}

fn create_navigation_abort_signal<'s>(
    scope: &mut v8::PinScope<'s, '_>,
) -> v8::Local<'s, v8::Value> {
    crate::abort_signal_route::new_abort_signal(scope, Vec::new()).map_or_else(|| v8::null(scope).into(), Into::into)
}

fn navigation_destination_get_state_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let destination = args.this();
    let state =
        navigation_destination_state(scope, destination).unwrap_or_else(|| v8::null(scope).into());
    rv.set(structured_clone_value(scope, state).unwrap_or(state));
}

/// 获取导航目标的原生拥有者；scope/destination 为作用域及 Realm 视图，返回共享 backing，无新增异常，不能通过公开属性读取内部状态。
fn navigation_destination_backing<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>) -> v8::Local<'s, v8::Object> {
    crate::util::get_private_object(scope, destination, NAVIGATION_DESTINATION_BACKING_SLOT).unwrap_or(destination)
}

/// 更新导航目标的私有 URL；scope/destination/url 为作用域、目标和已校验地址，无返回值或新增异常；redirect 不得重新创建实例同名属性。
pub(super) fn set_navigation_destination_url<'s>(scope: &mut v8::PinScope<'s, '_>, destination: v8::Local<'s, v8::Object>, url: &str) {
    let destination = navigation_destination_backing(scope, destination);
    let value = v8_string(scope, url).unwrap_or_else(|| v8::String::empty(scope));
    set_private_value(scope, destination, DESTINATION_URL, value.into());
}
