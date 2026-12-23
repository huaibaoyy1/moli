use super::*;
use crate::content_security_policy::TrustedTypesForScriptRequirements;
use crate::util::{get_private_value, set_private_value};
use crate::web_api_interfaces;
use crate::webidl;
use moli_webapi_declare::{WebApiFunctionTemplate, WebApiObject};

mod policy_callbacks;
mod realm_state;

use policy_callbacks::{
    TrustedTypePolicyCallbackOutcome, invoke_policy_callback, parse_policy_callback_carriers,
};

#[cfg(test)]
pub(crate) use realm_state::trusted_types_lazy_state_materialized;

const TRUSTED_TYPE_VALUE_SLOT: &str = "__moliTrustedTypeValue";
const TRUSTED_SCRIPT_CODE_LIKE_CONSTRUCTOR_SLOT: &str = "__moliTrustedScriptCodeLikeConstructor";
const TRUSTED_TYPE_HTML_PROTOTYPE_SLOT: &str = "__moliTrustedHTMLPrototype";
const TRUSTED_TYPE_SCRIPT_PROTOTYPE_SLOT: &str = "__moliTrustedScriptPrototype";
const TRUSTED_TYPE_SCRIPT_URL_PROTOTYPE_SLOT: &str = "__moliTrustedScriptURLPrototype";
const TRUSTED_TYPE_HTML_CONSTRUCTOR_SLOT: &str = "__moliTrustedHTMLConstructor";
const TRUSTED_TYPE_SCRIPT_CONSTRUCTOR_SLOT: &str = "__moliTrustedScriptConstructor";
const TRUSTED_TYPE_SCRIPT_URL_CONSTRUCTOR_SLOT: &str = "__moliTrustedScriptURLConstructor";
const TRUSTED_TYPES_DEFAULT_POLICY_SLOT: &str = "__moliTrustedTypesDefaultPolicy";
const TRUSTED_TYPE_POLICY_PROTOTYPE_SLOT: &str = "__moliTrustedTypePolicyPrototype";
const TRUSTED_TYPES_CREATE_HTML_SLOT: &str = "__moliTrustedTypesCreateHTML";
const TRUSTED_TYPES_CREATE_SCRIPT_SLOT: &str = "__moliTrustedTypesCreateScript";
const TRUSTED_TYPES_CREATE_SCRIPT_URL_SLOT: &str = "__moliTrustedTypesCreateScriptURL";
const TRUSTED_TYPES_POLICY_NAME_SLOT: &str = "__moliTrustedTypesPolicyName";

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::TrustedTypePolicyFactory)]
struct TrustedTypesFactoryDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: v8::Local<'scope, v8::Object>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TrustedTypePolicyFactory, enumerable, receiver)]
struct TrustedTypesFactoryPrototypeDeclaration {
    #[webapi(accessor_property = "emptyHTML", getter = trusted_types_empty_html_getter)]
    empty_html: (),
    #[webapi(accessor_property, getter = trusted_types_empty_script_getter)]
    empty_script: (),
    #[webapi(accessor_property, getter = trusted_types_default_policy_getter)]
    default_policy: (),
    #[webapi(method, callback = trusted_types_create_policy_callback, length = 1)]
    create_policy: (),
    #[webapi(method, callback = trusted_types_attribute_type_callback, length = 2)]
    get_attribute_type: (),
    #[webapi(method, callback = trusted_types_property_type_callback, length = 2)]
    get_property_type: (),
    #[webapi(method, callback = trusted_types_type_mapping_callback, length = 0)]
    get_type_mapping: (),
    #[webapi(method = "isHTML", callback = trusted_types_is_html_callback, length = 1)]
    is_html: (),
    #[webapi(method, callback = trusted_types_is_script_callback, length = 1)]
    is_script: (),
    #[webapi(method = "isScriptURL", callback = trusted_types_is_script_url_callback, length = 1)]
    is_script_url: (),
}

#[derive(WebApiObject)]
#[webapi(plain)]
struct TrustedTypeObjectDeclaration<'scope> {
    #[webapi(slot = TRUSTED_TYPE_VALUE_SLOT)]
    value: v8::Local<'scope, v8::String>,
}

#[derive(Default, WebApiObject)]
#[webapi(plain)]
struct TrustedTypePrototypeDeclaration {
    #[webapi(method = "toJSON", callback = trusted_type_to_string_callback, length = 0, enumerable)]
    to_json: (),
    #[webapi(method = "toString", callback = trusted_type_to_string_callback, length = 0, enumerable)]
    to_string: (),
    #[webapi(method, callback = trusted_type_to_string_callback, length = 0)]
    value_of: (),
}

#[derive(WebApiObject)]
#[webapi(interface = web_api_interfaces::TrustedTypePolicy)]
struct TrustedTypePolicyDeclaration<'scope> {
    #[webapi(prototype)]
    prototype: v8::Local<'scope, v8::Object>,
    #[webapi(slot = TRUSTED_TYPES_POLICY_NAME_SLOT)]
    name_value: v8::Local<'scope, v8::String>,
    #[webapi(slot = TRUSTED_TYPES_CREATE_HTML_SLOT)]
    create_html_callback: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = TRUSTED_TYPES_CREATE_SCRIPT_SLOT)]
    create_script_callback: Option<v8::Local<'scope, v8::Object>>,
    #[webapi(slot = TRUSTED_TYPES_CREATE_SCRIPT_URL_SLOT)]
    create_script_url_callback: Option<v8::Local<'scope, v8::Object>>,
}

#[derive(WebApiFunctionTemplate)]
#[webapi(interface = web_api_interfaces::TrustedTypePolicy, enumerable, receiver)]
struct TrustedTypePolicyPrototypeDeclaration {
    #[webapi(accessor_property, getter = trusted_type_policy_name_getter)]
    name: (),
    #[webapi(
        method = "createHTML",
        callback = trusted_type_policy_create_callback,
        data = crate::util::callback_data_index_value(scope, 0),
        length = 1
    )]
    create_html: (),
    #[webapi(
        method,
        callback = trusted_type_policy_create_callback,
        data = crate::util::callback_data_index_value(scope, 1),
        length = 1
    )]
    create_script: (),
    #[webapi(
        method = "createScriptURL",
        callback = trusted_type_policy_create_callback,
        data = crate::util::callback_data_index_value(scope, 2),
        length = 1
    )]
    create_script_url: (),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TrustedTypeKind {
    Html,
    Script,
    ScriptUrl,
}

impl TrustedTypeKind {
    fn interface(self) -> moli_webapi_declare::WebApiInterfaceDescriptor {
        match self {
            Self::Html => web_api_interfaces::TrustedHTML::DESCRIPTOR,
            Self::Script => web_api_interfaces::TrustedScript::DESCRIPTOR,
            Self::ScriptUrl => web_api_interfaces::TrustedScriptURL::DESCRIPTOR,
        }
    }

    fn constructor_name(self) -> &'static str {
        self.interface().name()
    }

    fn create_method_name(self) -> &'static str {
        match self {
            Self::Html => "createHTML",
            Self::Script => "createScript",
            Self::ScriptUrl => "createScriptURL",
        }
    }

    fn callback_slot(self) -> &'static str {
        match self {
            Self::Html => TRUSTED_TYPES_CREATE_HTML_SLOT,
            Self::Script => TRUSTED_TYPES_CREATE_SCRIPT_SLOT,
            Self::ScriptUrl => TRUSTED_TYPES_CREATE_SCRIPT_URL_SLOT,
        }
    }

    fn prototype_slot(self) -> &'static str {
        match self {
            Self::Html => TRUSTED_TYPE_HTML_PROTOTYPE_SLOT,
            Self::Script => TRUSTED_TYPE_SCRIPT_PROTOTYPE_SLOT,
            Self::ScriptUrl => TRUSTED_TYPE_SCRIPT_URL_PROTOTYPE_SLOT,
        }
    }

    fn constructor_slot(self) -> &'static str {
        match self {
            Self::Html => TRUSTED_TYPE_HTML_CONSTRUCTOR_SLOT,
            Self::Script => TRUSTED_TYPE_SCRIPT_CONSTRUCTOR_SLOT,
            Self::ScriptUrl => TRUSTED_TYPE_SCRIPT_URL_CONSTRUCTOR_SLOT,
        }
    }

    fn from_callback_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Html),
            1 => Some(Self::Script),
            2 => Some(Self::ScriptUrl),
            _ => None,
        }
    }
}

const TRUSTED_TYPE_KINDS: [TrustedTypeKind; 3] = [
    TrustedTypeKind::Html,
    TrustedTypeKind::Script,
    TrustedTypeKind::ScriptUrl,
];

/// 在原模板安装真实TrustedTypes成员；参数为当前作用域、模板与接口名，无返回值或新增异常，必须在对象绑定前调用以保留原私有槽和receiver。
pub(crate) fn install_trusted_types_template_bindings<'s>(scope: &mut v8::PinScope<'s, '_, ()>, template: v8::Local<'s, v8::FunctionTemplate>, name: &str) {
    let prototype = template.prototype_template(scope);
    match name {
        "TrustedTypePolicyFactory" => TrustedTypesFactoryPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        "TrustedTypePolicy" => TrustedTypePolicyPrototypeDeclaration::initialize_prototype_template(scope, prototype),
        _ => {}
    }
}

pub(crate) fn install_trusted_types_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    realm_state::install_lazy_trusted_types_runtime_state(scope, global)
}

pub(crate) fn install_trusted_types_eval_runtime_state<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    install_function_constructor_wrappers(scope, global)
}

pub(crate) fn trusted_script_url_string_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    requirements: TrustedTypesForScriptRequirements,
    sink: &'static str,
    api_name: &'static str,
) -> Option<String> {
    trusted_type_string_or_throw(
        scope,
        value,
        TrustedTypeKind::ScriptUrl,
        requirements,
        sink,
        api_name,
        TrustedTypeErrorKind::Type,
    )
}

pub(crate) fn trusted_html_string_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    requirements: TrustedTypesForScriptRequirements,
    sink: &'static str,
    api_name: &'static str,
) -> Option<String> {
    trusted_type_string_or_throw(
        scope,
        value,
        TrustedTypeKind::Html,
        requirements,
        sink,
        api_name,
        TrustedTypeErrorKind::Type,
    )
}

pub(crate) fn trusted_html_value_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    trusted_type_string(scope, value, TrustedTypeKind::Html)
}

pub(crate) fn trusted_script_string_or_type_error<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    requirements: TrustedTypesForScriptRequirements,
    sink: &'static str,
    api_name: &'static str,
) -> Option<String> {
    trusted_type_string_or_throw(
        scope,
        value,
        TrustedTypeKind::Script,
        requirements,
        sink,
        api_name,
        TrustedTypeErrorKind::Type,
    )
}

pub(crate) fn trusted_script_string_for_script_element_execution(
    scope: &mut v8::PinScope<'_, '_>,
    original: &str,
    sink: &'static str,
) -> Option<String> {
    let default_value = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        apply_default_trusted_type_policy(
            &mut scope,
            original,
            TrustedTypeKind::Script,
            sink,
            TrustedTypeErrorKind::ScriptExecution,
        )
    };
    if let Some(default_value) = default_value {
        return Some(default_value);
    }
    dispatch_trusted_types_sink_violation_event_without_stack(scope, sink, original);
    None
}

/// Result of applying the Trusted Types pre-navigation conversion to a
/// decoded `javascript:` source.
///
/// Owner-specific CSP event dispatch deliberately remains outside this
/// module. This layer owns only Trusted Type values and default-policy calls.
pub(crate) struct JavascriptUrlTrustedTypesCheck {
    pub(crate) source: Option<String>,
    pub(crate) violated: bool,
}

/// Apply the Trusted Types pre-navigation conversion for a decoded
/// `javascript:` source. Policy exceptions are consumed because this runs in
/// the later navigation task, not in the API call that queued the navigation.
pub(crate) fn check_javascript_url_trusted_types(
    scope: &mut v8::PinScope<'_, '_>,
    original: &str,
    requirements: TrustedTypesForScriptRequirements,
) -> JavascriptUrlTrustedTypesCheck {
    if !requirements.requires_conversion() {
        return JavascriptUrlTrustedTypesCheck {
            source: Some(original.to_owned()),
            violated: false,
        };
    }
    let outcome = {
        let try_catch = std::pin::pin!(v8::TryCatch::new(scope));
        let mut scope = try_catch.init();
        apply_default_trusted_type_policy_outcome(
            &mut scope,
            original,
            TrustedTypeKind::Script,
            "Location href",
        )
    };
    match outcome {
        DefaultTrustedTypePolicyOutcome::Value(value)
            if url::Url::parse(&format!("javascript:{value}")).is_ok() =>
        {
            JavascriptUrlTrustedTypesCheck {
                source: Some(value),
                violated: false,
            }
        }
        DefaultTrustedTypePolicyOutcome::Value(_)
        | DefaultTrustedTypePolicyOutcome::Unavailable
        | DefaultTrustedTypePolicyOutcome::Rejected
        | DefaultTrustedTypePolicyOutcome::Exception => JavascriptUrlTrustedTypesCheck {
            source: (!requirements.is_enforced()).then(|| original.to_owned()),
            violated: true,
        },
    }
}

pub(crate) enum TrustedTypesCodeGenerationCheck {
    AllowOriginal,
    AllowModified(String),
    Block,
}

pub(crate) fn trusted_types_code_generation_check<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: v8::Local<'s, v8::Value>,
    is_code_like: bool,
    requirements: TrustedTypesForScriptRequirements,
) -> TrustedTypesCodeGenerationCheck {
    if let Some(value) = trusted_type_string(scope, source, TrustedTypeKind::Script) {
        return TrustedTypesCodeGenerationCheck::AllowModified(value);
    }
    if is_code_like {
        return js_value_to_string(scope, source)
            .map(TrustedTypesCodeGenerationCheck::AllowModified)
            .unwrap_or(TrustedTypesCodeGenerationCheck::Block);
    }
    if !source.is_string() {
        return TrustedTypesCodeGenerationCheck::AllowOriginal;
    }
    let Some(original) = js_value_to_string(scope, source) else {
        return TrustedTypesCodeGenerationCheck::Block;
    };
    if !requirements.requires_conversion() {
        return TrustedTypesCodeGenerationCheck::AllowModified(original);
    }
    trusted_script_string_for_code_generation(scope, &original, requirements)
        .map(TrustedTypesCodeGenerationCheck::AllowModified)
        .unwrap_or(TrustedTypesCodeGenerationCheck::Block)
}

fn trusted_script_string_for_code_generation(
    scope: &mut v8::PinScope<'_, '_>,
    original: &str,
    requirements: TrustedTypesForScriptRequirements,
) -> Option<String> {
    let Some(function_source) = function_constructor_code_generation_source(original) else {
        return trusted_script_string_for_eval_source(scope, original, requirements);
    };
    trusted_script_string_for_code_generation_sink(
        scope,
        original,
        function_source.default_policy_input,
        "Function",
        function_source.violation_sample,
        requirements,
        "Trusted Types default policy must not transform strings passed to Function.",
    )
}

struct FunctionConstructorCodeGenerationSource<'a> {
    default_policy_input: &'a str,
    violation_sample: &'a str,
}

fn function_constructor_code_generation_source(
    source: &str,
) -> Option<FunctionConstructorCodeGenerationSource<'_>> {
    let default_policy_input = source
        .strip_prefix('(')
        .and_then(|source| source.strip_suffix(')'))?;
    let generated_prefix = [
        "(function anonymous",
        "(async function anonymous",
        "(function* anonymous",
        "(async function* anonymous",
    ]
    .into_iter()
    .find(|prefix| source.starts_with(prefix))?;
    Some(FunctionConstructorCodeGenerationSource {
        default_policy_input,
        violation_sample: &source[generated_prefix.len()..],
    })
}

fn trusted_script_string_for_eval_source(
    scope: &mut v8::PinScope<'_, '_>,
    original: &str,
    requirements: TrustedTypesForScriptRequirements,
) -> Option<String> {
    trusted_script_string_for_code_generation_sink(
        scope,
        original,
        original,
        "eval",
        original,
        requirements,
        "Trusted Types default policy must not transform strings passed to eval.",
    )
}

fn trusted_script_string_for_code_generation_sink(
    scope: &mut v8::PinScope<'_, '_>,
    original: &str,
    default_policy_input: &str,
    sink: &'static str,
    violation_sample: &str,
    requirements: TrustedTypesForScriptRequirements,
    transformed_value_error: &'static str,
) -> Option<String> {
    let outcome = apply_default_trusted_type_policy_outcome(
        scope,
        default_policy_input,
        TrustedTypeKind::Script,
        sink,
    );
    match outcome {
        DefaultTrustedTypePolicyOutcome::Value(value) if value == default_policy_input => {
            Some(original.to_owned())
        }
        DefaultTrustedTypePolicyOutcome::Value(_) => {
            dispatch_trusted_types_sink_violation_event(scope, sink, violation_sample);
            throw_eval_error(scope, transformed_value_error);
            None
        }
        DefaultTrustedTypePolicyOutcome::Exception => None,
        outcome @ (DefaultTrustedTypePolicyOutcome::Unavailable
        | DefaultTrustedTypePolicyOutcome::Rejected) => {
            dispatch_trusted_types_sink_violation_event(scope, sink, violation_sample);
            if requirements.is_enforced() {
                if matches!(outcome, DefaultTrustedTypePolicyOutcome::Rejected) {
                    throw_trusted_type_policy_result_error(
                        scope,
                        TrustedTypeErrorKind::Eval,
                        TrustedTypeKind::Script,
                    );
                } else {
                    throw_trusted_type_error(
                        scope,
                        TrustedTypeErrorKind::Eval,
                        sink,
                        TrustedTypeKind::Script,
                        sink,
                    );
                }
                None
            } else {
                Some(original.to_owned())
            }
        }
    }
}

#[derive(Clone, Copy)]
enum TrustedTypeErrorKind {
    Type,
    Eval,
    ScriptExecution,
}

enum DefaultTrustedTypePolicyOutcome {
    Unavailable,
    Value(String),
    Rejected,
    Exception,
}

fn trusted_type_string_or_throw<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    kind: TrustedTypeKind,
    requirements: TrustedTypesForScriptRequirements,
    sink: &'static str,
    api_name: &'static str,
    error_kind: TrustedTypeErrorKind,
) -> Option<String> {
    if let Some(value) = trusted_type_string(scope, value, kind) {
        return Some(value);
    }
    if !requirements.requires_conversion() {
        return js_value_to_string(scope, value);
    }
    let original = js_value_to_string(scope, value)?;
    let default_policy = apply_default_trusted_type_policy_outcome(scope, &original, kind, sink);
    let default_policy_rejected = match default_policy {
        DefaultTrustedTypePolicyOutcome::Value(value) => return Some(value),
        DefaultTrustedTypePolicyOutcome::Exception => return None,
        DefaultTrustedTypePolicyOutcome::Unavailable => false,
        DefaultTrustedTypePolicyOutcome::Rejected => true,
    };
    dispatch_trusted_types_sink_violation_event(scope, sink, &original);
    if requirements.is_enforced() {
        if default_policy_rejected {
            throw_trusted_type_policy_result_error(scope, error_kind, kind);
        } else {
            throw_trusted_type_error(scope, error_kind, api_name, kind, sink);
        }
        None
    } else {
        Some(original)
    }
}

fn apply_default_trusted_type_policy<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    input: &str,
    kind: TrustedTypeKind,
    sink: &'static str,
    error_kind: TrustedTypeErrorKind,
) -> Option<String> {
    match apply_default_trusted_type_policy_outcome(scope, input, kind, sink) {
        DefaultTrustedTypePolicyOutcome::Value(value) => Some(value),
        DefaultTrustedTypePolicyOutcome::Rejected => {
            throw_trusted_type_policy_result_error(scope, error_kind, kind);
            None
        }
        DefaultTrustedTypePolicyOutcome::Unavailable
        | DefaultTrustedTypePolicyOutcome::Exception => None,
    }
}

fn apply_default_trusted_type_policy_outcome<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    input: &str,
    kind: TrustedTypeKind,
    sink: &'static str,
) -> DefaultTrustedTypePolicyOutcome {
    let global = scope.get_current_context().global(scope);
    let Some(policy) = get_private_value(scope, global, TRUSTED_TYPES_DEFAULT_POLICY_SLOT)
        .and_then(|policy| v8::Local::<v8::Object>::try_from(policy).ok())
    else {
        return DefaultTrustedTypePolicyOutcome::Unavailable;
    };
    let Some(input) = v8_string(scope, input) else {
        return DefaultTrustedTypePolicyOutcome::Exception;
    };
    let type_name = v8str(scope, kind.constructor_name());
    let sink = v8str(scope, sink);
    let args = [input.into(), type_name.into(), sink.into()];
    match invoke_policy_callback(scope, policy, kind, &args) {
        TrustedTypePolicyCallbackOutcome::Missing => DefaultTrustedTypePolicyOutcome::Unavailable,
        TrustedTypePolicyCallbackOutcome::Returned(Some(value)) => {
            DefaultTrustedTypePolicyOutcome::Value(value)
        }
        TrustedTypePolicyCallbackOutcome::Returned(None) => {
            DefaultTrustedTypePolicyOutcome::Rejected
        }
        TrustedTypePolicyCallbackOutcome::Abrupt => DefaultTrustedTypePolicyOutcome::Exception,
    }
}

fn trusted_type_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    kind: TrustedTypeKind,
) -> Option<String> {
    let object = v8::Local::<v8::Object>::try_from(value).ok()?;
    if !kind.interface().is_instance(scope, object) {
        return None;
    }
    let value = get_private_value(scope, object, TRUSTED_TYPE_VALUE_SLOT)?;
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

fn js_value_to_string<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<String> {
    value
        .to_string(scope)
        .map(|value| value.to_rust_string_lossy(scope))
}

struct TrustedTypeConstructorBinding<'s> {
    kind: TrustedTypeKind,
    constructor: v8::Local<'s, v8::Function>,
    prototype: v8::Local<'s, v8::Object>,
}

fn build_trusted_type_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: TrustedTypeKind,
) -> Result<TrustedTypeConstructorBinding<'s>> {
    let name = kind.constructor_name();
    let constructor = v8::Function::builder(trusted_type_illegal_constructor_callback)
        .data(v8str(scope, name).into())
        .length(0)
        .build(scope)
        .ok_or_else(|| anyhow!("failed to create {name} constructor"))?;
    constructor.set_name(v8str(scope, name));
    let prototype = constructor
        .get(scope, v8str(scope, "prototype").into())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
        .ok_or_else(|| anyhow!("{name}.prototype missing"))?;
    TrustedTypePrototypeDeclaration::default()
        .initialize(scope, prototype)
        .map_err(|error| anyhow!("failed to initialize {name}.prototype declaration: {error}"))?;
    prototype
        .define_own_property(
            scope,
            v8::Symbol::get_to_string_tag(scope).into(),
            v8str(scope, name).into(),
            v8::PropertyAttribute::DONT_ENUM,
        )
        .unwrap_or(false)
        .then_some(())
        .ok_or_else(|| anyhow!("failed to install {name} @@toStringTag"))?;
    Ok(TrustedTypeConstructorBinding {
        kind,
        constructor,
        prototype,
    })
}

fn install_trusted_script_code_like_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    let template = v8::FunctionTemplate::new(scope, trusted_script_code_like_constructor_callback);
    template.instance_template(scope).set_code_like();
    let constructor = template
        .get_function(scope)
        .ok_or_else(|| anyhow!("failed to create TrustedScript code-like constructor"))?;
    set_private_value(
        scope,
        global,
        TRUSTED_SCRIPT_CODE_LIKE_CONSTRUCTOR_SLOT,
        constructor.into(),
    );
    Ok(())
}

fn build_trusted_type_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    kind: TrustedTypeKind,
    value: String,
) -> Option<v8::Local<'s, v8::Object>> {
    let global = scope.get_current_context().global(scope);
    let prototype = get_private_value(scope, global, kind.prototype_slot())
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())?;
    let value = v8_string(scope, &value)?;
    let object = if kind == TrustedTypeKind::Script {
        get_private_value(scope, global, TRUSTED_SCRIPT_CODE_LIKE_CONSTRUCTOR_SLOT)
            .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())?
            .new_instance(scope, &[])?
    } else {
        v8::Object::new(scope)
    };
    TrustedTypeObjectDeclaration::new(value)
        .initialize(scope, object)
        .expect("TrustedType object declaration should initialize");
    kind.interface().initialize(scope, object).ok()?;
    let _ = object.set_prototype(scope, prototype.into());
    Some(object)
}

fn trusted_type_illegal_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let name = args.data().to_rust_string_lossy(scope);
    throw_type_error(scope, &if args.is_construct_call() { format!("Failed to construct '{name}': Illegal constructor") } else { "Illegal constructor".to_owned() });
}

fn trusted_script_code_like_constructor_callback<'s>(
    _scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
}

fn trusted_type_to_string_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let this = args.this();
    let Some(value) = get_private_value(scope, this, TRUSTED_TYPE_VALUE_SLOT) else {
        throw_type_error(scope, "Illegal invocation");
        return;
    };
    rv.set(value);
}

fn trusted_types_create_policy_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(name) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument("TrustedTypePolicyFactory.createPolicy", 1),
        "Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': 1 argument required, but only 0 present.",
    ) else {
        return;
    };
    let name: String = name.into();
    let Some(callbacks) = parse_policy_callback_carriers(scope, args.get(1)) else {
        return;
    };

    if !trusted_types_policy_name_allowed(scope, &name) {
        throw_type_error(
            scope,
            "Failed to execute 'createPolicy' on 'TrustedTypePolicyFactory': Content Security Policy disallows creating a policy with the given name.",
        );
        return;
    }

    let global = scope.get_current_context().global(scope);
    let Some(prototype) = get_private_value(scope, global, TRUSTED_TYPE_POLICY_PROTOTYPE_SLOT)
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok()) else {
        throw_type_error(scope, "TrustedTypePolicy prototype is unavailable.");
        return;
    };
    let policy_name = v8_string(scope, &name).unwrap_or_else(|| v8::String::empty(scope));
    let policy = TrustedTypePolicyDeclaration::new(
        prototype,
        policy_name,
        callbacks.create_html,
        callbacks.create_script,
        callbacks.create_script_url,
    )
    .bind(scope)
    .expect("TrustedTypePolicy declaration should bind");

    if name == "default" {
        let global = scope.get_current_context().global(scope);
        set_private_value(
            scope,
            global,
            TRUSTED_TYPES_DEFAULT_POLICY_SLOT,
            policy.into(),
        );
    }
    rv.set(policy.into());
}

fn trusted_types_policy_name_allowed(scope: &mut v8::PinScope<'_, '_>, name: &str) -> bool {
    if let Some(allowed) = crate::worker::worker_allows_trusted_type_policy_name(scope, name) {
        return allowed;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return true;
    };
    unsafe { &*host_ptr }.allows_trusted_type_policy_name(scope, name)
}

/// 读取或创建缓存在 Realm 全局私有槽里的空可信值。
fn trusted_types_empty_value<'s>(scope: &mut v8::PinScope<'s, '_>, kind: TrustedTypeKind, slot: &str, rv: &mut v8::ReturnValue<'s, v8::Value>) {
    let global = scope.get_current_context().global(scope);
    if let Some(value) = get_private_value(scope, global, slot) { rv.set(value); return; }
    let Some(value) = build_trusted_type_object(scope, kind, String::new()) else { return; };
    set_private_value(scope, global, slot, value.into());
    rv.set(value.into());
}

/// 返回 `emptyHTML`：内容为空的可信值，每个 Realm 只创建一次；非法 receiver 由声明级检查抛出 TypeError。
fn trusted_types_empty_html_getter<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    trusted_types_empty_value(scope, TrustedTypeKind::Html, "__moliTrustedTypes:emptyHTML", &mut rv);
}

/// 返回 `emptyScript`：内容为空的可信值，每个 Realm 只创建一次；非法 receiver 由声明级检查抛出 TypeError。
fn trusted_types_empty_script_getter<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    trusted_types_empty_value(scope, TrustedTypeKind::Script, "__moliTrustedTypes:emptyScript", &mut rv);
}

/// 返回 TrustedTypePolicyFactory.defaultPolicy 的当前缓存值。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：已创建 default policy 时返回该对象，否则返回 `null`。
/// 异常：非法 receiver 由声明级 receiver 检查抛出 TypeError。
fn trusted_types_default_policy_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    _args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let global = scope.get_current_context().global(scope);
    match get_private_value(scope, global, TRUSTED_TYPES_DEFAULT_POLICY_SLOT) {
        Some(policy) => rv.set(policy),
        None => rv.set_null(),
    }
}

/// 除 `*` 以外的可信类型映射，取自 Chrome 154。
const TYPE_MAPPING: &str = r#"{"embed":{"attributes":{"src":"TrustedScriptURL"},"properties":{"src":"TrustedScriptURL"}},"iframe":{"attributes":{"srcdoc":"TrustedHTML"},"properties":{"srcdoc":"TrustedHTML"}},"object":{"attributes":{"codebase":"TrustedScriptURL","data":"TrustedScriptURL"},"properties":{"codeBase":"TrustedScriptURL","data":"TrustedScriptURL"}},"script":{"attributes":{"src":"TrustedScriptURL","href":"TrustedScriptURL"},"properties":{"innerText":"TrustedScript","src":"TrustedScriptURL","text":"TrustedScript","textContent":"TrustedScript","href":"TrustedScriptURL"}}}"#;
/// `*` 映射中的事件处理属性名（省略 `on`），顺序与 Chrome 154 一致；值一律是 `TrustedScript`。
const EVENT_ATTRIBUTES: &str = "abort abortpayment activate active addsourcebuffer addstream addtrack advertisementreceived afterprint animationcancel animationend animationiteration \
animationstart appinstalled audioend audioprocess audiostart autofill auxclick backgroundfetchabort backgroundfetchclick backgroundfetchfail \
backgroundfetchsuccess beforecopy beforecreatepolicy beforecut beforefilter beforeinput beforeinstallprompt beforematch beforepaste beforeprint \
beforetoggle beforeunload beforexrselect begin beginevent blocked blur boundary bufferedamountlow cancel canmakepayment canplay canplaythrough \
capturedmousechange capturehandlechange change characterboundsupdate characteristicvaluechanged chargingchange chargingtimechange click \
clipboardchange close closing command complete compositionend compositionstart compositionupdate configurationchange connect connecting \
connectionavailable connectionstatechange contentdelete contentvisibilityautostatechange contextlost contextmenu contextoverflow contextrestored \
controllerchange cookiechange copy cuechange currententrychange currentscreenchange cut dataavailable datachannel dblclick dequeue devicechange \
devicemotion deviceorientation deviceorientationabsolute dischargingtimechange disconnect dispose domactivate domcontentloaded domfocusin domfocusout \
downloadprogress drag dragend dragenter dragleave dragover dragstart drop durationchange emptied encrypted end ended endevent enter \
enterpictureinpicture error exit fetch finish focus focusin focusout formdata frameratechange freeze fullscreenchange fullscreenerror gamepadconnected \
gamepaddisconnected gamepadrawinputchanged gatheringstatechange gattserverdisconnected geometrychange gestureflingstart gesturelongpress \
gestureshowpress gesturetap gesturetapdown gesturetapunconfirmed gotpointercapture hashchange hdrheadroomchange icecandidate icecandidateerror \
iceconnectionstatechange icegatheringstatechange inactive input inputreport inputsourceschange install installresult interest interfacerequest invalid \
jobstatechange keydown keypress keystatuseschange keyup languagechange leavepictureinpicture levelchange load loadeddata loadedmetadata loadend \
loading loadingdone loadingerror loadstart location loseinterest lostpointercapture managedconfigurationchange mark message messageerror midimessage \
mousedown mouseenter mouseleave mousemove mouseout mouseover mouseup mousewheel move mute navigate navigateerror navigatesuccess negotiationneeded \
nomatch notificationclick notificationclose offline online open orientationchange overscrollcancel overscrollchanging overscrollend overscrollstart \
pagehide pagereveal pageshow pageswap paint paste pause payerdetailchange paymentmethodchange paymentrequest periodicsync play playing pointercancel \
pointerdown pointerenter pointerleave pointerlockchange pointerlockerror pointermove pointerout pointerover pointerrawupdate pointerup popoverhide \
popovershow popstate prerenderingchange prioritychange processorerror progress promptaction promptdismiss push pushsubscriptionchange quotaoverflow \
ratechange reading readingerror readystatechange redraw reflectionchange rejectionhandled release remove removesourcebuffer removestream removetrack \
repeat repeatevent reset resize resourcetimingbufferfull result resume rtctransform samplebufferfull screenschange scroll scrollend scrollsnapchange \
scrollsnapchanging search securitypolicyviolation seeked seeking select selectedcandidatepairchange selectend selectionchange selectstart \
shippingaddresschange shippingoptionchange show signalingstatechange sinkchange slotchange soundend soundstart sourceclose sourceended sourceopen \
speechend speechstart squeeze squeezeend squeezestart stalled start statechange stop storage stream submit success suspend sync terminate \
textformatupdate textinput textupdate timeout timeupdate timezonechange toggle tonechange toolactivated toolcancel toolchange touchcancel touchend \
touchmove touchstart track transitioncancel transitionend transitionrun transitionstart typechange uareplaceend uareplacestart unbounded \
uncapturederror unhandledrejection unload unmute update updateend updatefound updatestart upgradeneeded validationstatuschange versionchange \
visibilitychange visibilitymaskchange voiceschanged volumechange waiting waitingforkey webglcontextcreationerror webglcontextlost webglcontextrestored \
webkitanimationend webkitanimationiteration webkitanimationstart webkitbeforetextinserted webkiteditablecontentchanged webkitfullscreenchange \
webkitfullscreenerror webkitspeechchange webkittransitionend webkitvisibilitychange wheel writablechange write writeend writestart zoomlevelchange";

/// 生成完整的类型映射，成员顺序与 Chrome 一致。
fn type_mapping<'s>(scope: &mut v8::PinScope<'s, '_>) -> Option<v8::Local<'s, v8::Object>> {
    let events = EVENT_ATTRIBUTES.split_ascii_whitespace().map(|name| format!("\"on{name}\":\"TrustedScript\"")).collect::<Vec<_>>().join(",");
    let text = format!("{},\"*\":{{\"attributes\":{{{events}}},\"properties\":{{\"innerHTML\":\"TrustedHTML\",\"outerHTML\":\"TrustedHTML\"}}}}}}", &TYPE_MAPPING[..TYPE_MAPPING.len() - 1]);
    let text = crate::util::v8_string(scope, &text)?;
    v8::Local::<v8::Object>::try_from(v8::json::parse(scope, text)?).ok()
}

/// `getTypeMapping()`：返回新的映射对象。
fn trusted_types_type_mapping_callback<'s>(scope: &mut v8::PinScope<'s, '_>, _args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(mapping) = type_mapping(scope) { rv.set(mapping.into()); }
}

/// 查询元素的 `kind`（`attributes` 或 `properties`）需要的可信类型；没有要求时返回 null。
fn lookup_type<'s>(scope: &mut v8::PinScope<'s, '_>, args: &v8::FunctionCallbackArguments<'s>, kind: &'static str) -> Option<v8::Local<'s, v8::Value>> {
    let tag = args.get(0).to_string(scope)?.to_rust_string_lossy(scope).to_ascii_lowercase();
    let name = args.get(1).to_string(scope)?.to_rust_string_lossy(scope);
    // 属性名不区分大小写，IDL 成员名区分。
    let name = if kind == "attributes" { name.to_ascii_lowercase() } else { name };
    let mapping = type_mapping(scope)?;
    let name = crate::util::v8_string(scope, &name)?;
    for owner in [tag.as_str(), "*"] {
        let owner = crate::util::v8_string(scope, owner)?;
        if !mapping.has_own_property(scope, owner.into())? { continue; }
        let Ok(entry) = v8::Local::<v8::Object>::try_from(mapping.get(scope, owner.into())?) else { continue };
        let Ok(members) = v8::Local::<v8::Object>::try_from(entry.get(scope, crate::util::v8str(scope, kind).into())?) else { continue };
        if members.has_own_property(scope, name.into())? { return members.get(scope, name.into()); }
    }
    Some(v8::null(scope).into())
}

/// `getAttributeType(tagName, attribute)`。
fn trusted_types_attribute_type_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(value) = lookup_type(scope, &args, "attributes") { rv.set(value); }
}

/// `getPropertyType(tagName, property)`。
fn trusted_types_property_type_callback<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s, v8::Value>) {
    if let Some(value) = lookup_type(scope, &args, "properties") { rv.set(value); }
}

/// 读取 TrustedTypePolicy.name 的私有槽值。
/// 参数：`scope`、`args` 和 `rv` 分别为 V8 作用域、回调参数和返回槽。
/// 返回：合法 policy 返回名称，缺失时返回 `undefined`。
/// 异常：非法 receiver 由声明级 receiver 检查抛出 TypeError。
fn trusted_type_policy_name_getter<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    match get_private_value(scope, args.this(), TRUSTED_TYPES_POLICY_NAME_SLOT) {
        Some(value) => rv.set(value),
        None => rv.set_undefined(),
    }
}

fn trusted_type_policy_create_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(kind) = crate::util::callback_data_item(
        scope,
        &args,
        &TRUSTED_TYPE_KINDS,
        "Trusted Type policy methods",
    )
    .or_else(|| {
        args.data()
            .uint32_value(scope)
            .and_then(|index| TrustedTypeKind::from_callback_index(index as usize))
    }) else {
        return;
    };
    let policy = args.this();
    let Some(input) = webidl::required_argument::<webidl::DomString>(
        scope,
        &args,
        0,
        webidl::Context::argument(kind.create_method_name(), 1),
        "TrustedTypePolicy creation methods require an input value.",
    ) else {
        return;
    };
    let Some(input) = v8_string(scope, &String::from(input)) else {
        return;
    };
    let mut callback_arguments = Vec::with_capacity(args.length().max(1) as usize);
    callback_arguments.push(input.into());
    for index in 1..args.length() {
        callback_arguments.push(args.get(index));
    }
    let value = match invoke_policy_callback(scope, policy, kind, &callback_arguments) {
        TrustedTypePolicyCallbackOutcome::Missing => {
            throw_type_error(
                scope,
                &format!(
                    "Policy's TrustedTypePolicyOptions did not specify a '{}' member.",
                    kind.create_method_name()
                ),
            );
            return;
        }
        TrustedTypePolicyCallbackOutcome::Returned(value) => value.unwrap_or_default(),
        TrustedTypePolicyCallbackOutcome::Abrupt => return,
    };
    let Some(object) = build_trusted_type_object(scope, kind, value) else {
        return;
    };
    rv.set(object.into());
}

fn trusted_types_is_html_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_bool(trusted_type_string(scope, args.get(0), TrustedTypeKind::Html).is_some());
}

fn trusted_types_is_script_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_bool(trusted_type_string(scope, args.get(0), TrustedTypeKind::Script).is_some());
}

fn trusted_types_is_script_url_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    rv.set_bool(trusted_type_string(scope, args.get(0), TrustedTypeKind::ScriptUrl).is_some());
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum TrustedFunctionConstructorKind {
    Function,
    AsyncFunction,
    GeneratorFunction,
    AsyncGeneratorFunction,
}

impl TrustedFunctionConstructorKind {
    fn name(self) -> &'static str {
        match self {
            Self::Function => "Function",
            Self::AsyncFunction => "AsyncFunction",
            Self::GeneratorFunction => "GeneratorFunction",
            Self::AsyncGeneratorFunction => "AsyncGeneratorFunction",
        }
    }

    fn prototype_expression(self) -> &'static str {
        match self {
            Self::Function => "Function.prototype",
            Self::AsyncFunction => "Object.getPrototypeOf(async function() {})",
            Self::GeneratorFunction => "Object.getPrototypeOf(function*() {})",
            Self::AsyncGeneratorFunction => "Object.getPrototypeOf(async function*() {})",
        }
    }

    fn source_wrapper(self, params: &str, body: &str) -> String {
        match self {
            Self::Function => format!("(function anonymous({params}) {{\n{body}\n}})"),
            Self::AsyncFunction => format!("(async function anonymous({params}) {{\n{body}\n}})"),
            Self::GeneratorFunction => {
                format!("(function* anonymous({params}) {{\n{body}\n}})")
            }
            Self::AsyncGeneratorFunction => {
                format!("(async function* anonymous({params}) {{\n{body}\n}})")
            }
        }
    }

    fn default_policy_source(self, params: &str, body: &str) -> String {
        let prefix = match self {
            Self::Function => "function anonymous",
            Self::AsyncFunction => "async function anonymous",
            Self::GeneratorFunction => "function* anonymous",
            Self::AsyncGeneratorFunction => "async function* anonymous",
        };
        format!("{prefix}({params}\n) {{\n{body}\n}}")
    }
}

const TRUSTED_FUNCTION_CONSTRUCTOR_KINDS: [TrustedFunctionConstructorKind; 4] = [
    TrustedFunctionConstructorKind::Function,
    TrustedFunctionConstructorKind::AsyncFunction,
    TrustedFunctionConstructorKind::GeneratorFunction,
    TrustedFunctionConstructorKind::AsyncGeneratorFunction,
];

fn install_function_constructor_wrappers<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    global: v8::Local<'s, v8::Object>,
) -> Result<()> {
    for (index, kind) in TRUSTED_FUNCTION_CONSTRUCTOR_KINDS.into_iter().enumerate() {
        let data = crate::util::callback_data_index_value(scope, index);
        let constructor = v8::Function::builder(trusted_types_function_constructor_callback)
            .data(data)
            .length(1)
            .build(scope)
            .ok_or_else(|| anyhow!("failed to build {} Trusted Types wrapper", kind.name()))?;
        constructor.set_name(v8str(scope, kind.name()));
        if let Some(prototype) = eval_object(scope, kind.prototype_expression()) {
            let _ = prototype.define_own_property(
                scope,
                v8str(scope, "constructor").into(),
                constructor.into(),
                v8::PropertyAttribute::DONT_ENUM,
            );
        }
        if kind == TrustedFunctionConstructorKind::Function {
            define_global_value(scope, global, "Function", constructor.into())?;
        }
    }
    Ok(())
}

fn eval_object<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    source: &'static str,
) -> Option<v8::Local<'s, v8::Object>> {
    let source = v8str(scope, source);
    v8::Script::compile(scope, source, None)
        .and_then(|script| crate::script_execution::execute_compiled_script(scope, script))
        .and_then(|value| v8::Local::<v8::Object>::try_from(value).ok())
}

fn trusted_types_function_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    let Some(kind) = crate::util::callback_data_item(
        scope,
        &args,
        &TRUSTED_FUNCTION_CONSTRUCTOR_KINDS,
        "Trusted Types Function constructor wrappers",
    ) else {
        return;
    };
    let Some((params, body)) = function_constructor_source_parts(scope, &args, kind) else {
        return;
    };
    let source = kind.source_wrapper(&params, &body);
    let Some(source) = v8_string(scope, &source) else {
        return;
    };
    let Some(script) = v8::Script::compile(scope, source, None) else {
        return;
    };
    if let Some(function) = crate::script_execution::execute_compiled_script(scope, script) {
        rv.set(function);
    }
}

fn function_constructor_source_parts<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: &v8::FunctionCallbackArguments<'s>,
    kind: TrustedFunctionConstructorKind,
) -> Option<(String, String)> {
    let argument_count = args.length();
    if argument_count == 0 {
        let empty = v8::String::empty(scope);
        let body = trusted_script_string_for_function_constructor(scope, empty.into(), "", kind)?;
        return Some((String::new(), body));
    }
    let mut params = Vec::new();
    for index in 0..argument_count.saturating_sub(1) {
        params.push(js_value_to_string(scope, args.get(index))?);
    }
    let params = params.join(",");
    let body = trusted_script_string_for_function_constructor(
        scope,
        args.get(argument_count.saturating_sub(1)),
        &params,
        kind,
    )?;
    Some((params, body))
}

fn trusted_script_string_for_function_constructor<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
    params: &str,
    kind: TrustedFunctionConstructorKind,
) -> Option<String> {
    if let Some(value) = trusted_type_string(scope, value, TrustedTypeKind::Script) {
        return Some(value);
    }
    let original = js_value_to_string(scope, value)?;
    if trusted_types_eval_is_allowed(scope) {
        return Some(original);
    }
    let violation_sample = function_constructor_violation_sample(params, &original);
    let default_policy_source = kind.default_policy_source(params, &original);
    if let Some(default_value) = apply_default_trusted_type_policy(
        scope,
        &default_policy_source,
        TrustedTypeKind::Script,
        "Function",
        TrustedTypeErrorKind::Eval,
    ) {
        if default_value == default_policy_source {
            return Some(original);
        }
        dispatch_trusted_types_sink_violation_event(scope, "Function", &violation_sample);
        throw_eval_error(
            scope,
            "Trusted Types default policy must not transform strings passed to Function.",
        );
        return None;
    }
    dispatch_trusted_types_sink_violation_event(scope, "Function", &violation_sample);
    throw_trusted_type_error(
        scope,
        TrustedTypeErrorKind::Eval,
        "Function",
        TrustedTypeKind::Script,
        "Function",
    );
    None
}

fn trusted_types_eval_is_allowed(scope: &mut v8::PinScope<'_, '_>) -> bool {
    if let Some(allowed) = crate::worker::worker_allows_trusted_types_eval(scope) {
        return allowed;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return false;
    };
    unsafe { &*host_ptr }.allows_trusted_types_eval(scope)
}

fn function_constructor_violation_sample(params: &str, body: &str) -> String {
    format!("({params}\n) {{\n{body}\n}}")
}

fn dispatch_trusted_types_sink_violation_event(
    scope: &mut v8::PinScope<'_, '_>,
    sink: &str,
    sample: &str,
) {
    if crate::worker::get_worker_state(scope).is_some() {
        crate::worker::dispatch_worker_trusted_types_sink_violation_event(scope, sink, sample);
        return;
    }
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    unsafe { &mut *host_ptr }
        .dispatch_trusted_types_sink_csp_violation_event_best_effort(scope, host_ptr, sink, sample);
}

fn dispatch_trusted_types_sink_violation_event_without_stack(
    scope: &mut v8::PinScope<'_, '_>,
    sink: &str,
    sample: &str,
) {
    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    unsafe { &mut *host_ptr }
        .dispatch_trusted_types_sink_csp_violation_event_without_stack_best_effort(
            scope, host_ptr, sink, sample,
        );
}

fn throw_trusted_type_error(
    scope: &mut v8::PinScope<'_, '_>,
    error_kind: TrustedTypeErrorKind,
    api_name: &'static str,
    kind: TrustedTypeKind,
    sink: &'static str,
) {
    let message = format!(
        "Failed to execute '{api_name}': This document requires '{}' assignment for the '{}' sink.",
        kind.constructor_name(),
        sink
    );
    match error_kind {
        TrustedTypeErrorKind::Type => throw_type_error(scope, &message),
        TrustedTypeErrorKind::Eval => throw_eval_error(scope, &message),
        TrustedTypeErrorKind::ScriptExecution => {}
    }
}

fn throw_trusted_type_policy_result_error(
    scope: &mut v8::PinScope<'_, '_>,
    error_kind: TrustedTypeErrorKind,
    kind: TrustedTypeKind,
) {
    let message = format!(
        "Trusted Types default policy did not return a {} value.",
        kind.constructor_name()
    );
    match error_kind {
        TrustedTypeErrorKind::Type => throw_type_error(scope, &message),
        TrustedTypeErrorKind::Eval => throw_eval_error(scope, &message),
        TrustedTypeErrorKind::ScriptExecution => {}
    }
}

fn throw_eval_error(scope: &mut v8::PinScope<'_, '_>, message: &str) {
    let global = scope.get_current_context().global(scope);
    if let Some(constructor) = global
        .get(scope, v8str(scope, "EvalError").into())
        .and_then(|value| v8::Local::<v8::Function>::try_from(value).ok())
    {
        let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
        if let Some(error) = constructor.new_instance(scope, &[message.into()]) {
            scope.throw_exception(error.into());
            return;
        }
    }
    let message = v8_string(scope, message).unwrap_or_else(|| v8::String::empty(scope));
    scope.throw_exception(v8::Exception::error(scope, message));
}
