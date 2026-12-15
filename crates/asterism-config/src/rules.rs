use asterism_domain::{
    approval::{
        matcher::invalid_globs,
        rule::{ApprovalRule, RuleAction, ScopedRule},
    },
    layer::Layer,
};
use toml::Value;

use crate::{source::LayerSource, warning::ConfigWarning};

/// 各階層の `approval.rules` を、階層と番号つきで集める。壊れたルールだけを捨てる。
pub fn collect_rules(layers: &[LayerSource]) -> (Vec<ScopedRule>, Vec<ConfigWarning>) {
    let mut rules = vec![];
    let mut warnings = vec![];
    for src in layers.iter().filter(|s| s.layer != Layer::Default) {
        let Some(raw) = src.table.get("approval").and_then(|a| a.get("rules")) else { continue };
        let warn = |path: String, message: String| ConfigWarning { layer: Some(src.layer), path, message };
        let Value::Array(items) = raw else {
            warnings.push(warn("approval.rules".into(), "配列（[[approval.rules]]）で書いてください".into()));
            continue;
        };
        for (index, item) in items.iter().enumerate() {
            let path = format!("approval.rules[{index}]");
            let mut rule = match item.clone().try_into::<ApprovalRule>() {
                Ok(rule) => rule,
                Err(e) => {
                    warnings.push(warn(path, format!("このルールは無視しました: {e}")));
                    continue;
                }
            };
            let bad = invalid_globs(&rule);
            if !bad.is_empty() {
                warnings.push(warn(path, format!("不正な glob があるため無視しました: {}", bad.join(", "))));
                continue;
            }
            if rule.locked && (src.layer != Layer::Global || rule.action != RuleAction::Deny) {
                warnings
                    .push(warn(path, "locked はグローバルの deny にだけ付けられます。locked を外して扱います".into()));
                rule.locked = false;
            }
            rules.push(ScopedRule { layer: src.layer, index, rule });
        }
    }
    (rules, warnings)
}
