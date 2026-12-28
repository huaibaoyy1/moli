pub(crate) fn install_request_bindings(
    scope: &mut v8::PinScope<'_, '_, ()>,
    template: v8::Local<'_, v8::FunctionTemplate>,
) {
    let prototype = template.prototype_template(scope);
    RequestSlotAccessorsPrefixDeclaration::initialize_prototype_template(scope, prototype);
    install_response_body_methods(scope, prototype, true);
    RequestSlotAccessorsSuffixDeclaration::initialize_prototype_template(scope, prototype);
    crate::network_host::response::install_request_body_tail_methods(scope, prototype);
}

pub(crate) fn install_response_bindings<'s>(
    scope: &mut v8::PinScope<'s, '_, ()>,
    template: v8::Local<'s, v8::FunctionTemplate>,
) {
    ResponseTemplateMethodsDeclaration::initialize_template(scope, template);
    let prototype = template.prototype_template(scope);
    ResponseSlotAccessorsDeclaration::initialize_prototype_template(scope, prototype);
    install_response_body_methods(scope, prototype, false);
}

fn body_already_used<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    slot: &str,
) -> bool {
    if is_response_slot(slot) {
        return response_slot_bool(scope, object, slot)
            || body_stream_is_disturbed(scope, object, RESPONSE_BODY_SLOT, true);
    }
    request_slot_bool(scope, object, slot)
        || body_stream_is_disturbed(scope, object, REQUEST_BODY_SLOT, false)
}

fn body_stream_is_disturbed<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    object: v8::Local<'s, v8::Object>,
    body_slot: &'static str,
    response: bool,
) -> bool {
    let body = if response {
        response_slot_object(scope, object, body_slot)
    } else {
        request_slot_object(scope, object, body_slot)
    };
    body.is_some_and(|stream| readable_stream_disturbed(scope, stream))
}

fn is_response_slot(slot: &str) -> bool {
    matches!(
        slot,
        RESPONSE_TYPE_SLOT
            | RESPONSE_URL_SLOT
            | RESPONSE_INTERNAL_URL_SLOT
            | RESPONSE_REDIRECTED_SLOT
            | RESPONSE_STATUS_SLOT
            | RESPONSE_OK_SLOT
            | RESPONSE_STATUS_TEXT_SLOT
            | RESPONSE_HEADERS_SLOT
            | RESPONSE_BODY_SLOT
            | RESPONSE_BODY_USED_SLOT
    )
}
