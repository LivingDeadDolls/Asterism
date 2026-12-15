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
        }
    }
}
