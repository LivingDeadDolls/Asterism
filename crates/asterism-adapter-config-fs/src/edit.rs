use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    io,
    path::Path,
};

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
///
/// \`expected\` は、呼ぶ側が読んだときのファイルの版（\`version_of\`）。番号で配列の要素を書くときだけ照合し、違えば書かずにエラーにする
/// （古い画面から書くと、消した・増えた要素のぶん位置がずれて、別の要素を書き換え・削除するため）。None なら照合しない（CLI）。
pub fn set_value(
    file: &Path,
    key: &[String],
    value: Option<&serde_json::Value>,
    expected: Option<&str>,
) -> io::Result<String> {
    // 読んでから書くまでのあいだに、ほかのプロセス（画面・CLI）が同じファイルを書かないように
    with_lock(file, || set_value_locked(file, key, value, expected))
}

/// ファイルの版（中身のハッシュ。無いファイルは空の中身の版）
pub fn version_of(text: &str) -> String {
    let mut h = DefaultHasher::new();
    text.hash(&mut h);
    format!("{:016x}", h.finish())
}

fn set_value_locked(
    file: &Path,
    key: &[String],
    value: Option<&serde_json::Value>,
    expected: Option<&str>,
) -> io::Result<String> {
    let text = match fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    // 版を添えた書き込みは、番号での書き込みでも配列ごとの書き戻しでも照らす（読んだ後のほかの変更を消さない）
    if expected.is_some_and(|v| v != version_of(&text)) {
        return Err(io::Error::other(
            "設定ファイルが、画面に表示している内容から変更されています。読み込み直してから、やり直してください",
        ));
    }
    let mut doc: DocumentMut = text.parse().map_err(|e| io::Error::other(format!("TOML の構文エラー: {e}")))?;
    let (last, parents) = key.split_last().ok_or_else(|| io::Error::other("キーが空です"))?;
    // 数字は、今そこが配列のときだけ番号とみなす（`mcp.servers.123` のような数字だけの名前の表を消せるように）
    if last == "+" || (last.parse::<usize>().is_ok() && is_array(doc.as_item(), parents)) {
        let (array_key, table_path) = parents.split_last().ok_or_else(|| io::Error::other("配列のキーがありません"))?;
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
    // インラインの配列（`rules = []`・`rules = [{ … }]`。CLI でまとめて書いたときなど）は、要素を残したまま [[配列]] に作り直す
    // （キーの飾りも付け直す）。テーブルでない要素があれば触らない
    let inline: Option<Vec<Table>> = table
        .get(array_key)
        .and_then(Item::as_array)
        .and_then(|a| a.iter().map(|v| v.as_inline_table().map(|t| t.clone().into_table())).collect());
    if let Some(elements) = inline {
        table.remove(array_key);
        let mut array = ArrayOfTables::new();
        elements.into_iter().for_each(|t| array.push(t));
        table.insert(array_key, Item::ArrayOfTables(array));
    }
    let array = table
        .entry(array_key)
        .or_insert_with(|| Item::ArrayOfTables(ArrayOfTables::new()))
        .as_array_of_tables_mut()
        .ok_or_else(|| io::Error::other(format!("`{array_key}` が [[配列]] ではありません")))?;
    match (at.parse::<usize>().ok(), new_table) {
        (None, Some(t)) => array.push(t),
        (Some(i), Some(mut t)) => {
            let old = array.get_mut(i).ok_or_else(|| io::Error::other(format!("{array_key}[{i}] がありません")))?;
            *t.decor_mut() = old.decor().clone(); // 要素の前のコメントを残す
            *old = t;
        }
        (Some(i), None) if i < array.len() => {
            array.remove(i);
            // 最後の 1 つを消したら、空の配列（`key = []`）として残す（[[配列]] は空だと書き出されず、項目ごと消えて下の階層の値が戻るため）
            if array.is_empty() {
                table.insert(array_key, Item::Value(toml_edit::Value::Array(toml_edit::Array::new())));
            }
        }
        _ => return Err(io::Error::other(format!("{array_key} の {at} を書き換えられません"))),
    }
    Ok(())
}

/// 書いた内容（`set_value` の戻り値）の、`path` の配列の要素の数（`+` で足した要素の番号を知るため）
pub fn array_len(text: &str, path: &[String]) -> Option<usize> {
    let doc: DocumentMut = text.parse().ok()?;
    let item = path.iter().try_fold(doc.as_item(), |item, seg| item.get(seg))?;
    item.as_array_of_tables().map(|a| a.len()).or_else(|| item.as_array().map(|a| a.len()))
}

fn is_array(root: &Item, path: &[String]) -> bool {
    path.iter().try_fold(root, |item, seg| item.get(seg)).is_some_and(|i| i.is_array() || i.is_array_of_tables())
}

fn parent_table<'a>(mut table: &'a mut Table, parents: &[String]) -> io::Result<&'a mut Table> {
    for seg in parents {
        let item = table.entry(seg).or_insert_with(|| {
            let mut t = Table::new();
            t.set_implicit(true);
            Item::Table(t)
        });
        if let Some(inline) = item.as_inline_table() {
            let mut t = inline.clone().into_table();
            // 行末のコメントは、表にした見出しの行に移す（消さない）
            if let Some(comment) = inline.decor().suffix() {
                t.decor_mut().set_suffix(comment.clone());
            }
            *item = Item::Table(t);
        }
        table = item.as_table_mut().ok_or_else(|| io::Error::other(format!("`{seg}` がテーブルではありません")))?;
    }
    Ok(table)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{set_value, version_of};

    fn key(s: &str) -> Vec<String> {
        s.split('.').map(String::from).collect()
    }

    #[test]
    fn keeps_comments_and_creates_tables() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, "# 自分のメモ\n[terminal]\nfont_size = 12 # 小さめ\n").unwrap();

        set_value(&file, &key("terminal.scrollback"), Some(&serde_json::json!(9000)), None).unwrap();
        let out =
            set_value(&file, &key("agents.profiles.claude.default_model"), Some(&serde_json::json!("opus")), None)
                .unwrap();
        assert!(out.contains("# 自分のメモ"));
        assert!(out.contains("font_size = 12 # 小さめ"));
        assert!(out.contains("scrollback = 9000"));
        assert!(out.contains("[agents.profiles.claude]\ndefault_model = \"opus\""), "{out}");

        let out = set_value(&file, &key("terminal.font_size"), None, None).unwrap();
        assert!(!out.contains("font_size"));
    }

    #[test]
    fn element_edits_keep_comments_and_invalid_neighbours() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let src = "# rm は禁止\n[[approval.rules]]\ncommand = \"rm -rf*\"\naction = \"deny\"\n\n# 壊れたルール（残す）\n[[approval.rules]]\naction = \"maybe\"\n\n# テストは許可\n[[approval.rules]]\ncommand = \"npm test*\"\naction = \"allow\"\n";
        std::fs::write(&file, src).unwrap();

        let changed = serde_json::json!({ "command": "npm run test*", "action": "allow" });
        let out = set_value(&file, &key("approval.rules.2"), Some(&changed), None).unwrap();
        assert!(
            out.contains("# rm は禁止") && out.contains("# 壊れたルール（残す）") && out.contains("# テストは許可"),
            "{out}"
        );
        assert!(out.contains("action = \"maybe\""));
        assert!(out.contains("npm run test*"));

        let added = serde_json::json!({ "kind": "edit", "action": "ask" });
        let out = set_value(&file, &key("approval.rules.+"), Some(&added), None).unwrap();
        assert_eq!(out.matches("[[approval.rules]]").count(), 4);

        let out = set_value(&file, &key("approval.rules.0"), None, None).unwrap();
        assert!(!out.contains("rm -rf*") && out.contains("action = \"maybe\""), "{out}");

        // インラインの配列（rules = [{ … }]）も、要素を残して画面から変えられる
        std::fs::write(&file, "[approval]\nrules = [{ kind = \"read\", action = \"allow\" }]\n").unwrap();
        let out = set_value(&file, &key("approval.rules.+"), Some(&added), None).unwrap();
        assert!(out.matches("[[approval.rules]]").count() == 2 && out.contains("kind = \"read\""), "{out}");

        // 最後の 1 つを消しても、空の配列として残る（下の階層の値を戻さない）
        std::fs::write(&file, "[[hooks.on]]\nevent = \"done\"\nrun = \"x\"\n").unwrap();
        let out = set_value(&file, &key("hooks.on.0"), None, None).unwrap();
        assert!(out.contains("on = []"), "{out}");

        // CLI で空にした配列（rules = []）にも、画面から足せる
        std::fs::write(&file, "[approval]\nrules = []\n").unwrap();
        let out = set_value(&file, &key("approval.rules.+"), Some(&added), None).unwrap();
        assert!(out.contains("[[approval.rules]]") && out.contains("kind = \"edit\""), "{out}");
    }

    #[test]
    fn a_table_named_by_digits_is_a_key_not_an_index() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, "[mcp.servers.123]\ncommand = \"x\"\n\n[mcp.servers.web]\ncommand = \"y\"\n").unwrap();
        let out = set_value(&file, &key("mcp.servers.123"), None, None).unwrap();
        assert!(!out.contains("123") && out.contains("[mcp.servers.web]"), "{out}");
    }

    #[test]
    fn the_end_of_line_comment_of_an_inline_table_survives() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        std::fs::write(&file, "[terminal]\nprofiles = { zsh = { command = \"zsh\" } } # 自分のメモ\n").unwrap();
        let out =
            set_value(&file, &key("terminal.profiles.bash"), Some(&serde_json::json!({ "command": "bash" })), None)
                .unwrap();
        assert!(out.contains("# 自分のメモ") && out.contains("bash"), "{out}");
    }

    #[test]
    fn removing_a_category_empties_it_and_keeps_comments_and_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config.toml");
        let src = "# 自分のメモ\n[terminal]\nfont_size = 14\n\n[terminal.profiles.zsh]\ncommand = \"/bin/zsh\"\n\n[appearance]\naccent = \"#ff0000\"\n";
        std::fs::write(&file, src).unwrap();

        let out = set_value(&file, &key("terminal"), None, None).unwrap();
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
        let out = set_value(&file, &key("approval.rules"), Some(&rules), None).unwrap();
        assert_eq!(out.matches("[[approval.rules]]").count(), 2, "{out}");
        let back: toml::Table = out.parse().unwrap();
        assert_eq!(back["approval"]["rules"][0]["command"].as_str(), Some("npm test*"));
    }

    #[test]
    fn writing_by_index_from_a_stale_view_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("c.toml");
        let rule = |c: &str| serde_json::json!({ "agent": "*", "command": c, "action": "deny" });
        for c in ["a", "b", "c"] {
            set_value(&file, &key("approval.rules.+"), Some(&rule(c)), None).unwrap();
        }
        let seen = version_of(&fs::read_to_string(&file).unwrap());
        // 別の窓が a を消す → 古い画面が「1 番目（b）」を消そうとしても、c を消さずに断る
        set_value(&file, &key("approval.rules.0"), None, None).unwrap();
        assert!(set_value(&file, &key("approval.rules.1"), None, Some(&seen)).is_err());
        assert!(fs::read_to_string(&file).unwrap().contains("\"c\""), "c は残る");
        // 読み直した版なら書ける
        let now = version_of(&fs::read_to_string(&file).unwrap());
        set_value(&file, &key("approval.rules.0"), None, Some(&now)).unwrap();
        // 配列ごとの書き戻しも、版を添えたら照らす
        let all = serde_json::json!([rule("z")]);
        assert!(set_value(&file, &key("approval.rules"), Some(&all), Some(&seen)).is_err());
    }
}
