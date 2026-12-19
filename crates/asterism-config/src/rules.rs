use asterism_kernel::layer::Layer;
use globset::{Glob, GlobBuilder};
use serde::Serialize;
use toml::Value;

use crate::{
    model::approval::{ApprovalRule, RuleAction},
    source::LayerSource,
    warning::ConfigWarning,
};

/// どの階層の何番目のルールかを覚えたルール。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScopedRule {
    pub layer: Layer,
    pub index: usize,
    pub rule: ApprovalRule,
}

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

/// 書けない glob（判定の asterism-approval と同じ globset の作り方で、作れないもの）。
fn invalid_globs(rule: &ApprovalRule) -> Vec<String> {
    let text = std::iter::once(&rule.agent).chain(rule.command.iter()).filter(|p| Glob::new(p).is_err());
    let paths = rule.paths.iter().filter(|p| GlobBuilder::new(p).literal_separator(true).build().is_err());
    text.chain(paths).cloned().collect()
}
