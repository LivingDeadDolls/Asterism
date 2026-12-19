//! エージェント別の上書き（`agents.profiles.<名前>.overrides`）を、合成に重ねる階層として取り出す。

use toml::{Table, Value};

use crate::{source::LayerSource, warning::ConfigWarning};

/// 上書きの中で使えないキー。`agents` は上書きの中の上書きになり、`approval.rules` はルール自身が `agent` で絞れる
const FORBIDDEN: [(&str, Option<&str>); 2] = [("agents", None), ("approval", Some("rules"))];

/// 各階層から `agent` の上書きを取り出し、同じ階層の名前のまま、弱い順に並べる。
/// 呼び出し側は 4 つの階層の後ろにこれを足して合成する（どの階層の上書きも、上書きの無い値より強い）。
pub fn agent_layers(layers: &[LayerSource], agent: &str) -> (Vec<LayerSource>, Vec<ConfigWarning>) {
    let mut out = vec![];
    let mut warnings = vec![];
    for src in layers {
        let overrides = src
            .table
            .get("agents")
            .and_then(|a| a.get("profiles"))
            .and_then(|p| p.get(agent))
            .and_then(|p| p.get("overrides"));
        let Some(overrides) = overrides else { continue };
        let Some(table) = overrides.as_table() else {
            warnings.push(warn(src, agent, "", "overrides はテーブルで指定してください"));
            continue;
        };
        let mut table: Table = table.clone();
        for (key, sub) in FORBIDDEN {
            let removed = match sub {
                None => table.remove(key).is_some(),
                Some(sub) => table.get_mut(key).and_then(Value::as_table_mut).is_some_and(|t| t.remove(sub).is_some()),
            };
            if removed {
                let path = sub.map_or(key.to_string(), |s| format!("{key}.{s}"));
                warnings.push(warn(
                    src,
                    agent,
                    &format!(".{path}"),
                    "エージェント別の上書きでは使えないため、無視しました",
                ));
            }
        }
        out.push(LayerSource::new(src.layer, table));
    }
    (out, warnings)
}

fn warn(src: &LayerSource, agent: &str, rest: &str, message: &str) -> ConfigWarning {
    ConfigWarning {
        layer: Some(src.layer),
        path: format!("agents.profiles.{agent}.overrides{rest}"),
        message: message.into(),
    }
}
