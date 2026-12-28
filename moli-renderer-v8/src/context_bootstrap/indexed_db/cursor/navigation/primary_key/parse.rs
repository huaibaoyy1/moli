use super::*;

pub(super) fn parse_continue_primary_key_key<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    value: v8::Local<'s, v8::Value>,
) -> Option<Key> {
    match parse_idb_key(scope, value) {
        Ok(Some(key)) => Some(key),
        _ => {
            crate::context_bootstrap::throw_dom_exception_value(scope, "The parameter is not a valid key.", "DataError");
            None
        }
    }
}
