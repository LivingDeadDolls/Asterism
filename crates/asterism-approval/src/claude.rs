//! Claude Code のフック（`PermissionRequest`・`PreToolUse`）で届くツールの呼び出しを、判定の要求にする（P9: TUI のエージェント）。
//! 知っているツールだけを読む。知らないツール（MCP のツールなど）・読めない形は None（PermissionRequest では何も答えず Claude Code 自身が人に聞き、PreToolUse では MCP のツールだけを種類 other として deny だけを判定する）。

use serde_json::Value;

use crate::request::PermissionRequest;

/// `tool_name` と `tool_input`（Claude Code のフックの stdin の値）から、判定の要求を作る。
/// パスは `paths_of`（呼ぶ側が渡す。作業フォルダからの相対にしたもの。リンクの実体と書かれたままの名前の両方のことがある）で直す。
pub fn claude_request(
    agent: &str,
    tool_name: &str,
    tool_input: &Value,
    paths_of: impl Fn(&str) -> Vec<String>,
) -> Option<PermissionRequest> {
    let text = |key: &str| tool_input.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty());
    let path = |key: &str| text(key).map(&paths_of).unwrap_or_default();
    let (kind, command, paths) = match tool_name {
        // Monitor もシェルのコマンドを動かす（`ws` の形は command が無いので読まない）
        "Bash" | "Monitor" => ("execute", Some(text("command")?.to_string()), vec![]),
        "Edit" | "Write" | "MultiEdit" => ("edit", None, nonempty(path("file_path"))?),
        "NotebookEdit" => ("edit", None, nonempty(path("notebook_path"))?),
        "Read" => ("read", None, nonempty(path("file_path"))?),
        "Glob" | "Grep" => ("search", None, path("path")),
        "WebFetch" | "WebSearch" => ("fetch", None, vec![]),
        _ => return None,
    };
    Some(PermissionRequest { agent: agent.into(), kind: kind.into(), command, paths })
}

fn nonempty(paths: Vec<String>) -> Option<Vec<String>> {
    (!paths.is_empty()).then_some(paths)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use std::path::Path;

    use super::*;
    use crate::extract::relative_paths;

    /// 作業フォルダ `cwd` からの相対にするだけ（リンクはたどらない）
    fn rel(cwd: &Path) -> impl Fn(&str) -> Vec<String> + '_ {
        move |p| relative_paths(&[p.to_string()], cwd)
    }

    #[test]
    fn known_tools_become_requests_with_relative_paths() {
        let cwd = Path::new("/w/task");
        let r =
            claude_request("claude", "Edit", &json!({ "file_path": "/w/task/src/a.ts", "old_string": "x" }), rel(cwd))
                .unwrap();
        assert_eq!((r.kind.as_str(), r.paths), ("edit", vec!["src/a.ts".to_string()]));
        let r =
            claude_request("claude", "Bash", &json!({ "command": "npm test", "description": "t" }), rel(cwd)).unwrap();
        assert_eq!((r.kind.as_str(), r.command.as_deref(), r.agent.as_str()), ("execute", Some("npm test"), "claude"));
        let r = claude_request("claude", "Write", &json!({ "file_path": "/etc/hosts" }), rel(cwd)).unwrap();
        assert_eq!(r.paths, ["/etc/hosts"], "作業フォルダの外は絶対パスのまま（相対の glob の allow に一致しない）");
        assert_eq!(claude_request("claude", "Grep", &json!({ "pattern": "x" }), rel(cwd)).unwrap().kind, "search");
        let r =
            claude_request("claude", "Monitor", &json!({ "command": "tail -f a.log", "timeout_ms": 1000 }), rel(cwd))
                .unwrap();
        assert_eq!((r.kind.as_str(), r.command.as_deref()), ("execute", Some("tail -f a.log")));
    }

    #[test]
    fn unknown_tools_and_unreadable_inputs_are_left_to_the_agent() {
        let cwd = Path::new("/w");
        assert_eq!(claude_request("claude", "mcp__web__open", &json!({}), rel(cwd)), None);
        assert_eq!(claude_request("claude", "Bash", &json!({ "command": " " }), rel(cwd)), None);
        assert_eq!(claude_request("claude", "Edit", &json!({}), rel(cwd)), None);
    }
}
