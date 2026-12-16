use std::{fs, io, path::Path};

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table};

use crate::{
    atomic::{atomic_write, with_lock},
    json_to_toml::to_item,
};

/// 1 つのキーを書き換える（`value` が None なら消して、下の階層の値に戻す）。
/// コメントや他のキーの書式は残す。書いた内容を返す。
///
/// `[[配列]]` の要素はキーの末尾に番号（ファイル内の位置）を付けて 1 件ずつ書き換える。
/// `+` は末尾に追加。他の要素（不正なものも含む）とそのコメントには触らない。
pub fn set_value(file: &Path, key: &[String], value: Option<&serde_json::Value>) -> io::Result<String> {
    // 読んでから書くまでのあいだに、ほかのプロセス（画面・CLI）が同じファイルを書かないように
    with_lock(file, || set_value_locked(file, key, value))
}

fn set_value_locked(file: &Path, key: &[String], value: Option<&serde_json::Value>) -> io::Result<String> {
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let mut doc: DocumentMut = text.parse().map_err(|e| io::Error::other(format!("TOML の構文エラー: {e}")))?;
    let (last, parents) = key.split_last().ok_or_else(|| io::Error::other("キーが空"))?;
    if last == "+" || last.parse::<usize>().is_ok() {
        let (array_key, table_path) = parents.split_last().ok_or_else(|| io::Error::other("配列のキーがない"))?;
        set_element(parent_table(doc.as_table_mut(), table_path)?, array_key, last, value)?;
    } else {
        let table = parent_table(doc.as_table_mut(), parents)?;
        match value.and_then(to_item) {
            Some(item) => {
                table.insert(last, item);
            }
            // 分類（最上位の表）は見出しとその上のコメントを残して中身だけ消す。空の分類は既定値と同じ。
            // 下の表（`agents.profiles.<名前>` など）は空でも「ある」意味になるので、丸ごと消す
            None if parents.is_empty() => match table.get_mut(last).and_then(Item::as_table_mut) {
                Some(t) => t.clear(),
                None => {
                    table.remove(last);
                }
            },
            None => {
                table.remove(last);
            }
        }
    }
    let out = doc.to_string();
    atomic_write(file, &out)?;
    Ok(out)
}

fn set_element(table: &mut Table, array_key: &str, at: &str, value: Option<&serde_json::Value>) -> io::Result<()> {
    let new_table = match value.and_then(to_item) {
        Some(Item::Table(t)) => Some(t),
        Some(_) => return Err(io::Error::other("配列の要素はテーブルで指定してください")),
        None => None,
    };
    let array = table
        .entry(array_key)
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .ok_or_else(|| io::Error::other(format!("`{array_key}` が [[配列]] ではない")))?;
    match (at.parse::<usize>().ok(), new_table) {
        (None, Some(t)) => array.push(t),
        (Some(i), Some(mut t)) => {
            let old = array.get_mut(i).ok_or_else(|| io::Error::other(format!("{array_key}[{i}] がない")))?;
            *t.decor_mut() = old.decor().clone(); // 要素の前のコメントを残す
            *old = t;
        }
        (Some(i), None) if i < array.len() => {
            array.remove(i);
        }
        _ => return Err(io::Error::other(format!("{array_key} の {at} を書き換えられない"))),
    }
    Ok(())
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
    fn element_edits_keep_comments_and_invalid_neighbours() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let src = "# rm は禁止\n[[approval.rules]]\ncommand = \"rm -rf*\"\naction = \"deny\"\n\n# 壊れたルール（残す）\n[[approval.rules]]\naction = \"maybe\"\n\n# テストは許可\n[[approval.rules]]\ncommand = \"npm test*\"\naction = \"allow\"\n";
        std::fs::write(&file, src).unwrap();

        let changed = serde_json::json!({ "command": "npm run test*", "action": "allow" });
        let out = set_value(&file, &key("approval.rules.2"), Some(&changed)).unwrap();
        assert!(
            out.contains("# rm は禁止") && out.contains("# 壊れたルール（残す）") && out.contains("# テストは許可"),
            "{out}"
        );
        assert!(out.contains("action = \"maybe\""));
        assert!(out.contains("npm run test*"));

        let added = serde_json::json!({ "kind": "edit", "action": "ask" });
        let out = set_value(&file, &key("approval.rules.+"), Some(&added)).unwrap();
        assert_eq!(out.matches("[[approval.rules]]").count(), 4);

        let out = set_value(&file, &key("approval.rules.0"), None).unwrap();
        assert!(!out.contains("rm -rf*") && out.contains("action = \"maybe\""), "{out}");
    }

    #[test]
    fn removing_a_category_empties_it_and_keeps_comments_and_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let src = "# 自分のメモ\n[terminal]\nfont_size = 14\n\n[terminal.profiles.zsh]\ncommand = \"/bin/zsh\"\n\n[appearance]\naccent = \"#ff0000\"\n";
        std::fs::write(&file, src).unwrap();

        let out = set_value(&file, &key("terminal"), None).unwrap();
        assert!(!out.contains("font_size") && !out.contains("profiles"), "{out}");
        assert!(out.starts_with("# 自分のメモ\n[terminal]\n"), "見出しとその上のコメントは残す: {out}");
        let back: toml::Table = out.parse().unwrap();
        assert_eq!(back["appearance"]["accent"].as_str(), Some("#ff0000"));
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
