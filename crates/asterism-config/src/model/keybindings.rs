use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// キーの割り当て。`command = "-"` でその key の割り当てを外す
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Keybinding {
    /// 例: `"cmd+shift+t"`
    pub key: String,
    /// 実行するコマンド ID。例: `"panel.openTerminal"`
    pub command: String,
    /// 有効になる条件。例: `"approvalPending && !terminalFocus"`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
}

/// キーバインド
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Keybindings {
    /// 全階層の分を連結し、同じ key と when なら後のものが勝つ
    pub bindings: Vec<Keybinding>,
}

fn bind(key: &str, command: &str, when: Option<&str>) -> Keybinding {
    Keybinding { key: key.into(), command: command.into(), when: when.map(Into::into) }
}

impl Default for Keybindings {
    fn default() -> Self {
        let mut bindings = vec![
            bind("cmd+b", "panel.openBoard", None),
            bind("cmd+,", "panel.openSettings", None),
            bind("cmd+t", "panel.openChat", None),
            bind("cmd+shift+t", "panel.openTerminal", None),
            bind("cmd+shift+d", "panel.openDiff", None),
            bind("cmd+enter", "approval.allow", Some("approvalPending")),
            bind("cmd+backspace", "approval.deny", Some("approvalPending")),
            bind("cmd+shift+l", "layout.reset", None),
        ];
        bindings.extend((1..=9).map(|n| bind(&format!("cmd+{n}"), &format!("task.focus.{n}"), None)));
        Self { bindings }
    }
}
