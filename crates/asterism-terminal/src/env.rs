//! ターミナルに渡さない環境変数: Asterism を起動した元のアプリ（T3 Code・Claude Code・Orca など）が自分の子のために入れたもの。
//! 残すと、ターミナルの中で動くエージェントが「そのアプリの中で動いている」と思い込む（例: Claude Code が子のセッションとして動く）。
//! ターミナルはログインシェルで開くので、利用者が自分のシェルの設定で書いたもの（`CLAUDE_CODE_USE_BEDROCK` など）は、そこで入り直す。

const PREFIXES: [&str; 5] = ["T3CODE_", "CLAUDE_CODE_", "CLAUDE_AGENT_SDK_", "ORCA_", "ASTERISM_"];
const NAMES: [&str; 6] =
    ["CLAUDECODE", "CLAUDE_PID", "CLAUDE_EFFORT", "AI_AGENT", "MCP_CONNECTION_NONBLOCKING", "__CFBundleIdentifier"];

/// 起動元から受け継いでも、ターミナルには渡さないものか（`ASTERISM_*` は Asterism がターミナルごとに入れ直す）。
pub fn is_foreign(key: &str) -> bool {
    PREFIXES.iter().any(|p| key.starts_with(p)) || NAMES.contains(&key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn other_apps_variables_are_dropped_and_ordinary_ones_kept() {
        for k in [
            "T3CODE_THREAD_ID",
            "CLAUDE_CODE_ENTRYPOINT",
            "CLAUDE_CODE_SESSION_ID",
            "CLAUDECODE",
            "ORCA_TERMINAL",
            "ASTERISM_TASK",
        ] {
            assert!(is_foreign(k), "{k}");
        }
        for k in ["PATH", "HOME", "LANG", "CODEX_HOME", "ANTHROPIC_API_KEY", "CLAUDE_CONFIG_DIR"] {
            assert!(!is_foreign(k), "{k}");
        }
    }
}
