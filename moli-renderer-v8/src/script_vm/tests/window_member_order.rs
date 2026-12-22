use super::*;

const CHROME_ORDER: &str = include_str!("../../context_bootstrap/window_member_order.txt");
/// 普通 `http://` 页面上 Chrome 不提供的成员。
const SECURE_ONLY: &[&str] = &["cookieStore", "ondevicemotion", "ondeviceorientation", "ondeviceorientationabsolute", "onpointerrawupdate", "caches", "documentPictureInPicture", "fetchLater", "getScreenDetails", "queryLocalFonts", "showDirectoryPicker", "showOpenFilePicker", "showSaveFilePicker"];

fn window_keys(url: &str) -> (String, String) {
    let mut vm = new_storage_test_vm(url);
    let keys = vm.eval("Object.keys(window).filter(name => name !== 'huaibao').join('\\n')").expect("Window keys should be readable");
    let reserved = vm.eval("Object.entries(Object.getOwnPropertyDescriptors(window)).filter(([name, value]) => value.enumerable && 'value' in value && value.value === undefined).map(([name]) => name).join()").expect("Window descriptors should be readable");
    (keys, reserved)
}

#[test]
fn window_enumerable_members_follow_chrome_order() {
    let (keys, reserved) = window_keys("https://window-order.test/");
    assert_eq!(keys, CHROME_ORDER.trim_end());
    assert_eq!(reserved, "", "建页后不应留下占位成员");
}

#[test]
fn insecure_window_hides_secure_context_members() {
    let (keys, reserved) = window_keys("http://window-order.test/");
    assert_eq!(keys, CHROME_ORDER.lines().filter(|name| !SECURE_ONLY.contains(name)).collect::<Vec<_>>().join("\n"));
    assert_eq!(reserved, "");
    let mut vm = new_storage_test_vm("http://window-order.test/");
    let hidden = vm.eval("[...['usb', 'getBattery', 'clipboard', 'locks', 'canShare'].map(name => name in navigator), 'browsingTopics' in document, 'isExtended' in screen, 'geolocation' in navigator].join()").expect("insecure prototypes should be readable");
    assert_eq!(hidden, "false,false,false,false,false,false,false,true");
}

#[test]
fn window_replaceable_metrics_accept_assignment() {
    let mut vm = new_storage_test_vm("https://window-replaceable.test/");
    let result = vm.eval("['innerWidth', 'innerHeight', 'outerWidth', 'outerHeight', 'devicePixelRatio', 'scrollX', 'scrollY', 'pageXOffset', 'pageYOffset'].map(name => { const setter = typeof Object.getOwnPropertyDescriptor(window, name).set; window[name] = 'own'; return setter + ':' + window[name]; }).join()").expect("replaceable metrics should accept assignment");
    assert_eq!(result, ["function:own"; 9].join(","));
}
