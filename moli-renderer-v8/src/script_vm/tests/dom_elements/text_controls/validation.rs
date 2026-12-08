#[test]
fn character_data_constructors_parse_webidl_data() {
    let mut vm = new_storage_test_vm("https://character-data-constructors.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const text = new Text('hello');
              const emptyText = new Text();
              const comment = new Comment(null);
              return [
                text.data,
                emptyText.data,
                comment.data
              ].join('|');
            })()
            "#,
        )
        .expect("Text and Comment constructors should parse WebIDL data");

    assert_eq!(result, "hello||null");
}
#[test]
fn character_data_methods_parse_webidl_arguments() {
    let mut vm = new_storage_test_vm("https://character-data-methods.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const text = document.createTextNode('abcdef');
              function probe(callback) {
                try {
                  return callback();
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              text.appendData(null);
              text.insertData('1', 'X');
              text.deleteData(2, '2');
              text.replaceData(0, 1, undefined);
              const slice = text.substringData(1, 4);
              return [
                text.data,
                slice,
                probe(() => text.substringData(99, 1)),
                probe(() => text.appendData(Symbol()))
              ].join('|');
            })()
            "#,
        )
        .expect("CharacterData methods should parse WebIDL arguments");

    assert_eq!(
        result,
        "undefinedXdefnull|ndef|throw:IndexSizeError|throw:TypeError"
    );
}
#[test]
fn character_data_edit_methods_queue_noop_mutation_records() {
    let mut vm = new_storage_test_vm("https://character-data-noop-mutations.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const text = document.createTextNode('CHANGED');
              const observer = new MutationObserver(() => {});
              observer.observe(text, { characterData: true, characterDataOldValue: true });
              text.appendData('');
              text.insertData(2, '');
              text.deleteData(0, 0);
              text.replaceData(0, 2, 'CH');
              return observer.takeRecords().map(record => record.oldValue).join('|');
            })()
            "#,
        )
        .expect("CharacterData no-op edit methods should queue mutation records");

    assert_eq!(result, "CHANGED|CHANGED|CHANGED|CHANGED");
}
#[test]
fn character_data_methods_preserve_split_surrogate_pairs() {
    let mut vm = new_storage_test_vm("https://character-data-surrogates.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const codes = value => Array.from(
                { length: value.length },
                (_, index) => value.charCodeAt(index).toString(16)
              );
              const text = document.createTextNode('test');
              text.data = '🌠 test 🌠 TEST';
              const substring = codes(text.substringData(1, 8));
              text.replaceData(1, 4, '--');
              const replaced = codes(text.data);

              const comment = document.createComment('test');
              comment.data = '🌠 test 🌠 TEST';
              comment.insertData(1, '\uDF1F ');
              const inserted = codes(comment.data);
              comment.data = '🌠 test 🌠 TEST';
              comment.deleteData(1, 4);
              const deleted = codes(comment.data);

              return JSON.stringify({ substring, replaced, inserted, deleted });
            })()
            "#,
        )
        .expect("CharacterData methods should preserve split surrogate code units");

    assert_eq!(
        result,
        r#"{"substring":["df20","20","74","65","73","74","20","d83c"],"replaced":["d83c","2d","2d","73","74","20","d83c","df20","20","54","45","53","54"],"inserted":["d83c","df1f","20","df20","20","74","65","73","74","20","d83c","df20","20","54","45","53","54"],"deleted":["d83c","73","74","20","d83c","df20","20","54","45","53","54"]}"#
    );
}
#[test]
fn live_character_data_accessors_parse_webidl_values() {
    let mut vm = new_storage_test_vm("https://character-data-accessor-webidl.test/");

    let result = vm
        .eval(
            r##"
(() => {
  const probe = callback => {
    try {
      const value = callback();
      return value === undefined ? 'undefined' : String(value);
    } catch (error) {
      return `throw:${error && error.name}`;
    }
  };
  const text = document.createTextNode('seed');
  const comment = document.createComment('note');
  text.data = {
    toString() {
      return 'data-object';
    }
  };
  const dataObject = `${text.data}:${text.nodeValue}`;
  text.data = null;
  const dataNull = `${text.data}:${text.nodeValue}`;
  const dataSymbol = probe(() => { text.data = Symbol('data'); });
  comment.nodeValue = {
    toString() {
      return 'node-object';
    }
  };
  const nodeObject = `${comment.data}:${comment.nodeValue}`;
  comment.nodeValue = null;
  const nodeNull = `${comment.data}:${comment.nodeValue}`;
  comment.nodeValue = undefined;
  const nodeUndefined = `${comment.data}:${comment.nodeValue}`;
  const nodeSymbol = probe(() => { comment.nodeValue = Symbol('nodeValue'); });
  return [
    dataObject,
    dataNull,
    dataSymbol,
    nodeObject,
    nodeNull,
    nodeUndefined,
    nodeSymbol
  ].join('|');
})()
"##,
        )
        .expect("live character-data accessors should parse WebIDL values");

    assert_eq!(
        result,
        "data-object:data-object|:|throw:TypeError|node-object:node-object|:|:|throw:TypeError"
    );
}
#[test]
fn input_file_value_setter_rejects_non_empty_values() {
    let mut vm = new_storage_test_vm("https://forms-input-file-value.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'file';
              function probe(value) {
                try {
                  input.value = value;
                  return `ok:${input.value}:${input.getAttribute('value')}`;
                } catch (error) {
                  return `throw:${error.name}:${input.value}:${input.getAttribute('value')}`;
                }
              }
              const empty = probe('');
              const nullValue = probe(null);
              const stringValue = probe('foo');
              const numberValue = probe(10);
              const undefinedValue = probe(undefined);
              input.setAttribute('value', 'bar');
              const withAttribute = probe('');
              return [
                empty,
                nullValue,
                stringValue,
                numberValue,
                undefinedValue,
                withAttribute
              ].join('|');
            })()
            "#,
        )
        .expect("file input value setter should evaluate");

    assert_eq!(
        result,
        "ok::null|ok::null|throw:InvalidStateError::null|throw:InvalidStateError::null|throw:InvalidStateError::null|ok::bar"
    );
}
#[test]
fn input_color_value_parses_css_colors_across_value_sources() {
    let mut vm = new_storage_test_vm("https://forms-input-color-css.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'color';
              const values = [
                '#fff',
                'crimson',
                'rgb(1,1,1,0.2)',
                'hsl(150deg 100 53.5)',
                'color(display-p3 .5 0 0)',
                'color(display-p3 1 0 0)',
                'ActiveBorder',
                'currentColor',
                'inherit'
              ].map(value => {
                input.value = value;
                return input.value;
              });

              const fromAttribute = document.createElement('input');
              fromAttribute.setAttribute('type', 'color');
              fromAttribute.setAttribute('value', 'bisque');

              const fromTypeChange = document.createElement('input');
              fromTypeChange.setAttribute('value', 'color(display-p3 .5 0 0)');
              fromTypeChange.type = 'color';

              return [
                values.join(','),
                fromAttribute.value,
                fromTypeChange.value
              ].join('|');
            })()
            "#,
        )
        .expect("CSS color input value sanitization should evaluate");

    assert_eq!(
        result,
        "#ffffff,#dc143c,#010101,#12ff88,#8c0000,#ff0000,#a9a9a9,#000000,#000000|#ffe4c4|#8c0000"
    );
}

#[test]
fn text_control_selection_accessors_parse_webidl_values() {
    let mut vm = new_storage_test_vm("https://forms-selection-accessor-webidl.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'text';
              input.value = 'abcdef';
              let startValueOfCalls = 0;
              let endValueOfCalls = 0;
              function probe(callback) {
                try {
                  return String(callback());
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              input.setSelectionRange(1, 5);
              input.selectionStart = {
                valueOf() {
                  startValueOfCalls += 1;
                  return '3.9';
                }
              };
              const afterStartObject = `${input.selectionStart},${input.selectionEnd}:${startValueOfCalls}`;
              input.setSelectionRange(0, 5);
              input.selectionEnd = {
                valueOf() {
                  endValueOfCalls += 1;
                  return null;
                }
              };
              const afterEndObject = `${input.selectionStart},${input.selectionEnd}:${endValueOfCalls}`;
              input.setSelectionRange(1, 4);
              const startSymbol = probe(() => { input.selectionStart = Symbol('start'); });
              const afterStartSymbol = `${input.selectionStart},${input.selectionEnd}`;
              const endThrowing = probe(() => {
                input.selectionEnd = {
                  valueOf() {
                    throw new RangeError('end');
                  }
                };
              });
              const afterEndThrowing = `${input.selectionStart},${input.selectionEnd}`;
              input.selectionStart = -1;
              return [
                afterStartObject,
                afterEndObject,
                startSymbol,
                afterStartSymbol,
                endThrowing,
                afterEndThrowing,
                `${input.selectionStart},${input.selectionEnd}`
              ].join('|');
            })()
            "#,
        )
        .expect("text control selection accessors should parse WebIDL values");

    assert_eq!(
        result,
        "3,5:1|0,0:1|throw:TypeError|1,4|throw:RangeError|1,4|6,6"
    );
}
#[test]
fn input_step_methods_parse_webidl_arguments() {
    let mut vm = new_storage_test_vm("https://forms-step-webidl.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'number';
              input.step = '2';
              input.value = '4';
              function probe(callback) {
                try {
                  return String(callback());
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              input.stepUp(undefined);
              const afterDefault = input.value;
              input.stepDown('1.9');
              const afterString = input.value;
              input.stepUp(4294967297);
              const afterWrap = input.value;
              const symbol = probe(() => input.stepUp(Symbol()));
              const afterSymbol = input.value;
              input.stepDown(null);
              return [
                afterDefault,
                afterString,
                afterWrap,
                symbol,
                afterSymbol,
                input.value
              ].join('|');
            })()
            "#,
        )
        .expect("input step methods should parse WebIDL arguments");

    assert_eq!(result, "6|4|6|throw:TypeError|6|6");
}
#[test]
fn input_numeric_setters_parse_webidl_values() {
    let mut vm = new_storage_test_vm("https://forms-numeric-setters-webidl.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const input = document.createElement('input');
              input.type = 'number';
              const textarea = document.createElement('textarea');
              let valueAsNumberCalls = 0;
              let maxLengthCalls = 0;
              let sizeCalls = 0;
              function probe(callback) {
                try {
                  return String(callback());
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              input.valueAsNumber = {
                valueOf() {
                  valueAsNumberCalls += 1;
                  return '7.5';
                }
              };
              const valueObject = `${input.value}:${valueAsNumberCalls}`;
              input.valueAsNumber = NaN;
              const valueNaN = `${input.value}:${Number.isNaN(input.valueAsNumber)}`;
              const valueInfinity = probe(() => { input.valueAsNumber = Infinity; });
              const valueSymbol = probe(() => { input.valueAsNumber = Symbol('n'); });
              const valueThrowing = probe(() => {
                input.valueAsNumber = {
                  valueOf() {
                    throw new RangeError('valueAsNumber');
                  }
                };
              });
              const checkbox = document.createElement('input');
              checkbox.type = 'checkbox';
              const unsupportedFinite = probe(() => { checkbox.valueAsNumber = 1; });
              const unsupportedInfinity = probe(() => { checkbox.valueAsNumber = Infinity; });
              const unsupportedSymbol = probe(() => { checkbox.valueAsNumber = Symbol('n'); });
              input.maxLength = {
                valueOf() {
                  maxLengthCalls += 1;
                  return '4.9';
                }
              };
              const maxObject = `${input.maxLength}:${maxLengthCalls}`;
              const maxSymbol = probe(() => { input.maxLength = Symbol('max'); });
              const maxNegative = probe(() => { input.maxLength = -1; });
              textarea.minLength = null;
              const minNull = textarea.minLength;
              input.size = {
                valueOf() {
                  sizeCalls += 1;
                  return '8.9';
                }
              };
              const sizeObject = `${input.size}:${sizeCalls}`;
              const sizeZero = probe(() => { input.size = 0; });
              input.size = -1;
              const sizeNegative = input.size;
              const sizeSymbol = probe(() => { input.size = Symbol('size'); });
              return [
                valueObject,
                valueNaN,
                valueInfinity,
                valueSymbol,
                valueThrowing,
                unsupportedFinite,
                unsupportedInfinity,
                unsupportedSymbol,
                maxObject,
                maxSymbol,
                maxNegative,
                minNull,
                sizeObject,
                sizeZero,
                sizeNegative,
                sizeSymbol
              ].join('|');
            })()
            "#,
        )
        .expect("input numeric setters should parse WebIDL values");

    assert_eq!(
        result,
        "7.5:1|:true|throw:TypeError|throw:TypeError|throw:RangeError|throw:InvalidStateError|throw:TypeError|throw:TypeError|4:1|throw:TypeError|throw:IndexSizeError|0|8:1|throw:IndexSizeError|20|throw:TypeError"
    );
}
#[test]
fn input_value_as_date_matches_supported_temporal_types() {
    let mut vm = new_storage_test_vm("https://forms-value-as-date.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              function probe(callback) {
                try {
                  return String(callback());
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              function summarize(type, value, dateValue) {
                const input = document.createElement('input');
                input.type = type;
                input.value = value;
                const millis = input.valueAsDate && input.valueAsDate.getTime();
                input.valueAsDate = new Date(dateValue);
                const afterSet = input.value;
                input.valueAsDate = null;
                return `${type}:${millis}:${afterSet}:${input.value}`;
              }
              const hidden = document.createElement('input');
              hidden.type = 'hidden';
              const date = document.createElement('input');
              date.type = 'date';
              const datetime = document.createElement('input');
              datetime.type = 'datetime-local';
              datetime.value = '2026-01-01T00:00';
              return [
                summarize('date', '2019-12-10', '2016-02-29T00:00:00.000Z'),
                summarize('month', '2019-12', '2016-02-29T00:00:00.000Z'),
                summarize('week', '2019-W50', '2019-12-09T00:00:00.000Z'),
                summarize('time', '12:00', '1970-01-01T23:59:00.000Z'),
                `hidden:${hidden.valueAsDate}:${probe(() => { hidden.valueAsDate = new Date(0); })}`,
                `bad:${probe(() => { date.valueAsDate = {}; })}`,
                `invalid:${probe(() => { date.valueAsDate = new Date(NaN); })}:${date.value}`,
                `datetime:${datetime.valueAsDate}:${probe(() => { datetime.valueAsDate = new Date('2026-01-01T00:00:00.000Z'); })}`
              ].join('|');
            })()
            "#,
        )
        .expect("input valueAsDate should match temporal input semantics");

    assert_eq!(
        result,
        "date:1575936000000:2016-02-29:|month:1575158400000:2016-02:|week:1575849600000:2019-W50:|time:43200000:23:59:|hidden:null:throw:InvalidStateError|bad:throw:TypeError|invalid:undefined:|datetime:null:throw:InvalidStateError"
    );
}
#[test]
fn input_value_as_number_matches_temporal_and_range_types() {
    let mut vm = new_storage_test_vm("https://forms-value-as-number.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              function summarize(type, value, nextNumber) {
                const input = document.createElement('input');
                input.type = type;
                if (type === 'range') {
                  input.min = '0';
                  input.max = '100';
                }
                input.value = value;
                const before = input.valueAsNumber;
                input.valueAsNumber = nextNumber;
                return `${type}:${before}:${input.value}`;
              }
              return [
                summarize('date', '2019-12-10', 1456704000000),
                summarize('month', '2019-12', -1),
                summarize('week', '2019-W50', -20217600000),
                summarize('time', '12:00', 2.7343337071894478e26),
                summarize('time', '23:59', -3600000),
                summarize('datetime-local', '2019-12-10T12:00', 2.7343337071894478e26),
                summarize('number', '123.456', 1000),
                summarize('range', '', 50)
              ].join('|');
            })()
            "#,
        )
        .expect("input valueAsNumber should match HTML input numeric semantics");

    assert_eq!(
        result,
        "date:1575936000000:2016-02-29|month:599:1969-12|week:1575849600000:1969-W20|time:43200000:10:54:10.944|time:86340000:23:00|datetime-local:1575979200000:|number:123.456:1000|range:50:50"
    );
}
#[test]
fn select_collection_methods_parse_webidl_arguments() {
    let mut vm = new_storage_test_vm("https://forms-select-webidl.test/");

    let result = vm
        .eval(
            r#"
            (() => {
              const select = document.createElement('select');
              select.innerHTML = `
                <option id="first" name="first-name" value="a">A</option>
                <option id="second" name="second-name" value="b">B</option>
                <option id="null" name="null-name" value="c">C</option>
                <option id="third" value="d">D</option>
              `;
              const options = select.options;
              function probe(callback) {
                try {
                  const value = callback();
                  return value && value.value ? value.value : String(value);
                } catch (error) {
                  return 'throw:' + error.name;
                }
              }
              const itemString = probe(() => select.item('1.9'));
              const itemWrapped = probe(() => select.item(-1));
              const namedNull = probe(() => select.namedItem(null));
              const namedSymbol = probe(() => select.namedItem(Symbol()));
              const itemMissing = probe(() => select.item());
              const namedMissing = probe(() => select.namedItem());
              select.remove('1.9');
              const afterSelectRemove = Array.from(options).map(option => option.value).join('');
              options.remove(Infinity);
              const afterOptionsInfinity = Array.from(options).map(option => option.value).join('');
              options.remove({ valueOf() { return 1; } });
              const afterOptionsObject = Array.from(options).map(option => option.value).join('');
              const optionsBigInt = probe(() => options.remove(1n));
              const selectBigInt = probe(() => select.remove(1n));
              return [
                itemString,
                itemWrapped,
                namedNull,
                namedSymbol,
                itemMissing,
                namedMissing,
                afterSelectRemove,
                afterOptionsInfinity,
                afterOptionsObject,
                optionsBigInt,
                selectBigInt
              ].join('|');
            })()
            "#,
        )
        .expect("select collection methods should parse WebIDL arguments");

    assert_eq!(
        result,
        "b|null|c|throw:TypeError|throw:TypeError|throw:TypeError|acd|cd|c|throw:TypeError|throw:TypeError"
    );
}
#[test]
fn select_remove_overload_preserves_webidl_argument_presence() {
    let mut vm = new_storage_test_vm("https://forms-select-remove-overload.test/");

    let result = vm
        .eval(
            r##"
(() => {
  const parent = document.body || document.documentElement || document;
  const values = select => Array.from(select.options).map(option => option.value).join('');
  const probe = callback => {
    try {
      const value = callback();
      return value === undefined ? 'undefined' : String(value);
    } catch (error) {
      return `throw:${error && error.name}`;
    }
  };

  const byUndefined = document.createElement('select');
  byUndefined.innerHTML = '<option value="a">A</option><option value="b">B</option>';
  byUndefined.remove(undefined);

  const byNull = document.createElement('select');
  byNull.innerHTML = '<option value="x">X</option><option value="y">Y</option>';
  byNull.remove(null);

  const byOmitted = document.createElement('select');
  byOmitted.innerHTML = '<option value="m">M</option>';
  parent.appendChild(byOmitted);
  const omittedResult = probe(() => byOmitted.remove());

  const bySymbol = document.createElement('select');
  bySymbol.innerHTML = '<option value="q">Q</option>';
  const symbolResult = probe(() => bySymbol.remove(Symbol('index')));

  return [
    values(byUndefined),
    values(byNull),
    omittedResult,
    String(byOmitted.parentNode === null),
    symbolResult,
    values(bySymbol)
  ].join('|');
})()
"##,
        )
        .expect("select.remove overload WebIDL probe should run");

    assert_eq!(result, "b|y|undefined|true|throw:TypeError|q");
}
#[test]
fn select_add_and_collection_setters_parse_webidl_arguments() {
    let mut vm = new_storage_test_vm("https://forms-select-add-webidl.test/");

    let result = vm
        .eval(
            r#"
(() => {
  const probe = (callback) => {
    try {
      return String(callback());
    } catch (error) {
      return `throw:${error && error.name}`;
    }
  };

  const select = document.createElement('select');
  select.innerHTML = '<option value="a">A</option><option value="b">B</option><option value="c">C</option>';
  const options = select.options;
  const values = [];
  values.push(probe(() => select.add()));
  values.push(probe(() => options.add()));
  values.push(probe(() => select.add(document.createElement('div'))));
  values.push(probe(() => options.add(document.createElement('div'))));
  values.push(probe(() => select.add(new Option('symbol', 'symbol'), Symbol('before'))));
  values.push(probe(() => options.add(new Option('throw', 'throw'), { valueOf() { throw new RangeError('boom'); } })));

  options.add(new Option('middle', 'middle'), '1.9');
  select.add(new Option('front', 'front'), { valueOf() { return 0; } });
  select.add(new Option('end', 'end'), null);
  values.push(Array.from(options).map(option => option.value).join(','));

  const sized = document.createElement('select');
  sized.innerHTML = '<option value="x">X</option><option value="y">Y</option><option value="z">Z</option>';
  sized.length = '1.9';
  values.push(Array.from(sized.options).map(option => option.value).join(','));
  values.push(probe(() => { sized.length = Symbol('length'); }));
  sized.options.length = { valueOf() { return 3; } };
  values.push(String(sized.options.length));
  sized.length = -1;
  values.push(String(sized.length));
  sized.options.length = -1;
  values.push(String(sized.options.length));
  sized.options.length = 100001;
  values.push(String(sized.options.length));
  sized.options.selectedIndex = { valueOf() { return 2; } };
  values.push(String(sized.selectedIndex));
  values.push(probe(() => { sized.options.selectedIndex = Symbol('selectedIndex'); }));
  values.push(String(sized.selectedIndex));

  const indexed = document.createElement('select');
  indexed.options[10001] = new Option('large', 'large');
  values.push(String(indexed.options.length));
  values.push(indexed.options[10001].value);
  indexed.options[10001] = new Option('replace', 'replace');
  values.push(String(indexed.options.length));
  values.push(indexed.options[10001].value);

  return values.join('|');
})()
"#,
        )
        .expect("select add and collection setters should parse WebIDL arguments");

    assert_eq!(
        result,
        "throw:TypeError|throw:TypeError|throw:TypeError|throw:TypeError|throw:TypeError|throw:RangeError|front,a,middle,b,c,end|x|throw:TypeError|3|3|3|3|2|throw:TypeError|2|10002|large|10002|replace"
    );
}
