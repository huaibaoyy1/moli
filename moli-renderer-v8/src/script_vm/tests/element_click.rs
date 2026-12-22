use super::*;
use crate::runtime::{RendererElementClickTarget, RendererPointerEventProperties};

#[test]
fn native_element_click_initializes_layout_once() {
    let mut vm = new_parsed_test_vm(
        "https://click-native-geometry.test/",
        "<!doctype html><button id=target style='position:absolute;left:40px;top:40px;width:120px;height:70px'>go</button>",
    );
    let target = vm.document_runtime.get_element_by_id("target").unwrap();
    let before = vm.layout_pass_observability_for_test().1;
    for _ in 0..2 {
        assert!(matches!(
            vm.prepare_element_click(target).unwrap(),
            RendererElementClickTarget::Pointer(_)
        ));
        assert_eq!(vm.layout_pass_observability_for_test().1, before + 1);
    }
}

#[test]
fn native_element_click_follows_style_changes() {
    for native_sequence in [false, true] {
        let mut vm = new_parsed_test_vm(
            "https://click-snapshot.test/",
            "<!doctype html><button id=target style='position:absolute;left:40px;top:40px;width:120px;height:70px'>go</button>",
        );
        vm.eval("window.events=[];for(const type of ['mousemove','mousedown','mouseup','click'])document.addEventListener(type,e=>events.push([type,e.target.id]))").unwrap();
        let target = vm.document_runtime.get_element_by_id("target").unwrap();
        let RendererElementClickTarget::Pointer(first) = vm.prepare_element_click(target).unwrap() else {
            panic!("real layout must prepare pointer input");
        };
        assert_eq!((first.root_x, first.root_y), (100.0, 75.0));
        vm.eval("target.style.left='300px'").unwrap();
        let RendererElementClickTarget::Pointer(click) = vm.prepare_element_click(target).unwrap() else {
            panic!("real layout must prepare pointer input");
        };
        assert_eq!((click.root_x, click.root_y), (360.0, 75.0));
        if native_sequence {
            vm.dispatch_prepared_element_click(click).unwrap();
        } else {
            for (event, buttons) in [("mousemove", 0), ("mousedown", 1), ("mouseup", 0)] {
                vm.dispatch_mouse_event_at_point_with_pointer(
                    click.root_x,
                    click.root_y,
                    event,
                    0,
                    Some(buttons),
                    i32::from(event != "mousemove"),
                    0.0,
                    0.0,
                    RendererPointerEventProperties::default(),
                )
                .unwrap();
            }
        }
        assert_eq!(
            vm.eval("JSON.stringify(events)").unwrap(),
            r#"[["mousemove","target"],["mousedown","target"],["mouseup","target"],["click","target"]]"#
        );
    }
}

#[test]
fn native_element_click_mock_preparation_does_not_build_layout() {
    let mut vm = new_parsed_test_vm(
        "https://click-mock.test/",
        "<!doctype html><html><body><button id=target>go</button></body></html>",
    );
    vm.set_layout_policy(moli_page_types::LayoutPolicy::Mock);
    let target = vm.document_runtime.get_element_by_id("target").unwrap();
    let before = vm.layout_pass_observability_for_test().1;
    assert_eq!(
        vm.prepare_element_click(target).unwrap(),
        RendererElementClickTarget::DomActivation
    );
    assert_eq!(vm.layout_pass_observability_for_test().1, before);
}

#[test]
fn native_element_click_does_not_publish_after_scrolling_an_offscreen_target() {
    let mut vm = new_rendered_test_vm(
        "https://click-offscreen.test/",
        "<!doctype html><button id=target style='position:absolute;top:3000px'>go</button>",
    );
    let target = vm.document_runtime.get_element_by_id("target").unwrap();
    let before = vm.layout_pass_observability_for_test().1;
    assert!(matches!(
        vm.prepare_element_click(target),
        Err(crate::runtime::RendererElementClickError::NoClickableRect)
    ));
    assert_eq!(vm.layout_pass_observability_for_test().1, before);
    publish_layout_for_test(&mut vm);
    assert!(matches!(
        vm.prepare_element_click(target).unwrap(),
        RendererElementClickTarget::Pointer(_)
    ));
    assert_eq!(vm.layout_pass_observability_for_test().1, before + 1);
}
