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
    let probe = "[...['GPU', 'GPUBufferUsage', 'XRSystem', 'ServiceWorker', 'CookieStore', 'Bluetooth', 'WebTransport', 'VideoDecoder', 'LockManager'].map(name => name in window), Object.getOwnPropertyNames(Navigator.prototype).includes('serviceWorker'), 'InputDeviceInfo' in window].join()";
    let mut vm = new_storage_test_vm("https://window-interfaces.test/");
    assert_eq!(vm.eval(probe).expect("secure interfaces should be readable"), "true,true,true,true,true,true,true,true,true,true,true");
    let mut vm = new_storage_test_vm("http://window-interfaces.test/");
    assert_eq!(vm.eval(probe).expect("insecure interfaces should be readable"), "false,false,false,false,false,false,false,false,false,false,true");
}

#[test]
fn node_range_owns_boundary_containers() {
    let mut vm = new_storage_test_vm("https://node-range.test/");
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
