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
    if let Ok(config) = serde_json::from_value::<Config>(input.clone()) {
        return Resolved { config, warnings: vec![], provenance, rejected: vec![] };
    }
    let mut acc = serde_json::to_value(Config::default()).expect("既定値は JSON にできる");
    let mut out = Output { warnings: vec![], dropped: vec![], rejected: vec![], disabled: vec![] };
    apply(&mut acc, &mut vec![], &input, &merged.provenance, &mut out);
    // 同じ表の正しい `enabled = true` より後に当てる（キーの順で上書きされないように）
    for table in std::mem::take(&mut out.disabled) {
        let path = [table.as_slice(), &["enabled".to_string()]].concat();
        if let Err(e) = try_set(&mut acc, &path, Value::Bool(false)) {
            out.reject(&table, e, &merged.provenance);
        }
    }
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
    /// 無効にする表（`enabled = false` を当てる）
    disabled: Vec<Vec<String>>,
}

impl Output {
    /// 値を丸ごと捨てる。`enabled`・`agents` を捨てたときは、下の階層の値に戻さずに、その表を無効にする
    /// （止める・絞るつもりで書いた値が、有効・全エージェントとして動かないように）
    fn reject(&mut self, path: &[String], message: String, prov: &Provenance) {
        if let Some(label) = guarded(path) {
            self.disable(path, None, format!("{message}（{label}を無効にしました）"), prov);
            return;
        }
        let w = warning(path, None, message, prov);
        self.rejected.push((path.to_vec(), w.layer));
        self.warnings.push(w);
    }

    fn disable(&mut self, path: &[String], index: Option<usize>, message: String, prov: &Provenance) {
        self.warnings.push(warning(path, index, message, prov));
        self.disabled.push(path[..path.len() - 1].to_vec());
    }
}

/// `mcp.servers.<名前>` の `enabled`・`agents`、`agents.profiles.<名前>` の `enabled` なら、その表の呼び名
/// （プロファイルに `agents` の項目は無いので、知らないキーとしてそのキーだけを捨てる）
fn guarded(path: &[String]) -> Option<&'static str> {
    let [table, kind, _, key] = path else { return None };
    match (table.as_str(), kind.as_str(), key.as_str()) {
        ("mcp", "servers", "enabled" | "agents") => Some("このサーバー"),
        ("agents", "profiles", "enabled") => Some("このエージェント"),
        _ => None,
    }
}

/// 既存の値がテーブルなら潜り、そうでなければ値ごと当ててみて、通らなければ捨てる。
fn apply(acc: &mut Value, path: &mut Vec<String>, value: &Value, prov: &Provenance, out: &mut Output) {
    if let (Some(incoming), Some(Value::Object(_))) = (value.as_object(), pointer(acc, path)) {
        for (key, v) in incoming {
            path.push(key.clone());
            apply(acc, path, v, prov, out);
            path.pop();
        }
        return;
    }
    let err = match try_set(acc, path, value.clone()) {
        Ok(()) => return,
        Err(e) => e,
    };
    // 既定値に無い表（`mcp.servers.<名前>` など）は、空の表を置けるならキーごとに当てる
    // （知らないキー 1 つで、同じ表の `enabled = false` まで捨てて下の階層の値に戻さないように）。
    // shortcut: 必須の項目がある表（`terminal.commands.<名前>`・`terminal.profiles.<名前>`）は空の表を置けず、今も丸ごと捨てる
    // （上の階層で足した `when` などが消えて下の階層の値に戻る）。困ったら、必須の項目を先に当ててからキーごとに当てる
    if value.is_object() && try_set(acc, path, Value::Object(Default::default())).is_ok() {
        return apply(acc, path, value, prov, out);
    }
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
    // 要素を全部捨てて空になった `agents` は「全エージェント」になるので、その表を無効にする
    if let (Some(label), true, false) = (guarded(path), kept.is_empty(), items.is_empty()) {
        out.disable(path, None, format!("正しい要素がありません（{label}を無効にしました）"), prov);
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
