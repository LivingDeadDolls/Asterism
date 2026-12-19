use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use serde_json::{Value, json};

/// メニューの 1 行。`command = "-"` は区切り線
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MenuEntry {
    /// 実行するコマンド ID（例: `"terminal.new"`）。`"-"` は区切り線
    #[schemars(title = "コマンド")]
    pub command: String,
    /// コマンドに渡す引数。例: `{ direction = "right" }`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "引数")]
    pub args: Option<Value>,
    /// 出す名前。省略するとコマンドの名前
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "名前")]
    pub label: Option<String>,
    /// アイコンの名前（例: `"terminal"`）。知らない名前なら出さない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "アイコン")]
    pub icon: Option<String>,
    /// 出す条件（when 式）。成り立たないときは行を出さない
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "条件")]
    pub when: Option<String>,
    /// この引数の選べる値ごとの行を作る（例: `"profile"`）。メニューでは名前を見出しにしてその下に並べ、
    /// ツールバーでは押すとその行のメニューを開く
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "値ごとに並べる引数")]
    pub expand: Option<String>,
}

/// メニューの中身。項目はコマンド ID で書く
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Menus {
    /// タブ列の ⌄（新規作成）。引数 `group` はそのタブ列で埋まる
    #[schemars(title = "タブの新規作成")]
    pub tab_new: Vec<MenuEntry>,
    /// 起動項目: タブ列の ⌄ の一番上に、この順でアイコンを横 1 列に並べる（「起動項目のカスタマイズ」で変える）。
    /// それぞれコマンド `launch.<id>` になり、パレットとキー割り当てから呼べる。初めは空
    #[schemars(title = "起動項目")]
    pub launchers: Vec<Launcher>,
    /// タブの右クリック。引数 `group` はそのタブのタブ列、`panel` はそのタブで埋まる
    #[schemars(title = "タブの右クリック")]
    pub tab_context: Vec<MenuEntry>,
    /// タスクのカードの右クリック。引数 `task` と when 式の文脈は、そのカードのタスクになる
    #[schemars(title = "タスクの右クリック")]
    pub task_context: Vec<MenuEntry>,
    /// プロジェクトの見出しの ⋯。引数 `project` はそのプロジェクトになり、when 式の文脈に
    /// `projectTasksOpen`（タスク一覧を開いている）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入る。
    /// 先頭には、ここに書かなくても「対応済み (件数)」（対応済みのタスクを新しい順に横に開く）が付く
    #[schemars(title = "プロジェクトの ⋯")]
    pub project_context: Vec<MenuEntry>,
    /// エクスプローラーの行の右クリック。引数 `path` はその行（作業ツリーからの相対パス）になり、when 式の文脈に
    /// `explorerFolder`（フォルダの行）・`explorerWritable`（本物の作業ツリー。見本のタスクとブラウザ版では false）が入る
    #[schemars(title = "エクスプローラーの右クリック")]
    pub explorer_context: Vec<MenuEntry>,
    /// 窓の右上の開閉アイコンの左に並べるボタン（アイコンがあればアイコン、なければ名前を出す）。`expand` の行は押すとメニューを開く
    #[schemars(title = "ツールバー")]
    pub toolbar: Vec<MenuEntry>,
}

/// 起動項目の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LauncherKind {
    /// 新しいターミナルのタブで `command` を実行する（タブにはこの項目のロゴと名前を出す）
    Command,
    /// 新しいターミナル（terminal.default_profile）
    Terminal,
    /// Diff タブ
    Diff,
}

/// 起動項目（⌄ の一番上の列の 1 つ）
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Launcher {
    /// コマンド ID `launch.<id>` の後半（キー割り当てに使う）。英数字・`-`・`_`
    #[schemars(regex(pattern = r"^[A-Za-z0-9_-]+$"))]
    #[schemars(title = "ID")]
    pub id: String,
    #[schemars(title = "種類")]
    pub kind: LauncherKind,
    /// 表示名（ツールチップとタブの名前）
    #[schemars(title = "表示名")]
    pub label: String,
    /// kind = command: 実行するコマンドと引数。例: `"claude"`
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(title = "コマンド")]
    pub command: String,
    /// kind = command: ロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）。省略するとターミナルのアイコン
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "ロゴ")]
    pub icon: Option<String>,
    /// kind = command: 足す環境変数。`ASTERISM_` で始まるものは Asterism が決めるので足せない
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(title = "環境変数")]
    pub env: BTreeMap<String, String>,
    /// 列に出さない（キー割り当てとパレットからは呼べる）
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(title = "隠す")]
    pub hidden: bool,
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
                entry("terminal.new", "新しいターミナル", "terminal").expand("profile"),
                separator(),
                entry("panel.openDiff", "Diff", "diff"),
                separator(),
                entry("launchers.customize", "起動項目のカスタマイズ...", "edit"),
                entry("settings.open", "ターミナルの設定...", "gear").args(json!({ "category": "terminal" })),
            ],
            launchers: vec![],
            tab_context: vec![
                entry("terminal.new", "右に分割", "split-right").args(json!({ "direction": "right" })),
                entry("terminal.new", "下に分割", "split-down").args(json!({ "direction": "below" })),
                separator(),
                plain("tab.close", "閉じる"),
                plain("tab.closeOthers", "ほかのタブをすべて閉じる"),
            ],
            task_context: vec![
                entry("task.openInNewWindow", "新しいウィンドウで開く", "new-window"),
                entry("task.createWorktree", "ブランチとワークツリーを作る...", "tree").when("taskDeferred"),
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
                entry("project.openSettings", "プロジェクトの設定...", "gear").when("projectHasRoot"),
                plain("project.openConfig", "プロジェクトの設定ファイルを開く").when("projectHasRoot"),
                // git なしのプロジェクトでも、この PC に git があれば後から git init できる
                entry("project.gitInit", "git で管理を始める（git init）", "git").when("!projectIsGit && gitAvailable"),
                separator(),
                entry("project.confirmRemove", "削除...", "trash"),
            ],
            explorer_context: vec![
                entry("file.open", "Diff で開く", "diff").when("!explorerFolder"),
                plain("explorer.openInEditor", "外部のエディタで開く"),
                plain("explorer.reveal", "Finder で表示"),
                separator(),
                plain("explorer.newFile", "新しいファイル..."),
                entry("explorer.newFolder", "新しいフォルダ...", "folder-plus"),
                entry("explorer.rename", "名前の変更...", "edit"),
                entry("explorer.confirmTrash", "削除...", "trash"),
                separator(),
                plain("explorer.copyPath", "パスをコピー"),
                plain("explorer.copyRelativePath", "相対パスをコピー"),
            ],
            toolbar: vec![],
        }
    }
}
