use super::super::super::events;
use super::*;
use crate::web_api_interfaces;
use crate::webidl;
use crate::util::{throw_type_error, v8str};
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

const OLD_VERSION_SLOT: &str = "__moli_idb_event_old_version";
const DATA_LOSS_SLOT: &str = "__moli_idb_event_data_loss";
const NEW_VERSION_SLOT: &str = "__moli_idb_event_new_version";

#[derive(WebApiObject)]
#[webapi(fragment)]
struct IdbVersionChangeEventFieldsDeclaration<'scope> {
    #[webapi(slot = OLD_VERSION_SLOT)]
    old_version: u64,
    #[webapi(slot = NEW_VERSION_SLOT)]
    new_version: v8::Local<'scope, v8::Value>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::IDBVersionChangeEvent, enumerable, receiver)]
struct IdbVersionChangeEventPrototypeDeclaration {
    #[webapi(accessor_property, getter = old_version_getter)]
    old_version: (),
    #[webapi(accessor_property, getter = new_version_getter)]
    new_version: (),
    #[webapi(accessor_property, getter = data_loss_getter)]
    data_loss: (),
    #[webapi(accessor_property = "dataLossMessage", getter = data_loss_message_getter)]
    data_loss_message: (),
}

pub(in crate::context_bootstrap::indexed_db) fn install_version_change_event_template_bindings<
    's,
>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    prototype: v8::Local<'s, v8::ObjectTemplate>,
    name: &str,
) {
    if name == "IDBVersionChangeEvent" {
        IdbVersionChangeEventPrototypeDeclaration::initialize_prototype_template(scope, prototype);
    }
}

fn old_version_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = events::event_private_value(scope, args.this(), OLD_VERSION_SLOT) {
        rv.set(value);
    }
}

fn new_version_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if let Some(value) = events::event_private_value(scope, args.this(), NEW_VERSION_SLOT) {
        rv.set(value);
    }
}

fn data_loss_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !crate::web_api_interfaces::IDBVersionChangeEvent::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    let value = events::event_private_value(scope, args.this(), DATA_LOSS_SLOT).unwrap_or_else(|| v8str(scope, "none").into());
    rv.set(value);
}

fn data_loss_message_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    if !crate::web_api_interfaces::IDBVersionChangeEvent::is_instance(scope, args.this()) {
        throw_type_error(scope, "Illegal invocation");
        return;
    }
    rv.set(v8str(scope, "").into());
}

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBVersionChangeEvent")]
struct IdbVersionChangeEventConstructorArgs {
    #[webidl(required, name = "type")]
    event_type: String,
    #[webidl(index = 1, dictionary)]
    init: IdbVersionChangeEventInit,
}

#[derive(Clone, Copy, Default, webidl::WebIdlEnum)]
#[webidl(name = "IDBDataLossAmount", rename_all = "lowercase")]
enum IdbDataLossAmount {
    #[default]
    None,
    Total,
}

#[derive(Default, webidl::WebIdlDictionary)]
#[webidl(prefix = "IDBVersionChangeEventInit")]
struct IdbVersionChangeEventInit {
    // WebIDL reads inherited EventInit members first, then this dictionary's
    // members in lexicographic order. The derive preserves declaration order.
    // Chrome 读取前三项但不采用：事件始终不冒泡、不可取消、不穿过影子边界。
    #[webidl(name = "bubbles", default = false)]
    _bubbles: bool,
    #[webidl(name = "cancelable", default = false)]
    _cancelable: bool,
    #[webidl(name = "composed", default = false)]
    _composed: bool,
    #[webidl(name = "dataLoss", converter = "enum", default = IdbDataLossAmount::None)]
    data_loss: IdbDataLossAmount,
    #[webidl(nullable)]
    new_version: Option<u64>,
    #[webidl(default = 0)]
    old_version: u64,
}

pub(in crate::context_bootstrap) fn idb_version_change_event_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbVersionChangeEventConstructorArgs>(scope, &args)
    else {
        return;
    };
    let wrapper = args.this();
    let event = events::new_event_state(scope);
    if matches!(parsed.init.data_loss, IdbDataLossAmount::Total) { let total = v8str(scope, "total").into(); events::set_event_private_value(scope, event, DATA_LOSS_SLOT, total); }
    events::initialize_event_object(
        scope,
        event,
        &parsed.event_type,
        false,
        false,
    );
    events::define_event_property(
        scope,
        event,
        "composed",
        v8::Boolean::new(scope, false).into(),
    );
    IdbVersionChangeEventFieldsDeclaration::new(
        parsed.init.old_version,
        version_change_nullable_version_value(scope, parsed.init.new_version),
    )
    .initialize(scope, event)
    .expect("IDBVersionChangeEvent fields declaration should initialize");
    crate::web_api_interfaces::initialize(scope, event, "IDBVersionChangeEvent")
        .expect("IDBVersionChangeEvent brand");
    if events::initialize_event_wrapper(scope, wrapper, event).is_some() {
        rv.set(wrapper.into());
    }
}

pub(in crate::context_bootstrap::indexed_db) fn dispatch_version_change_event<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    target: v8::Local<'s, v8::Object>,
    event_type: &str,
    old_version: u64,
    new_version: Option<u64>,
) -> IdbEventOutcome {
    let state = events::new_event_state(scope);
    events::initialize_event_object(scope, state, event_type, false, false);
    IdbVersionChangeEventFieldsDeclaration::new(
        old_version,
        version_change_nullable_version_value(scope, new_version),
    )
    .initialize(scope, state)
    .expect("IDBVersionChangeEvent state");
    crate::web_api_interfaces::initialize(scope, state, "IDBVersionChangeEvent")
        .expect("IDBVersionChangeEvent brand");
    let Some(event) = events::new_event_wrapper(scope, state) else {
        return IdbEventOutcome { canceled: false, threw: false };
    };
    events::mark_event_trusted(scope, event);
    dispatch_idb_event_object(scope, target, event_type, event)
}

fn version_change_nullable_version_value<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    version: Option<u64>,
) -> v8::Local<'s, v8::Value> {
    version
        .map(|value| v8::Number::new(scope, value as f64).into())
        .unwrap_or_else(|| v8::null(scope).into())
}
