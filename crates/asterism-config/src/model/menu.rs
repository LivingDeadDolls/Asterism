use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// メニューの 1 行。`command = "-"` は区切り線
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MenuEntry {
    /// 実行するコマンド ID（例: `"terminal.new"`）。`"-"` は区切り線
    pub command: String,
    /// コマンドに渡す引数。例: `{ direction = "right" }`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Value>,
    /// 出す名前。省略するとコマンドの名前
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// アイコンの名前（例: `"terminal"`）。知らない名前なら出さない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 出す条件（when 式）。成り立たないときは行を出さない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// この引数の選べる値ごとの行を、横に開くメニューにする（例: `"profile"`）
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expand: Option<String>,
}

/// メニューの中身。項目はコマンド ID で書く
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Menus {
    /// タブ列の ⌄（新規作成）。引数 `group` はそのタブ列で埋まる
    pub tab_new: Vec<MenuEntry>,
    /// タスクのカードの右クリック。引数 `task` と when 式の文脈は、そのカードのタスクになる
    pub task_context: Vec<MenuEntry>,
}

fn entry(command: &str, label: &str, icon: &str) -> MenuEntry {
    MenuEntry {
        command: command.into(),
        args: None,
        label: Some(label.into()),
        icon: Some(icon.into()),
        when: None,
        expand: None,
    }
}

fn separator() -> MenuEntry {
    MenuEntry { command: "-".into(), args: None, label: None, icon: None, when: None, expand: None }
}

impl MenuEntry {
    fn args(mut self, args: Value) -> Self {
        self.args = Some(args);
        self
    }
    fn when(mut self, when: &str) -> Self {
        self.when = Some(when.into());
        self
    }
    fn expand(mut self, arg: &str) -> Self {
        self.expand = Some(arg.into());
        self
    }
}

impl Default for Menus {
    fn default() -> Self {
        Self {
            tab_new: vec![
                entry("terminal.new", "新しいターミナル", "terminal").expand("profile"),
                entry("terminal.new", "ターミナルを右に分割", "split-right").args(json!({ "direction": "right" })),
                entry("terminal.new", "ターミナルを下に分割", "split-down").args(json!({ "direction": "below" })),
                separator(),
                entry("panel.openDiff", "Diff", "diff"),
                separator(),
                entry("settings.open", "ターミナルの設定...", "gear").args(json!({ "category": "terminal" })),
            ],
            task_context: vec![
                entry("task.openInNewWindow", "新しいウィンドウで開く", "new-window"),
                separator(),
                entry("task.confirmDone", "対応済みにする", "check").when("!taskDone"),
                entry("task.reopen", "元に戻す", "undo").when("taskDone"),
            ],
        }
    }
}
