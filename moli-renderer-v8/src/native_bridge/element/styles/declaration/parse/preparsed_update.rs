/// 应用已解析的单属性声明；block为当前块，parsed为同一重要级的已验证声明，返回是否实际变化，无解析错误。
/// 调用方须保留side entry和URL基准处理；先用Stylo判断逻辑属性顺序和同值，避免无变化写入制造DOM及布局失效。
pub(super) fn apply_preparsed_pdb_property(block: &mut moli_css_parse::CssDeclarationBlock, parsed: moli_css_parse::CssDeclarationBlock) -> bool {
    use style::properties::{PropertyDeclarationId, PropertyId, SourcePropertyDeclaration, SourcePropertyDeclarationUpdate};
    let parsed = parsed.into_inner();
    let Some((_, importance)) = parsed.declaration_importance_iter().next() else { return false; };
    let mut source = SourcePropertyDeclaration::default();
    for (declaration, priority) in parsed.declaration_importance_iter() { debug_assert_eq!(priority, importance); source.push(declaration.clone()); }
    let mut target = std::mem::take(block).into_inner();
    let mut updates = SourcePropertyDeclarationUpdate::default();
    if !target.prepare_for_update(&source, importance, &mut updates) { *block = moli_css_parse::CssDeclarationBlock::new(target); return false; }
    // 变化路径保持现有替换规则；重要级覆盖与logical顺序不能用字符串相等替代。
    for (declaration, _) in parsed.declaration_importance_iter() {
        let property = match declaration.id() { PropertyDeclarationId::Longhand(id) => PropertyId::NonCustom(id.into()), PropertyDeclarationId::Custom(name) => PropertyId::Custom(name.clone()) };
        if let Some(first) = target.first_declaration_to_remove(&property) { target.remove_property(&property, first); }
    }
    for (declaration, importance) in parsed.declaration_importance_iter() { target.push(declaration.clone(), importance); }
    *block = moli_css_parse::CssDeclarationBlock::new(target);
    true
}
