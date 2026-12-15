use std::{fs, io, path::Path};

use toml_edit::{DocumentMut, Item, Table};

use crate::{atomic::atomic_write, json_to_toml::to_item};

/// 1 つのキーを書き換える（`value` が None なら消して、下の階層の値に戻す）。
/// コメントや他のキーの書式は残す。書いた内容を返す。
pub fn set_value(file: &Path, key: &[String], value: Option<&serde_json::Value>) -> io::Result<String> {
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut doc: DocumentMut = text.parse().map_err(|e| io::Error::other(format!("TOML の構文エラー: {e}")))?;
    let (last, parents) = key.split_last().ok_or_else(|| io::Error::other("キーが空"))?;
    let table = parent_table(doc.as_table_mut(), parents)?;
    match value.and_then(to_item) {
        Some(item) => {
            table.insert(last, item);
        }
        None => {
            table.remove(last);
        }
    }
    let out = doc.to_string();
    atomic_write(file, &out)?;
    Ok(out)
}

fn parent_table<'a>(mut table: &'a mut Table, parents: &[String]) -> io::Result<&'a mut Table> {
    for seg in parents {
        let item = table.entry(seg).or_insert_with(|| {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        });
        if let Some(inline) = item.as_inline_table() {
            *item = Item::Table(inline.clone().into_table());
        }
        table = item.as_table_mut().ok_or_else(|| io::Error::other(format!("`{seg}` がテーブルではない")))?;
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use super::set_value;

    fn key(s: &str) -> Vec<String> {
        s.split('.').map(String::from).collect()
    }

    #[test]
    fn keeps_comments_and_creates_tables() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, "# 自分のメモ\n[terminal]\nfont_size = 12 # 小さめ\n").unwrap();

        set_value(&file, &key("terminal.scrollback"), Some(&serde_json::json!(9000))).unwrap();
        let out =
            set_value(&file, &key("agents.profiles.claude.default_model"), Some(&serde_json::json!("opus"))).unwrap();
        assert!(out.contains("# 自分のメモ"));
        assert!(out.contains("font_size = 12 # 小さめ"));
        assert!(out.contains("scrollback = 9000"));
        assert!(out.contains("[agents.profiles.claude]\ndefault_model = \"opus\""), "{out}");

        let out = set_value(&file, &key("terminal.font_size"), None).unwrap();
        assert!(!out.contains("font_size"));
    }

    #[test]
    fn writes_rules_as_array_of_tables() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let rules =
            serde_json::json!([{ "command": "npm test*", "action": "allow" }, { "kind": "edit", "action": "ask" }]);
        let out = set_value(&file, &key("approval.rules"), Some(&rules)).unwrap();
        assert_eq!(out.matches("[[approval.rules]]").count(), 2, "{out}");
        let back: toml::Table = out.parse().unwrap();
        assert_eq!(back["approval"]["rules"][0]["command"].as_str(), Some("npm test*"));
    }
}
