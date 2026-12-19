// 自動生成: ui/scripts/gen-config-types.mjs（手で編集しない）

/**
 * タスクのカードの 2 行目に出す項目
 */
export type CardMeta = 'issue' | 'branch' | 'pr' | 'approval';
export type RuleAction = 'allow' | 'deny' | 'ask';
export type AgentEvent = 'approval_requested' | 'turn_finished' | 'error' | 'any';
export type PanelKind = 'chat' | 'diff' | 'terminal' | 'preview';
/**
 * 起動項目の種類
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
   * 新しいタスクで使うエージェント（profiles のキー）
   */
  default?: string;
  /**
   * タスク作成で最初に選ばれているエフォート
   */
  default_effort?: 'low' | 'medium' | 'high' | 'xhigh' | 'max';
  /**
   * エージェントの定義。キーがエージェント名
   */
  profiles?: {
    [k: string]: AgentProfile;
  };
}
/**
 * ACP エージェントの起動方法と既定値
 */
export interface AgentProfile {
  args?: string[];
  /**
   * ACP サーバとして起動するコマンド
   */
  command?: string;
  /**
   * その他の ACP config option の既定値
   */
  config_options?: {
    [k: string]: string;
  };
  /**
   * 既定のセッションモード（ACP の mode id）
   */
  default_mode?: string | null;
  /**
   * 既定のモデル。省略するとエージェント側の既定
   */
  default_model?: string | null;
  enabled?: boolean;
  /**
   * 環境変数。値に `keychain:<名前>` と書くとキーチェーンから読む
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 表示名
   */
  label?: string;
  /**
   * タスク作成で選べるモデルの候補（ACP の config option `model` に渡す値）
   */
  models?: string[];
  /**
   * このエージェントのタスクでだけ効かせる設定（VS Code の言語別の設定に当たる）。書き方は設定ファイルと同じ。
   * 例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`。
   * 各階層の分を、4 つの階層を合成した後に同じ順で重ねる。中の `agents` と `approval.rules` は使えない（ルールは `agent` で絞る）
   */
  overrides?: {
    [k: string]: unknown;
  };
  /**
   * ロゴの表示に使うプロバイダー（anthropic / openai / google など）
   */
  provider?: string | null;
  /**
   * ターミナルで起動するときのコマンド（エージェントの CLI をそのまま動かす）
   */
  terminal_command?: string;
}
/**
 * 外観
 */
export interface Appearance {
  /**
   * アクセント色（CSS の色）
   */
  accent?: string;
  /**
   * 配色テーマ（`~/.asterism/themes/<名前>.toml` の名前）。省略すると組み込みの配色
   */
  color_theme?: string | null;
  /**
   * CSS 変数の上書き（どのテーマにも効く。テーマとテーマごとの上書きより強い）。例: `{ "--a-bg" = "#101418" }`。
   * 変数: `--a-bg`・`--a-panel`・`--a-raised`・`--a-fg`・`--a-muted`・`--a-border`・`--a-warn`・`--a-ok`・`--a-err`・`--a-info`
   */
  colors?: {
    [k: string]: string;
  };
  /**
   * 追加で読み込むユーザー CSS のパス（拡張子は .css。`~/` で始めるとホームから、相対パスは ASTERISM_HOME から）
   */
  custom_css?: string | null;
  /**
   * 表示密度
   */
  density?: 'compact' | 'comfortable';
  /**
   * エクスプローラーのファイルアイコン
   */
  file_icons?: 'colored' | 'monochrome' | 'none';
  /**
   * 等幅フォント
   */
  font_mono?: string;
  /**
   * 基本の文字サイズ（px）
   */
  font_size?: number;
  /**
   * UI のフォント
   */
  font_ui?: string;
  /**
   * タスクのカードの 2 行目に出す項目と、その順。空なら 2 行目を出さない
   */
  task_card_meta?: CardMeta[];
  /**
   * 長いタスク名の見せ方（サイドバー）
   */
  task_title_overflow?: 'ellipsis' | 'slide';
  /**
   * テーマ
   */
  theme?: 'system' | 'dark' | 'light';
  /**
   * テーマごとの上書き。キーはテーマの名前。例: `[appearance.theme_overrides.solarized.colors]`
   */
  theme_overrides?: {
    [k: string]: ThemeOverride;
  };
  translucency?: Translucency;
  /**
   * メニューバーにアイコン（トレイ）を出す。承認待ちの数と、承認待ちのエージェントの一覧（押すとそのタスクへ）
   */
  tray?: boolean;
  /**
   * UI 全体の拡大率
   */
  ui_zoom?: number;
}
/**
 * 配色テーマ 1 つへの上書き
 */
export interface ThemeOverride {
  /**
   * そのテーマの CSS 変数の上書き
   */
  colors?: {
    [k: string]: string;
  };
}
/**
 * ウィンドウの半透明と背景画像
 */
export interface Translucency {
  /**
   * ウィンドウの背景を半透明にし、後ろのデスクトップやほかのウィンドウをぼかして見せる（macOS）
   */
  enabled?: boolean;
  /**
   * 背景に敷く画像（Asterism のホームの `backgrounds/` の中のファイル名。設定画面の「画像を選ぶ」でコピーしたもの）。空にすると画像を敷かない。半透明がオンのときだけ使う
   */
  image?: string | null;
  /**
   * 画像のぼかし（px）
   */
  image_blur?: number;
  /**
   * 画像の濃さ（0 で見えない、1 でそのまま）
   */
  image_opacity?: number;
  /**
   * サイドバー・タブの列・右パネル・ターミナルの背景の濃さ（0 で透けきる、1 で不透明）。設定画面では逆の「透明度」（右ほど透ける）で見せる
   */
  opacity?: number;
}
/**
 * 承認
 */
export interface Approval {
  /**
   * ルールに一致しなかったときの既定の振る舞い
   */
  mode?: 'supervised' | 'auto_accept_edits' | 'full_access';
  /**
   * 承認待ちになったら通知する
   */
  notify_on_request?: boolean;
  /**
   * 承認ルール。全階層を連結し、locked deny → タスク → リポジトリ → グローバルの順に評価する
   */
  rules?: ApprovalRule[];
}
/**
 * `[[approval.rules]]` の 1 件。省略した条件は「何にでも一致する」。
 */
export interface ApprovalRule {
  action: RuleAction;
  /**
   * エージェント名の glob。例: `"claude"`, `"*"`
   */
  agent?: string;
  /**
   * コマンドの glob。allow はシェルの制御記号を含むコマンドには一致しない
   */
  command?: string | null;
  /**
   * ACP の tool kind（read / edit / delete / move / search / execute / think / fetch / other）。省略で全種類
   */
  kind?: string | null;
  /**
   * グローバル階層の deny だけに付けられる。下の階層から上書きできなくなる
   */
  locked?: boolean;
  /**
   * 対象パスの glob。allow は全パスの一致、deny / ask は 1 つでも一致で成立。allow は省いても、作業フォルダの外のパス（`..` を含むものも）には一致しない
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
   * 変更の前後に表示する行数
   */
  context_lines?: number;
  /**
   * 外部の diff ツールで開くコマンド。例: `"difft {left} {right}"`
   */
  external_tool?: string | null;
  ignore_whitespace?: boolean;
  style?: 'unified' | 'split';
  wrap?: boolean;
}
/**
 * 外部のエディタ（エクスプローラーの右クリックの「外部のエディタで開く」）
 */
export interface Editor {
  /**
   * 開くコマンド。`{path}` はファイルの絶対パスに置き換わる（書かなければ末尾に足す）。
   * タスクのターミナルの新しいタブで動かす（`nvim` などターミナルのエディタも使える）。例: `"code {path}"`・`"cursor"`・`"zed"`。
   * 省略すると macOS の既定のアプリで開く（`open`。ターミナルは開かない）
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
 * エージェントのイベントで実行するもの。run と webhook のどちらか、または両方
 */
export interface Hook {
  /**
   * エージェント名の glob
   */
  agent?: string;
  event: AgentEvent;
  /**
   * リポジトリ名の glob
   */
  repo?: string;
  /**
   * worktree で実行するシェルコマンド。イベントは環境変数 ASTERISM_EVENT で渡す
   */
  run?: string | null;
  timeout_secs?: number;
  /**
   * イベントを JSON で POST する URL。`keychain:<名前>` と書くと、送るときにキーチェーンから読む
   */
  webhook?: string | null;
}
/**
 * キーバインド
 */
export interface Keybindings {
  /**
   * 全階層の分を連結し、同じ key と when なら後のものが勝つ
   */
  bindings?: Keybinding[];
}
/**
 * キーの割り当て。`command = "-"` でその key の割り当てを外す
 */
export interface Keybinding {
  /**
   * コマンドに渡す引数。例: `{ index = 1 }`
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * 実行するコマンド ID。例: `"panel.openTerminal"`
   */
  command: string;
  /**
   * 例: `"cmd+shift+t"`。空白で区切ると 2 段のキー（例: `"cmd+k cmd+s"`）
   */
  key: string;
  /**
   * 有効になる条件。VS Code と同じ when 式。例: `"approvalPending && !terminalFocus"`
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
   * 名前付きのレイアウト。コマンド `layout.apply`（引数 `{ name = "<名前>" }`）で適用する
   */
  presets?: {
    [k: string]: LayoutPreset1;
  };
  /**
   * タスクごとに最後のレイアウトを覚える
   */
  remember_per_task?: boolean;
  right_panel?: RightPanel;
  sidebar?: Sidebar;
}
/**
 * タスクを初めて開いたときに開くタブ（起動時に開くタブ）。既定は Terminal を 1 つ。
 * 空にしても、開いたときにタブが 1 つも無ければ Terminal を 1 つ開く。
 * 例: `main = ["chat"]`、`side = ["diff", "terminal"]`
 */
export interface LayoutPreset {
  /**
   * 分割する向き
   */
  direction?: 'right' | 'below';
  /**
   * 主グループのタブ
   */
  main?: PanelKind[];
  /**
   * 分割した側のタブ（空なら分割しない）
   */
  side?: PanelKind[];
  /**
   * 分割した側の大きさ（全体に対する割合）
   */
  side_ratio?: number;
}
/**
 * メニューの中身。項目はコマンド ID で書く
 */
export interface Menus {
  /**
   * エクスプローラーの行の右クリック。引数 `path` はその行（作業ツリーからの相対パス）になり、when 式の文脈に
   * `explorerFolder`（フォルダの行）・`explorerWritable`（本物の作業ツリー。見本のタスクとブラウザ版では false）が入る
   */
  explorer_context?: MenuEntry[];
  /**
   * 起動項目: タブ列の ⌄ の一番上に、この順でアイコンを横 1 列に並べる（「起動項目のカスタマイズ」で変える）。
   * それぞれコマンド `launch.<id>` になり、パレットとキー割り当てから呼べる。初めは空
   */
  launchers?: Launcher[];
  /**
   * プロジェクトの見出しの ⋯。引数 `project` はそのプロジェクトになり、when 式の文脈に
   * `projectTasksOpen`（タスク一覧を開いている）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入る。
   * 先頭には、ここに書かなくても「対応済み (件数)」（対応済みのタスクを新しい順に横に開く）が付く
   */
  project_context?: MenuEntry[];
  /**
   * タブの右クリック。引数 `group` はそのタブのタブ列、`panel` はそのタブで埋まる
   */
  tab_context?: MenuEntry[];
  /**
   * タブ列の ⌄（新規作成）。引数 `group` はそのタブ列で埋まる
   */
  tab_new?: MenuEntry[];
  /**
   * タスクのカードの右クリック。引数 `task` と when 式の文脈は、そのカードのタスクになる
   */
  task_context?: MenuEntry[];
  /**
   * 窓の右上の開閉アイコンの左に並べるボタン（アイコンがあればアイコン、なければ名前を出す）。`expand` の行は押すとメニューを開く
   */
  toolbar?: MenuEntry[];
}
/**
 * メニューの 1 行。`command = "-"` は区切り線
 */
export interface MenuEntry {
  /**
   * コマンドに渡す引数。例: `{ direction = "right" }`
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * 実行するコマンド ID（例: `"terminal.new"`）。`"-"` は区切り線
   */
  command: string;
  /**
   * この引数の選べる値ごとの行を作る（例: `"profile"`）。メニューでは名前を見出しにしてその下に並べ、
   * ツールバーでは押すとその行のメニューを開く
   */
  expand?: string | null;
  /**
   * アイコンの名前（例: `"terminal"`）。知らない名前なら出さない
   */
  icon?: string | null;
  /**
   * 出す名前。省略するとコマンドの名前
   */
  label?: string | null;
  /**
   * 出す条件（when 式）。成り立たないときは行を出さない
   */
  when?: string | null;
}
/**
 * 起動項目（⌄ の一番上の列の 1 つ）
 */
export interface Launcher {
  /**
   * kind = command: 実行するコマンドと引数。例: `"claude"`
   */
  command?: string;
  /**
   * kind = command: 足す環境変数。`ASTERISM_` で始まるものは Asterism が決めるので足せない
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 列に出さない（キー割り当てとパレットからは呼べる）
   */
  hidden?: boolean;
  /**
   * kind = command: ロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）。省略するとターミナルのアイコン
   */
  icon?: string | null;
  /**
   * コマンド ID `launch.<id>` の後半（キー割り当てに使う）。英数字・`-`・`_`
   */
  id: string;
  kind: LauncherKind;
  /**
   * 表示名（ツールチップとタブの名前）
   */
  label: string;
}
/**
 * タスクを開いたときの初期レイアウト
 */
export interface LayoutPreset1 {
  /**
   * 分割する向き
   */
  direction?: 'right' | 'below';
  /**
   * 主グループのタブ
   */
  main?: PanelKind[];
  /**
   * 分割した側のタブ（空なら分割しない）
   */
  side?: PanelKind[];
  /**
   * 分割した側の大きさ（全体に対する割合）
   */
  side_ratio?: number;
}
/**
 * 右パネル
 */
export interface RightPanel {
  /**
   * 上に並べるビューと、その順。書かなかったビューは出さない
   */
  views?: RightView[];
}
/**
 * サイドバー（タスクの一覧）
 */
export interface Sidebar {
  /**
   * 幅の既定（px）。境目をつかんで 180〜480 の間で変えられ、ダブルクリックでこの幅に戻る
   */
  width?: number;
}
/**
 * MCP サーバー（エージェントとのセッションを作るときに、エージェントへ渡す。DESIGN §1 の「ブラウザ（エージェント用）」）
 */
export interface Mcp {
  /**
   * サーバーの名前 → 起動のしかた。例: `[mcp.servers.playwright] command = "npx"`
   */
  servers?: {
    [k: string]: McpServer;
  };
}
/**
 * stdio で動く MCP サーバー 1 つ
 */
export interface McpServer {
  /**
   * 渡すエージェント（`agents.profiles` のキー）。空ならすべてのエージェントに渡す
   */
  agents?: string[];
  args?: string[];
  /**
   * 起動するコマンド
   */
  command?: string;
  /**
   * false にすると、どのエージェントにも渡さない
   */
  enabled?: boolean;
  /**
   * 環境変数。値に `keychain:<名前>` と書くと、サーバーを起動するときにキーチェーン（サービス asterism・アカウント <名前>）から読む。書き込みは `asterism secret set <名前>`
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
   * アプリが前面にあるときは system 通知を出さない
   */
  mute_when_focused?: boolean;
  /**
   * 上から順に評価し、一致したものをすべて適用する
   */
  rules?: NotifyRule[];
}
/**
 * 条件つきの通知先
 */
export interface NotifyRule {
  /**
   * エージェント名の glob
   */
  agent?: string;
  channels: Channel[];
  event: AgentEvent;
  /**
   * リポジトリ名の glob
   */
  repo?: string;
  /**
   * 鳴らす音（ファイルパスか macOS のサウンド名）
   */
  sound?: string | null;
}
/**
 * プロジェクト（リポジトリ）
 */
export interface Project {
  /**
   * サイドバーに出すアイコン画像。リポジトリからの相対パスか絶対パス。省略する（か読めない）と、GitHub の持ち主のアバター（git の origin、フォークなら upstream）、リポジトリの favicon・icon・logo の順に探す
   */
  icon?: string | null;
  /**
   * Asterism から git init したとき、続けて空の最初のコミットを作る（コミットが無いとワークツリーもブランチも作れないため）
   */
  initial_commit?: boolean;
  /**
   * Issue のあるリポジトリ（`owner/name`。GitHub Enterprise なら `host/owner/name`）。タスク作成で Issue を番号だけで取り込むときはここから読み、
   * ほかのリポジトリの Issue を取り込んだときに知らせる。省略すると git の origin のリポジトリ
   */
  issue_repo?: string | null;
  /**
   * サイドバーに出す名前。省略するとフォルダ名（タスクの ID などに使う名前は変わらない）
   */
  name?: string | null;
}
/**
 * 定期実行
 */
export interface Schedules {
  /**
   * 定期実行の一覧（設定の「定期実行」で足す・止める・今すぐ実行）
   */
  list?: Schedule[];
}
/**
 * 定期実行の 1 件: 決めた時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作り、エージェントに指示を実行させる。
 * アプリを開いている間だけ動く（閉じていた間の分は実行せず、次に開いたときに受信箱に「実行しなかった」と出す）
 */
export interface Schedule {
  /**
   * エージェント（agents.profiles のキー）
   */
  agent: string;
  /**
   * `time` の曜日（空なら毎日）
   */
  days?: Weekday[];
  /**
   * 止めているときは false
   */
  enabled?: boolean;
  /**
   * 前回いつ実行したかを覚えるための ID（英数字・`-`・`_`）
   */
  id: string;
  /**
   * この分数ごとに実行する（5 分以上）。`time` とどちらか
   */
  interval_minutes?: number | null;
  /**
   * 名前（作るタスクの名前の頭）
   */
  name: string;
  /**
   * プロジェクト（リポジトリのフォルダの名前。サイドバーの表示名 `project.name` ではない）
   */
  project: string;
  /**
   * エージェントへの指示
   */
  prompt: string;
  /**
   * 毎日この時刻（`HH:MM`、24 時間）に実行する。`interval_minutes` とどちらか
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
 * コミットのメッセージを作る（ソース管理の「メッセージを作る」）
 */
export interface CommitMessage {
  /**
   * メッセージを作るコマンド（シェルで、ワークツリーを作業フォルダにして動かす）。指示と差分を標準入力で渡し、標準出力を入力欄に入れる
   */
  command?: string;
}
/**
 * ターミナル
 */
export interface Terminal {
  /**
   * ユーザーコマンド。キーが名前（コマンド ID は `user.<名前>`）。例: `[terminal.commands.test] command = "pnpm test"`
   */
  commands?: {
    [k: string]: UserCommand;
  };
  copy_on_select?: boolean;
  cursor_blink?: boolean;
  cursor_style?: 'block' | 'bar' | 'underline';
  /**
   * + で開くターミナル（profiles のキー）
   */
  default_profile?: string;
  /**
   * 省略すると appearance.font_mono
   */
  font_family?: string | null;
  font_size?: number;
  /**
   * エージェントの TUI（claude・codex）が入力待ちのまま、この分数だけ使われなければ止める（休止）。出力とセッションは残し、タブの「再開」で続きから始める。0 で止めない
   */
  hibernate_after_minutes?: number;
  /**
   * 起動するものの一覧。キーが表示名
   */
  profiles?: {
    [k: string]: TerminalProfile;
  };
  /**
   * 保持する行数
   */
  scrollback?: number;
  /**
   * 新しく開くタブの名前。`{command}` は起動するコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名
   */
  tab_title?: string;
}
/**
 * ユーザーコマンド（VS Code の tasks に当たる）。コマンド `user.<名前>` になり、パレット・キー割り当て・メニューから呼べる。
 * 実行すると、開いているタスクのワークツリーで新しいターミナルのタブを開き、`command` を流す
 */
export interface UserCommand {
  /**
   * ターミナルで流すコマンド行。例: `"pnpm test"`
   */
  command: string;
  /**
   * 使うプロファイル（profiles のキー）。省略すると default_profile
   */
  profile?: string | null;
  /**
   * パレットに出す名前。省略するとキーの名前
   */
  title?: string | null;
  /**
   * 実行できる条件（when 式。キー割り当てとパレットで見る）
   */
  when?: string | null;
}
/**
 * 新しいターミナルで起動するもの（タブ列の ⌄ →「新しいターミナル」で選ぶ）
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
   * 画面に保持するイベントの上限（セッションごと）。古いものは保存先から読み直す
   */
  max_events_in_memory?: number;
  /**
   * タイムラインの最大幅（px、0 で制限なし）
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
 * worktree
 */
export interface Worktree {
  /**
   * 分岐元の ref
   */
  base_ref?: string;
  /**
   * 未 push のコミットがあれば削除しない
   */
  block_if_unpushed?: boolean;
  /**
   * ブランチ名のテンプレート。変数は root と同じ
   */
  branch_template?: string;
  /**
   * マージ後や対応済みにしたときの、ワークツリーとローカルブランチの片付け
   */
  cleanup?: 'ask' | 'never' | 'auto';
  /**
   * ワークツリー名（置き場所の下のディレクトリ名）のテンプレート。変数は root と同じ
   */
  name_template?: string;
  /**
   * 置き場所（タスク作成の「場所」の初期値）。変数: {repo} {slug} {agent} {date} {issue}
   */
  root?: string;
  setup?: Setup;
  teardown?: Teardown;
}
/**
 * worktree を作った直後の準備
 */
export interface Setup {
  /**
   * worktree の中で順に実行するコマンド
   */
  commands?: string[];
  /**
   * 元のチェックアウトからコピーするファイルの glob。例: `[".env*"]`
   */
  copy?: string[];
  /**
   * シンボリックリンクで共有するディレクトリ。例: `["node_modules"]`
   */
  symlink?: string[];
}
/**
 * ワークツリーを消す前の後片付け（setup の削除時版。例: 動かしているサーバーを止める・一時ファイルを消す）
 */
export interface Teardown {
  /**
   * worktree の中で順に実行するコマンド（`sh -c`）。失敗したらそこで止める（ワークツリーは消す）。例: `["docker compose down"]`
   */
  commands?: string[];
}
