//! エージェントの権限の要求から、判定に使う値を取り出す（仮決め K57・K58。DESIGN §9-3・§9-6 は未決のまま）。

use std::path::{Component, Path, PathBuf};

/// ACP の `rawInput` からコマンドの文字列を取り出す。形はエージェントごとに違うので、知っている形だけを読む:
/// `{ "command": "npm test" }`・`{ "command": ["npm", "test"] }`・`{ "cmd": … }`。読めなければ None
/// （呼ぶ側は、execute の要求でコマンドが取れなければ、ルールに関係なく人に聞く）。
pub fn command_of(raw_input: Option<&serde_json::Value>) -> Option<String> {
    let v = raw_input?;
    let field = v.get("command").or_else(|| v.get("cmd"))?;
    match field {
        serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
        serde_json::Value::Array(parts) if !parts.is_empty() => {
            let words: Option<Vec<&str>> = parts.iter().map(|p| p.as_str()).collect();
            words.map(|w| w.join(" ")).filter(|s| !s.trim().is_empty())
        }
        _ => None,
    }
}

/// 要求のパス（ACP の `locations`。絶対パスで届く）を、作業フォルダ（ワークツリー）からの相対パスにする（ルールの glob は相対で書くため）。
/// 作業フォルダの外のパスと、`..` を含むパスは絶対パスのまま残す（相対の glob に一致しないので、allow は効かない）。作業フォルダ自身は `.`。
pub fn relative_paths(paths: &[String], base: &Path) -> Vec<String> {
    paths
        .iter()
        .map(|p| {
            let path = Path::new(p);
            let has_parent = path.components().any(|c| c == Component::ParentDir);
            match path.strip_prefix(base) {
                // 作業フォルダ自身は "."（外の絶対パスと取り違えて、paths を省いた allow まで外さないように）
                Ok(rel) if !has_parent && rel.as_os_str().is_empty() => ".".into(),
                Ok(rel) if !has_parent => rel.to_string_lossy().into_owned(),
                _ => p.clone(),
            }
        })
        .collect()
}

/// `..` を字面の上で畳んだパス（リンクはたどらない。根より上へは出ない）。deny / ask を `src/../.env` にも効かせるため
/// で、allow の判定には使わない（リンクの先の `..` は字面と違う場所を指すことがある）。
pub fn collapse_parents(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir if matches!(out.components().next_back(), Some(Component::Normal(_))) => {
                out.pop();
            }
            Component::ParentDir if out.has_root() => {}
            Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn commands_are_read_only_from_known_shapes() {
        let cases = [
            (json!({ "command": "npm test" }), Some("npm test")),
            (json!({ "command": ["npm", "run", "build"] }), Some("npm run build")),
            (json!({ "cmd": "ls -la" }), Some("ls -la")),
            (json!({ "command": "  " }), None),
            (json!({ "command": ["npm", 1] }), None),
            (json!({ "script": "rm -rf /" }), None),
            (json!("rm -rf /"), None),
        ];
        for (input, want) in cases {
            assert_eq!(command_of(Some(&input)).as_deref(), want, "{input}");
        }
        assert_eq!(command_of(None), None);
    }

    #[test]
    fn paths_become_relative_to_the_worktree_only_when_inside_it() {
        let base = Path::new("/w/web/fix");
        let paths = ["/w/web/fix/src/a.ts", "/w/web/other/b.ts", "/w/web/fix/../other/c.ts", "/w/web/fix", "rel/d.ts"]
            .map(String::from);
        assert_eq!(
            relative_paths(&paths, base),
            ["src/a.ts", "/w/web/other/b.ts", "/w/web/fix/../other/c.ts", ".", "rel/d.ts"]
        );
    }

    #[test]
    fn parents_collapse_by_spelling_without_climbing_above_the_root() {
        let cases = [
            ("/w/fix/src/../.env", "/w/fix/.env"),
            ("/w/./a/b/../../c", "/w/c"),
            ("/../x", "/x"),
            ("../a/../b", "../b"),
        ];
        for (input, want) in cases {
            assert_eq!(collapse_parents(Path::new(input)), Path::new(want), "{input}");
        }
    }
}
