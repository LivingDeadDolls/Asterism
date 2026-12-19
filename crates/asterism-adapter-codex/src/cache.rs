//! 出せたハッシュを、Codex の版とフックの定義ごとに覚える（`<ホーム>/codex-hook-trust.json`。毎回 app-server を起動すると遅いため）。

use std::{collections::BTreeMap, path::Path};

use serde_json::{Map, Value};

use crate::trust;

const FILE: &str = "codex-hook-trust.json";

/// 覚えたもの。形が崩れたものは無かったことにする（コマンド行に入るため）
pub fn get(home: &Path, version: &str, hooks: &str) -> Option<BTreeMap<String, String>> {
    let entry = read(home).remove(&key(version, hooks))?;
    let trusted: BTreeMap<String, String> =
        entry.as_object()?.iter().map(|(k, v)| Some((k.clone(), v.as_str()?.to_string()))).collect::<Option<_>>()?;
    (!trusted.is_empty() && trusted.iter().all(|(k, h)| trust::valid(k, h))).then_some(trusted)
}

pub fn put(home: &Path, version: &str, hooks: &str, trusted: &BTreeMap<String, String>) -> std::io::Result<()> {
    let mut all = read(home);
    all.insert(key(version, hooks), serde_json::to_value(trusted)?);
    let file = home.join(FILE);
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&all)?)?;
    std::fs::rename(tmp, file)
}

fn read(home: &Path) -> Map<String, Value> {
    std::fs::read(home.join(FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

// shortcut: 版の文字列が同じまま数え方が変わった Codex（手元で組んだものなど）では、古いハッシュのままになる。困る声があれば、実行ファイルの大きさ・更新日時も鍵に入れる
fn key(version: &str, hooks: &str) -> String {
    format!("{version}\t{hooks}")
}
