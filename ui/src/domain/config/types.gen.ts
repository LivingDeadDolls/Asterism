// 自動生成: ui/scripts/gen-config-types.mjs（手で編集しない）

/**
 * タスクのカードの 2 行目に表示する項目
 */
export type CardMeta = 'issue' | 'branch' | 'pr' | 'approval';
export type RuleAction = 'allow' | 'deny' | 'ask';
export type AgentEvent = 'approval_requested' | 'turn_finished' | 'error' | 'any';
export type PanelKind = 'chat' | 'diff' | 'terminal' | 'preview';
/**
 * 起動するもの（コマンド・新しいターミナル・Diff タブ）です。
 */
export type LauncherKind = 'command' | 'terminal' | 'diff';
/**
 * 右パネルのビュー
 */
export type RightView = 'explorer' | 'scm' | 'sidechat' | 'subagents' | 'sessions' | 'search' | 'ports';
export type Channel = 'system' | 'sound' | 'badge';
/**
 * 曜日
 */
export type Weekday = 'mon' | 'tue' | 'wed' | 'thu' | 'fri' | 'sat' | 'sun';

/**
 * Asterism の設定（`~/.asterism/config.toml`、`<repo>/.asterism.toml`、タスク単位の上書き）。
 */
export interface Config {
  agents?: Agents;
  appearance?: Appearance;
  approval?: Approval;
  diff?: Diff;
  editor?: Editor;
  hooks?: Hooks;
  keybindings?: Keybindings;
  layout?: Layout;
  mcp?: Mcp;
  notifications?: Notifications;
  project?: Project;
  schedules?: Schedules;
  scm?: Scm;
  terminal?: Terminal;
  timeline?: Timeline;
  worktree?: Worktree;
}
/**
 * エージェント
 */
export interface Agents {
  /**
   * 新しいタスクで使うエージェント（profiles のキー）です。
   */
  default?: string;
  /**
   * タスク作成で最初に選択されているエフォートです。
   */
  default_effort?: 'low' | 'medium' | 'high' | 'xhigh' | 'max';
  /**
   * エージェントの定義です。キーがエージェント名になります。
   */
  profiles?: {
    [k: string]: AgentProfile;
  };
}
/**
 * ACP エージェントの起動方法と既定値です。
 */
export interface AgentProfile {
  args?: string[];
  /**
   * チャットで使う ACP サーバーとして起動するコマンドです。
   */
  command?: string;
  /**
   * その他の ACP config option の既定値です。
   */
  config_options?: {
    [k: string]: string;
  };
  /**
   * 既定のセッションモードです（ACP の mode id）。
   */
  default_mode?: string | null;
  /**
   * 省略するとエージェント側の既定を使います。
   */
  default_model?: string | null;
  enabled?: boolean;
  /**
   * 値に `keychain:<名前>` と書くと、キーチェーンから読み込みます。
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 表示名
   */
  label?: string;
  /**
   * タスク作成で選択できるモデルの候補です（ACP の config option `model` に渡す値）。
   */
  models?: string[];
  /**
   * このエージェントのタスクにだけ適用する設定です（VS Code の言語別の設定に相当します）。書き方は設定ファイルと同じです。
   * 例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`。
   * 4 つの階層を合成した後に、各階層の分を同じ順で重ねます。中の `agents` と `approval.rules` は使えません（ルールは `agent` で絞り込みます）。
   */
  overrides?: {
    [k: string]: unknown;
  };
  /**
   * ロゴの表示に使うプロバイダーです（anthropic / openai / google など）。
   */
  provider?: string | null;
  /**
   * ターミナルで起動するときのコマンドです（エージェントの CLI をそのまま実行します）。
   */
  terminal_command?: string;
}
/**
 * 外観
 */
export interface Appearance {
  /**
   * CSS の色で指定します。
   */
  accent?: string;
  /**
   * `~/.asterism/themes/<名前>.toml` の名前で指定します。省略すると組み込みの配色を使います。
   */
  color_theme?: string | null;
  /**
   * CSS 変数を上書きします。どのテーマにも適用され、テーマとテーマごとの上書きより優先します。例: `{ "--a-bg" = "#101418" }`。
   * 変数: `--a-bg`・`--a-panel`・`--a-raised`・`--a-fg`・`--a-muted`・`--a-border`・`--a-warn`・`--a-ok`・`--a-err`・`--a-info`
   */
  colors?: {
    [k: string]: string;
  };
  /**
   * 追加で読み込むユーザー CSS のパスです（拡張子は .css）。`~/` で始めるとホームから、相対パスは ASTERISM_HOME から探します。
   */
  custom_css?: string | null;
  /**
   * 表示密度
   */
  density?: 'compact' | 'comfortable';
  /**
   * エクスプローラーに表示するファイルアイコンです。
   */
  file_icons?: 'colored' | 'monochrome' | 'none';
  /**
   * 等幅フォント
   */
  font_mono?: string;
  /**
   * 基本の文字サイズです（px）。
   */
  font_size?: number;
  /**
   * UI のフォント
   */
  font_ui?: string;
  /**
   * タスクのカードの 2 行目に表示する項目と、その順番です。空にすると 2 行目を表示しません。
   */
  task_card_meta?: CardMeta[];
  /**
   * サイドバーで 1 行に収まらないタスク名の表示方法です。
   */
  task_title_overflow?: 'ellipsis' | 'slide';
  /**
   * テーマ
   */
  theme?: 'system' | 'dark' | 'light';
  /**
   * キーはテーマの名前です。例: `[appearance.theme_overrides.solarized.colors]`
   */
  theme_overrides?: {
    [k: string]: ThemeOverride;
  };
  translucency?: Translucency;
  /**
   * メニューバーにアイコンを表示します。承認待ちの数とエージェントの一覧を表示し、クリックするとそのタスクを開きます。
   */
  tray?: boolean;
  /**
   * UI 全体の拡大率です。
   */
  ui_zoom?: number;
}
/**
 * 配色テーマ 1 つへの上書きです。
 */
export interface ThemeOverride {
  /**
   * このテーマの CSS 変数を上書きします。
   */
  colors?: {
    [k: string]: string;
  };
}
/**
 * ウィンドウの背景を半透明にし、後ろに画像を表示します。
 */
export interface Translucency {
  /**
   * ウィンドウの背景を半透明にし、後ろのデスクトップやほかのウィンドウをぼかして表示します（macOS）。
   */
  enabled?: boolean;
  /**
   * 背景に表示する画像です（Asterism のホームの `backgrounds/` にあるファイル名）。空にすると画像を表示しません。半透明がオンのときだけ使います。
   */
  image?: string | null;
  /**
   * 画像のぼかしの強さです（px）。
   */
  image_blur?: number;
  /**
   * 画像の濃さです（0 で非表示、1 で元の濃さ）。
   */
  image_opacity?: number;
  /**
   * サイドバー・タブ列・右パネル・ターミナルの背景の濃さです（0 で完全に透明、1 で不透明）。設定画面では逆向きの「透明度」として表示します。
   */
  opacity?: number;
}
/**
 * 承認
 */
export interface Approval {
  /**
   * ルールに一致しなかったときの既定の動作です。
   */
  mode?: 'supervised' | 'auto_accept_edits' | 'full_access';
  /**
   * 承認待ちになったら通知します。
   */
  notify_on_request?: boolean;
  /**
   * 全階層を連結し、locked deny → タスク → リポジトリ → グローバルの順に評価します。
   */
  rules?: ApprovalRule[];
}
/**
 * `[[approval.rules]]` の 1 件です。省略した条件は、何にでも一致します。
 */
export interface ApprovalRule {
  action: RuleAction;
  /**
   * エージェント名の glob です。例: `"claude"`、`"*"`
   */
  agent?: string;
  /**
   * コマンドの glob です。allow は、シェルの制御記号を含むコマンドには一致しません。
   */
  command?: string | null;
  /**
   * ツールの種類（read / edit / delete / move / search / execute / think / fetch / other）です。省略するとすべての種類に一致します。
   */
  kind?: string | null;
  /**
   * グローバル階層の deny にだけ付けられます。付けると、下の階層から上書きできなくなります。
   */
  locked?: boolean;
  /**
   * 対象パスの glob です。allow はすべてのパスが一致したとき、deny / ask は 1 つでも一致したときに成立します。allow は、省略しても作業フォルダの外のパス（`..` を含むものも）には一致しません。
   */
  paths?: string[];
}
/**
 * Diff
 */
export interface Diff {
  /**
   * 変更のない範囲を折りたたむ
   */
  collapse_unchanged?: boolean;
  /**
   * 変更の前後に表示する行数です。
   */
  context_lines?: number;
  /**
   * 外部の diff ツールで開くコマンドです。例: `"difft {left} {right}"`
   */
  external_tool?: string | null;
  ignore_whitespace?: boolean;
  style?: 'unified' | 'split';
  wrap?: boolean;
}
/**
 * エクスプローラーの右クリックメニューから開く、外部のエディタです。
 */
export interface Editor {
  /**
   * ファイルを開くコマンドです。`{path}` はファイルの絶対パスに置き換わります（書かなければ末尾に追加します）。
   * タスクのターミナルの新しいタブで実行します（`nvim` などターミナルのエディタも使えます）。例: `"code {path}"`・`"cursor"`・`"zed"`。
   * 省略すると macOS の既定のアプリで開きます（`open`。ターミナルは開きません）。
   */
  command?: string | null;
}
/**
 * フック
 */
export interface Hooks {
  on?: Hook[];
}
/**
 * エージェントのイベントで実行する処理です。run と webhook のどちらか、または両方を指定します。
 */
export interface Hook {
  /**
   * エージェント名の glob です。
   */
  agent?: string;
  event: AgentEvent;
  /**
   * リポジトリ名の glob です。
   */
  repo?: string;
  /**
   * ワークツリーで実行するシェルコマンドです。イベントは環境変数 ASTERISM_EVENT で渡します。
   */
  run?: string | null;
  /**
   * コマンドと Webhook のタイムアウトの秒数です。
   */
  timeout_secs?: number;
  /**
   * イベントを JSON で POST する URL です。`keychain:<名前>` と書くと、送信時にキーチェーンから読み込みます。
   */
  webhook?: string | null;
}
/**
 * キー割り当て
 */
export interface Keybindings {
  /**
   * 全階層の分を連結します。key と when が同じものは、後のものが優先されます。
   */
  bindings?: Keybinding[];
}
/**
 * キーの割り当てです。`command = "-"` にすると、そのキーの割り当てを解除します。
 */
export interface Keybinding {
  /**
   * コマンドに渡す引数です。例: `{ index = 1 }`
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * 実行するコマンド ID です。例: `"panel.openTerminal"`
   */
  command: string;
  /**
   * 例: `"cmd+shift+t"`。空白で区切ると 2 段階のキー（例: `"cmd+k cmd+s"`）になります。
   */
  key: string;
  /**
   * 有効になる条件です。VS Code と同じ when 式で書きます。例: `"approvalPending && !terminalFocus"`
   */
  when?: string | null;
}
/**
 * レイアウト
 */
export interface Layout {
  default?: LayoutPreset;
  menus?: Menus;
  /**
   * 名前付きのレイアウトです。コマンド `layout.apply`（引数 `{ name = "<名前>" }`）で適用します。
   */
  presets?: {
    [k: string]: LayoutPreset1;
  };
  /**
   * タスクごとに最後のレイアウトを記憶し、次に開いたときに元に戻します。
   */
  remember_per_task?: boolean;
  right_panel?: RightPanel;
  sidebar?: Sidebar;
}
/**
 * タスクを最初に開いたときに開くタブです。既定は Terminal 1 つです。
 * 空にしても、タブが 1 つも無ければ Terminal を 1 つ開きます。
 * 例: `main = ["chat"]`、`side = ["diff", "terminal"]`
 */
export interface LayoutPreset {
  /**
   * 分割の向き
   */
  direction?: 'right' | 'below';
  /**
   * 主グループのタブ
   */
  main?: PanelKind[];
  /**
   * 分割した側に開くタブです。空にすると分割しません。
   */
  side?: PanelKind[];
  /**
   * 分割した側の大きさを、全体に対する割合で指定します。
   */
  side_ratio?: number;
}
/**
 * メニューの項目です。項目はコマンド ID で指定します。
 */
export interface Menus {
  /**
   * エクスプローラーの行を右クリックしたときのメニューです。引数 `path` にはその行（作業ツリーからの相対パス）が入り、when 式の文脈に
   * `explorerFolder`（フォルダの行）・`explorerWritable`（実際の作業ツリー。サンプルのタスクとブラウザ版では false）が入ります。
   */
  explorer_context?: MenuEntry[];
  /**
   * タブ列の ⌄ の一番上に、この順番でアイコンを横 1 列に並べます（「起動項目のカスタマイズ…」で変更できます）。
   * それぞれコマンド `launch.<id>` になり、パレットとキー割り当てから実行できます。既定では空です。
   */
  launchers?: Launcher[];
  /**
   * プロジェクトの見出しの ⋯ のメニューです。引数 `project` にはそのプロジェクトが入り、when 式の文脈に
   * `projectTasksOpen`（タスク一覧を開いている）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入ります。
   * 先頭には、ここに書かなくても「対応済み (件数)」が付きます。
   */
  project_context?: MenuEntry[];
  /**
   * タブを右クリックしたときのメニューです。引数 `group` にはそのタブのタブ列、`panel` にはそのタブが入ります。
   */
  tab_context?: MenuEntry[];
  /**
   * タブ列の ⌄ のメニューです。引数 `group` にはそのタブ列が入ります。
   */
  tab_new?: MenuEntry[];
  /**
   * タスクのカードを右クリックしたときのメニューです。引数 `task` と when 式の文脈には、そのカードのタスクが入ります。
   */
  task_context?: MenuEntry[];
  /**
   * ウィンドウ右上のパネル切り替えアイコンの左に並べるボタンです（アイコンがあればアイコン、なければ名前を表示します）。`expand` の行はクリックするとメニューを開きます。
   */
  toolbar?: MenuEntry[];
}
/**
 * メニューの 1 行です。`command = "-"` は区切り線になります。
 */
export interface MenuEntry {
  /**
   * コマンドに渡す引数です。例: `{ direction = "right" }`
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * 実行するコマンド ID です（例: `"terminal.new"`）。`"-"` は区切り線になります。
   */
  command: string;
  /**
   * この引数の値ごとに行を作ります（例: `"profile"`）。メニューでは名前を見出しにしてその下に並べ、
   * ツールバーではクリックするとそれらの行のメニューを開きます。
   */
  expand?: string | null;
  /**
   * アイコンの名前です（例: `"terminal"`）。不明な名前のときは表示しません。
   */
  icon?: string | null;
  /**
   * 表示する名前です。省略するとコマンドの名前を使います。
   */
  label?: string | null;
  /**
   * 表示する条件を when 式で指定します。条件を満たさないときは行を表示しません。
   */
  when?: string | null;
}
/**
 * タブ列の ⌄ の一番上の列に並べる起動項目です。
 */
export interface Launcher {
  /**
   * kind = command のとき、実行するコマンドと引数です。例: `"claude"`
   */
  command?: string;
  /**
   * kind = command のとき、追加する環境変数です。`ASTERISM_` で始まるものは Asterism が設定するため追加できません。
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 列に表示しません（キー割り当てとパレットからは実行できます）。
   */
  hidden?: boolean;
  /**
   * kind = command のときのロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）です。省略するとターミナルのアイコンになります。
   */
  icon?: string | null;
  /**
   * コマンド ID `launch.<id>` の後半で、キー割り当てに使います。英数字・`-`・`_` が使えます。
   */
  id: string;
  kind: LauncherKind;
  /**
   * ツールチップとタブに表示する名前です。
   */
  label: string;
}
/**
 * タスクを開いたときのレイアウトです。
 */
export interface LayoutPreset1 {
  /**
   * 分割の向き
   */
  direction?: 'right' | 'below';
  /**
   * 主グループのタブ
   */
  main?: PanelKind[];
  /**
   * 分割した側に開くタブです。空にすると分割しません。
   */
  side?: PanelKind[];
  /**
   * 分割した側の大きさを、全体に対する割合で指定します。
   */
  side_ratio?: number;
}
/**
 * 右パネル
 */
export interface RightPanel {
  /**
   * 上部に並べるビューと、その順番です。書かなかったビューは表示しません。
   */
  views?: RightView[];
}
/**
 * タスクの一覧を表示するサイドバーです。
 */
export interface Sidebar {
  /**
   * 既定の幅です（px）。境界をドラッグすると 180〜480 の範囲で変更でき、ダブルクリックするとこの幅に戻ります。
   */
  width?: number;
}
/**
 * エージェントとのセッションを開始するときに、エージェントへ渡す MCP サーバーです。
 */
export interface Mcp {
  /**
   * サーバーの名前ごとの起動方法です。例: `[mcp.servers.playwright] command = "npx"`
   */
  servers?: {
    [k: string]: McpServer;
  };
}
/**
 * stdio で動く MCP サーバーです。
 */
export interface McpServer {
  /**
   * 渡す先のエージェント（`agents.profiles` のキー）です。空にするとすべてのエージェントに渡します。
   */
  agents?: string[];
  args?: string[];
  /**
   * 起動するコマンドです。
   */
  command?: string;
  /**
   * オフにすると、どのエージェントにも渡しません。
   */
  enabled?: boolean;
  /**
   * 値に `keychain:<名前>` と書くと、サーバーの起動時にキーチェーン（サービス asterism・アカウント <名前>）から読み込みます。キーチェーンへの保存は `asterism secret set <名前>` で行います。
   */
  env?: {
    [k: string]: string;
  };
}
/**
 * 通知
 */
export interface Notifications {
  enabled?: boolean;
  /**
   * アプリが前面にあるときは、システム通知を表示しません。
   */
  mute_when_focused?: boolean;
  /**
   * 上から順に評価し、一致したものをすべて適用します。
   */
  rules?: NotifyRule[];
}
/**
 * 条件付きの通知のルールです。
 */
export interface NotifyRule {
  /**
   * エージェント名の glob です。
   */
  agent?: string;
  channels: Channel[];
  event: AgentEvent;
  /**
   * リポジトリ名の glob です。
   */
  repo?: string;
  /**
   * 鳴らすサウンドです（ファイルパスか macOS のサウンド名）。
   */
  sound?: string | null;
}
/**
 * プロジェクト（リポジトリ）
 */
export interface Project {
  /**
   * サイドバーに表示するアイコン画像です。リポジトリからの相対パスか絶対パスで指定します。省略した場合（または読めない場合）は、GitHub のオーナーのアバター（git の origin、フォークなら upstream）、リポジトリの favicon・icon・logo の順に探します。
   */
  icon?: string | null;
  /**
   * Asterism から git init したとき、続けて空の最初のコミットを作成します（コミットが無いと、ワークツリーもブランチも作成できないため）。
   */
  initial_commit?: boolean;
  /**
   * Issue のあるリポジトリです（`owner/name`。GitHub Enterprise なら `host/owner/name`）。タスク作成で Issue を番号だけで取り込むときはここから読み込み、
   * ほかのリポジトリの Issue を取り込んだときは通知します。省略すると git の origin のリポジトリを使います。
   */
  issue_repo?: string | null;
  /**
   * サイドバーに表示する名前です。省略するとフォルダ名を使います（タスクの ID などに使う名前は変わりません）。
   */
  name?: string | null;
}
/**
 * 定期実行
 */
export interface Schedules {
  /**
   * 定期実行の一覧です。
   */
  list?: Schedule[];
}
/**
 * 決まった時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作成し、エージェントに指示を実行させます。
 * アプリを開いている間だけ動きます（閉じていた間の分は実行せず、次に開いたときに受信箱に表示します）。
 */
export interface Schedule {
  /**
   * 使用するエージェント（agents.profiles のキー）です。
   */
  agent: string;
  /**
   * `time` で実行する曜日です。空にすると毎日実行します。
   */
  days?: Weekday[];
  /**
   * 停止しているときは false です。
   */
  enabled?: boolean;
  /**
   * 前回の実行日時を記録するための ID です（英数字・`-`・`_`）。
   */
  id: string;
  /**
   * この分数ごとに実行します（5 分以上）。`time` とどちらか一方を指定します。
   */
  interval_minutes?: number | null;
  /**
   * 作成するタスクの名前の先頭に付けます。
   */
  name: string;
  /**
   * リポジトリのフォルダの名前です（サイドバーの表示名 `project.name` ではありません）。
   */
  project: string;
  /**
   * エージェントへの指示です。
   */
  prompt: string;
  /**
   * 毎日この時刻（`HH:MM`、24 時間制）に実行します。`interval_minutes` とどちらか一方を指定します。
   */
  time?: string | null;
}
/**
 * ソース管理
 */
export interface Scm {
  commit_message?: CommitMessage;
}
/**
 * ソース管理ビューでコミットメッセージを生成するときの設定です。
 */
export interface CommitMessage {
  /**
   * メッセージを生成するコマンドです（ワークツリーを作業フォルダにしてシェルで実行します）。指示と差分を標準入力で渡し、標準出力を入力欄に入れます。
   */
  command?: string;
}
/**
 * ターミナル
 */
export interface Terminal {
  /**
   * キーが名前になります（コマンド ID は `user.<名前>`）。例: `[terminal.commands.test] command = "pnpm test"`
   */
  commands?: {
    [k: string]: UserCommand;
  };
  copy_on_select?: boolean;
  cursor_blink?: boolean;
  cursor_style?: 'block' | 'bar' | 'underline';
  /**
   * + で開くターミナルのプロファイル（profiles のキー）です。
   */
  default_profile?: string;
  /**
   * 省略すると appearance.font_mono を使います。
   */
  font_family?: string | null;
  font_size?: number;
  /**
   * エージェントの TUI（claude・codex）が入力待ちのまま、この時間（分）使われなければ休止します。出力とセッションは残り、タブから再開できます。0 にすると休止しません。
   */
  hibernate_after_minutes?: number;
  /**
   * ターミナルで起動するシェルやコマンドの一覧です。キーが表示名になります。
   */
  profiles?: {
    [k: string]: TerminalProfile;
  };
  /**
   * 保持する行数です。
   */
  scrollback?: number;
  /**
   * 新しく開くタブの名前です。`{command}` は起動するコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名に置き換わります。
   */
  tab_title?: string;
}
/**
 * ユーザーコマンドです（VS Code のタスクに相当します）。コマンド `user.<名前>` として、パレット・キー割り当て・メニューから実行できます。
 * 実行すると、開いているタスクのワークツリーで新しいターミナルのタブを開き、`command` を実行します。
 */
export interface UserCommand {
  /**
   * ターミナルで実行するコマンドです。例: `"pnpm test"`
   */
  command: string;
  /**
   * 使用するプロファイル（profiles のキー）です。省略すると default_profile を使います。
   */
  profile?: string | null;
  /**
   * パレットに表示する名前です。省略するとキーの名前を使います。
   */
  title?: string | null;
  /**
   * 実行できる条件を when 式で指定します。キー割り当てとパレットで使います。
   */
  when?: string | null;
}
/**
 * 新しいターミナルで起動するシェルやコマンドです（タブ列の ⌄ で選択します）。
 */
export interface TerminalProfile {
  args?: string[];
  command: string;
}
/**
 * タイムライン
 */
export interface Timeline {
  /**
   * 画面に保持するイベントの上限です（セッションごと）。古いものは保存先から読み直します。
   */
  max_events_in_memory?: number;
  /**
   * タイムラインの最大幅です（px）。0 にすると制限しません。
   */
  max_width?: number;
  /**
   * 思考の表示
   */
  thoughts?: 'collapsed' | 'expanded' | 'hidden';
  /**
   * ツール呼び出しの表示
   */
  tool_calls?: 'compact' | 'detailed';
}
/**
 * ワークツリー
 */
export interface Worktree {
  /**
   * 新しいブランチの元にする ref です。
   */
  base_ref?: string;
  /**
   * push していないコミットがあるときは削除しません。
   */
  block_if_unpushed?: boolean;
  /**
   * ブランチ名のテンプレートです。変数は root と同じです。
   */
  branch_template?: string;
  /**
   * merge 後や対応済みにしたときの、ワークツリーとローカルブランチの削除の扱いです。
   */
  cleanup?: 'ask' | 'never' | 'auto';
  /**
   * ワークツリー名（置き場所の下のディレクトリ名）のテンプレートです。変数は root と同じです。
   */
  name_template?: string;
  /**
   * ワークツリーを置く場所です（タスク作成の「場所」の初期値）。変数: {repo} {slug} {agent} {date} {issue}
   */
  root?: string;
  setup?: Setup;
  teardown?: Teardown;
}
/**
 * ワークツリーを作成した直後に行うセットアップです。
 */
export interface Setup {
  /**
   * ワークツリーの中で順に実行するコマンドです。
   */
  commands?: string[];
  /**
   * 元のチェックアウトからコピーするファイルの glob です。例: `[".env*"]`
   */
  copy?: string[];
  /**
   * シンボリックリンクで共有するディレクトリです。例: `["node_modules"]`
   */
  symlink?: string[];
}
/**
 * ワークツリーを削除する前に実行するコマンドです（例: 動かしているサーバーの停止、一時ファイルの削除）。
 */
export interface Teardown {
  /**
   * ワークツリーの中で順に実行するコマンドです（`sh -c`）。失敗するとそこで停止します（ワークツリーは削除します）。例: `["docker compose down"]`
   */
  commands?: string[];
}
