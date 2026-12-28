use super::*;

#[derive(webidl::WebIdlArgs)]
#[webidl(prefix = "IDB cursor open")]
struct IdbOpenCursorArgs<'s> {
    #[webidl(converter = "raw")]
    query: Option<v8::Local<'s, v8::Value>>,
    #[webidl(index = 1, converter = "raw")]
    direction: Option<v8::Local<'s, v8::Value>>,
}

pub(in crate::context_bootstrap::indexed_db::stores) struct ParsedOpenCursorArgs {
    pub(in crate::context_bootstrap::indexed_db::stores) query: Option<IdbKeyRangeQuery>,
    pub(in crate::context_bootstrap::indexed_db::stores) direction: CursorDirection,
}

/// 解析 `openCursor`、`openKeyCursor` 的参数；`usable` 是仓库或索引的可用性检查，
/// 次序在方向之后、键之前。
pub(in crate::context_bootstrap::indexed_db::stores) fn parse_open_cursor_args<'s>(
    scope: &mut v8::PinScope<'s, '_>,
    args: v8::FunctionCallbackArguments<'s>,
    operation_name: &'static str,
    usable: impl FnOnce(&mut v8::PinScope<'s, '_>) -> bool,
) -> Option<ParsedOpenCursorArgs> {
    let parsed = webidl::parse_args::<IdbOpenCursorArgs<'s>>(scope, &args)?;
    let query_value = parsed.query.unwrap_or_else(|| v8::undefined(scope).into());
    let direction_value = parsed
        .direction
        .unwrap_or_else(|| v8::undefined(scope).into());
    let direction = match parse_cursor_direction(scope, direction_value, operation_name) {
        Ok(direction) => direction,
        Err(error) => {
            webidl::throw_error(scope, &error);
            return None;
        }
    };
    if !usable(scope) {
        return None;
    }
    let Ok(query) = parse_key_or_range(scope, query_value) else {
        crate::context_bootstrap::throw_dom_exception_value(scope, "The parameter is not a valid key.", "DataError");
        return None;
    };
    Some(ParsedOpenCursorArgs { query, direction })
}
