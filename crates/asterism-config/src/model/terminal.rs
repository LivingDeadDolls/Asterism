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

/// 新しいターミナルで起動するシェルやコマンドです（タブ列の ⌄ で選択します）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TerminalProfile {
    #[schemars(title = "コマンド")]
    pub command: String,
    #[serde(default)]
    #[schemars(title = "引数")]
    pub args: Vec<String>,
}

/// ユーザーコマンドです（VS Code のタスクに相当します）。コマンド `user.<名前>` として、パレット・キー割り当て・メニューから実行できます。
/// 実行すると、開いているタスクのワークツリーで新しいターミナルのタブを開き、`command` を実行します。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct UserCommand {
    /// ターミナルで実行するコマンドです。例: `"pnpm test"`
    #[schemars(title = "コマンド")]
    pub command: String,
    /// パレットに表示する名前です。省略するとキーの名前を使います。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "名前")]
    pub title: Option<String>,
    /// 使用するプロファイル（profiles のキー）です。省略すると default_profile を使います。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "プロファイル")]
    pub profile: Option<String>,
    /// 実行できる条件を when 式で指定します。キー割り当てとパレットで使います。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "条件")]
    pub when: Option<String>,
}

/// ターミナル
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Terminal {
    /// ターミナルで起動するシェルやコマンドの一覧です。キーが表示名になります。
    #[schemars(title = "プロファイル")]
    pub profiles: BTreeMap<String, TerminalProfile>,
    /// + で開くターミナルのプロファイル（profiles のキー）です。
    #[schemars(title = "既定のプロファイル")]
    pub default_profile: String,
    /// 省略すると appearance.font_mono を使います。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "フォント")]
    pub font_family: Option<String>,
    #[schemars(title = "文字サイズ")]
    pub font_size: u8,
    #[schemars(title = "カーソルの形")]
    pub cursor_style: CursorStyle,
    #[schemars(title = "カーソルを点滅")]
    pub cursor_blink: bool,
    /// 保持する行数です。
    #[schemars(title = "スクロールバック")]
    pub scrollback: u32,
    #[schemars(title = "選択時にコピー")]
    pub copy_on_select: bool,
    /// エージェントの TUI（claude・codex）が入力待ちのまま、この時間（分）使われなければ休止します。出力とセッションは残り、タブから再開できます。0 にすると休止しません。
    #[schemars(title = "休止までの時間")]
    pub hibernate_after_minutes: u32,
    /// 新しく開くタブの名前です。`{command}` は起動するコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名に置き換わります。
    #[schemars(title = "タブの名前")]
    pub tab_title: String,
    /// キーが名前になります（コマンド ID は `user.<名前>`）。例: `[terminal.commands.test] command = "pnpm test"`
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
