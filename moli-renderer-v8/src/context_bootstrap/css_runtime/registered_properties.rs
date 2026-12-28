use super::*;
use crate::{
    context_bootstrap::range::current_document_object,
    document_runtime::DomHandle,
    native_bridge::{callback_value_dom_handle, child_window_handle_from_marker_data},
    style_engine::{CssCustomPropertyRegistration, CssCustomPropertyRegistrationError},
    util::{get_private_value, set_private_value},
    webidl,
};
use style::stylist::RegisterCustomPropertyResult;

const CSS_OWNER_DOCUMENT_HANDLE_SLOT: &str = "__moliCssOwnerDocumentHandle";

#[derive(webidl::WebIdlDictionary)]
#[webidl(prefix = "PropertyDefinition")]
struct PropertyDefinition {
    // 成员按 WebIDL 规定的字母序读取，缺多个必填项时先报 inherits。
    #[webidl(required)]
    inherits: bool,
    initial_value: Option<String>,
    #[webidl(required)]
    name: String,
    #[webidl(default = "*")]
    syntax: String,
}

pub(super) fn css_register_property_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    _rv: v8::ReturnValue<'_, v8::Value>,
) {
    let raw = args.get(0);
    let parsed = match webidl::parse_dictionary::<PropertyDefinition>(
        scope,
        raw,
        webidl::Context::argument("CSS.registerProperty", 1),
    ) {
        Ok(Some(parsed)) => parsed,
        Ok(None) => {
            webidl::throw_type_error(
                scope,
                "Failed to execute 'registerProperty' on 'CSS': The provided value is not of type 'PropertyDefinition'.",
            );
            return;
        }
        Err(error) => {
            webidl::throw_error(scope, &error);
            return;
        }
    };

    let registration = CssCustomPropertyRegistration {
        name: parsed.name,
        syntax: parsed.syntax,
        inherits: parsed.inherits,
        initial_value: parsed.initial_value,
    };

    let Some(host_ptr) = context_host_ptr_from_global_bridge(scope) else {
        return;
    };
    let Some(document_handle) = css_register_property_document_handle(scope, args.this()) else {
        return;
    };
    let host = unsafe { &mut *host_ptr };
    match host
        .validate_css_custom_property_registration_for_document(document_handle, &registration)
    {
        RegisterCustomPropertyResult::SuccessfullyRegistered => {}
        RegisterCustomPropertyResult::AlreadyRegistered => {
            webidl::throw_dom_exception(
                scope,
                "InvalidModificationError",
                "The name provided has already been registered.",
            );
            return;
        }
        error => {
            throw_css_property_registration_error(scope, error);
            return;
        }
    }

    match host.register_css_custom_property_for_document(document_handle, registration) {
        Ok(()) => {}
        Err(CssCustomPropertyRegistrationError::AlreadyRegistered) => {
            webidl::throw_dom_exception(
                scope,
                "InvalidModificationError",
                "The name provided has already been registered.",
            );
        }
    }
}

pub(super) fn set_css_owner_document_handle(
    scope: &mut v8::PinScope<'_, '_>,
    css: v8::Local<'_, v8::Object>,
    document_handle: DomHandle,
) {
    let value = v8::BigInt::new_from_u64(scope, document_handle.index() as u64);
    set_private_value(scope, css, CSS_OWNER_DOCUMENT_HANDLE_SLOT, value.into());
}

fn css_register_property_document_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    css_owner_document_handle(scope, receiver).or_else(|| {
        current_document_object(scope)
            .and_then(|document| callback_value_dom_handle(scope, document.into()))
    })
}

fn css_owner_document_handle<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    receiver: v8::Local<'s, v8::Object>,
) -> Option<DomHandle> {
    get_private_value(scope, receiver, CSS_OWNER_DOCUMENT_HANDLE_SLOT)
        .and_then(|value| child_window_handle_from_marker_data(scope, value))
}

fn throw_css_property_registration_error(
    scope: &mut v8::PinScope<'_, '_>,
    error: RegisterCustomPropertyResult,
) {
    let message = match error {
        RegisterCustomPropertyResult::InvalidName => {
            "Custom property names must start with '--'."
        }
        RegisterCustomPropertyResult::InvalidSyntax => {
            "The syntax provided is not a valid custom property syntax."
        }
        RegisterCustomPropertyResult::NoInitialValue => {
            "An initial value must be provided if the syntax is not '*'"
        }
        RegisterCustomPropertyResult::InvalidInitialValue => {
            "The initial value provided does not parse for the given syntax."
        }
        RegisterCustomPropertyResult::InitialValueNotComputationallyIndependent => {
            "The initial value provided is not computationally independent."
        }
        RegisterCustomPropertyResult::AlreadyRegistered => {
            webidl::throw_dom_exception(
                scope,
                "InvalidModificationError",
                "The name provided has already been registered.",
            );
            return;
        }
        RegisterCustomPropertyResult::SuccessfullyRegistered => {
            unreachable!("successful CSS.registerProperty validation is not an error")
        }
    };
    webidl::throw_dom_exception(scope, "SyntaxError", message);
}
