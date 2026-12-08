/// 返回Chromium命名属性的枚举顺序；scope为所属Realm，返回真实原生字段列表，无异常；不含按声明条目单独枚举的数字索引。
pub(crate) fn style_named_property_names<'s>(scope: &mut v8::PinScope<'s, '_>) -> v8::Local<'s, v8::Array> {
    let names = CHROMIUM_STYLE_NAMES.iter().filter_map(|name| v8_string(scope, name).map(Into::into)).collect::<Vec<_>>();
    v8::Array::new_with_elements(scope, &names)
}

/// 为脱离DOM的样式实例安装命名拦截器；instance为原生实例模板，无返回值或异常；与live样式共用字段元数据和实际CSS读写状态。
fn install_style_named_properties(instance: v8::Local<'_, v8::ObjectTemplate>) {
    instance.set_named_property_handler(v8::NamedPropertyHandlerConfiguration::new().getter(detached_style_named_getter).setter(detached_style_named_setter).query(detached_style_named_query).enumerator(detached_style_named_enumerator));
}

/// 读取命名CSS字段；scope/key/args为Realm、名称及原生holder，rv返回真实样式值；未知名称或非法holder不拦截，转换失败保留V8异常。
fn detached_style_named_getter<'s>(scope: &mut v8::PinScope<'s, '_>, key: v8::Local<'s, v8::Name>, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Value>) -> v8::Intercepted {
    if !is_lightweight_style_object(scope, args.holder()) { return v8::Intercepted::kNo; }
    let Ok(key) = v8::Local::<v8::String>::try_from(key) else { return v8::Intercepted::kNo; };
    let key = key.to_rust_string_lossy(scope);
    if !css_style_declaration_exposes_property_name(&key) { return v8::Intercepted::kNo; }
    let name = canonical_style_property_identifier(&key);
    let value = style_property_value(scope, args.holder(), &name);
    if let Some(value) = v8_string(scope, &value) { rv.set(value.into()); }
    v8::Intercepted::kYes
}

/// 写入命名CSS字段；scope/key/value/args为作用域、名称、JS值及holder，无返回数据；未知字段交回V8，合法字段复用解析/通知并保留转换异常。
fn detached_style_named_setter<'s>(scope: &mut v8::PinScope<'s, '_>, key: v8::Local<'s, v8::Name>, value: v8::Local<'s, v8::Value>, args: v8::PropertyCallbackArguments<'s>, _rv: v8::ReturnValue<'_, v8::Boolean>) -> v8::Intercepted {
    if !is_lightweight_style_object(scope, args.holder()) { return v8::Intercepted::kNo; }
    let Ok(key) = v8::Local::<v8::String>::try_from(key) else { return v8::Intercepted::kNo; };
    let key = key.to_rust_string_lossy(scope);
    if !css_style_declaration_exposes_property_name(&key) { return v8::Intercepted::kNo; }
    let name = canonical_style_property_identifier(&key);
    let value = if value.is_null_or_undefined() { String::new() } else { let Some(value) = value.to_string(scope) else { return v8::Intercepted::kYes; }; value.to_rust_string_lossy(scope) };
    set_style_entry(scope, args.holder(), &name, &value, false);
    notify_style_changed(scope, args.holder());
    v8::Intercepted::kYes
}

/// 声明虚拟自有CSS字段描述符；scope/key/args为Realm、属性名及holder，rv返回属性标志；无异常，epub别名按Chromium设为非枚举。
fn detached_style_named_query<'s>(scope: &mut v8::PinScope<'s, '_>, key: v8::Local<'s, v8::Name>, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Integer>) -> v8::Intercepted {
    if !is_lightweight_style_object(scope, args.holder()) { return v8::Intercepted::kNo; }
    let Ok(key) = v8::Local::<v8::String>::try_from(key) else { return v8::Intercepted::kNo; };
    let key = key.to_rust_string_lossy(scope);
    if !css_style_declaration_exposes_property_name(&key) { return v8::Intercepted::kNo; }
    rv.set_int32(if key.starts_with("epub") { v8::PropertyAttribute::DONT_ENUM.as_u32() as i32 } else { 0 });
    v8::Intercepted::kYes
}

/// 返回脱离DOM样式的命名字段；scope/args为Realm及holder，rv返回字段数组，无异常；原型不持私有状态时返回空数组。
fn detached_style_named_enumerator<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::PropertyCallbackArguments<'s>, mut rv: v8::ReturnValue<'_, v8::Array>) {
    if is_lightweight_style_object(scope, args.holder()) { rv.set(style_named_property_names(scope)); } else { rv.set(v8::Array::new(scope, 0)); }
}
