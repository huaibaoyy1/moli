use super::*;

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::IntersectionObserverEntry)]
struct IntersectionObserverEntryDeclaration<'scope> {
    #[webapi(slot = "__moliIntersectionEntryTarget")]
    target: v8::Local<'scope, v8::Value>,
    #[webapi(slot = "__moliIntersectionEntryIntersecting")]
    is_intersecting: bool,
    #[webapi(slot = "__moliIntersectionEntryVisible")]
    is_visible: bool,
    #[webapi(slot = "__moliIntersectionEntryRatio")]
    intersection_ratio: f64,
    #[webapi(slot = "__moliIntersectionEntryBoundingRect")]
    bounding_client_rect: v8::Local<'scope, v8::Value>,
    #[webapi(slot = "__moliIntersectionEntryIntersectionRect")]
    intersection_rect: v8::Local<'scope, v8::Value>,
    #[webapi(slot = "__moliIntersectionEntryRootBounds")]
    root_bounds: v8::Local<'scope, v8::Value>,
    #[webapi(slot = "__moliIntersectionEntryTime")]
    time: f64,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IntersectionObserver, enumerable, receiver)]
struct IntersectionObserverPrototypeAccessorsDeclaration {
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 0))]
    root: (),
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 1))]
    root_margin: (),
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 2))]
    scroll_margin: (),
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 3))]
    thresholds: (),
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 4))]
    delay: (),
    #[webapi(accessor_property, getter = intersection_observer_attribute_getter_callback, data = callback_data_index_value(scope, 5))]
    track_visibility: (),
}

#[derive(WebApiFunctionTemplate)]
#[webapi(
    interface = web_api_interfaces::IntersectionObserverEntry,
    enumerable,
    receiver
)]
struct IntersectionObserverEntryPrototypeAccessorsDeclaration {
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 0))]
    time: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 1))]
    root_bounds: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 2))]
    bounding_client_rect: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 3))]
    intersection_rect: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 4))]
    is_intersecting: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 5))]
    is_visible: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 6))]
    intersection_ratio: (),
    #[webapi(accessor_property, getter = intersection_observer_entry_attribute_getter_callback, data = callback_data_index_value(scope, 7))]
    target: (),
}

pub(crate) fn intersection_observer_entry_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(
            scope,
            "Failed to construct 'IntersectionObserverEntry': Please use the 'new' operator.",
        );
        return;
    }
    let Some(init) = args.get(0).to_object(scope) else {
        throw_type_error(
            scope,
            "Failed to construct 'IntersectionObserverEntry': 1 argument required.",
        );
        return;
    };
    initialize_intersection_observer_entry_from_init(scope, args.this(), init);
    rv.set(args.this().into());
}

pub(crate) fn install_intersection_observer_template_accessors<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
    interface_name: &str,
) {
    // Keep both observer objects and delivered entry objects shaped like the
    // WebIDL surface: sites feature-detect with `"intersectionRatio" in
    // IntersectionObserverEntry.prototype`, while the actual values live on
    // each immutable entry instance.
    let prototype = template.prototype_template(scope);
    match interface_name {
        "IntersectionObserver" => {
            IntersectionObserverPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        "IntersectionObserverEntry" => {
            IntersectionObserverEntryPrototypeAccessorsDeclaration::initialize_prototype_template(
                scope, prototype,
            );
        }
        _ => {}
    }
}

pub(super) fn invoke_intersection_deliveries<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    deliveries: Vec<IntersectionObserverDelivery<'s>>,
) {
    for delivery in deliveries {
        if !delivery.callback.is_current(unsafe { &*host_ptr }) {
            continue;
        }
        let entries =
            build_intersection_entries_array(scope, host_ptr, &delivery.options, &delivery.entries);
        let observer_value: v8::Local<'_, v8::Value> = delivery.observer.into();
        match delivery.callback.invoke(
            scope,
            host_ptr,
            "IntersectionObserver callback",
            observer_value,
            &[entries.into(), observer_value],
        ) {
            WindowWebIdlCallbackFunctionOutcome::Threw(report) => {
                report_event_callback_exception(
                    scope,
                    host_ptr,
                    "intersectionobserver",
                    delivery.callback.relevant_identity(),
                    None,
                    &report,
                );
            }
            WindowWebIdlCallbackFunctionOutcome::Returned
            | WindowWebIdlCallbackFunctionOutcome::Retired => {}
        }
    }
}

pub(crate) fn intersection_observer_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    if !args.is_construct_call() {
        throw_type_error(
            scope,
            "Failed to construct 'IntersectionObserver': Please use the 'new' operator.",
        );
        return;
    }
    let Some(parsed) = webidl::parse_args::<IntersectionObserverConstructorArgs>(scope, &args)
    else {
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    let options = match parse_intersection_observer_options(scope, parsed.options, |root| {
        dom_access::is_intersection_root(host_ptr, root)
    }) {
        Ok(options) => options,
        Err(IntersectionObserverOptionsError::Range(message)) => {
            throw_range_error(scope, message);
            return;
        }
        Err(IntersectionObserverOptionsError::Type(message)) => {
            throw_type_error(scope, &message);
            return;
        }
        Err(IntersectionObserverOptionsError::WebIdl(error)) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };
    if define_intersection_observer_slots(scope, host_ptr, args.this(), &options).is_none() {
        return;
    }
    dom_access::init_intersection_observer(scope, host_ptr, args.this(), parsed.callback, options);
    rv.set(args.this().into());
}

pub(crate) fn intersection_observer_observe_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(target) = crate::native_bridge::branded_node_handle(
        scope,
        args.get(0),
        web_api_interfaces::Element::DESCRIPTOR,
    ) else {
        throw_type_error(
            scope,
            "Failed to execute 'observe' on 'IntersectionObserver': parameter 1 is not of type 'Element'.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    if !dom_access::observe_intersection_target(scope, host_ptr, args.this(), target) {
        throw_type_error(
            scope,
            "Failed to execute 'observe' on 'IntersectionObserver': parameter 1 is not of type 'Element'.",
        );
        return;
    }
    rv.set_undefined();
}

pub(crate) fn intersection_observer_unobserve_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(target) = crate::native_bridge::branded_node_handle(
        scope,
        args.get(0),
        web_api_interfaces::Element::DESCRIPTOR,
    ) else {
        throw_type_error(
            scope,
            "Failed to execute 'unobserve' on 'IntersectionObserver': parameter 1 is not of type 'Element'.",
        );
        return;
    };
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    if !dom_access::unobserve_intersection_target(scope, host_ptr, args.this(), target) {
        throw_type_error(
            scope,
            "Failed to execute 'unobserve' on 'IntersectionObserver': parameter 1 is not of type 'Element'.",
        );
        return;
    }
    rv.set_undefined();
}

pub(crate) fn intersection_observer_disconnect_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set_undefined();
        return;
    };
    dom_access::disconnect_intersection_observer(scope, host_ptr, args.this());
    rv.set_undefined();
}

pub(crate) fn intersection_observer_take_records_callback(
    scope: &mut v8::PinScope<'_, '_>,
    args: v8::FunctionCallbackArguments<'_>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    };
    let Some(entries) = dom_access::take_intersection_records(scope, host_ptr, args.this()) else {
        rv.set(v8::Array::new(scope, 0).into());
        return;
    };
    rv.set(entries.into());
}


pub(super) fn build_intersection_entries_array<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    options: &IntersectionObserverOptions,
    entries: &[QueuedIntersectionEntry],
) -> v8::Local<'s, v8::Array> {
    let values = entries
        .iter()
        .copied()
        .map(|entry| {
            build_intersection_entry_object(scope, host_ptr, options, entry)
                .map(v8::Local::<v8::Value>::from)
                .unwrap_or_else(|| v8::null(scope).into())
        })
        .collect::<Vec<_>>();
    serialize_v8_array(scope, values.as_slice()).unwrap_or_else(|| v8::Array::new(scope, 0))
}

fn build_intersection_entry_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    options: &IntersectionObserverOptions,
    entry: QueuedIntersectionEntry,
) -> Option<v8::Local<'s, v8::Object>> {
    let target = entry.target;
    let target_wrapper = wrap_node_handle(scope, host_ptr, target)?;
    let metrics = entry.metrics;
    let ratio = metrics.ratio;
    let is_intersecting = metrics.is_intersecting;
    let target_rect = metrics.target_rect;
    let root_rect = metrics.root_rect;
    let intersection_rect = metrics.intersection_rect;
    let bounding_client_rect = target_rect.to_object(scope);
    let intersection_rect = intersection_rect.to_object(scope);
    let root_bounds = root_rect.to_object(scope);
    IntersectionObserverEntryDeclaration {
        target: target_wrapper.into(),
        is_intersecting,
        is_visible: options.track_visibility && is_intersecting,
        intersection_ratio: ratio,
        bounding_client_rect: bounding_client_rect.into(),
        intersection_rect: intersection_rect.into(),
        root_bounds: root_bounds.into(),
        time: entry.time,
    }
    .bind(scope)
    .ok()
}

fn initialize_intersection_observer_entry_from_init<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    init: v8::Local<'s, v8::Object>,
) {
    let value = |scope: &mut v8::PinScope<'s, '_>, name: &'static str| {
        init.get(scope, v8str(scope, name).into())
            .unwrap_or_else(|| v8::undefined(scope).into())
    };
    let time = value(scope, "time").number_value(scope).unwrap_or(0.0);
    let root_bounds = value(scope, "rootBounds");
    let bounding_client_rect = value(scope, "boundingClientRect");
    let intersection_rect = value(scope, "intersectionRect");
    let target = value(scope, "target");
    let is_intersecting = value(scope, "isIntersecting").boolean_value(scope);
    let is_visible = value(scope, "isVisible").boolean_value(scope);
    let ratio = value(scope, "intersectionRatio")
        .number_value(scope)
        .unwrap_or(0.0);

    let _ = IntersectionObserverEntryDeclaration {
        time,
        root_bounds,
        bounding_client_rect,
        intersection_rect,
        target,
        is_intersecting,
        is_visible,
        intersection_ratio: ratio,
    }
    .initialize(scope, object);
}

pub(super) fn create_rect_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> v8::Local<'s, v8::Object> {
    build_dom_rect_object(scope, x, y, width, height)
}

pub(super) fn wrap_node_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    host_ptr: *mut JsContextHost,
    handle: NativeNodeId,
) -> Option<v8::Local<'s, v8::Object>> {
    wrapped_handle_value(scope, host_ptr, handle)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}


enum IntersectionObserverOptionsError {
    Type(String),
    WebIdl(webidl::WebIdlError),
    Range(&'static str),
}

pub(super) fn intersection_observer_root_member<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    member: &'static str,
) -> Result<Option<NativeNodeId>, webidl::WebIdlError> {
    let Some(value) = webidl::legacy_optional_member::<v8::Local<'s, v8::Value>>(
        scope,
        object,
        member,
        webidl::Context::member("IntersectionObserverInit", member),
    )?
    else {
        return Ok(None);
    };
    let root = crate::native_bridge::branded_node_handle(
        scope,
        value,
        web_api_interfaces::Node::DESCRIPTOR,
    )
    .ok_or_else(|| {
        webidl::WebIdlError::custom_message(
            "Failed to construct 'IntersectionObserver': root is not a Node.",
        )
    })?;
    let valid = context_host_ptr_from_global_bridge(scope)
        .is_some_and(|host_ptr| dom_access::is_intersection_root(host_ptr, root));
    if !valid {
        return Err(webidl::WebIdlError::custom_message(
            "Failed to construct 'IntersectionObserver': root must be an Element or Document.",
        ));
    }
    Ok(Some(root))
}

fn parse_intersection_observer_options<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: Option<v8::Local<'s, v8::Value>>,
    mut root_is_valid: impl FnMut(NativeNodeId) -> bool,
) -> Result<IntersectionObserverOptions, IntersectionObserverOptionsError> {
    let Some(value) = value else {
        return Ok(IntersectionObserverOptions::default());
    };
    let init = match webidl::parse_dictionary::<IntersectionObserverInitMembers>(
        scope,
        value,
        webidl::Context::argument("IntersectionObserver", 2),
    ) {
        Ok(Some(init)) => init,
        Ok(None) => return Ok(IntersectionObserverOptions::default()),
        Err(error) => return Err(IntersectionObserverOptionsError::WebIdl(error)),
    };

    let mut options = IntersectionObserverOptions::default();
    if let Some(root) = init.root {
        if !root_is_valid(root) {
            return Err(IntersectionObserverOptionsError::Type(
                "Failed to construct 'IntersectionObserver': root must be an Element or Document."
                    .to_owned(),
            ));
        }
        options.root = Some(root);
    }

    options.root_margin = normalize_root_margin(&init.root_margin).ok_or_else(|| {
        IntersectionObserverOptionsError::Type(
            "Failed to construct 'IntersectionObserver': rootMargin must be specified in pixels or percent.".to_owned(),
        )
    })?;
    options.scroll_margin = normalize_root_margin(&init.scroll_margin).ok_or_else(|| {
        IntersectionObserverOptionsError::Type(
            "Failed to construct 'IntersectionObserver': scrollMargin must contain 1 to 4 px or percentage values.".to_owned(),
        )
    })?;

    if let Some(thresholds) = threshold_option(scope, init.threshold)? {
        options.thresholds = thresholds;
    }
    options.delay = init.delay;
    options.track_visibility = init.track_visibility;
    if options.track_visibility && options.delay < 100 {
        options.delay = 100;
    }

    Ok(options)
}

pub(super) fn bool_option(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> bool {
    let Some(key) = v8_string(scope, key) else {
        return false;
    };
    object
        .get(scope, key.into())
        .is_some_and(|value| value.boolean_value(scope))
}

fn threshold_option<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: Option<v8::Local<'s, v8::Value>>,
) -> Result<Option<Vec<f64>>, IntersectionObserverOptionsError> {
    let Some(value) = value else { return Ok(None) };

    let mut thresholds = if value.is_object() {
        webidl::convert::<webidl::Sequence<webidl::Double>>(
            scope,
            value,
            webidl::Context::member("IntersectionObserverInit", "threshold"),
        )
        .map_err(IntersectionObserverOptionsError::WebIdl)?
        .0
        .into_iter()
        .map(|value| validate_intersection_threshold(value.0))
        .collect::<Result<Vec<_>, _>>()?
    } else {
        vec![threshold_number(scope, value)?]
    };
    thresholds.sort_by(|left, right| left.partial_cmp(right).unwrap_or(Ordering::Equal));
    if thresholds.is_empty() {
        thresholds.push(0.0);
    }
    Ok(Some(thresholds))
}

fn threshold_number<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Result<f64, IntersectionObserverOptionsError> {
    let Some(number) = value.number_value(scope) else {
        return Err(IntersectionObserverOptionsError::Type(
            "Failed to construct 'IntersectionObserver': Threshold values must be numbers between 0 and 1".to_owned(),
        ));
    };
    validate_intersection_threshold(number)
}

fn validate_intersection_threshold(number: f64) -> Result<f64, IntersectionObserverOptionsError> {
    if !number.is_finite() || !(0.0..=1.0).contains(&number) {
        return Err(IntersectionObserverOptionsError::Range(
            "Failed to construct 'IntersectionObserver': Threshold values must be numbers between 0 and 1",
        ));
    }
    Ok(number)
}

pub(super) fn string_set_option(
    scope: &mut v8::PinScope<'_, '_>,
    object: v8::Local<'_, v8::Object>,
    key: &str,
) -> Option<HashSet<String>> {
    let key = v8_string(scope, key)?;
    let value = object.get(scope, key.into())?;
    let array = v8::Local::<v8::Array>::try_from(value).ok()?;
    let mut result = HashSet::new();
    for index in 0..array.length() {
        let entry = array.get_index(scope, index)?;
        let text = entry.to_string(scope)?.to_rust_string_lossy(scope);
        result.insert(text);
    }
    Some(result)
}

fn define_intersection_observer_slots(
    scope: &mut v8::PinScope<'_, '_>,
    host_ptr: *mut JsContextHost,
    observer: v8::Local<'_, v8::Object>,
    options: &IntersectionObserverOptions,
) -> Option<()> {
    let root_value = options
        .root
        .and_then(|handle| wrap_node_handle(scope, host_ptr, handle))
        .map(v8::Local::<v8::Value>::from)
        .unwrap_or_else(|| v8::null(scope).into());
    set_private_value(scope, observer, INTERSECTION_OBSERVER_ROOT_SLOT, root_value);
    if let Some(root_margin) = v8_string(scope, &options.root_margin) {
        set_private_value(
            scope,
            observer,
            INTERSECTION_OBSERVER_ROOT_MARGIN_SLOT,
            root_margin.into(),
        );
    }
    if let Some(scroll_margin) = v8_string(scope, &options.scroll_margin) {
        set_private_value(
            scope,
            observer,
            INTERSECTION_OBSERVER_SCROLL_MARGIN_SLOT,
            scroll_margin.into(),
        );
    }
    let thresholds = crate::util::serialize_v8_array(scope, options.thresholds.as_slice())?;
    if thresholds.set_integrity_level(scope, v8::IntegrityLevel::Frozen) != Some(true) {
        return None;
    }
    set_private_value(
        scope,
        observer,
        INTERSECTION_OBSERVER_THRESHOLDS_SLOT,
        thresholds.into(),
    );
    set_private_value(
        scope,
        observer,
        INTERSECTION_OBSERVER_DELAY_SLOT,
        v8::Integer::new(scope, options.delay).into(),
    );
    set_private_value(
        scope,
        observer,
        INTERSECTION_OBSERVER_TRACK_VISIBILITY_SLOT,
        v8::Boolean::new(scope, options.track_visibility).into(),
    );
    Some(())
}

fn intersection_observer_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = callback_data_item(
        scope,
        &args,
        INTERSECTION_OBSERVER_ATTRIBUTE_NAMES,
        "IntersectionObserver attribute names",
    ) else {
        rv.set_undefined();
        return;
    };
    let slot = match name {
        "root" => INTERSECTION_OBSERVER_ROOT_SLOT,
        "rootMargin" => INTERSECTION_OBSERVER_ROOT_MARGIN_SLOT,
        "scrollMargin" => INTERSECTION_OBSERVER_SCROLL_MARGIN_SLOT,
        "thresholds" => INTERSECTION_OBSERVER_THRESHOLDS_SLOT,
        "delay" => INTERSECTION_OBSERVER_DELAY_SLOT,
        "trackVisibility" => INTERSECTION_OBSERVER_TRACK_VISIBILITY_SLOT,
        _ => {
            rv.set_undefined();
            return;
        }
    };
    rv.set(
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into()),
    );
}

fn intersection_observer_entry_attribute_getter_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(slot) = callback_data_item(
        scope,
        &args,
        INTERSECTION_OBSERVER_ENTRY_ATTRIBUTE_SLOTS,
        "IntersectionObserverEntry attribute slots",
    ) else {
        rv.set_undefined();
        return;
    };
    let value =
        get_private_value(scope, args.this(), slot).unwrap_or_else(|| v8::undefined(scope).into());
    rv.set(value);
}

const INTERSECTION_OBSERVER_ATTRIBUTE_NAMES: &[&str] = &[
    "root",
    "rootMargin",
    "scrollMargin",
    "thresholds",
    "delay",
    "trackVisibility",
];

const INTERSECTION_OBSERVER_ENTRY_ATTRIBUTE_SLOTS: &[&str] = &[
    "__moliIntersectionEntryTime",
    "__moliIntersectionEntryRootBounds",
    "__moliIntersectionEntryBoundingRect",
    "__moliIntersectionEntryIntersectionRect",
    "__moliIntersectionEntryIntersecting",
    "__moliIntersectionEntryVisible",
    "__moliIntersectionEntryRatio",
    "__moliIntersectionEntryTarget",
];

pub(super) fn timestamp_millis() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
        * 1000.0
}

