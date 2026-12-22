//! アプリを閉じたとき・休止したときに残す、ターミナルの出力の末尾とエージェントのセッション（DESIGN §9-8 の決定:
//! 次に開いたときは出力を戻し、エージェントは動かさずに「再開」を出す）。保存の仕方は port（`SavedStore`）越し。

use serde::{Deserialize, Serialize};

/// ターミナルで動いていたエージェントの TUI と、そのセッション（分かれば）。再開に使う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSession {
    /// コマンド名（`claude`・`codex`）
    pub agent: String,
    /// エージェントのセッション ID（Claude Code・Codex はフックの `session_id`。分からなければ無し）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// 残したもの。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Saved {
    /// 出力の末尾（端末の制御文字を含むまま）
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentSession>,
    /// しばらく使っていないので止めた（アプリを閉じたのではない）
    #[serde(default)]
    pub hibernated: bool,
}

/// 残す先（adapter が実装する）。キーはタスクとパネル。
pub trait SavedStore: Send + Sync {
    /// 書けなければ Err（休止は、書けたものだけを止める）
    fn save(&self, task: &str, panel: &str, saved: &Saved) -> Result<(), String>;
    fn get(&self, task: &str, panel: &str) -> Option<Saved>;
    fn remove(&self, task: &str, panel: &str);
    /// そのタスクの全部（タスクを片付けたとき）
    fn remove_task(&self, task: &str);
}

/// 前面で動いていればエージェントの TUI とみなすコマンド名（再開の仕方を知っているもの）。
pub const RESUMABLE_AGENTS: [&str; 2] = ["claude", "codex"];

/// 「再開」を出すもの（新しく起動したターミナルに、前に動いていたエージェントがあれば）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resumable {
    pub agent: AgentSession,
    pub hibernated: bool,
}

/// 残した出力を、新しく起動したターミナルの出力の先頭に写す形にする: 代替画面（TUI が使う）への切り替えを外し
/// （外さないと、戻ったときにエージェントの最後の画面が消える）、色とカーソルを戻して区切りの行を足す。
pub fn restored_prelude(text: &str) -> String {
    let mut out = text.to_string();
    for seq in ["\x1b[?1049h", "\x1b[?1049l", "\x1b[?1047h", "\x1b[?1047l", "\x1b[?47h", "\x1b[?47l"] {
        out = out.replace(seq, "");
    }
    // TUI が入れたままのもの（マウスの報告・フォーカスの報告・カーソルキーのアプリモード）も切る。切らないと、
    // 新しいシェルでマウスを動かしただけで報告の文字がプロンプトに打たれる
    out + "\x1b[?1000l\x1b[?1002l\x1b[?1003l\x1b[?1006l\x1b[?1004l\x1b[?1l\x1b>"
        + "\x1b[0m\x1b[?25h\r\n\x1b[2m──── 前回の出力（ここまで）────\x1b[0m\r\n"
}

#[cfg(test)]
mod tests {
    use super::restored_prelude;

    #[test]
    fn prelude_drops_alternate_screen_and_adds_a_divider() {
        let p = restored_prelude("a\x1b[?1049hTUI\x1b[2J\x1b[?1049lb");
        assert!(p.starts_with("aTUI\x1b[2Jb"));
        assert!(p.contains("\x1b[?1003l"), "マウスの報告を切る");
        assert!(p.ends_with("前回の出力（ここまで）────\x1b[0m\r\n"));
    }
}
