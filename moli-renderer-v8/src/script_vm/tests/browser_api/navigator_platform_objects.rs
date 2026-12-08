use super::*;

const PLATFORM_OBJECTS: &str = r#"[["gpu", "GPU"], ["keyboard", "Keyboard"], ["locks", "LockManager"], ["mediaSession", "MediaSession"], ["scheduling", "Scheduling"], ["ink", "Ink"], ["bluetooth", "Bluetooth"], ["credentials", "CredentialsContainer"], ["wakeLock", "WakeLock"], ["virtualKeyboard", "VirtualKeyboard"], ["devicePosture", "DevicePosture"], ["hid", "HID"], ["usb", "USB"], ["serial", "Serial"], ["xr", "XRSystem"], ["presentation", "Presentation"], ["windowControlsOverlay", "WindowControlsOverlay"], ["managed", "NavigatorManagedData"], ["login", "NavigatorLogin"], ["protectedAudience", "ProtectedAudience"]]"#;

/// 验证首层对象的品牌、原型和缓存；无参数，无返回值，行为不符时断言失败；只读取首层getter，不调用下级设备方法。
#[test]
fn navigator_platform_objects_have_native_identity_and_stable_references() {
    let mut vm = new_storage_test_vm("https://navigator-platform.test/");
    let result = vm.eval(&format!(r#"
        (() => {{
          const platforms = {PLATFORM_OBJECTS};
          const failures = [];
          for (const [key, name] of platforms) {{
            const descriptor = Object.getOwnPropertyDescriptor(Navigator.prototype, key);
            const object = navigator[key];
            if (!(object instanceof globalThis[name]) || Object.getPrototypeOf(object) !== globalThis[name].prototype) failures.push(key + ':prototype');
            if (object !== navigator[key] || Object.prototype.toString.call(object) !== '[object ' + name + ']') failures.push(key + ':identity');
            if (Object.hasOwn(navigator, key) || Object.getOwnPropertyNames(object).length !== 0) failures.push(key + ':own');
            if (descriptor.get.name !== 'get ' + key || descriptor.get.length !== 0 || descriptor.set !== undefined || !descriptor.enumerable || !descriptor.configurable) failures.push(key + ':descriptor');
            for (const fake of [null, undefined, {{}}, Navigator.prototype, Object.create(navigator), new Proxy(navigator, {{}})]) {{
              try {{ descriptor.get.call(fake); failures.push(key + ':receiver'); }}
              catch (error) {{ if (!(error instanceof TypeError)) failures.push(key + ':error'); }}
            }}
          }}
          return JSON.stringify(failures);
        }})()
    "#)).expect("Navigator首层对象应可读取");
    assert_eq!(result, "[]");
}

/// 验证缓存属于Navigator创建Realm，避免借用getter时落入调用者Realm；无参数，无返回值，失败触发断言；使用库内DOM fixture，不启动浏览器oracle。
#[test]
fn navigator_platform_objects_keep_the_owner_realm_when_getters_are_borrowed() {
    let mut vm = new_parsed_test_vm("https://navigator-platform-realm.test/", "<!doctype html><body></body>");
    let result = vm.eval(&format!(r#"
        (() => {{
          const platforms = {PLATFORM_OBJECTS};
          const frame = document.createElement('iframe');
          document.body.appendChild(frame);
          const child = frame.contentWindow;
          const childNavigator = child.navigator;
          const failures = [];
          for (const [key, name] of platforms) {{
            const parentGetter = Object.getOwnPropertyDescriptor(Navigator.prototype, key).get;
            const object = parentGetter.call(childNavigator);
            const parent = navigator[key];
            const childGetter = Object.getOwnPropertyDescriptor(child.Navigator.prototype, key).get;
            if (object !== childNavigator[key] || object === parent || Object.getPrototypeOf(object) !== child[name].prototype) failures.push(key + ':owner');
            if (childGetter.call(navigator) !== parent || Object.getPrototypeOf(parent) !== globalThis[name].prototype) failures.push(key + ':borrow');
          }}
          frame.remove();
          return JSON.stringify(failures);
        }})()
    "#)).expect("借用getter仍应在对象所属Realm构造");
    assert_eq!(result, "[]");
}

/// 验证对象在访问前不创建且不调用可改写的公开GPU构造器；无参数，无返回值，失败触发断言；依赖内部缓存诊断区分检测与真正访问。
#[test]
fn navigator_platform_objects_are_lazy_and_ignore_replaced_public_constructors() {
    let mut vm = new_storage_test_vm("https://navigator-platform-lazy.test/");
    let before = vm.with_default_context_scope_and_checkpoint_for_test(|scope, _| {
        Ok(crate::context_bootstrap::materialized_navigator_subobject_keys(scope))
    }).expect("应可读取Navigator缓存诊断");
    assert!(before.is_empty());
    assert_eq!(vm.eval(&format!(r#"
        {PLATFORM_OBJECTS}.every(([key]) => typeof Object.getOwnPropertyDescriptor(Navigator.prototype, key).get === 'function')
    "#)).expect("仅查看getter声明不创建对象"), "true");
    let after = vm.with_default_context_scope_and_checkpoint_for_test(|scope, _| {
        Ok(crate::context_bootstrap::materialized_navigator_subobject_keys(scope))
    }).expect("应可读取检测后的缓存");
    assert!(after.is_empty());
    let result = vm.eval(r#"
        (() => {
          const prototype = GPU.prototype;
          Object.defineProperty(globalThis, 'GPU', { value: function () { throw new Error('public constructor must not run'); }, configurable: true });
          const object = navigator.gpu;
          return object === navigator.gpu && Object.getPrototypeOf(object) === prototype && Object.prototype.toString.call(object) === '[object GPU]';
        })()
    "#).expect("内部对象绑定不调用页面替换的GPU构造器");
    assert_eq!(result, "true");
    let cached = vm.with_default_context_scope_and_checkpoint_for_test(|scope, _| {
        Ok(crate::context_bootstrap::materialized_navigator_subobject_keys(scope))
    }).expect("应只创建被访问的GPU对象");
    assert_eq!(cached, vec!["gpu"]);
}
