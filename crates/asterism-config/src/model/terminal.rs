use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    #[default]
    Block,
    Bar,
    Underline,
}

/// 新しいターミナルで起動するもの（タブ列の ⌄ →「新しいターミナル」で選ぶ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerminalProfile {
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

/// ユーザーコマンド（VS Code の tasks に当たる）。コマンド `user.<名前>` になり、パレット・キー割り当て・メニューから呼べる。
/// 実行すると、開いているタスクのワークツリーで新しいターミナルのタブを開き、`command` を流す
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UserCommand {
    /// ターミナルで流すコマンド行。例: `"pnpm test"`
    pub command: String,
    /// パレットに出す名前。省略するとキーの名前
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 使うプロファイル（profiles のキー）。省略すると default_profile
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    /// 実行できる条件（when 式。キー割り当てとパレットで見る）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// タブ列の ⌄ の一番上の列とタブに出すロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）。省略するとターミナルのアイコン
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 足す環境変数。例: `{ CLAUDE_CONFIG_DIR = "~/.claude-work" }`（`ASTERISM_` で始まるものは Asterism が決めるので上書きできない）
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub env: BTreeMap<String, String>,
}

impl UserCommand {
    /// 初めから入れておく、エージェントの CLI を起動するコマンド
    fn agent(command: &str, title: &str, icon: &str) -> Self {
        Self {
            command: command.into(),
            title: Some(title.into()),
            profile: None,
            when: None,
            icon: Some(icon.into()),
            env: BTreeMap::new(),
        }
    }
}

/// ターミナル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Terminal {
    /// 起動するものの一覧。キーが表示名
    pub profiles: BTreeMap<String, TerminalProfile>,
    /// + で開くターミナル（profiles のキー）
    pub default_profile: String,
    /// 省略すると appearance.font_mono
    #[serde(skip_serializing_if = "Option::is_none")]
    pub font_family: Option<String>,
    pub font_size: u8,
    pub cursor_style: CursorStyle,
    pub cursor_blink: bool,
    /// 保持する行数
    pub scrollback: u32,
    pub copy_on_select: bool,
    /// 新しく開くタブの名前。`{command}` は起動するコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名
    pub tab_title: String,
    /// ユーザーコマンド。キーが名前（コマンド ID は `user.<名前>`）。例: `[terminal.commands.test] command = "pnpm test"`
    pub commands: BTreeMap<String, UserCommand>,
}

fn shell(command: &str, args: &[&str]) -> TerminalProfile {
    TerminalProfile { command: command.into(), args: args.iter().map(|a| a.to_string()).collect() }
}

impl Default for Terminal {
    fn default() -> Self {
        Self {
            profiles: BTreeMap::from([
                ("zsh".into(), shell("/bin/zsh", &["-l"])),
                ("bash".into(), shell("/bin/bash", &["-l"])),
                ("tmux".into(), shell("tmux", &["new-session", "-A", "-s", "asterism"])),
            ]),
            default_profile: "zsh".into(),
            font_family: None,
            font_size: 12,
            cursor_style: CursorStyle::Block,
            cursor_blink: true,
            scrollback: 5000,
            copy_on_select: false,
            tab_title: "{command}".into(),
            // エージェントの CLI。この PC に入っていないものは ⌄ の列に出さない
            commands: BTreeMap::from([
                ("claude".into(), UserCommand::agent("claude", "Claude Code", "anthropic")),
                ("codex".into(), UserCommand::agent("codex", "Codex", "openai")),
                ("gemini".into(), UserCommand::agent("gemini", "Gemini CLI", "google")),
            ]),
        }
    }
}
