use std::pin::pin;
use moli_v8_test_util::ensure_v8;
use moli_webapi_declare::WebApiFunctionTemplate;

/// 只读取一次入参数组；scope/args/rv为V8调用，写回首元素；JS getter异常保留，不提前执行摘要。
fn first<'s>(scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) {
    let array = v8::Local::<v8::Array>::try_from(args.get(0)).unwrap();
    if let Some(value) = array.get_index(scope, 0) { rv.set(value); }
}

/// 原样返回参数；scope无额外用途，args/rv为当前调用；不读取对象属性，不吞异常，供trace旁路回归使用。
fn echo<'s>(_scope: &mut v8::PinScope<'s, '_>, args: v8::FunctionCallbackArguments<'s>, mut rv: v8::ReturnValue<'s>) { rv.set(args.get(0)); }

#[derive(WebApiFunctionTemplate)]
#[webapi(name = "TraceProbe", constructor = "illegal")]
struct TraceProbe {
    #[webapi(method, length = 1, callback = first)]
    first: (),
    #[webapi(method, length = 1, callback = echo)]
    echo: (),
}

/// 验证关闭trace时不读取参数/返回数组的getter；无参数，无返回，断言失败即错误；使用独立测试二进制固定全局开关。
#[test]
fn disabled_trace_never_reads_user_properties() {
    moli_trace::configure_webidl_trace(false, "top");
    ensure_v8();
    let mut isolate = v8::Isolate::new(v8::CreateParams::default());
    let scope = pin!(v8::HandleScope::new(&mut isolate));
    let scope = &mut scope.init();
    let context = v8::Context::new(scope, Default::default());
    let scope = &mut v8::ContextScope::new(scope, context);
    let constructor = TraceProbe::build(scope).get_function(scope).unwrap();
    let key = v8::String::new(scope, "TraceProbe").unwrap();
    context.global(scope).set(scope, key.into(), constructor.into()).unwrap();
    let script = r#"(() => {
        const probe=Object.create(TraceProbe.prototype), values=[1,2];let reads=0;
        Object.defineProperty(values,0,{get(){reads++;return 7;}});
        const value=probe.first(values),firstReads=reads;reads=0;
        const same=probe.echo(values)===values,echoReads=reads;
        const throwing=[1];Object.defineProperty(throwing,0,{get(){throw Error('trace must not read');}});
        return JSON.stringify([value,firstReads,same,echoReads,probe.echo(throwing)===throwing]);
    })()"#;
    let source = v8::String::new(scope, script).unwrap();
    let value = v8::Script::compile(scope, source, None).unwrap().run(scope).unwrap();
    assert_eq!(value.to_rust_string_lossy(scope), "[7,1,true,0,true]");
}
