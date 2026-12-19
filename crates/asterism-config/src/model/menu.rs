use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use serde_json::{Value, json};

/// メニューの 1 行です。`command = "-"` は区切り線になります。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MenuEntry {
    /// 実行するコマンドの ID です。`-` にすると区切り線になります。
    /// 例: `terminal.new`
    #[schemars(title = "コマンド")]
    pub command: String,
    /// コマンドに渡す引数です。
    /// 例: `{ direction = "right" }`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "引数")]
    pub args: Option<Value>,
    /// 表示する名前です。省略するとコマンドの名前を使います。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "名前")]
    pub label: Option<String>,
    /// アイコンの名前です（例: `"terminal"`）。不明な名前のときは表示しません。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "アイコン")]
    pub icon: Option<String>,
    /// 表示する条件を when 式で指定します。条件を満たさないときは行を表示しません。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "条件")]
    pub when: Option<String>,
    /// この引数の候補を 1 つずつ項目にします。
    /// 例: `profile`。メニューでは名前を見出しにしてその下に並べ、ツールバーではクリックすると候補のメニューを開きます。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "展開する引数")]
    pub expand: Option<String>,
}

/// メニューの項目です。項目はコマンド ID で指定します。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Menus {
    /// タブ列の ⌄ のメニューです。
    /// 引数 `group` にはそのタブ列が入ります。
    #[schemars(title = "タブの新規作成")]
    pub tab_new: Vec<MenuEntry>,
    /// タブ列の ⌄ の一番上に、この順番でアイコンを横 1 列に並べます（「起動項目のカスタマイズ…」で変更できます）。
    /// それぞれコマンド `launch.<id>` になり、パレットとキー割り当てから実行できます。既定では空です。
    #[schemars(title = "起動項目")]
    pub launchers: Vec<Launcher>,
    /// タブを右クリックしたときのメニューです。
    /// 引数 `group` にはそのタブのタブ列、`panel` にはそのタブが入ります。
    #[schemars(title = "タブの右クリックメニュー")]
    pub tab_context: Vec<MenuEntry>,
    /// タスクカードを右クリックしたときのメニューです。
    /// 引数 `task` と when 式の文脈には、そのカードのタスクが入ります。
    #[schemars(title = "タスクの右クリックメニュー")]
    pub task_context: Vec<MenuEntry>,
    /// プロジェクトの見出しの ⋯ のメニューです。先頭には「対応済み (件数)」が付きます。
    /// 引数 `project` にはそのプロジェクトが入ります。
    /// when 式の文脈には `projectTasksOpen`（タスク一覧を展開している）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入ります。
    #[schemars(title = "プロジェクトのメニュー")]
    pub project_context: Vec<MenuEntry>,
    /// エクスプローラーの行を右クリックしたときのメニューです。
    /// 引数 `path` にはその行（ワークツリーからの相対パス）が入ります。
    /// when 式の文脈には `explorerFolder`（フォルダの行）・`explorerWritable`（実際のワークツリー。サンプルのタスクとブラウザ版では false）が入ります。
    #[schemars(title = "エクスプローラーの右クリックメニュー")]
    pub explorer_context: Vec<MenuEntry>,
    /// ウィンドウ右上のパネル切り替えアイコンの左に並べるボタンです。
    /// アイコンがあればアイコン、なければ名前を表示します。「展開する引数」を指定した行は、クリックするとメニューを開きます。
    #[schemars(title = "ツールバー")]
    pub toolbar: Vec<MenuEntry>,
}

/// 起動するもの（コマンド・新しいターミナル・Diff タブ）です。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LauncherKind {
    /// コマンド（新しいターミナルのタブで `command` を実行します。タブにはこの項目のロゴと名前を表示します）
    Command,
    /// 新しいターミナル（既定のプロファイルで開きます）
    Terminal,
    /// Diff タブ
    Diff,
}

/// タブ列の ⌄ の一番上の列に並べる起動項目です。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Launcher {
    /// コマンド ID `launch.<id>` の後半で、キー割り当てに使います。英数字・`-`・`_` が使えます。
    #[schemars(regex(pattern = r"^[A-Za-z0-9_-]+$"))]
    #[schemars(title = "ID")]
    pub id: String,
    #[schemars(title = "種類")]
    pub kind: LauncherKind,
    /// ツールチップとタブに表示する名前です。
    #[schemars(title = "表示名")]
    pub label: String,
    /// kind = command のとき、実行するコマンドと引数です。例: `"claude"`
    #[serde(default, skip_serializing_if = "String::is_empty")]
    #[schemars(title = "コマンド")]
    pub command: String,
    /// kind = command のときのロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）です。省略するとターミナルのアイコンになります。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(title = "ロゴ")]
    pub icon: Option<String>,
    /// kind = command のとき、追加する環境変数です。`ASTERISM_` で始まるものは Asterism が設定するため追加できません。
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[schemars(title = "環境変数")]
    pub env: BTreeMap<String, String>,
    /// 列に表示しません（キー割り当てとパレットからは実行できます）。
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    #[schemars(title = "非表示")]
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
                entry("launchers.customize", "起動項目のカスタマイズ…", "edit"),
                entry("settings.open", "ターミナルの設定…", "gear").args(json!({ "category": "terminal" })),
            ],
            launchers: vec![],
            tab_context: vec![
                entry("terminal.new", "右に分割", "split-right").args(json!({ "direction": "right" })),
                entry("terminal.new", "下に分割", "split-down").args(json!({ "direction": "below" })),
                separator(),
                plain("tab.close", "閉じる"),
                plain("tab.closeOthers", "その他を閉じる"),
            ],
            task_context: vec![
                entry("task.openInNewWindow", "新しいウィンドウで開く", "new-window"),
                entry("task.createWorktree", "ブランチとワークツリーを作成…", "tree").when("taskDeferred"),
                separator(),
                entry("task.confirmDone", "対応済みにする", "check").when("!taskDone"),
                entry("task.reopen", "未対応に戻す", "undo").when("taskDone"),
            ],
            project_context: vec![
                plain("project.toggleTasks", "タスク一覧を折りたたむ")
                    .args(json!({ "open": false }))
                    .when("projectTasksOpen"),
                plain("project.toggleTasks", "タスク一覧を展開")
                    .args(json!({ "open": true }))
                    .when("!projectTasksOpen"),
                entry("project.openSettings", "プロジェクトの設定…", "gear").when("projectHasRoot"),
                plain("project.openConfig", "プロジェクトの設定ファイルを開く").when("projectHasRoot"),
                // git なしのプロジェクトでも、この PC に git があれば後から git init できる
                entry("project.gitInit", "Git リポジトリを初期化", "git").when("!projectIsGit && gitAvailable"),
                separator(),
                entry("project.confirmRemove", "削除…", "trash"),
            ],
            explorer_context: vec![
                entry("file.open", "Diff で開く", "diff").when("!explorerFolder"),
                plain("explorer.openInEditor", "外部のエディタで開く"),
                plain("explorer.reveal", "Finder で表示"),
                separator(),
                plain("explorer.newFile", "新しいファイル…"),
                entry("explorer.newFolder", "新しいフォルダ…", "folder-plus"),
                entry("explorer.rename", "名前の変更…", "edit"),
                entry("explorer.confirmTrash", "削除…", "trash"),
                separator(),
                plain("explorer.copyPath", "パスをコピー"),
                plain("explorer.copyRelativePath", "相対パスをコピー"),
            ],
            toolbar: vec![],
        }
    }
}
