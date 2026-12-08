#[path = "../../moli-renderer-v8/src/native_bridge/element/styles/declaration/parse/preparsed_update.rs"]
mod production;

use moli_css_parse::parse_declaration_block;

/// 相同typed值与重要级不产生替换；无参数/返回，失败panic；直接包含生产函数，避免为几个断言重编renderer测试图。
#[test]
fn identical_values_keep_declaration_order() {
    for seed in ["top:20px;left:30px", "--arrow-position:10px;top:20px;left:30px", "top:20px !important;left:30px"] {
        let mut block = parse_declaration_block(seed);let before = block.css_text();
        for _ in 0..3 {
            for declaration in ["top:20px", "left:30px", "--arrow-position:10px"] {
                let name = declaration.split(':').next().unwrap();if !block.property_is_declared(name) { continue; }
                let parsed = if block.property_priority(name) { parse_declaration_block(&(declaration.to_owned()+" !important")) } else { parse_declaration_block(declaration) };
                assert!(!production::apply_preparsed_pdb_property(&mut block, parsed));assert_eq!(block.css_text(), before);
            }
        }
    }
}

/// 值或重要级改变仍保留原变化路径；无参数/返回，失败panic；防止把normal覆盖important误判成无变化。
#[test]
fn changed_value_and_priority_still_apply() {
    for (seed, parsed) in [("top:20px !important;left:30px", "top:20px"), ("top:20px;left:30px", "top:21px"), ("--arrow-position:10px;top:20px", "--arrow-position:11px")] {
        let mut block=parse_declaration_block(seed);assert!(production::apply_preparsed_pdb_property(&mut block,parse_declaration_block(parsed)));
        let name=parsed.split(':').next().unwrap();assert!(!block.property_priority(name));assert_eq!(block.property_value(name),parse_declaration_block(parsed).property_value(name));
    }
}

/// 物理/逻辑属性冲突即使值相同也必须更新顺序；无参数/返回，失败panic；避免过度同值短路导致真实布局错误。
#[test]
fn logical_conflict_is_not_skipped() {
    let mut block=parse_declaration_block("margin-left:10px;margin-inline-start:20px");
    assert!(production::apply_preparsed_pdb_property(&mut block,parse_declaration_block("margin-left:10px")));
    assert!(block.css_text().find("margin-left").unwrap()>block.css_text().find("margin-inline-start").unwrap());
}
