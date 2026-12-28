use super::*;

/// `ProcessingInstruction` 的属性方法读写 `data`；期望结果来自 Chrome 156。
#[test]
fn processing_instruction_attributes_edit_data() {
    let mut vm = new_parsed_test_vm("https://pi.test/", "<!doctype html><body></body>");
    let result = vm
        .eval(
            r#"(() => {
                const pi = data => document.createProcessingInstruction('t', data);
                const edit = (data, run) => { const node = pi(data); let result; try { result = run(node); } catch (error) { return `${error.name}: ${error.message}`; } return [result, node.data, node.getAttributeNames().join(), node.hasAttributes()].join('|'); };
                const node = document.body.appendChild(pi('a="1"')), observer = new MutationObserver(() => {});
                observer.observe(node, { characterData: true, characterDataOldValue: true });
                node.setAttribute('a', '2'); node.setAttribute('a', '2'); node.removeAttribute('zz'); node.toggleAttribute('q');
                return [
                    edit('a=\'1\'   b="2" ', node => node.setAttribute('c', '3')),
                    edit('a="1" junk', node => node.setAttribute('a', '9')),
                    edit('a="1" junk', node => node.removeAttribute('a')),
                    edit('a="1" b="2"', node => node.toggleAttribute('a')),
                    edit('a="1"', node => node.toggleAttribute('a', true)),
                    edit('', node => node.setAttribute('1a', '<"\n')),
                    edit('', node => node.setAttribute('a b', '')),
                    edit('a="1"', node => { node.data = 'b="2"'; return [node.getAttribute('b'), node.getAttribute('a'), node.hasAttribute('B')]; }),
                    observer.takeRecords().map(record => record.type + ' ' + record.oldValue).join(),
                ].join('\n');
            })()"#,
        )
        .expect("属性方法应可执行");
    assert_eq!(
        result,
        "|a=\"1\" b=\"2\" c=\"3\"|a,b,c|true\n|a=\"9\"|a|true\n|a=\"1\" junk||false\n|b=\"2\"|b|true\n|a=\"1\"|a|true\n|1a=\"&lt;&quot;&#10;\"|1a|true\nInvalidCharacterError: Failed to execute 'setAttribute' on 'ProcessingInstruction': Invalid attribute name: a b\n2,,false|b=\"2\"|b|true\ncharacterData a=\"1\",characterData a=\"2\",characterData a=\"2\""
    );
}

/// 原型成员的次序与 Chrome 156 相同；`add` 的参数个数是 1。
#[test]
fn prototype_member_order_matches_chrome() {
    let mut vm = new_parsed_test_vm("https://order.test/", "<!doctype html><body></body>");
    let result = vm
        .eval(
            r#"[DocumentFragment, CharacterData, IntersectionObserver, FormData, URLSearchParams].map(({ prototype }) => Reflect.ownKeys(prototype).filter(key => key !== 'constructor').map(key => typeof key === 'symbol' ? key.description.slice(7) : key).join()).concat(DataTransferItemList.prototype.add.length).join('\n')"#,
        )
        .expect("应能列出原型成员");
    assert_eq!(
        result,
        "children,firstElementChild,lastElementChild,childElementCount,append,getElementById,moveBefore,prepend,querySelector,querySelectorAll,replaceChildren,toStringTag,unscopables\n\
         data,length,previousElementSibling,nextElementSibling,after,appendData,before,deleteData,insertData,remove,replaceData,replaceWith,substringData,toStringTag,unscopables\n\
         root,rootMargin,scrollMargin,thresholds,delay,trackVisibility,disconnect,observe,takeRecords,unobserve,toStringTag\n\
         append,delete,get,getAll,has,set,entries,forEach,keys,values,toStringTag,iterator\n\
         size,append,delete,get,getAll,has,set,sort,toString,entries,forEach,keys,values,toStringTag,iterator\n1"
    );
}

/// 写入与原来相同的内容也会产生变更记录；期望结果来自 Chrome 156。
#[test]
fn rewriting_same_character_data_queues_mutation_records() {
    let mut vm = new_storage_test_vm("https://character-data-records.test/");
    let result = vm
        .eval(
            r#"[['data', 'a'], ['nodeValue', 'a'], ['textContent', 'a']].map(([name, value]) =>
                [document.createTextNode('a'), document.createComment('a'), document.createProcessingInstruction('t', 'a')].map(node => {
                    const observer = new MutationObserver(() => {});
                    observer.observe(node, { characterData: true });
                    node[name] = value;
                    return observer.takeRecords().length;
                }).join('')).join()"#,
        )
        .expect("字符数据变更记录应可读取");
    assert_eq!(result, "111,111,111");
}
