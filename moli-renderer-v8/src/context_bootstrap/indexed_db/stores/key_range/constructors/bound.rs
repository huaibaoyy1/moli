use super::*;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDBKeyRange.bound")]
struct IdbKeyRangeBoundArgs<'s> {
    #[webidl(required, converter = "raw")]
    lower: v8::Local<'s, v8::Value>,
    #[webidl(required, converter = "raw")]
    upper: v8::Local<'s, v8::Value>,
    #[webidl(default = false)]
    lower_open: bool,
    #[webidl(default = false)]
    upper_open: bool,
}

pub(in crate::context_bootstrap::indexed_db) fn idb_key_range_bound_callback<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    mut rv: v8::ReturnValue<'s, v8::Value>,
) {
    let Some(parsed) = webidl::parse_args::<IdbKeyRangeBoundArgs<'s>>(scope, &args) else {
        return;
    };
    let lower = match parse_idb_key(scope, parsed.lower) {
        Ok(Some(key)) => key,
        _ => {
            crate::context_bootstrap::throw_dom_exception_value(scope, "The parameter is not a valid key.", "DataError");
            return;
        }
    };
    let upper = match parse_idb_key(scope, parsed.upper) {
        Ok(Some(key)) => key,
        _ => {
            crate::context_bootstrap::throw_dom_exception_value(scope, "The parameter is not a valid key.", "DataError");
            return;
        }
    };
    if compare_idb_keys(&lower, &upper) > 0 {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The lower key is greater than the upper key.", "DataError");
        return;
    }
    if (parsed.lower_open || parsed.upper_open) && compare_idb_keys(&lower, &upper) == 0 {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The lower key and upper key are equal and one of the bounds is open.", "DataError");
        return;
    }
    let range = IdbKeyRangeQuery {
        lower: Some(lower),
        upper: Some(upper),
        lower_open: parsed.lower_open,
        upper_open: parsed.upper_open,
    };
    if let Some(object) = create_key_range_object(scope, &range) {
        rv.set(object.into());
    } else {
        rv.set_undefined();
    }
}
