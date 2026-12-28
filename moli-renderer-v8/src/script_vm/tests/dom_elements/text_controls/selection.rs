#[test]
fn text_control_selection_methods_parse_webidl_arguments() {
    let mut vm = new_storage_test_vm("https://forms-selection-webidl.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'text';
              input.value = 'abcdef';
              function probe(callback) {
                try {
                  return String(callback());
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              input.setSelectionRange(undefined, '3.9', null);
              const first = `${input.selectionStart},${input.selectionEnd},${input.selectionDirection}`;
              const missing = probe(() => input.setSelectionRange(1));
              const symbolDirection = probe(() => input.setSelectionRange(0, 1, Symbol()));
              const afterFailed = `${input.selectionStart},${input.selectionEnd},${input.selectionDirection}`;
              input.setSelectionRange(0, 1, 'backward');
              const backward = `${input.selectionStart},${input.selectionEnd},${input.selectionDirection}`;
              input.selectionDirection = 'forward';
              const forward = `${input.selectionStart},${input.selectionEnd},${input.selectionDirection}`;
              input.setSelectionRange(-1, 2);
              return [
                first,
                missing,
                symbolDirection,
                afterFailed,
                backward,
                forward,
                `${input.selectionStart},${input.selectionEnd},${input.selectionDirection}`
              ].join('|');
            })()
            "#,
        )
        .expect("text control selection methods should parse WebIDL arguments");

    assert_eq!(
        result,
        "0,3,forward|throw:TypeError|throw:TypeError|0,3,forward|0,1,backward|0,1,forward|2,2,forward"
    );
}

#[test]
fn text_control_selection_accessors_use_owner_prototypes() {
    let mut vm = new_storage_test_vm("https://forms-selection-prototypes.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const assert = (condition, message) => {
                if (!condition) throw new Error(message);
              };
              const own = (object, name) =>
                Object.prototype.hasOwnProperty.call(object, name);
              const accessor = (prototype, name) => {
                const descriptor = Object.getOwnPropertyDescriptor(prototype, name);
                assert(!!descriptor, `${name} descriptor missing`);
                assert(typeof descriptor.get === "function", `${name} getter`);
                assert(typeof descriptor.set === "function", `${name} setter`);
                assert(descriptor.enumerable === true, `${name} enumerable`);
                assert(descriptor.configurable === true, `${name} configurable`);
              };

              for (const prototype of [HTMLInputElement.prototype, HTMLTextAreaElement.prototype]) {
                accessor(prototype, "selectionStart");
                accessor(prototype, "selectionEnd");
                accessor(prototype, "selectionDirection");
              }

              const input = document.createElement("input");
              input.type = "text";
              input.value = "abcdef";
              const textarea = document.createElement("textarea");
              textarea.value = "ghijkl";
              const detachedDoc = document.implementation.createHTMLDocument("");
              const detachedInput = detachedDoc.createElement("input");
              detachedInput.type = "text";
              detachedInput.value = "mnop";
              const detachedTextarea = detachedDoc.createElement("textarea");
              detachedTextarea.value = "qrst";

              for (const element of [input, textarea, detachedInput, detachedTextarea]) {
                for (const name of ["selectionStart", "selectionEnd", "selectionDirection"]) {
                  assert(!own(element, name), `${element.localName}.${name} should not be own before set`);
                }
              }

              input.selectionStart = 1;
              input.selectionEnd = 3;
              input.selectionDirection = "backward";
              textarea.selectionStart = 2;
              textarea.selectionEnd = 4;
              detachedInput.selectionStart = 1;
              detachedInput.selectionEnd = 2;
              detachedTextarea.selectionStart = 1;
              detachedTextarea.selectionEnd = 3;

              for (const element of [input, textarea, detachedInput, detachedTextarea]) {
                for (const name of ["selectionStart", "selectionEnd", "selectionDirection"]) {
                  assert(!own(element, name), `${element.localName}.${name} should stay inherited`);
                  assert(delete element[name], `${element.localName}.${name} delete`);
                  assert(!own(element, name), `${element.localName}.${name} should not be own after delete`);
                }
              }

              return [
                input.selectionStart,
                input.selectionEnd,
                input.selectionDirection,
                textarea.selectionStart,
                textarea.selectionEnd,
                detachedInput.selectionStart,
                detachedInput.selectionEnd,
                detachedTextarea.selectionStart,
                detachedTextarea.selectionEnd
              ].join("|");
            })()
            "#,
        )
        .expect("text control selection prototype accessors should evaluate");

    assert_eq!(result, "1|3|backward|2|4|1|2|1|3");
}

#[test]
fn text_control_value_setters_reset_selection_only_when_api_value_changes() {
    let mut vm = new_storage_test_vm("https://forms-selection-value-reset.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'text';
              input.value = 'hello';
              input.setSelectionRange(1, 3, 'backward');
              input.value = 'hello';
              const inputSame = [
                input.selectionStart,
                input.selectionEnd,
                input.selectionDirection
              ].join(':');
              input.value = 'hello2';
              const inputDifferent = [
                input.selectionStart,
                input.selectionEnd,
                input.selectionDirection
              ].join(':');

              const textarea = document.createElement('textarea');
              textarea.value = 'hell\no';
              textarea.setSelectionRange(1, 3, 'backward');
              textarea.value = 'hell\r\no';
              const textareaSame = [
                textarea.selectionStart,
                textarea.selectionEnd,
                textarea.selectionDirection
              ].join(':');
              textarea.value = 'hello2';
              const textareaDifferent = [
                textarea.selectionStart,
                textarea.selectionEnd,
                textarea.selectionDirection
              ].join(':');

              return [
                inputSame,
                inputDifferent,
                textareaSame,
                textareaDifferent
              ].join('|');
            })()
            "#,
        )
        .expect("text control value selection reset should evaluate");

    assert_eq!(result, "1:3:backward|6:6:forward|1:3:backward|6:6:forward");
}
#[test]
fn text_control_default_value_type_and_reset_paths_clamp_selection() {
    let mut vm = new_storage_test_vm("https://forms-selection-clamp-reset.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const textarea = document.createElement('textarea');
              textarea.textContent = 'foobar';
              textarea.selectionStart = 3;
              textarea.selectionEnd = 5;
              textarea.firstChild.remove();
              const textareaAfterRemove = `${textarea.selectionStart}:${textarea.selectionEnd}`;
              textarea.appendChild(document.createTextNode('foobar'));
              textarea.selectionStart = 3;
              textarea.selectionEnd = 5;
              textarea.defaultValue = 'foobar';
              const textareaAfterDefault = `${textarea.selectionStart}:${textarea.selectionEnd}`;

              const urlInput = document.createElement('input');
              urlInput.type = 'text';
              urlInput.value = 'http://example.com   ';
              urlInput.type = 'url';
              const urlAfterType = `${urlInput.selectionStart}:${urlInput.selectionEnd}`;

              const colorInput = document.createElement('input');
              colorInput.type = 'text';
              colorInput.value = '#123456xx';
              colorInput.type = 'color';
              colorInput.type = 'text';
              const colorAfterType = `${colorInput.selectionStart}:${colorInput.selectionEnd}`;

              const checkboxFromNumber = document.createElement('input');
              checkboxFromNumber.type = 'number';
              checkboxFromNumber.value = 'bad';
              checkboxFromNumber.type = 'checkbox';
              const checkboxAfterType = checkboxFromNumber.value;

              const radioFromDate = document.createElement('input');
              radioFromDate.type = 'date';
              radioFromDate.value = 'not-a-date';
              radioFromDate.type = 'radio';
              const radioAfterType = radioFromDate.value;

              const hiddenToText = document.createElement('input');
              hiddenToText.type = 'hidden';
              hiddenToText.value = 'abcdefghij';
              hiddenToText.type = 'text';
              const hiddenToTextSelection = `${hiddenToText.selectionStart}:${hiddenToText.selectionEnd}`;

              const checkboxToSearch = document.createElement('input');
              checkboxToSearch.type = 'checkbox';
              checkboxToSearch.type = 'search';
              const checkboxToSearchSelection = `${checkboxToSearch.selectionStart}:${checkboxToSearch.selectionEnd}`;

              const form = document.createElement('form');
              const resetInput = document.createElement('input');
              resetInput.type = 'text';
              resetInput.setAttribute('value', 'abc');
              form.append(resetInput);
              resetInput.value = 'abcde';
              form.reset();
              const afterFormReset = `${resetInput.value}:${resetInput.selectionStart}:${resetInput.selectionEnd}`;

              return [
                textareaAfterRemove,
                textareaAfterDefault,
                urlAfterType,
                colorAfterType,
                checkboxAfterType,
                radioAfterType,
                hiddenToTextSelection,
                checkboxToSearchSelection,
                afterFormReset
              ].join('|');
            })()
            "#,
        )
        .expect("text control selection clamp/reset paths should evaluate");

    assert_eq!(result, "0:0|0:0|18:18|0:0|on|on|0:0|0:0|abc:3:3");
}

#[test]
fn input_click_activation_state_and_type_change_defaults_match_browser_order() {
    let mut vm = new_storage_html_test_vm("https://forms-input-click-activation.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const host = document.body || document.documentElement || document;
  const results = [];

  const checkbox = document.createElement('input');
  checkbox.type = 'checkbox';
  host.appendChild(checkbox);
  const checkboxEvents = [];
  checkbox.addEventListener('click', event => {
    checkboxEvents.push(`click:${checkbox.checked}`);
    event.preventDefault();
    checkboxEvents.push(`prevented:${checkbox.checked}`);
  });
  checkbox.click();
  checkboxEvents.push(`after:${checkbox.checked}`);
  results.push(checkboxEvents.join(','));

  const dispatched = document.createElement('input');
  dispatched.type = 'checkbox';
  host.appendChild(dispatched);
  const dispatchedEvents = [];
  dispatched.addEventListener('click', () => dispatchedEvents.push(`click:${dispatched.checked}`));
  dispatched.addEventListener('input', () => dispatchedEvents.push('input'));
  dispatched.addEventListener('change', () => dispatchedEvents.push('change'));
  const allowed = dispatched.dispatchEvent(new MouseEvent('click', {
    bubbles: true,
    cancelable: true
  }));
  results.push(`${allowed}:${dispatched.checked}:${dispatchedEvents.join(',')}`);

  const form = document.createElement('form');
  const typeChanged = document.createElement('input');
  typeChanged.type = 'text';
  typeChanged.name = 'n1';
  typeChanged.value = 'v1';
  form.appendChild(typeChanged);
  host.appendChild(form);
  const submits = [];
  form.addEventListener('submit', event => {
    event.preventDefault();
    submits.push(`${typeChanged.type}:${typeChanged.value}`);
  });
  typeChanged.addEventListener('click', () => {
    typeChanged.type = 'submit';
    typeChanged.value = 'v2';
  });
  typeChanged.click();
  results.push(submits.join(','));

  const radioForm = document.createElement('form');
  radioForm.innerHTML = '<input id="radio1" type="radio" name="group" checked><input id="radio2" type="radio" name="group">';
  host.appendChild(radioForm);
  const radio1 = radioForm.querySelector('#radio1');
  const radio2 = radioForm.querySelector('#radio2');
  const radioEvents = [];
  radio2.addEventListener('click', event => {
    radioEvents.push(`${radio1.checked}:${radio2.checked}`);
    event.preventDefault();
  });
  radio2.click();
  radioEvents.push(`${radio1.checked}:${radio2.checked}`);
  results.push(radioEvents.join(','));

  const singleRadio = document.createElement('input');
  singleRadio.type = 'radio';
  host.appendChild(singleRadio);
  singleRadio.addEventListener('click', event => event.preventDefault());
  singleRadio.click();
  results.push(String(singleRadio.checked));

  return results.join('|');
})()
"#,
        )
        .expect("input click activation probe should evaluate");

    assert_eq!(
        result,
        "click:true,prevented:true,after:false|true:true:click:true,input,change|submit:v2|false:true,true:false|false"
    );
}

#[test]
fn checkbox_click_activation_tracks_trust_and_indeterminate_state() {
    let mut vm = new_storage_html_test_vm("https://forms-checkbox-click-activation.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const host = document.body || document.documentElement || document;
  const results = [];

  for (const initiallyChecked of [false, true]) {
    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.checked = initiallyChecked;
    checkbox.indeterminate = true;
    host.appendChild(checkbox);
    const events = [];
    checkbox.addEventListener('click', event => {
      events.push(`click:${event.isTrusted}:${checkbox.checked}:${checkbox.indeterminate}`);
    });
    checkbox.addEventListener('input', event => {
      events.push(`input:${event.isTrusted}:${checkbox.checked}:${checkbox.indeterminate}`);
    });
    checkbox.addEventListener('change', event => {
      events.push(`change:${event.isTrusted}:${checkbox.checked}:${checkbox.indeterminate}`);
    });
    checkbox.click();
    events.push(`after:${checkbox.checked}:${checkbox.indeterminate}`);
    results.push(events.join(','));
  }

  const canceled = document.createElement('input');
  canceled.type = 'checkbox';
  host.appendChild(canceled);
  const canceledEvents = [];
  canceled.addEventListener('click', event => {
    canceledEvents.push(`click:${canceled.checked}:${canceled.indeterminate}`);
    canceled.indeterminate = true;
    event.preventDefault();
    canceledEvents.push(`prevented:${canceled.checked}:${canceled.indeterminate}`);
  });
  canceled.click();
  canceledEvents.push(`after:${canceled.checked}:${canceled.indeterminate}`);
  results.push(canceledEvents.join(','));

  return results.join('|');
})()
"#,
        )
        .expect("checkbox activation trust and indeterminate probe should evaluate");

    assert_eq!(
        result,
        "click:false:true:false,input:true:true:false,change:true:true:false,after:true:false|click:false:false:false,input:true:false:false,change:true:false:false,after:false:false|click:true:false,prevented:true:true,after:false:false"
    );
}

#[test]
fn detached_checkbox_and_radio_activation_omits_input_and_change_events() {
    let mut vm = new_storage_test_vm("https://forms-detached-activation.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const results = [];
  for (const type of ['checkbox', 'radio']) {
    for (const dispatch of ['click', 'dispatchEvent']) {
      const input = document.createElement('input');
      input.type = type;
      const events = [];
      input.addEventListener('input', () => events.push('input'));
      input.addEventListener('change', () => events.push('change'));
      if (dispatch === 'click') {
        input.click();
      } else {
        input.dispatchEvent(new MouseEvent('click'));
      }
      results.push(`${type}:${dispatch}:${input.checked}:${events.join(',')}`);
    }
  }
  return results.join('|');
})()
"#,
        )
        .expect("detached input activation probe should evaluate");

    assert_eq!(
        result,
        "checkbox:click:true:|checkbox:dispatchEvent:true:|radio:click:true:|radio:dispatchEvent:true:"
    );
}

#[test]
fn dispatched_mouse_click_selects_one_activation_target() {
    let mut vm = new_storage_test_vm("https://forms-dispatched-activation.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const results = [];

  const wrongClass = document.createElement('input');
  wrongClass.type = 'checkbox';
  const spoofedMouseEvent = new Event('click');
  Object.setPrototypeOf(spoofedMouseEvent, MouseEvent.prototype);
  wrongClass.dispatchEvent(spoofedMouseEvent);
  results.push(`wrong:${wrongClass.checked}`);

  const branded = document.createElement('input');
  branded.type = 'checkbox';
  const mouseEventWithoutMousePrototype = new MouseEvent('click');
  Object.setPrototypeOf(mouseEventWithoutMousePrototype, Event.prototype);
  branded.dispatchEvent(mouseEventWithoutMousePrototype);
  results.push(`branded:${branded.checked}`);

  const parent = document.createElement('input');
  parent.type = 'checkbox';
  parent.append(new Text('target'));
  parent.firstChild.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  results.push(`parent:${parent.checked}`);

  const nonBubblingParent = document.createElement('input');
  nonBubblingParent.type = 'checkbox';
  nonBubblingParent.append(new Text('target'));
  nonBubblingParent.firstChild.dispatchEvent(new MouseEvent('click'));
  results.push(`nonbubbling:${nonBubblingParent.checked}`);

  for (const type of ['checkbox', 'radio']) {
    const input = document.createElement('input');
    input.type = type;
    input.disabled = true;
    input.dispatchEvent(new MouseEvent('click'));
    results.push(`disabled-${type}:${input.checked}`);

    const canceled = document.createElement('input');
    canceled.type = type;
    canceled.disabled = true;
    let checkedDuringClick = false;
    canceled.onclick = event => {
      checkedDuringClick = canceled.checked;
      event.preventDefault();
    };
    canceled.dispatchEvent(new MouseEvent('click', { cancelable: true }));
    results.push(`canceled-${type}:${checkedDuringClick}:${canceled.checked}`);
  }

  return results.join('|');
})()
"#,
        )
        .expect("dispatched mouse click activation probe should evaluate");

    assert_eq!(
        result,
        "wrong:false|branded:true|parent:true|nonbubbling:false|disabled-checkbox:true|canceled-checkbox:true:false|disabled-radio:true|canceled-radio:true:false"
    );
}

#[tokio::test]
async fn text_control_selection_mutations_queue_select_event() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://forms-selection-select-event.test/",
        &loader,
    );
    macro_rules! advance_until_select_event_count {
        ($expected:expr, $context:literal) => {{
            for _ in 0..8 {
                if vm
                    .eval("globalThis.__textControlSelectEvents.length")
                    .expect("text control select event count should evaluate")
                    == $expected.to_string()
                {
                    break;
                }
                if !vm
                    .run_one_oldest_ready_page_task_executor_turn(&loader)
                    .await
                    .expect($context)
                {
                    break;
                }
            }
        }};
    }

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'text';
              input.value = 'foobar';
              globalThis.__textControlSelectInput = input;
              globalThis.__textControlSelectEvents = [];
              input.addEventListener('select', (event) => {
                globalThis.__textControlSelectEvents.push([
                  event.type,
                  event.isTrusted,
                  event.bubbles,
                  event.cancelable,
                  input.selectionStart,
                  input.selectionEnd
                ].join(':'));
              });

              input.setSelectionRange(0, input.value.length);
              return [
                globalThis.__textControlSelectEvents.length,
                input.selectionStart,
                input.selectionEnd
              ].join(':');
            })()
            "#,
        )
        .expect("selection mutation setup should evaluate");

    assert_eq!(result, "0:0:6");
    advance_until_select_event_count!(1, "wait driver should advance queued select event");
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("queued select event log should evaluate"),
        "select:true:true:false:0:6"
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = globalThis.__textControlSelectInput;
              globalThis.__textControlSelectEvents = [];
              input.setRangeText('xy', 0, 3, 'select');
              return [
                globalThis.__textControlSelectEvents.length,
                input.value,
                input.selectionStart,
                input.selectionEnd
              ].join(':');
            })()
            "#,
        )
        .expect("setRangeText select-event setup should evaluate");

    assert_eq!(result, "0:xybar:0:2");
    advance_until_select_event_count!(
        1,
        "wait driver should advance queued setRangeText select event"
    );
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("queued setRangeText select event log should evaluate"),
        "select:true:true:false:0:2"
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = globalThis.__textControlSelectInput;
              globalThis.__textControlSelectEvents = [];
              input.setSelectionRange(1, 3);
              input.setSelectionRange(2, 4);
              return [
                globalThis.__textControlSelectEvents.length,
                input.selectionStart,
                input.selectionEnd
              ].join(':');
            })()
            "#,
        )
        .expect("coalesced select-event setup should evaluate");

    assert_eq!(result, "0:2:4");
    advance_until_select_event_count!(1, "wait driver should advance coalesced select event");
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("coalesced select event log should evaluate"),
        "select:true:true:false:2:4"
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = globalThis.__textControlSelectInput;
              globalThis.__textControlSelectEvents = [];
              input.selectionStart = 1;
              input.selectionDirection = 'backward';
              return [
                globalThis.__textControlSelectEvents.length,
                input.selectionStart,
                input.selectionEnd,
                input.selectionDirection
              ].join(':');
            })()
            "#,
        )
        .expect("selection accessor select-event setup should evaluate");

    assert_eq!(result, "0:1:4:backward");
    advance_until_select_event_count!(1, "wait driver should advance accessor select event");
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("accessor select event log should evaluate"),
        "select:true:true:false:1:4"
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = globalThis.__textControlSelectInput;
              globalThis.__textControlSelectEvents = [];
              input.select();
              return [
                globalThis.__textControlSelectEvents.length,
                input.selectionStart,
                input.selectionEnd
              ].join(':');
            })()
            "#,
        )
        .expect("select() async select-event setup should evaluate");

    assert_eq!(result, "0:0:5");
    advance_until_select_event_count!(1, "wait driver should advance select() select event");
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("select() select event log should evaluate"),
        "select:true:true:false:0:5"
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = globalThis.__textControlSelectInput;
              globalThis.__textControlSelectEvents = [];
              input.select();
              return [
                globalThis.__textControlSelectEvents.length,
                input.selectionStart,
                input.selectionEnd
              ].join(':');
            })()
            "#,
        )
        .expect("repeated select() async select-event setup should evaluate");

    assert_eq!(result, "0:0:5");
    let _ = vm
        .run_one_oldest_ready_page_task_executor_turn(&loader)
        .await
        .expect("wait driver should check repeated select() select event");
    assert_eq!(
        vm.eval("globalThis.__textControlSelectEvents.join('|')")
            .expect("repeated select() select event log should evaluate"),
        ""
    );
}
#[tokio::test]
async fn text_control_clone_resets_selection_but_still_queues_select_event() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://forms-selection-clone.test/",
        &loader,
    );

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'text';
              input.value = 'foobar';
              input.setSelectionRange(2, 4, 'backward');

              const textarea = document.createElement('textarea');
              textarea.value = 'foobar';
              textarea.setSelectionRange(1, 5, 'forward');

              const inputClone = input.cloneNode(true);
              const textareaClone = textarea.cloneNode(true);
              globalThis.__textControlInputClone = inputClone;
              globalThis.__textControlTextareaClone = textareaClone;
              globalThis.__textControlCloneSelectEvents = [];
              globalThis.__textControlCloneSelectionEvents = [];
              inputClone.addEventListener('selectionchange', () => {
                globalThis.__textControlCloneSelectionEvents.push('input');
              });
              textareaClone.addEventListener('selectionchange', () => {
                globalThis.__textControlCloneSelectionEvents.push('textarea');
              });
              inputClone.addEventListener('select', (event) => {
                globalThis.__textControlCloneSelectEvents.push([
                  'input',
                  event.isTrusted,
                  event.bubbles,
                  event.cancelable,
                  inputClone.selectionStart,
                  inputClone.selectionEnd
                ].join(':'));
              });
              textareaClone.addEventListener('select', (event) => {
                globalThis.__textControlCloneSelectEvents.push([
                  'textarea',
                  event.isTrusted,
                  event.bubbles,
                  event.cancelable,
                  textareaClone.selectionStart,
                  textareaClone.selectionEnd
                ].join(':'));
              });

              const beforeInput = `${inputClone.selectionStart}:${inputClone.selectionEnd}`;
              const beforeTextarea = `${textareaClone.selectionStart}:${textareaClone.selectionEnd}`;
              inputClone.setSelectionRange(0, inputClone.value.length);
              textareaClone.selectionEnd = textareaClone.value.length;
              const afterInput = `${inputClone.selectionStart}:${inputClone.selectionEnd}`;
              const afterTextarea = `${textareaClone.selectionStart}:${textareaClone.selectionEnd}`;

              return [
                `${inputClone.value}:${beforeInput}:${afterInput}:${inputClone.selectionDirection}`,
                `${textareaClone.value}:${beforeTextarea}:${afterTextarea}:${textareaClone.selectionDirection}`,
                globalThis.__textControlCloneSelectEvents.length,
                globalThis.__textControlCloneSelectionEvents.join(',')
              ].join('|');
            })()
            "#,
        )
        .expect("text control clone setup should evaluate");

    assert_eq!(result, "foobar:0:0:0:6:forward|foobar:0:0:0:6:forward|0|");
    for _ in 0..8 {
        if vm
            .eval("globalThis.__textControlCloneSelectEvents.length")
            .expect("clone select event count should evaluate")
            == "2"
            && vm
                .eval("globalThis.__textControlCloneSelectionEvents.length")
                .expect("clone selectionchange event count should evaluate")
                == "2"
        {
            break;
        }
        if !vm
            .run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("wait driver should advance queued clone select events")
        {
            break;
        }
    }
    assert_eq!(
        vm.eval("globalThis.__textControlCloneSelectEvents.join('|')")
            .expect("queued clone select event log should evaluate"),
        "input:true:true:false:0:6|textarea:true:true:false:0:6"
    );
    assert_eq!(
        vm.eval("globalThis.__textControlCloneSelectionEvents.join('|')")
            .expect("queued clone selectionchange event log should evaluate"),
        "input|textarea"
    );
}
#[tokio::test]
async fn text_control_selectionchange_bubbles_within_shadow_and_exec_delete_targets_document() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://forms-selectionchange-shadow-text-control.test/",
        &loader,
    );

    let result = vm
        .eval(
            r#"
(() => {
  const host = document.createElement('div');
  (document.body || document.documentElement || document).append(host);
  const shadow = host.attachShadow({ mode: 'open' });
  const input = document.createElement('input');
  input.value = 'hello';
  shadow.append(input);
  globalThis.__shadowTextControl = input;
  globalThis.__shadowTextControlInputEvents = [];
  globalThis.__shadowTextControlRootEvents = [];
  globalThis.__shadowTextControlDocumentEvents = [];
  input.addEventListener('selectionchange', event => {
    globalThis.__shadowTextControlInputEvents.push(
      [event.target === input, event.bubbles, event.cancelable, event.composed].join(',')
    );
  });
  shadow.addEventListener('selectionchange', event => {
    globalThis.__shadowTextControlRootEvents.push(event.target === input);
  });
  document.addEventListener('selectionchange', event => {
    globalThis.__shadowTextControlDocumentEvents.push(event.target === document ? 'document' : 'bubble');
  });
  input.focus();
  input.setSelectionRange(0, 1);
  return [
    input.selectionStart,
    input.selectionEnd,
    globalThis.__shadowTextControlInputEvents.length,
    globalThis.__shadowTextControlDocumentEvents.length
  ].join('|');
})()
"#,
        )
        .expect("shadow text control selectionchange setup should evaluate");

    assert_eq!(result, "0|1|0|0");
    for _ in 0..8 {
        if vm
            .eval("globalThis.__shadowTextControlRootEvents.length")
            .expect("shadow root selectionchange event count should evaluate")
            == "1"
        {
            break;
        }
        if !vm
            .run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("wait driver should advance queued shadow selectionchange")
        {
            break;
        }
    }
    assert_eq!(
        vm.eval(
            "[__shadowTextControlInputEvents, __shadowTextControlRootEvents, __shadowTextControlDocumentEvents].join('|')",
        )
        .expect("shadow selectionchange event log should evaluate"),
        "true,true,false,false|true|"
    );

    let result = vm
        .eval(
            r#"
(() => {
  const input = globalThis.__shadowTextControl;
  globalThis.__shadowTextControlInputEvents = [];
  globalThis.__shadowTextControlRootEvents = [];
  globalThis.__shadowTextControlDocumentEvents = [];
  input.setSelectionRange(5, 5);
  return [input.selectionStart, input.selectionEnd].join('|');
})()
"#,
        )
        .expect("shadow text control caret setup should evaluate");
    assert_eq!(result, "5|5");
    for _ in 0..8 {
        if vm
            .eval("globalThis.__shadowTextControlRootEvents.length")
            .expect("shadow root selectionchange pre-delete count should evaluate")
            == "1"
        {
            break;
        }
        if !vm
            .run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("wait driver should advance caret selectionchange")
        {
            break;
        }
    }

    let result = vm
        .eval(
            r#"
(() => {
  const input = globalThis.__shadowTextControl;
  globalThis.__shadowTextControlInputEvents = [];
  globalThis.__shadowTextControlRootEvents = [];
  globalThis.__shadowTextControlDocumentEvents = [];
  const returned = document.execCommand('delete');
  return [
    returned,
    input.value,
    input.selectionStart,
    input.selectionEnd,
    globalThis.__shadowTextControlInputEvents.length,
    globalThis.__shadowTextControlDocumentEvents.length
  ].join('|');
})()
"#,
        )
        .expect("shadow text control execCommand delete should evaluate");

    assert_eq!(result, "true|hell|4|4|0|0");
    for _ in 0..8 {
        if vm
            .eval("globalThis.__shadowTextControlDocumentEvents.length")
            .expect("document selectionchange delete count should evaluate")
            == "1"
        {
            break;
        }
        if !vm
            .run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("wait driver should advance document selectionchange")
        {
            break;
        }
    }
    assert_eq!(
        vm.eval(
            "globalThis.__shadowTextControlInputEvents.length + '|' + globalThis.__shadowTextControlDocumentEvents.join(',')",
        )
        .expect("document selectionchange delete log should evaluate"),
        "0|document"
    );
}

#[tokio::test]
async fn text_control_selectionchange_bubbles_through_nested_slots_to_document() {
    let loader = ResourceRequestClient::new(&moli_fetch::FetchConfig::default()).expect("loader");
    let mut vm = new_storage_page_task_executor_test_vm_with_loader(
        "https://forms-slotted-selectionchange.test/",
        &loader,
    );
    let assignments = vm
        .eval(
            r#"
globalThis.slottedSelectionEvents = [];
const outerHost = document.createElement("div");
document.body.append(outerHost);
const outerRoot = outerHost.attachShadow({ mode: "open" });
const innerHost = document.createElement("div");
outerRoot.append(innerHost);

const outerSlot = document.createElement("slot");
innerHost.append(outerSlot);
const innerRoot = innerHost.attachShadow({ mode: "open" });
const innerSlot = document.createElement("slot");
innerRoot.append(innerSlot);

const input = document.createElement("input");
input.value = "hello";
outerHost.append(input);
for (const [name, node] of [
  ["input", input], ["innerRoot", innerRoot], ["outerRoot", outerRoot], ["document", document],
]) {
  node.addEventListener("selectionchange", event => {
    slottedSelectionEvents.push([name, event.composed, event.target === input]);
  });
}
input.setSelectionRange(0, 1);
[input.assignedSlot === outerSlot, outerSlot.assignedSlot === innerSlot, input.getRootNode() === document].join("|");
"#,
        )
        .expect("nested slot assignments should evaluate");
    assert_eq!(assignments, "true|true|true");

    // setSelectionRange 先排入 select，随后才排入 selectionchange。
    for _ in 0..8 {
        if vm
            .eval("slottedSelectionEvents.length")
            .expect("slotted selection event count should evaluate")
            == "4"
        {
            break;
        }
        if !vm
            .run_one_oldest_ready_page_task_executor_turn(&loader)
            .await
            .expect("wait driver should advance slotted selectionchange")
        {
            break;
        }
    }
    assert_eq!(
        vm.eval("JSON.stringify(slottedSelectionEvents)")
            .expect("slotted selection event log should evaluate"),
        r#"[["input",false,true],["innerRoot",false,true],["outerRoot",false,true],["document",false,true]]"#
    );
}

#[test]
fn exec_command_insert_text_enforces_maxlength_in_utf16_units() {
    let mut vm = new_storage_test_vm("https://exec-command-insert-text-maxlength.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const root = document.documentElement || document.appendChild(document.createElement('html'));
  const body = document.body || root.appendChild(document.createElement('body'));
  const input = document.createElement('input');
  input.setAttribute('maxlength', ' +10tail');
  body.append(input);
  const events = [];
  input.addEventListener('input', () => events.push('input'));
  input.focus();
  const returned = document.execCommand('insertText', false, '👨‍👩‍👧‍👦');

  const lineInput = document.createElement('input');
  body.append(lineInput);
  lineInput.focus();
  const lineReturned = document.execCommand('insertText', false, 'A\r\nB\n');

  const rangeInput = document.createElement('input');
  rangeInput.value = 'A😀B';
  body.append(rangeInput);
  rangeInput.setRangeText('x', 1, 3, 'end');

  return JSON.stringify({
    returned,
    value: input.value,
    valueLength: input.value.length,
    selectionStart: input.selectionStart,
    selectionEnd: input.selectionEnd,
    events,
    lineReturned,
    lineValue: lineInput.value,
    rangeValue: rangeInput.value,
    rangeSelection: [rangeInput.selectionStart, rangeInput.selectionEnd]
  });
})()
"#,
        )
        .expect("execCommand insertText maxlength probe should evaluate");

    assert_eq!(
        result,
        r#"{"returned":true,"value":"👨‍👩‍👧‍","valueLength":9,"selectionStart":9,"selectionEnd":9,"events":["input"],"lineReturned":true,"lineValue":"A B","rangeValue":"AxB","rangeSelection":[2,2]}"#
    );
}

#[test]
fn exec_command_text_control_deletion_preserves_surrogate_pairs() {
    let mut vm = new_storage_test_vm("https://exec-command-surrogate-pairs.test/");

    for tag in ["input", "textarea"] {
        for (initial, command, start, end, value, caret) in [
            ("A😀B", "delete", 3, 3, "AB", 1),
            ("A😀B", "forwardDelete", 1, 1, "AB", 1),
            ("A😀B", "delete", 2, 2, "AB", 1),
            ("A😀B", "forwardDelete", 2, 2, "A😀", 3),
            ("A😀B", "delete", 0, 0, "A😀B", 0),
            ("A😀B", "forwardDelete", 4, 4, "A😀B", 4),
            ("A😀B", "delete", 1, 2, "AB", 1),
            ("A😀B", "forwardDelete", 1, 2, "AB", 1),
            ("A😀B", "delete", 2, 3, "AB", 1),
            ("A😀B", "forwardDelete", 2, 3, "A😀", 3),
            ("A😀B", "delete", 1, 3, "AB", 1),
            ("A😀B", "forwardDelete", 1, 3, "AB", 1),
            ("A😀B", "delete", 0, 2, "B", 0),
            ("A😀B", "forwardDelete", 0, 2, "B", 0),
            ("A😀B", "delete", 2, 4, "A😀", 3),
            ("A😀B", "forwardDelete", 2, 4, "A😀", 3),
            ("", "delete", 0, 0, "", 0),
            ("", "forwardDelete", 0, 0, "", 0),
            ("😀", "delete", 1, 1, "", 0),
            ("😀", "forwardDelete", 1, 1, "😀", 1),
            ("A😀", "delete", 2, 2, "A", 1),
            ("A😀", "forwardDelete", 2, 2, "A😀", 2),
            ("😀😀", "delete", 3, 3, "😀", 2),
            ("😀😀", "forwardDelete", 3, 3, "😀😀", 3),
        ] {
            let result = vm
                .eval(&format!(
                    r#"
(() => {{
  const root = document.documentElement || document.appendChild(document.createElement('html'));
  const body = document.body || root.appendChild(document.createElement('body'));
  const control = document.createElement('{tag}');
  body.append(control);
  control.value = '{initial}';
  control.focus();
  control.setSelectionRange({start}, {end});
  const before = [control.selectionStart, control.selectionEnd];
  const returned = document.execCommand('{command}');
  const result = [...before, returned, control.value, control.selectionStart, control.selectionEnd];
  control.remove();
  return JSON.stringify(result);
}})()
"#
                ))
                .expect("execCommand deletion should evaluate");
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&result).unwrap(),
                serde_json::json!([start, end, true, value, caret, caret]),
                "{tag} {command} value={initial:?} with selection [{start}, {end}]"
            );
        }
    }
}

