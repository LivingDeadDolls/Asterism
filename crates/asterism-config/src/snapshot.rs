use std::collections::BTreeMap;

use asterism_kernel::layer::Layer;
use serde::Serialize;

use crate::{
    agent_overrides::agent_layers,
    merge::merge,
    model::Config,
    provenance::Provenance,
    resolve::resolve,
    rules::{ScopedRule, collect_rules},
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
        let mut all: Vec<LayerSource> = std::iter::once(LayerSource::defaults()).chain(layers).collect();
        let (rules, rule_warnings) = collect_rules(&all);
        let mut override_warnings = vec![];
        if let Some(agent) = agent {
            let (extra, w) = agent_layers(&all, agent);
            all.extend(extra);
            override_warnings = w;
        }
        let mut resolved = resolve(&merge(&all));
        let mut warnings = resolved.warnings.clone();
        // 捨てた値は、書いた階層から外して合成し直す（壊れた値で、下の階層の正しい値まで既定値に戻さないように）
        while remove_rejected(&mut all, &resolved.rejected) {
            resolved = resolve(&merge(&all));
            let new: Vec<_> = resolved.warnings.iter().filter(|w| !warnings.contains(w)).cloned().collect();
            warnings.extend(new);
        }
        warnings.extend(rule_warnings);
        warnings.extend(override_warnings);
        Self { config: resolved.config, provenance: resolved.provenance, rules, warnings, versions: BTreeMap::new() }
    }
}

/// 捨てた値を、その階層の札を持ち、そのキーを書いている最後の（いちばん強い）ものから外す。1 つでも外せたら true
fn remove_rejected(all: &mut [LayerSource], rejected: &[(Vec<String>, Option<Layer>)]) -> bool {
    let mut removed = false;
    for (path, layer) in rejected {
        let Some((last, parents)) = path.split_last() else { continue };
        let table =
            all.iter_mut().rev().filter(|s| Some(s.layer) == *layer && s.layer != Layer::Default).find_map(|s| {
                parents
                    .iter()
                    .try_fold(&mut s.table, |t, k| t.get_mut(k)?.as_table_mut())
                    .filter(|t| t.contains_key(last))
            });
        removed |= table.is_some_and(|t| t.remove(last).is_some());
    }
    removed
}
