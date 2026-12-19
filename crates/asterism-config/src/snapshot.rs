use asterism_approval::{decision::Decision, evaluate::evaluate, request::PermissionRequest, rule::ScopedRule};
use serde::Serialize;

use crate::{
    agent_overrides::agent_layers, merge::merge, model::Config, provenance::Provenance, resolve::resolve,
    rules::collect_rules, source::LayerSource, warning::ConfigWarning,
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
        Self::build_for(layers, None)
    }

    /// `agent` があれば、各階層のそのエージェントの上書き（`agents.profiles.<名前>.overrides`）を、4 つの階層の後ろに同じ順で重ねる。
    pub fn build_for(layers: Vec<LayerSource>, agent: Option<&str>) -> Self {
        let mut all: Vec<LayerSource> = std::iter::once(LayerSource::defaults()).chain(layers).collect();
        let (rules, rule_warnings) = collect_rules(&all);
        let mut override_warnings = vec![];
        if let Some(agent) = agent {
            let (extra, w) = agent_layers(&all, agent);
            all.extend(extra);
            override_warnings = w;
        }
        let resolved = resolve(&merge(&all));
        let mut warnings = resolved.warnings;
        warnings.extend(rule_warnings);
        warnings.extend(override_warnings);
        Self { config: resolved.config, provenance: resolved.provenance, rules, warnings }
    }

    pub fn decide(&self, req: &PermissionRequest) -> Decision {
        evaluate(&self.rules, self.config.approval.mode, req)
    }
}
