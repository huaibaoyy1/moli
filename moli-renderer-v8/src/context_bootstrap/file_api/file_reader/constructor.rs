use super::*;

pub(in crate::context_bootstrap) fn file_reader_constructor_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'_, v8::Value>,
) {
    initialize_file_reader_object(scope, args.this());
    rv.set(args.this().into());
}
