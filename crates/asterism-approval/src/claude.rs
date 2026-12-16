//! Claude Code のフック（`PermissionRequest`）で届くツールの呼び出しを、判定の要求にする（P9: TUI のエージェント）。
//! 知っているツールだけを読む。知らないツール（MCP のツールなど）・読めない形は None（呼ぶ側は何も答えず、Claude Code 自身が人に聞く）。

use std::path::Path;

use serde_json::Value;

use crate::{extract::relative_paths, request::PermissionRequest};

/// `tool_name` と `tool_input`（Claude Code のフックの stdin の値）から、判定の要求を作る。パスは `real`（呼ぶ側が渡す、リンクをたどった実体）にしてから
/// `cwd`（同じく実体）からの相対にする。
pub fn claude_request(
    agent: &str,
    tool_name: &str,
    tool_input: &Value,
    cwd: &Path,
    real: impl Fn(&str) -> String,
) -> Option<PermissionRequest> {
    let text = |key: &str| tool_input.get(key).and_then(Value::as_str).filter(|s| !s.trim().is_empty());
    let path = |key: &str| text(key).map(|p| relative_paths(&[real(p)], cwd)).unwrap_or_default();
    let (kind, command, paths) = match tool_name {
        "Bash" => ("execute", Some(text("command")?.to_string()), vec![]),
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

    use super::*;

    fn same(p: &str) -> String {
        p.to_string()
    }

    #[test]
    fn known_tools_become_requests_with_relative_paths() {
        let cwd = Path::new("/w/task");
        let r =
            claude_request("claude", "Edit", &json!({ "file_path": "/w/task/src/a.ts", "old_string": "x" }), cwd, same)
                .unwrap();
        assert_eq!((r.kind.as_str(), r.paths), ("edit", vec!["src/a.ts".to_string()]));
        let r =
            claude_request("claude", "Bash", &json!({ "command": "npm test", "description": "t" }), cwd, same).unwrap();
        assert_eq!((r.kind.as_str(), r.command.as_deref(), r.agent.as_str()), ("execute", Some("npm test"), "claude"));
        let r = claude_request("claude", "Write", &json!({ "file_path": "/etc/hosts" }), cwd, same).unwrap();
        assert_eq!(r.paths, ["/etc/hosts"], "作業フォルダの外は絶対パスのまま（相対の glob の allow に一致しない）");
        assert_eq!(claude_request("claude", "Grep", &json!({ "pattern": "x" }), cwd, same).unwrap().kind, "search");
    }

    #[test]
    fn unknown_tools_and_unreadable_inputs_are_left_to_the_agent() {
        let cwd = Path::new("/w");
        assert_eq!(claude_request("claude", "mcp__web__open", &json!({}), cwd, same), None);
        assert_eq!(claude_request("claude", "Bash", &json!({ "command": " " }), cwd, same), None);
        assert_eq!(claude_request("claude", "Edit", &json!({}), cwd, same), None);
    }
}
