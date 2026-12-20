use std::collections::BTreeMap;

use asterism_kernel::layer::Layer;
use serde::Serialize;

use crate::{
    agent_overrides::agent_layers,
    merge::merge,
    model::Config,
    profile_check::reject_missing_default_profile,
    provenance::Provenance,
    prune::{drop_non_tables, remove_rejected},
    resolve::resolve,
    rules::{ScopedRule, collect_rules},
    schedule_check::schedule_warnings,
    source::LayerSource,
    warning::ConfigWarning,
};

/// ある文脈（グローバル / リポジトリ / タスク）で有効な設定の全体。
/// 承認の判定は持たない（判定の型への詰め替えと判定は asterism-core の `approval`）。
#[derive(Debug, Clone, Serialize)]
pub struct ConfigSnapshot {
    /// 有効な値。`approval.rules` は空で、ルールは `rules` に階層つきで入る
    pub config: Config,
    pub provenance: Provenance,
    pub rules: Vec<ScopedRule>,
    pub warnings: Vec<ConfigWarning>,
    /// 書き込める階層ごとの、読んだときのファイルの版（中身のハッシュ）。画面が位置（\`[[配列]]\` の番号）で書くときに渡し、
    /// 書く側が今のファイルと照合する（古い画面から、別の要素を書き換え・削除しないように）。読む側（adapter）が入れる
    pub versions: BTreeMap<Layer, String>,
}

impl ConfigSnapshot {
    /// `layers` は既定値以外の階層（弱い順）。既定値はここで先頭に足す。
    pub fn build(layers: Vec<LayerSource>) -> Self {
        Self::build_for(layers, None)
    }

    /// `agent` があれば、各階層のそのエージェントの上書き（`agents.profiles.<名前>.overrides`）を、4 つの階層の後ろに同じ順で重ねる。
    pub fn build_for(layers: Vec<LayerSource>, agent: Option<&str>) -> Self {
        let defaults = serde_json::to_value(Config::default()).expect("既定値は JSON にできる");
        let mut all: Vec<LayerSource> = std::iter::once(LayerSource::defaults()).chain(layers).collect();
        let mut warnings = vec![];
        all.iter_mut().for_each(|s| drop_non_tables(s, &defaults, &mut warnings));
        let (rules, rule_warnings) = collect_rules(&all);
        let mut override_warnings = vec![];
        if let Some(agent) = agent {
            let (mut extra, w) = agent_layers(&all, agent);
            extra.iter_mut().for_each(|s| drop_non_tables(s, &defaults, &mut warnings));
            all.extend(extra);
            override_warnings = w;
        }
        // 既定のプロファイルは、壊れた値を外して合成し直し終えてから見る（上の階層の壊れたプロファイルの上書きで、定義が一時的に消えるため）。
        // 外せない壊れた値が残ったとき（来歴の無い空のプロファイルの表など）も、外せる値が無くなった時点で見る（settled）
        let resolve = |all: &[LayerSource], settled: bool| {
            let mut r = resolve(&merge(all));
            if settled || r.rejected.is_empty() {
                reject_missing_default_profile(&mut r);
            }
            r
        };
        let mut resolved = resolve(&all, false);
        warnings.extend(resolved.warnings.clone());
        let mut settled = false;
        loop {
            // 捨てた値は、書いた階層から外して合成し直す（壊れた値で、下の階層の正しい値まで既定値に戻さないように）
            while remove_rejected(&mut all, &resolved.rejected) {
                resolved = resolve(&all, settled);
                let new: Vec<_> = resolved.warnings.iter().filter(|w| !warnings.contains(w)).cloned().collect();
                warnings.extend(new);
            }
            if settled || resolved.rejected.is_empty() {
                break;
            }
            settled = true;
            resolved = resolve(&all, true);
            let new: Vec<_> = resolved.warnings.iter().filter(|w| !warnings.contains(w)).cloned().collect();
            warnings.extend(new);
        }
        warnings.extend(schedule_warnings(&resolved.config.schedules.list, &resolved.provenance));
        warnings.extend(rule_warnings);
        warnings.extend(override_warnings);
        Self { config: resolved.config, provenance: resolved.provenance, rules, warnings, versions: BTreeMap::new() }
    }
}
