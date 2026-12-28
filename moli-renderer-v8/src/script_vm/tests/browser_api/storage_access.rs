use super::*;

/// 对应 Chrome 156：带选项的请求成功时得到 undefined，不公开 `StorageAccessHandle`。
#[test]
fn request_storage_access_with_types_resolves_undefined() {
    let mut vm = new_storage_page_task_executor_test_vm("https://storage-access.test/");
    vm.exec(
        r#"
globalThis.probe = "pending";
(async () => {
  const outcome = promise => promise.then(String, error => `${error.name}:${error.message}`);
  const order = [];
  await document.requestStorageAccess(new Proxy({}, { get(target, name) { order.push(name); return name === "all"; } }));
  return JSON.stringify([
    typeof StorageAccessHandle,
    await outcome(document.requestStorageAccess({ all: true })),
    await outcome(document.requestStorageAccess({ getDirectory: true })),
    await outcome(document.requestStorageAccess({})),
    await outcome(document.requestStorageAccess(null)),
    order.length
  ]);
})().then(value => { probe = value; }, error => { probe = `error:${error}`; });
"scheduled"
        "#,
        None,
    )
    .expect("storage access probe should schedule");
    let empty = "SecurityError:You must request access for at least one storage/communication medium.";
    assert_eq!(
        vm.eval_after_selected_page_tasks("String(globalThis.probe)").expect("storage access probe should settle"),
        format!(r#"["undefined","undefined","undefined","{empty}","{empty}",13]"#)
    );
}

#[test]
fn nested_first_party_storage_key_stays_partitioned_below_cross_site_parent() {
    let top = moli_storage_key::MoliStorageKey::first_party_from_url(
        &Url::parse("https://top.example/").unwrap(),
        None,
    );
    let cross_site_parent = moli_storage_key::MoliStorageKey::from_url_and_top_level_site(
        &Url::parse("https://third.example/").unwrap(),
        top.top_level_site().to_owned(),
        None,
    );
    let nested_top = moli_storage_key::MoliStorageKey::first_party_from_url(
        &Url::parse("https://top.example/nested").unwrap(),
        None,
    )
    .with_cross_site_ancestor();

    assert!(cross_site_parent.has_cross_site_ancestor());
    assert_eq!(nested_top.origin(), top.origin());
    assert_eq!(nested_top.top_level_site(), top.top_level_site());
    assert_ne!(
        nested_top.serialized_storage_key(),
        top.serialized_storage_key()
    );
}
