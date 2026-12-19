use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// キーの割り当てです。`command = "-"` にすると、そのキーの割り当てを解除します。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Keybinding {
    /// 例: `"cmd+shift+t"`。空白で区切ると 2 段階のキー（例: `"cmd+k cmd+s"`）になります。
    #[schemars(title = "キー")]
    pub key: String,
    /// 実行するコマンド ID です。例: `"panel.openTerminal"`
    #[schemars(title = "コマンド")]
    pub command: String,
    /// コマンドに渡す引数です。例: `{ index = 1 }`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "引数")]
    pub args: Option<Value>,
    /// 有効になる条件です。VS Code と同じ when 式で書きます。例: `"approvalPending && !terminalFocus"`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "条件")]
    pub when: Option<String>,
}

/// キー割り当て
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Keybindings {
    /// 全階層の分を連結します。key と when が同じものは、後のものが優先されます。
    #[schemars(title = "キー割り当て")]
    pub bindings: Vec<Keybinding>,
}

/// 承認の ⌘⏎・⌘⌫ の条件。フォーカスが承認待ちのカードの見えている Chat パネルの中にあり、ダイアログが無く、入力欄に無いか、カードと同じ Chat パネルの
/// 空の入力欄にあるときだけ（画面のコマンドの when と同じ。キーの意味は ui/src/domain/approval.ts）
const APPROVAL_WHEN: &str =
    "approvalPending && approvalChatFocus && !dialogOpen && (!inputFocus || approvalComposerFocus)";

fn bind(key: &str, command: &str, when: Option<&str>) -> Keybinding {
    Keybinding { key: key.into(), command: command.into(), args: None, when: when.map(Into::into) }
}

impl Default for Keybindings {
    fn default() -> Self {
        let mut bindings = vec![
            bind("cmd+,", "settings.open", None),
            bind("cmd+shift+p", "palette.commands", None),
            bind("cmd+p", "palette.tasks", Some("!taskWindow")),
            bind("cmd+t", "panel.openChat", None),
            bind("cmd+shift+t", "panel.openTerminal", None),
            bind("cmd+shift+d", "panel.openDiff", None),
            bind("cmd+enter", "approval.allow", Some(APPROVAL_WHEN)),
            bind("cmd+backspace", "approval.deny", Some(APPROVAL_WHEN)),
            bind("cmd+shift+l", "layout.reset", None),
            bind("cmd+k cmd+s", "settings.open", None).with_args(json!({ "category": "keybindings" })),
        ];
        bindings
            .extend((1..=9).map(|n| {
                bind(&format!("cmd+{n}"), "task.focus", Some("!taskWindow")).with_args(json!({ "index": n }))
            }));
        Self { bindings }
    }
}

impl Keybinding {
    fn with_args(mut self, args: Value) -> Self {
        self.args = Some(args);
        self
    }
}
