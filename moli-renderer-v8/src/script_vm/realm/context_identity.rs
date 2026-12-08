/// 同一V8 Context的路由身份不因重新登记改变；registration只管理本次句柄销毁责任。
fn context_identity(
    context: v8::Local<'_, v8::Context>,
    registration: DocumentInspectorContextRegistrationId,
) -> i64 {
    context
        .get_slot::<crate::execution::ExecutionContextIdentity>()
        .map(|identity| identity.0)
        .unwrap_or_else(|| {
            context.set_slot(std::rc::Rc::new(
                crate::execution::ExecutionContextIdentity(registration.value()),
            ));
            registration.value()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_registration_keeps_the_context_identity() {
        crate::ensure_v8_for_test();
        let isolate = &mut v8::Isolate::new(Default::default());
        let scope = std::pin::pin!(v8::HandleScope::new(isolate));
        let scope = &mut scope.init();
        let context = v8::Context::new(scope, Default::default());
        let first = DocumentInspectorContextRegistrationId::next();
        let second = DocumentInspectorContextRegistrationId::next();
        assert_ne!(first, second);
        assert_eq!(
            context_identity(context, first),
            context_identity(context, second)
        );
    }
}
