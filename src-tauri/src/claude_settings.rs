//! Claude Code の TUI に `--settings` で渡す設定（フックだけ）を、`~/.asterism/agent-hooks/claude.json` に書く（起動時に毎回）。
//! 利用者の Claude Code の設定ファイルは書き換えない。フックは同梱の CLI（この実行ファイルの隣の `asterism`）を絶対パスで呼ぶ。

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// 起動の引数で使う場所（`<home>/agent-hooks/claude.json`）。
pub fn path(home: &Path) -> PathBuf {
    home.join("agent-hooks").join("claude.json")
}

pub fn write(home: &Path) -> std::io::Result<PathBuf> {
    let cli = std::env::current_exe()?.with_file_name("asterism");
    let file = path(home);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&file, serde_json::to_string_pretty(&settings(&cli)).unwrap_or_default())?;
    Ok(file)
}

fn settings(cli: &Path) -> Value {
    let quoted = format!("'{}'", cli.display().to_string().replace('\'', "'\\''"));
    // 時間切れのときは、Claude Code はいつもの確認に戻る（止まらない）
    let hook = |event: &str| json!([{ "matcher": "*", "hooks": [{ "type": "command", "command": format!("{quoted} hook claude {event}"), "timeout": 15 }] }]);
    json!({ "hooks": {
        "PermissionRequest": hook("PermissionRequest"),
        // 確認が出ない操作（全許可・acceptEdits・利用者の allow）にも Asterism の deny を効かせる（deny のときだけ答える）
        "PreToolUse": hook("PreToolUse"),
        "UserPromptSubmit": hook("UserPromptSubmit"),
        "Stop": hook("Stop"),
        "SessionEnd": hook("SessionEnd"),
        // 入力待ちが続いた（idle_prompt）。TUI の確認で断った後の承認待ちを解くため（断ってもほかのフックは来ない）
        "Notification": hook("Notification"),
        // セッション ID を最初の発言の前に知るため（再開・分岐した直後も、新しい ID がここで届く）
        "SessionStart": hook("SessionStart"),
        // サブエージェントの一覧（右パネル）。PostToolUse はサブエージェントを起動するツールだけ（呼び出しと ID を結ぶため）
        "SubagentStart": hook("SubagentStart"),
        "SubagentStop": hook("SubagentStop"),
        "PostToolUse": [{ "matcher": "Agent|Task", "hooks": hook("PostToolUse")[0]["hooks"] }],
    } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hooks_call_the_bundled_cli_quoted() {
        let s = settings(Path::new("/Apps/It's Asterism.app/Contents/MacOS/asterism"));
        let cmd = s["hooks"]["Stop"][0]["hooks"][0]["command"].as_str().unwrap();
        assert_eq!(cmd, "'/Apps/It'\\''s Asterism.app/Contents/MacOS/asterism' hook claude Stop");
        assert!(s["hooks"]["PermissionRequest"].is_array());
        assert!(s["hooks"]["Notification"].is_array());
        assert_eq!(s["hooks"]["PostToolUse"][0]["matcher"], "Agent|Task");
        assert!(
            s["hooks"]["PostToolUse"][0]["hooks"][0]["command"].as_str().unwrap().ends_with("hook claude PostToolUse")
        );
    }
}
