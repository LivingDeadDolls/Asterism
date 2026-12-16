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
    /// タブ列の ⌄ の一番上に、アイコンで横 1 列に並べる起動の項目（「カスタマイズ」で変える）
    pub tab_new_row: LaunchRow,
    /// タブの右クリック。引数 `group` はそのタブのタブ列、`panel` はそのタブで埋まる
    pub tab_context: Vec<MenuEntry>,
    /// タスクのカードの右クリック。引数 `task` と when 式の文脈は、そのカードのタスクになる
    pub task_context: Vec<MenuEntry>,
    /// プロジェクトの見出しの ⋯。引数 `project` はそのプロジェクトになり、when 式の文脈に
    /// `projectTasksOpen`（タスク一覧を開いている）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入る
    pub project_context: Vec<MenuEntry>,
    /// 窓の右上の開閉アイコンの左に並べるボタン（アイコンがあればアイコン、なければ名前を出す）。`expand` の行は押すとメニューを開く
    pub toolbar: Vec<MenuEntry>,
}

/// 起動の項目の列の並びと非表示。項目はコマンド ID で書く（`terminal.new`・`panel.openDiff`・ユーザーコマンドの `user.<名前>`）。
/// `order` に無い項目は、その後ろに既定の並び（Terminal・Diff・ユーザーコマンドの名前順）で続く
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct LaunchRow {
    pub order: Vec<String>,
    pub hidden: Vec<String>,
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

fn plain(command: &str, label: &str) -> MenuEntry {
    MenuEntry { icon: None, ..entry(command, label, "") }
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
                // Diff と エージェントの CLI は、一番上の列（tab_new_row）に並ぶ
                entry("terminal.new", "新しいターミナル", "terminal").expand("profile"),
                separator(),
                entry("terminal.customizeLaunchRow", "上の列をカスタマイズ...", "edit"),
                entry("settings.open", "ターミナルの設定...", "gear").args(json!({ "category": "terminal" })),
            ],
            tab_new_row: LaunchRow::default(),
            tab_context: vec![
                entry("terminal.new", "右に分割", "split-right").args(json!({ "direction": "right" })),
                entry("terminal.new", "下に分割", "split-down").args(json!({ "direction": "below" })),
                separator(),
                plain("tab.close", "閉じる"),
                plain("tab.closeOthers", "ほかのタブをすべて閉じる"),
            ],
            task_context: vec![
                entry("task.openInNewWindow", "新しいウィンドウで開く", "new-window"),
                separator(),
                entry("task.confirmDone", "対応済みにする", "check").when("!taskDone"),
                entry("task.reopen", "元に戻す", "undo").when("taskDone"),
            ],
            project_context: vec![
                plain("project.toggleTasks", "タスク一覧を閉じる")
                    .args(json!({ "open": false }))
                    .when("projectTasksOpen"),
                plain("project.toggleTasks", "タスク一覧を開く")
                    .args(json!({ "open": true }))
                    .when("!projectTasksOpen"),
                plain("project.openConfig", "プロジェクトの設定ファイルを開く").when("projectHasRoot"),
                // git なしのプロジェクトでも、この PC に git があれば後から git init できる
                entry("project.gitInit", "git で管理を始める（git init）", "git").when("!projectIsGit && gitAvailable"),
                separator(),
                entry("project.confirmRemove", "削除...", "trash"),
            ],
            toolbar: vec![],
        }
    }
}
