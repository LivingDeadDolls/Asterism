use asterism_kernel::layer::Layer;
use toml::{Table, Value};

use crate::{
    provenance::{Provenance, is_under},
    source::LayerSource,
};

/// 全階層の分を連結する配列。それ以外の配列は後の階層が丸ごと置き換える。
pub const CONCAT_PATHS: [&str; 1] = ["keybindings.bindings"];
/// 合成に含めず、rules.rs が階層つきで集める配列。
pub const SCOPED_PATHS: [&str; 1] = ["approval.rules"];

pub struct Merged {
    pub table: Table,
    pub provenance: Provenance,
}

/// 階層を弱い順に重ねる。テーブルは再帰的に合成する。
pub fn merge(layers: &[LayerSource]) -> Merged {
    let mut merged = Merged { table: Table::new(), provenance: Provenance::new() };
    for src in layers {
        let mut table = src.table.clone();
        SCOPED_PATHS.iter().for_each(|p| remove_path(&mut table, p));
        merge_table(&mut merged.table, &table, "", src.layer, &mut merged.provenance);
    }
    merged
}

fn remove_path(table: &mut Table, dotted: &str) {
    let mut parts: Vec<&str> = dotted.split('.').collect();
    let Some(last) = parts.pop() else { return };
    let parent = parts.iter().try_fold(table, |t, k| t.get_mut(*k).and_then(Value::as_table_mut));
    if let Some(parent) = parent {
        parent.remove(last);
    }
}

fn merge_table(acc: &mut Table, incoming: &Table, prefix: &str, layer: Layer, prov: &mut Provenance) {
    for (key, value) in incoming {
        let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
        match (acc.get_mut(key), value) {
            (Some(Value::Array(existing)), Value::Array(items)) if CONCAT_PATHS.contains(&path.as_str()) => {
                for item in items {
                    prov.insert(format!("{path}[{}]", existing.len()), layer);
                    existing.push(item.clone());
                }
            }
            (Some(Value::Table(existing)), Value::Table(inner)) => merge_table(existing, inner, &path, layer, prov),
            _ => {
                prov.retain(|k, _| !is_under(k, &path));
                record_leaves(value, &path, layer, prov);
                acc.insert(key.clone(), value.clone());
            }
        }
    }
}

fn record_leaves(value: &Value, path: &str, layer: Layer, prov: &mut Provenance) {
    match value {
        Value::Table(t) => t.iter().for_each(|(k, v)| record_leaves(v, &format!("{path}.{k}"), layer, prov)),
        Value::Array(items) if CONCAT_PATHS.contains(&path) => {
            items.iter().enumerate().for_each(|(i, _)| {
                prov.insert(format!("{path}[{i}]"), layer);
            });
        }
        _ => {
            prov.insert(path.to_string(), layer);
        }
    }
}
