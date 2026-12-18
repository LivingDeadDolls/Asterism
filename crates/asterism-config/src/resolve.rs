use asterism_kernel::layer::Layer;
use serde_json::Value;

use crate::{
    merge::Merged,
    model::Config,
    provenance::{Provenance, drop_array_element, is_under},
    warning::ConfigWarning,
};

pub struct Resolved {
    pub config: Config,
    pub warnings: Vec<ConfigWarning>,
    /// 捨てた配列要素で番号を詰めた来歴
    pub provenance: Provenance,
    /// 丸ごと捨てた値（配列の要素を除く）のキーと、それを決めた階層
    pub rejected: Vec<(Vec<String>, Option<Layer>)>,
}

/// 合成済みの TOML を型に落とす。不正な値と不明なキーだけを捨て、警告にする。
pub fn resolve(merged: &Merged) -> Resolved {
    let input = serde_json::to_value(&merged.table).expect("TOML テーブルは JSON にできる");
    let mut provenance = merged.provenance.clone();
    let mut acc = serde_json::to_value(Config::default()).expect("既定値は JSON にできる");
    // serde は表（struct）に配列も受ける（`terminal = []` が黙って既定値になる）ので、そのときは近道をしない
    if !list_for_table(&input, &acc)
        && let Ok(config) = serde_json::from_value::<Config>(input.clone())
    {
        return Resolved { config, warnings: vec![], provenance, rejected: vec![] };
    }
    let mut out = Output { warnings: vec![], dropped: vec![], rejected: vec![] };
    apply(&mut acc, &mut vec![], &input, &merged.provenance, &mut out);
    out.dropped.sort_by_key(|d| std::cmp::Reverse(d.1));
    for (path, index) in &out.dropped {
        drop_array_element(&mut provenance, path, *index);
    }
    let config = serde_json::from_value(acc).expect("apply は検証済みの値だけを残す");
    Resolved { config, warnings: out.warnings, provenance, rejected: out.rejected }
}

struct Output {
    warnings: Vec<ConfigWarning>,
    /// (配列のパス, 元の番号)
    dropped: Vec<(String, usize)>,
    rejected: Vec<(Vec<String>, Option<Layer>)>,
}

impl Output {
    /// 値を丸ごと捨てる
    fn reject(&mut self, path: &[String], message: String, prov: &Provenance) {
        let w = warning(path, None, message, prov);
        self.rejected.push((path.to_vec(), w.layer));
        self.warnings.push(w);
    }
}

/// 既定値が表の場所に、配列が来ているか
fn list_for_table(value: &Value, default: &Value) -> bool {
    match (value, default) {
        (Value::Array(_), Value::Object(_)) => true,
        (Value::Object(v), Value::Object(d)) => v.iter().any(|(k, x)| d.get(k).is_some_and(|y| list_for_table(x, y))),
        _ => false,
    }
}

/// 既存の値がテーブルなら潜り、そうでなければ値ごと当ててみて、通らなければ捨てる。
fn apply(acc: &mut Value, path: &mut Vec<String>, value: &Value, prov: &Provenance, out: &mut Output) {
    match (value, pointer(acc, path)) {
        (Value::Object(incoming), Some(Value::Object(_))) => {
            for (key, v) in incoming {
                path.push(key.clone());
                apply(acc, path, v, prov, out);
                path.pop();
            }
            return;
        }
        (Value::Array(_), Some(Value::Object(_))) => {
            return out.reject(path, "表で書いてください（配列は使えません）".into(), prov);
        }
        _ => {}
    }
    let err = match try_set(acc, path, value.clone()) {
        Ok(()) => return,
        Err(e) => e,
    };
    let Some(items) = value.as_array() else {
        return out.reject(path, err, prov);
    };
    // その項目が配列を受け付けない（配列でない項目・不明なキー）なら、値ごと捨てて警告 1 件にする（要素ごとに試しても通らない）
    if let Err(e) = try_set(&mut acc.clone(), path, Value::Array(vec![])) {
        return out.reject(path, e, prov);
    }
    let mut kept = vec![];
    for (i, item) in items.iter().enumerate() {
        let mut candidate = kept.clone();
        candidate.push(item.clone());
        match try_set(acc, path, Value::Array(candidate)) {
            Ok(()) => kept.push(item.clone()),
            Err(e) => {
                out.warnings.push(warning(path, Some(i), e, prov));
                out.dropped.push((path.join("."), i));
            }
        }
    }
    // 通った要素だけなので失敗しない。万一失敗しても panic せず警告にする（設定を読む操作を全部止めないように）
    if let Err(e) = try_set(acc, path, Value::Array(kept)) {
        out.reject(path, e, prov);
    }
}

fn try_set(acc: &mut Value, path: &[String], value: Value) -> Result<(), String> {
    let mut candidate = acc.clone();
    set(&mut candidate, path, value);
    serde_json::from_value::<Config>(candidate.clone()).map_err(|e| e.to_string())?;
    *acc = candidate;
    Ok(())
}

fn pointer<'a>(v: &'a Value, path: &[String]) -> Option<&'a Value> {
    path.iter().try_fold(v, |cur, k| cur.get(k))
}

fn set(root: &mut Value, path: &[String], value: Value) {
    let Some((last, parents)) = path.split_last() else {
        *root = value;
        return;
    };
    let mut cur = root;
    for key in parents {
        let obj = cur.as_object_mut().expect("親はオブジェクト");
        cur = obj.entry(key.clone()).or_insert_with(|| Value::Object(Default::default()));
    }
    cur.as_object_mut().expect("親はオブジェクト").insert(last.clone(), value);
}

fn warning(path: &[String], index: Option<usize>, message: String, prov: &Provenance) -> ConfigWarning {
    let mut dotted = path.join(".");
    if let Some(i) = index {
        dotted = format!("{dotted}[{i}]");
    }
    // 置き換える配列は、要素ではなく配列（`a.b`）に来歴があるので、要素の階層はそこから引く
    let layer = prov.iter().filter(|(k, _)| is_under(k, &dotted) || is_under(&dotted, k)).map(|(_, l)| *l).max();
    ConfigWarning { layer, path: dotted, message: format!("この値は無視しました: {message}") }
}
