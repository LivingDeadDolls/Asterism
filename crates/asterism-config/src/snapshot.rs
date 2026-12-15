use asterism_domain::approval::{decision::Decision, evaluate::evaluate, request::PermissionRequest, rule::ScopedRule};
use serde::Serialize;

use crate::{
    merge::merge, model::Config, provenance::Provenance, resolve::resolve, rules::collect_rules, source::LayerSource,
    warning::ConfigWarning,
};

/// ある文脈（グローバル / リポジトリ / タスク）で有効な設定の全体。
#[derive(Debug, Clone, Serialize)]
pub struct ConfigSnapshot {
    /// 有効な値。`approval.rules` は空で、ルールは `rules` に階層つきで入る
    pub config: Config,
    pub provenance: Provenance,
    pub rules: Vec<ScopedRule>,
    pub warnings: Vec<ConfigWarning>,
}

impl ConfigSnapshot {
    /// `layers` は既定値以外の階層（弱い順）。既定値はここで先頭に足す。
    pub fn build(layers: Vec<LayerSource>) -> Self {
        let all: Vec<LayerSource> = std::iter::once(LayerSource::defaults()).chain(layers).collect();
        let resolved = resolve(&merge(&all));
        let (rules, rule_warnings) = collect_rules(&all);
        let mut warnings = resolved.warnings;
        warnings.extend(rule_warnings);
        Self { config: resolved.config, provenance: resolved.provenance, rules, warnings }
    }

    pub fn decide(&self, req: &PermissionRequest) -> Decision {
        evaluate(&self.rules, self.config.approval.mode, req)
    }
}
