use super::*;

/// 普通 `http://` 页面上 Chrome 不提供的成员。
const SECURE_ONLY: &str = "['cookieStore', 'ondevicemotion', 'ondeviceorientation', 'ondeviceorientationabsolute', 'onpointerrawupdate', 'caches', 'documentPictureInPicture', 'fetchLater', 'getScreenDetails', 'queryLocalFonts', 'showDirectoryPicker', 'showOpenFilePicker', 'showSaveFilePicker']";

#[test]
fn insecure_window_hides_secure_context_members() {
    let mut vm = new_storage_test_vm("https://window-members.test/");
    assert_eq!(vm.eval(&format!("{SECURE_ONLY}.filter(name => !(name in window)).join()")).expect("secure members should be readable"), "");
    let mut vm = new_storage_test_vm("http://window-members.test/");
    assert_eq!(vm.eval(&format!("{SECURE_ONLY}.filter(name => name in window).join()")).expect("insecure members should be readable"), "");
    let hidden = vm.eval("[...['usb', 'getBattery', 'clipboard', 'locks', 'canShare'].map(name => name in navigator), 'browsingTopics' in document, 'isExtended' in screen, 'geolocation' in navigator].join()").expect("insecure prototypes should be readable");
    assert_eq!(hidden, "false,false,false,false,false,false,false,true");
}

/// 普通 `http://` 页面不露出仅安全上下文的接口，且不必先读 `navigator` 才隐藏原型成员；`InputDeviceInfo` 在 Chrome 中仍可见。
#[test]
fn insecure_window_hides_secure_context_interfaces() {
    let probe = "[...['GPU', 'GPUBufferUsage', 'XRSystem', 'ServiceWorker', 'CookieStore', 'Bluetooth', 'WebTransport', 'VideoDecoder', 'LockManager'].map(name => name in window), Object.getOwnPropertyNames(Navigator.prototype).includes('serviceWorker'), 'InputDeviceInfo' in window, 'audioWorklet' in BaseAudioContext.prototype].join()";
    let mut vm = new_storage_test_vm("https://window-interfaces.test/");
    assert_eq!(vm.eval(probe).expect("secure interfaces should be readable"), "true,true,true,true,true,true,true,true,true,true,true,true");
    let mut vm = new_storage_test_vm("http://window-interfaces.test/");
    assert_eq!(vm.eval(probe).expect("insecure interfaces should be readable"), "false,false,false,false,false,false,false,false,false,false,true,false");
}

#[test]
fn node_range_owns_boundary_containers() {
    let mut vm = new_storage_html_test_vm("https://node-range.test/");
    let result = vm.eval("(() => { const range = document.createRange(); range.selectNodeContents(document.body); let error = ''; try { Object.getOwnPropertyDescriptor(NodeRange.prototype, 'startContainer').get.call({}); } catch (e) { error = e.name + ': ' + e.message; } return [range.startContainer === document.body, range.endContainer === document.body, Object.getOwnPropertyNames(AbstractRange.prototype).join(), Object.getOwnPropertyNames(NodeRange.prototype).join(), error].join('|'); })()").expect("range probe should evaluate");
    assert_eq!(result, "true|true|startOffset,endOffset,collapsed,constructor|startContainer,endContainer,constructor|TypeError: Illegal invocation");
}

#[test]
fn window_replaceable_metrics_accept_assignment() {
    let mut vm = new_storage_test_vm("https://window-replaceable.test/");
    let result = vm.eval("['innerWidth', 'innerHeight', 'outerWidth', 'outerHeight', 'devicePixelRatio', 'scrollX', 'scrollY', 'pageXOffset', 'pageYOffset'].map(name => { const setter = typeof Object.getOwnPropertyDescriptor(window, name).set; window[name] = 'own'; return setter + ':' + window[name]; }).join()").expect("replaceable metrics should accept assignment");
    assert_eq!(result, ["function:own"; 9].join(","));
}

/// V8 每个对象最多 1020 个描述符；全局模板超过时所有惰性接口会静默变成 `undefined`，因此逐个读取。
#[test]
fn window_interfaces_are_all_readable() {
    let mut vm = new_storage_test_vm("https://window-interfaces.test/");
    let missing = vm.eval("Object.getOwnPropertyNames(window).filter(name => /^[A-Z]/.test(name) && !['Infinity', 'NaN'].includes(name) && !['function', 'object'].includes(typeof window[name])).join()").expect("Window interfaces should be readable");
    assert_eq!(missing, "");
}

/// 期望值取自 Chrome 154：没有设备与手势时，这些方法必须返回 Promise，而不是同步抛错或返回 `undefined`。
#[test]
fn platform_methods_settle_like_chrome_without_devices() {
    let mut vm = new_storage_test_vm("https://platform-methods.test/");
    vm.eval(
        r#"
        globalThis.platformResult = "pending";
        (async () => {
          const settle = async call => { try { const promise = call(); if (!(promise instanceof Promise)) return "同步:" + promise; const value = await promise; return Array.isArray(value) ? "[]" + value.length : String(value); } catch (error) { return error.name; } };
          return (await Promise.all([
            () => navigator.credentials.get(), () => navigator.credentials.create({}), () => navigator.credentials.preventSilentAccess(),
            () => navigator.usb.getDevices(), () => navigator.usb.requestDevice({}), () => navigator.usb.requestDevice({ filters: [] }), () => navigator.usb.requestDevice.call({}),
            () => navigator.wakeLock.request("screen"), () => navigator.xr.isSessionSupported("inline"), () => navigator.setAppBadge(-1),
            () => PublicKeyCredential.isUserVerifyingPlatformAuthenticatorAvailable(), () => queryLocalFonts(), () => showOpenFilePicker(),
            () => navigator.requestMediaKeySystemAccess("org.w3.clearkey", [{ videoCapabilities: [{ contentType: 'video/webm; codecs="vp9"' }] }]).then(access => access.keySystem + access.getConfiguration().videoCapabilities.length),
            () => navigator.requestMediaKeySystemAccess("unknown", [{}])
          ].map(settle))).join("|");
        })().then(result => { platformResult = result; }, error => { platformResult = String(error); });
        "#,
    )
    .expect("platform probes should evaluate");
    assert_eq!(
        vm.eval("platformResult").expect("platform probes should settle"),
        "NotSupportedError|NotSupportedError|undefined|[]0|TypeError|SecurityError|TypeError|[object WakeLockSentinel]|true|TypeError|false|SecurityError|SecurityError|org.w3.clearkey1|NotSupportedError"
    );
}

/// 逐个执行已到期的页面任务，直到队列为空。
fn run_ready_tasks(vm: &mut ScriptVm) {
    while vm.has_ready_timeout() { vm.run_next_timeout_for_test().expect("ready task should run"); }
}

/// 锁按名称排队：回调不与 `request()` 同步，独占锁释放后才轮到后面的请求；`steal` 抢占、`ifAvailable` 得到 null。
#[test]
fn lock_manager_serializes_requests_by_name() {
    let mut vm = new_storage_test_vm("https://lock-manager.test/");
    vm.eval(
        r#"
        globalThis.lockLog = [];
        const log = value => lockLog.push(value);
        let release;
        navigator.locks.request("a", lock => { log("1:" + lock.name + ":" + lock.mode); return new Promise(resolve => { release = resolve; }); }).then(value => log("完成" + value));
        navigator.locks.request("a", { ifAvailable: true }, lock => log("可用:" + lock));
        navigator.locks.request("a", async () => { log("2"); const state = await navigator.locks.query(); log(state.held.length + "/" + state.pending.length); return new Promise(() => {}); }).catch(error => log(error.name));
        navigator.locks.request("-a", () => {}).catch(error => log(error.name));
        log("同步");
        "#,
    )
    .expect("lock requests should evaluate");
    run_ready_tasks(&mut vm);
    vm.eval("release(7)").expect("first lock should release");
    run_ready_tasks(&mut vm);
    vm.eval("navigator.locks.request('a', { steal: true }, () => log('抢占')); 0").expect("lock should be stolen");
    run_ready_tasks(&mut vm);
    assert_eq!(vm.eval("lockLog.join()").expect("lock log should be readable"), "同步,NotSupportedError,1:a:exclusive,可用:null,完成7,2,1/0,AbortError,抢占");
}

/// 离线文档中的 `<select>` 由代理实现，Symbol 键不能被当作字符串转换。
#[test]
fn detached_select_proxy_accepts_symbol_keys() {
    let mut vm = new_storage_test_vm("https://select-proxy.test/");
    assert_eq!(vm.eval("(() => { const select = document.implementation.createHTMLDocument('').createElement('select'); return `${select}|${Symbol.iterator in select}|${select[Symbol.toStringTag]}`; })()").expect("select should stringify"), "[object HTMLSelectElement]|true|HTMLSelectElement");
}

/// 可信类型映射与逐项查询使用同一份数据。
#[test]
fn trusted_types_mapping_matches_chrome() {
    let mut vm = new_storage_test_vm("https://trusted-types-mapping.test/");
    assert_eq!(vm.eval("[Object.keys(trustedTypes.getTypeMapping()).join(), trustedTypes.getAttributeType('SCRIPT', 'SRC'), trustedTypes.getAttributeType('div', 'onclick'), trustedTypes.getAttributeType('div', 'id'), trustedTypes.getPropertyType('div', 'innerHTML'), trustedTypes.getPropertyType('script', 'text')].join('|')").expect("type mapping should be readable"), "embed,iframe,object,script,*|TrustedScriptURL|TrustedScript||TrustedHTML|TrustedScript");
}

/// 期望值取自 Chrome 154：接口别名、前缀样式名归并、着色器延迟删除与已读正文的克隆报错。
#[test]
fn window_surface_matches_chrome() {
    let mut vm = new_storage_html_test_vm("https://surface.test/");
    assert_eq!(vm.eval(include_str!("chrome_surface.js")).expect("surface probe should evaluate"), r#"{"policy":[true,"PermissionsPolicy","[object PermissionsPolicy]",true],"style":["box-shadow","animation-name"],"shader":[true,true,false,0],"clone":"TypeError: Failed to execute 'clone' on 'Request': Request body is already used","observer":false,"mathml":false}"#);
}
