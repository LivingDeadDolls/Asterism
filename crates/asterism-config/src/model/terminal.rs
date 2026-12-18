use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CursorStyle {
    /// ブロック
    #[default]
    Block,
    /// 縦線
    Bar,
    /// 下線
    Underline,
}

/// 新しいターミナルで起動するもの（タブ列の ⌄ →「新しいターミナル」で選ぶ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerminalProfile {
    #[schemars(title = "コマンド")]
    pub command: String,
    #[serde(default)]
    #[schemars(title = "引数")]
    pub args: Vec<String>,
}

/// ユーザーコマンド（VS Code の tasks に当たる）。コマンド `user.<名前>` になり、パレット・キー割り当て・メニューから呼べる。
/// 実行すると、開いているタスクのワークツリーで新しいターミナルのタブを開き、`command` を流す
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UserCommand {
    /// ターミナルで流すコマンド行。例: `"pnpm test"`
    #[schemars(title = "コマンド")]
    pub command: String,
    /// パレットに出す名前。省略するとキーの名前
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "名前")]
    pub title: Option<String>,
    /// 使うプロファイル（profiles のキー）。省略すると default_profile
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "プロファイル")]
    pub profile: Option<String>,
    /// 実行できる条件（when 式。キー割り当てとパレットで見る）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "条件")]
    pub when: Option<String>,
}

/// ターミナル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Terminal {
    /// 起動するものの一覧。キーが表示名
    #[schemars(title = "プロファイル")]
    pub profiles: BTreeMap<String, TerminalProfile>,
    /// + で開くターミナル（profiles のキー）
    #[schemars(title = "既定のプロファイル")]
    pub default_profile: String,
    /// 省略すると appearance.font_mono
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "フォント")]
    pub font_family: Option<String>,
    #[schemars(title = "文字サイズ")]
    pub font_size: u8,
    #[schemars(title = "カーソルの形")]
    pub cursor_style: CursorStyle,
    #[schemars(title = "カーソルを点滅させる")]
    pub cursor_blink: bool,
    /// 保持する行数
    #[schemars(title = "スクロールバック")]
    pub scrollback: u32,
    #[schemars(title = "選択したらコピーする")]
    pub copy_on_select: bool,
    /// エージェントの TUI（claude・codex）が入力待ちのまま、この分数だけ使われなければ止める（休止）。出力とセッションは残し、タブの「再開」で続きから始める。0 で止めない
    #[schemars(title = "休止までの時間（分）")]
    pub hibernate_after_minutes: u32,
    /// 新しく開くタブの名前。`{command}` は起動するコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名
    #[schemars(title = "タブの名前")]
    pub tab_title: String,
    /// ユーザーコマンド。キーが名前（コマンド ID は `user.<名前>`）。例: `[terminal.commands.test] command = "pnpm test"`
    #[schemars(title = "ユーザーコマンド", extend("x-project" = true))]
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
            hibernate_after_minutes: 60,
            tab_title: "{command}".into(),
            commands: BTreeMap::new(),
        }
    }
}
