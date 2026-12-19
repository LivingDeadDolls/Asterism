//! 捨てる値を、それを書いた階層から外す（壊れた値で、下の階層の正しい値まで既定値に戻さないように）。

use asterism_kernel::layer::Layer;
use serde_json::Value;
use toml::Table;

use crate::{source::LayerSource, warning::ConfigWarning};

/// 既定値が表の場所に書いた表でない値（`terminal = []`）を、合成の前に外して警告にする。合成は型の違う値を丸ごと置き換えるので、
/// 残すと下の階層の表まで消し（さらに上の階層の表に消されると警告も出ない）、serde は表に配列も受けて黙って既定値にするため
pub(crate) fn drop_non_tables(src: &mut LayerSource, defaults: &Value, out: &mut Vec<ConfigWarning>) {
    walk(&mut src.table, defaults, &mut vec![], src.layer, out);
}

fn walk(table: &mut Table, default: &Value, path: &mut Vec<String>, layer: Layer, out: &mut Vec<ConfigWarning>) {
    let bad: Vec<String> = table
        .iter()
        .filter(|(k, v)| !v.is_table() && default.get(k).is_some_and(Value::is_object))
        .map(|(k, _)| k.clone())
        .collect();
    for key in bad {
        table.remove(&key);
        let dotted = path.iter().chain([&key]).cloned().collect::<Vec<_>>().join(".");
        let message = "この値は無視しました: テーブルで指定してください".into();
        out.push(ConfigWarning { layer: Some(layer), path: dotted, message });
    }
    for (key, v) in table.iter_mut() {
        if let (Some(t), Some(d)) = (v.as_table_mut(), default.get(key)) {
            path.push(key.clone());
            walk(t, d, path, layer, out);
            path.pop();
        }
    }
}

/// 解決で捨てた値を、その階層の札を持ち、そのキーを書いている最後の（いちばん強い）ものから外す。1 つでも外せたら true
pub(crate) fn remove_rejected(all: &mut [LayerSource], rejected: &[(Vec<String>, Option<Layer>)]) -> bool {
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
