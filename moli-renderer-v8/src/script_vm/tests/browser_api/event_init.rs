use super::*;

/// Chrome 156 对各事件初始化字典的读取顺序、转换结果与报错；`#` 开头是接口与读取顺序，其后是首次出现的成员。
/// 每个成员依次传入 Symbol、1、'x'、NaN、null、{}、-4294967298.7、[1]。由 `event_init.js` 在真实 Chrome 里运行得到。
const EXPECTED: &str = include_str!("event_init_chrome156.txt");
const PROBE: &str = include_str!("event_init.js");

/// 事件构造函数读取初始化字典的顺序、类型转换和报错必须与 Chrome 一致。
#[test]
fn event_init_dictionaries_match_chrome() {
    let mut vm = new_parsed_test_vm("https://event-init.test/", "<!doctype html><body></body>");
    let mut seen = std::collections::HashSet::new();
    let mut failures = Vec::new();
    for section in EXPECTED.split("\n# ").map(|section| section.trim_start_matches("# ").trim_end()) {
        let name = section.split_whitespace().next().expect("每段应以接口名开头");
        let probe = PROBE.trim_end().trim_end_matches(';');
        let actual = vm.eval(&format!("{probe}('{name}')")).unwrap_or_else(|error| format!("执行失败：{error}"));
        // 期望文件里重复的成员只在首次出现时记录，实际结果按同样规则去重。
        let actual = actual.lines().filter(|line| line.starts_with('#') || seen.insert((*line).to_owned())).collect::<Vec<_>>();
        let expected = std::iter::once(format!("# {section}")).flat_map(|section| section.lines().map(str::to_owned).collect::<Vec<_>>()).collect::<Vec<_>>();
        for line in &expected { if !actual.contains(&line.as_str()) { failures.push(format!("{name} 缺少：{line}")); } }
        for line in &actual { if !expected.iter().any(|expected| expected == line) { failures.push(format!("{name} 多出：{line}")); } }
    }
    assert!(failures.is_empty(), "{} 处与 Chrome 不同：\n{}", failures.len(), failures.join("\n"));
}

/// 事件对象保留构造时传入的来源设备、目标范围与动画。
#[test]
fn event_init_object_members_are_preserved() {
    let mut vm = new_parsed_test_vm("https://event-init.test/", "<!doctype html><body></body>");
    let result = vm
        .eval(
            r#"(() => {
                const source = new InputDeviceCapabilities({ firesTouchEvents: true });
                const devices = [UIEvent, FocusEvent, MouseEvent, KeyboardEvent, TouchEvent, InputEvent, CompositionEvent, WheelEvent, DragEvent, PointerEvent].every(Interface => new Interface('a', { sourceCapabilities: source }).sourceCapabilities === source);
                const range = new StaticRange({ startContainer: document, startOffset: 0, endContainer: document, endOffset: 0 });
                const input = new InputEvent('a', { targetRanges: [range], inputType: 'unknown' });
                const animation = document.body.animate([], 1);
                let live; try { new InputEvent('a', { targetRanges: [document.createRange()] }); } catch (error) { live = error.message; }
                return [devices, input.getTargetRanges()[0] === range, input.getTargetRanges() === input.getTargetRanges(), input.inputType === '',
                    new AnimationEvent('a', { animation }).animation === animation, new TransitionEvent('a', { animation }).animation === animation,
                    new MouseEvent('a', { relatedTarget: window }).relatedTarget === window, new KeyboardEvent('a', { keyCode: -1 }).which, live].join('|');
            })()"#,
        )
        .expect("事件成员应可读取");
    assert_eq!(result, "true|true|false|true|true|true|true|4294967295|Failed to construct 'InputEvent': Failed to read the 'targetRanges' property from 'InputEventInit': Failed to convert value to 'StaticRange'.");
}
