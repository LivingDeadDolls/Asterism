// 自動生成: ui/scripts/gen-config-types.mjs（手で編集しない）

/**
 * タスクカードの 2 行目に表示する項目
 */
export type CardMeta = 'issue' | 'branch' | 'pr' | 'approval';
export type PanelKind = 'chat' | 'diff' | 'terminal' | 'preview';
/**
 * 右パネルのビュー
 */
export type RightView = 'explorer' | 'scm' | 'sidechat' | 'subagents' | 'sessions' | 'search' | 'ports';
/**
 * 起動するもの（コマンド・新しいターミナル・Diff タブ）です。
 */
export type LauncherKind = 'command' | 'terminal' | 'diff';
export type RuleAction = 'allow' | 'deny' | 'ask';
export type AgentEvent = 'approval_requested' | 'turn_finished' | 'error' | 'any';
export type Channel = 'system' | 'sound' | 'badge';
/**
 * 曜日
 */
export type Weekday = 'mon' | 'tue' | 'wed' | 'thu' | 'fri' | 'sat' | 'sun';

/**
 * Asterism の設定（`~/.asterism/config.toml`、`<repo>/.asterism.toml`、タスク単位の上書き）。
 */
export interface Config {
  appearance?: Appearance;
  keybindings?: Keybindings;
  layout?: Layout;
  project?: Project;
  agents?: Agents;
  mcp?: Mcp;
  approval?: Approval;
  worktree?: Worktree;
  notifications?: Notifications;
  terminal?: Terminal;
  diff?: Diff;
  editor?: Editor;
  scm?: Scm;
  hooks?: Hooks;
  timeline?: Timeline;
  schedules?: Schedules;
}
/**
 * 外観
 */
export interface Appearance {
  theme?: 'system' | 'dark' | 'light';
  /**
   * CSS の色で指定します。
   */
  accent?: string;
  /**
   * 表示密度
   */
  density?: 'compact' | 'comfortable';
  /**
   * UI のフォント
   */
  font_ui?: string;
  /**
   * 等幅フォント
   */
  font_mono?: string;
  font_size?: number;
  ui_zoom?: number;
  /**
   * サイドバーで 1 行に収まらないタスク名の表示方法です。
   */
  task_title_overflow?: 'ellipsis' | 'slide';
  /**
   * タスクカードの 2 行目に、オンにした項目をこの順に表示します。すべてオフにすると 2 行目を表示しません。
   */
  task_card_meta?: CardMeta[];
  /**
   * 空にすると組み込みの配色を使います。
   * `~/.asterism/themes/<名前>.toml` の名前で指定します。
   */
  color_theme?: string | null;
  /**
   * 配色テーマごとに色を上書きします。
   * 名前には配色テーマの名前を指定します。例: `[appearance.theme_overrides.solarized.colors]`
   */
  theme_overrides?: {
    [k: string]: ThemeOverride;
  };
  /**
   * エクスプローラーに表示するファイルアイコンです。
   */
  file_icons?: 'colored' | 'monochrome' | 'none';
  /**
   * CSS 変数を上書きします。配色テーマより優先されます。
   * テーマごとの上書きよりも優先されます。例: `--a-bg=#101418`
   * 変数: `--a-bg`・`--a-panel`・`--a-raised`・`--a-fg`・`--a-muted`・`--a-border`・`--a-warn`・`--a-ok`・`--a-err`・`--a-info`
   */
  colors?: {
    [k: string]: string;
  };
  /**
   * 追加で読み込む CSS ファイル（.css）のパスです。
   * 相対パスは Asterism のホームから、`~/` で始めるとホームフォルダから探します。
   */
  custom_css?: string | null;
  /**
   * メニューバーにアイコンを表示します。承認待ちの数とエージェントの一覧を表示し、クリックするとそのタスクを開きます。
   */
  tray?: boolean;
  translucency?: Translucency;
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
   * 背景の濃さです（0 で透明、1 で不透明）。設定画面では逆向きの「透明度」として表示します。
   */
  opacity?: number;
  /**
   * 背景に表示する画像です。「半透明にする」がオンのときに使います。
   * Asterism のホームの `backgrounds/` にあるファイル名です。空にすると画像を表示しません。
   */
  image?: string | null;
  /**
   * 0% で非表示、100% で元の濃さです。
   * 設定ファイルには 0〜1 で書きます。
   */
  image_opacity?: number;
  /**
   * 画像のぼかしの強さです（px）。
   */
  image_blur?: number;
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
   * 例: `"cmd+shift+t"`。空白で区切ると 2 段階のキー（例: `"cmd+k cmd+s"`）になります。
   */
  key: string;
  /**
   * 実行するコマンド ID です。例: `"panel.openTerminal"`
   */
  command: string;
  /**
   * コマンドに渡す引数です。例: `{ index = 1 }`
   */
  args?: {
    [k: string]: unknown;
  };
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
  /**
   * コマンド「レイアウトを適用」で切り替えます。
   * コマンド ID は `layout.apply`、引数は `{ name = "<名前>" }` です。
   */
  presets?: {
    [k: string]: LayoutPreset1;
  };
  /**
   * タスクごとに最後のレイアウトを記憶し、次に開いたときに元に戻します。
   */
  remember_per_task?: boolean;
  sidebar?: Sidebar;
  right_panel?: RightPanel;
  menus?: Menus;
}
/**
 * タスクを最初に開いたときに開くタブです。既定は Terminal 1 つです。
 * 空にしても、タブが 1 つも無ければ Terminal を 1 つ開きます。例: `main = ["chat"]`、`side = ["diff", "terminal"]`
 */
export interface LayoutPreset {
  main?: PanelKind[];
  /**
   * 分割先に開くタブです。すべてオフにすると分割しません。
   */
  side?: PanelKind[];
  direction?: 'right' | 'below';
  /**
   * 分割先の大きさを、全体に対する割合（0〜1）で指定します。
   */
  side_ratio?: number;
}
/**
 * タスクを開いたときのレイアウトです。
 */
export interface LayoutPreset1 {
  main?: PanelKind[];
  /**
   * 分割先に開くタブです。すべてオフにすると分割しません。
   */
  side?: PanelKind[];
  direction?: 'right' | 'below';
  /**
   * 分割先の大きさを、全体に対する割合（0〜1）で指定します。
   */
  side_ratio?: number;
}
/**
 * タスクの一覧を表示するサイドバーです。
 */
export interface Sidebar {
  /**
   * 既定の幅です。境界をドラッグすると 180〜480 の範囲で変更でき、ダブルクリックするとこの幅に戻ります。
   */
  width?: number;
}
/**
 * 右パネル
 */
export interface RightPanel {
  /**
   * 上部に、オンにしたビューをこの順に並べます。オフにしたビューは表示しません。
   */
  views?: RightView[];
}
/**
 * メニューの項目です。項目はコマンド ID で指定します。
 */
export interface Menus {
  /**
   * タブ列の ⌄ のメニューです。
   * 引数 `group` にはそのタブ列が入ります。
   */
  tab_new?: MenuEntry[];
  /**
   * タブ列の ⌄ の一番上に、この順番でアイコンを横 1 列に並べます（「起動項目のカスタマイズ…」で変更できます）。
   * それぞれコマンド `launch.<id>` になり、パレットとキー割り当てから実行できます。既定では空です。
   */
  launchers?: Launcher[];
  /**
   * タブを右クリックしたときのメニューです。
   * 引数 `group` にはそのタブのタブ列、`panel` にはそのタブが入ります。
   */
  tab_context?: MenuEntry[];
  /**
   * タスクカードを右クリックしたときのメニューです。
   * 引数 `task` と when 式の文脈には、そのカードのタスクが入ります。
   */
  task_context?: MenuEntry[];
  /**
   * プロジェクトの見出しの ⋯ のメニューです。先頭には「対応済み (件数)」が付きます。
   * 引数 `project` にはそのプロジェクトが入ります。
   * when 式の文脈には `projectTasksOpen`（タスク一覧を展開している）・`projectHasRoot`（フォルダがある）・`projectIsGit`・`gitAvailable` が入ります。
   */
  project_context?: MenuEntry[];
  /**
   * エクスプローラーの行を右クリックしたときのメニューです。
   * 引数 `path` にはその行（ワークツリーからの相対パス）が入ります。
   * when 式の文脈には `explorerFolder`（フォルダの行）・`explorerWritable`（実際のワークツリー。サンプルのタスクとブラウザ版では false）が入ります。
   */
  explorer_context?: MenuEntry[];
  /**
   * ウィンドウ右上のパネル切り替えアイコンの左に並べるボタンです。
   * アイコンがあればアイコン、なければ名前を表示します。「展開する引数」を指定した行は、クリックするとメニューを開きます。
   */
  toolbar?: MenuEntry[];
}
/**
 * メニューの 1 行です。`command = "-"` は区切り線になります。
 */
export interface MenuEntry {
  /**
   * 実行するコマンドの ID です。`-` にすると区切り線になります。
   * 例: `terminal.new`
   */
  command: string;
  /**
   * コマンドに渡す引数です。
   * 例: `{ direction = "right" }`
   */
  args?: {
    [k: string]: unknown;
  };
  /**
   * 表示する名前です。省略するとコマンドの名前を使います。
   */
  label?: string | null;
  /**
   * アイコンの名前です（例: `"terminal"`）。不明な名前のときは表示しません。
   */
  icon?: string | null;
  /**
   * 表示する条件を when 式で指定します。条件を満たさないときは行を表示しません。
   */
  when?: string | null;
  /**
   * この引数の候補を 1 つずつ項目にします。
   * 例: `profile`。メニューでは名前を見出しにしてその下に並べ、ツールバーではクリックすると候補のメニューを開きます。
   */
  expand?: string | null;
}
/**
 * タブ列の ⌄ の一番上の列に並べる起動項目です。
 */
export interface Launcher {
  /**
   * コマンド ID `launch.<id>` の後半で、キー割り当てに使います。英数字・`-`・`_` が使えます。
   */
  id: string;
  kind: LauncherKind;
  /**
   * ツールチップとタブに表示する名前です。
   */
  label: string;
  /**
   * kind = command のとき、実行するコマンドと引数です。例: `"claude"`
   */
  command?: string;
  /**
   * kind = command のときのロゴ（プロバイダーの名前: `anthropic`・`openai`・`google`）です。省略するとターミナルのアイコンになります。
   */
  icon?: string | null;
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
}
/**
 * プロジェクト（リポジトリ）
 */
export interface Project {
  /**
   * サイドバーに表示する名前です。省略するとフォルダ名を使います（タスクの ID などに使う名前は変わりません）。
   */
  name?: string | null;
  /**
   * サイドバーに表示するアイコン画像です。プロジェクトのフォルダからの相対パスか絶対パスで指定します。省略した場合（または読めない場合）は、GitHub のオーナーのアバター（git の origin、フォークなら upstream）、プロジェクトのフォルダの favicon・icon・logo の順に探します。
   */
  icon?: string | null;
  /**
   * Issue のあるリポジトリです（`owner/name`）。空にすると Git の origin のリポジトリを使います。
   * GitHub Enterprise なら `host/owner/name` です。新しいタスクで Issue を番号だけでインポートするときはここから読み込み、ほかのリポジトリの Issue をインポートしたときは警告を表示します。
   */
  issue_repo?: string | null;
  /**
   * Asterism から git init したとき、続けて空の最初のコミットを作成します（コミットが無いと、ワークツリーもブランチも作成できないため）。
   */
  initial_commit?: boolean;
}
/**
 * エージェント
 */
export interface Agents {
  /**
   * 新しいタスクで使うエージェントです。
   */
  default?: string;
  /**
   * エージェントごとの起動方法です。
   * 名前がエージェント名になります。
   */
  profiles?: {
    [k: string]: AgentProfile;
  };
  /**
   * 新しいタスクで最初に選択されているエフォートです。
   */
  default_effort?: 'low' | 'medium' | 'high' | 'xhigh' | 'max';
}
/**
 * ACP エージェントの起動方法と既定値です。
 */
export interface AgentProfile {
  /**
   * 表示名
   */
  label?: string;
  /**
   * ロゴの表示に使うプロバイダーです（anthropic / openai / google など）。
   */
  provider?: string | null;
  /**
   * チャットで使う ACP サーバーとして起動するコマンドです。
   */
  command?: string;
  args?: string[];
  /**
   * ターミナルで起動するときのコマンドです（エージェントの CLI をそのまま実行します）。
   */
  terminal_command?: string;
  /**
   * 値に `keychain:<名前>` と書くと、キーチェーンから読み込みます。
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 新しいタスクで選択できるモデルの候補です。
   * ACP の config option `model` に渡します。
   */
  models?: string[];
  /**
   * 空にするとエージェント側の既定を使います。
   */
  default_model?: string | null;
  /**
   * 既定のセッションモードです。
   * ACP の mode id で指定します。
   */
  default_mode?: string | null;
  /**
   * エージェントに渡すその他の設定です。
   * ACP の config option の名前と既定値を指定します。
   */
  config_options?: {
    [k: string]: string;
  };
  enabled?: boolean;
  /**
   * このエージェントのタスクにだけ適用する設定です。
   * VS Code の言語別の設定に相当し、書き方は設定ファイルと同じです。例: `[agents.profiles.codex.overrides.approval] mode = "supervised"`。
   * 4 つの階層を合成した後に、各階層の分を同じ順で重ねます。中の `agents` と `approval.rules` は使えません（ルールは `agent` で絞り込みます）。
   */
  overrides?: {
    [k: string]: unknown;
  };
}
/**
 * エージェントとのセッションを開始するときに、エージェントへ渡す MCP サーバーです。
 */
export interface Mcp {
  /**
   * エージェントとのセッションを開始するときに渡す MCP サーバーです。
   * サーバーの名前ごとに起動方法を指定します。例: `[mcp.servers.playwright] command = "npx"`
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
   * 起動するコマンドです。
   */
  command?: string;
  args?: string[];
  /**
   * 値に `keychain:<名前>` と書くと、サーバーの起動時にキーチェーンから読み込みます。
   * キーチェーンのサービスは asterism、アカウントは <名前> です。保存は `asterism secret set <名前>` で行います。
   */
  env?: {
    [k: string]: string;
  };
  /**
   * 渡す先のエージェントです。空にするとすべてのエージェントに渡します。
   */
  agents?: string[];
  /**
   * オフにすると、どのエージェントにも渡しません。
   */
  enabled?: boolean;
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
   * 全階層を連結し、固定の拒否 → タスク → プロジェクト → グローバルの順に照合します。
   */
  rules?: ApprovalRule[];
  notify_on_request?: boolean;
}
/**
 * `[[approval.rules]]` の 1 件です。省略した条件は、何にでも一致します。
 */
export interface ApprovalRule {
  /**
   * エージェント名の glob です。例: `"claude"`、`"*"`
   */
  agent?: string;
  /**
   * ツールの種類（read / edit / delete / move / search / execute / think / fetch / other）です。省略するとすべての種類に一致します。
   */
  kind?: string | null;
  /**
   * コマンドの glob です。allow は、シェルの制御記号を含むコマンドには一致しません。
   */
  command?: string | null;
  /**
   * 対象パスの glob です。allow はすべてのパスが一致したとき、deny / ask は 1 つでも一致したときに成立します。allow は、省略しても作業フォルダの外のパス（`..` を含むものも）には一致しません。
   */
  paths?: string[];
  action: RuleAction;
  /**
   * グローバル階層の deny にだけ付けられます。付けると、下の階層から上書きできなくなります。
   */
  locked?: boolean;
}
/**
 * ワークツリー
 */
export interface Worktree {
  /**
   * ワークツリーを置くフォルダです。新しいタスクの「場所」の初期値になります。
   * 変数: `{repo}` `{slug}` `{agent}` `{date}` `{issue}`
   */
  root?: string;
  /**
   * ワークツリーのフォルダ名のテンプレートです。変数は「場所」と同じです。
   */
  name_template?: string;
  /**
   * ブランチ名のテンプレートです。変数は「場所」と同じです。
   */
  branch_template?: string;
  /**
   * 新しいブランチの作成元です。
   */
  base_ref?: string;
  setup?: Setup;
  teardown?: Teardown;
  /**
   * マージ後や対応済みにしたときの、ワークツリーとローカルブランチの削除の扱いです。
   */
  cleanup?: 'ask' | 'never' | 'auto';
  /**
   * push していないコミットがあるときは削除しません。
   */
  block_if_unpushed?: boolean;
}
/**
 * ワークツリーを作成した直後に行うセットアップです。
 */
export interface Setup {
  /**
   * プロジェクトのフォルダからコピーするファイルです（glob）。例: `.env*`
   */
  copy?: string[];
  /**
   * シンボリックリンクで共有するフォルダです。例: `node_modules`
   */
  symlink?: string[];
  /**
   * ワークツリーの中で順に実行するコマンドです。
   */
  commands?: string[];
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
   * 上から順に照合し、一致したルールをすべて適用します。
   */
  rules?: NotifyRule[];
}
/**
 * 条件付きの通知のルールです。
 */
export interface NotifyRule {
  event: AgentEvent;
  /**
   * 対象のエージェントです（* が使えます）。
   */
  agent?: string;
  /**
   * 対象のプロジェクトのフォルダ名です（* が使えます）。
   */
  repo?: string;
  channels: Channel[];
  /**
   * 鳴らすサウンドです（ファイルパスか macOS のサウンド名）。
   */
  sound?: string | null;
}
/**
 * ターミナル
 */
export interface Terminal {
  /**
   * ターミナルで起動するシェルやコマンドの一覧です。キーが表示名になります。
   */
  profiles?: {
    [k: string]: TerminalProfile;
  };
  /**
   * + で開くターミナルのプロファイルです。
   */
  default_profile?: string;
  /**
   * 空にすると、外観の「等幅フォント」を使います。
   */
  font_family?: string | null;
  font_size?: number;
  cursor_style?: 'block' | 'bar' | 'underline';
  cursor_blink?: boolean;
  /**
   * 保持する行数です。
   */
  scrollback?: number;
  copy_on_select?: boolean;
  /**
   * エージェントの TUI（claude・codex）が入力待ちのまま、この時間（分）使われなければ休止します。出力とセッションは残り、タブから再開できます。0 にすると休止しません。
   */
  hibernate_after_minutes?: number;
  /**
   * 新しいタブの名前です。`{command}` はコマンド名（無ければプロファイル名）、`{profile}` はプロファイル名になります。
   */
  tab_title?: string;
  /**
   * よく使うコマンドを登録します。パレットとメニューから実行できます。
   * 名前からコマンド ID `user.<名前>` を作り、キー割り当てにも使えます。例: `[terminal.commands.test] command = "pnpm test"`
   */
  commands?: {
    [k: string]: UserCommand;
  };
}
/**
 * 新しいターミナルで起動するシェルやコマンドです（タブ列の ⌄ で選択します）。
 */
export interface TerminalProfile {
  command: string;
  args?: string[];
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
   * パレットに表示する名前です。省略するとキーの名前を使います。
   */
  title?: string | null;
  /**
   * 使用するプロファイルです。空にすると既定のプロファイルを使います。
   */
  profile?: string | null;
  /**
   * 実行できる条件を when 式で指定します。キー割り当てとパレットで使います。
   */
  when?: string | null;
}
/**
 * Diff
 */
export interface Diff {
  style?: 'unified' | 'split';
  ignore_whitespace?: boolean;
  wrap?: boolean;
  /**
   * 変更の前後に表示する行数です。
   */
  context_lines?: number;
  /**
   * 変更のない範囲を折りたたむ
   */
  collapse_unchanged?: boolean;
  /**
   * 外部の差分ツールで開くコマンドです。例: `"difft {left} {right}"`
   */
  external_tool?: string | null;
}
/**
 * エクスプローラーの右クリックメニューから開く、外部のエディタです。
 */
export interface Editor {
  /**
   * ファイルを開くコマンドです（例: `code {path}`）。空にすると既定のアプリで開きます。
   * `{path}` はファイルの絶対パスに置き換わります（書かなければ末尾に追加します）。
   * タスクのターミナルの新しいタブで実行するため、`nvim` などターミナルのエディタも使えます。例: `"code {path}"`・`"cursor"`・`"zed"`。
   * 空のときは macOS の `open` で開きます（ターミナルは開きません）。
   */
  command?: string | null;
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
   * メッセージを生成するコマンドです。ワークツリーで実行し、指示と差分を標準入力で渡して、標準出力を入力欄に入れます。
   */
  command?: string;
}
/**
 * フック
 */
export interface Hooks {
  /**
   * 承認待ち・応答の完了・エラーのときに、コマンドを実行するか Webhook を送ります。
   */
  on?: Hook[];
}
/**
 * エージェントのイベントで実行する処理です。「コマンド」と「Webhook」のどちらか、または両方を指定します。
 */
export interface Hook {
  event: AgentEvent;
  /**
   * 対象のエージェントです（* が使えます）。
   */
  agent?: string;
  /**
   * 対象のプロジェクトのフォルダ名です（* が使えます）。
   */
  repo?: string;
  /**
   * ワークツリーで実行するシェルコマンドです。イベントは環境変数 ASTERISM_EVENT で渡します。
   */
  run?: string | null;
  /**
   * イベントを JSON で POST する URL です。`keychain:<名前>` と書くと、送信時にキーチェーンから読み込みます。
   */
  webhook?: string | null;
  /**
   * コマンドと Webhook のタイムアウトの秒数です。
   */
  timeout_secs?: number;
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
   * 思考の表示
   */
  thoughts?: 'collapsed' | 'expanded' | 'hidden';
  /**
   * ツール呼び出しの表示
   */
  tool_calls?: 'compact' | 'detailed';
  /**
   * タイムラインの最大幅です（px）。0 にすると制限しません。
   */
  max_width?: number;
}
/**
 * 定期実行
 */
export interface Schedules {
  /**
   * 決まった時刻か間隔で新しいタスクを作成し、エージェントに指示を実行させます。アプリを開いている間だけ動きます。
   */
  list?: Schedule[];
}
/**
 * 決まった時刻か間隔で、プロジェクトに新しいタスク（ワークツリー）を作成し、エージェントに指示を実行させます。
 * アプリを開いている間だけ動きます（閉じていた間の分は実行せず、次に開いたときに受信箱に表示します）。
 */
export interface Schedule {
  /**
   * 前回の実行日時を記録するための ID です（英数字・`-`・`_`）。
   */
  id: string;
  /**
   * 作成するタスクの名前の先頭に付けます。
   */
  name: string;
  /**
   * プロジェクトのフォルダの名前です。サイドバーの表示名ではありません。
   */
  project: string;
  /**
   * 使用するエージェントです。
   */
  agent: string;
  prompt: string;
  /**
   * 毎日この時刻（HH:MM、24 時間制）に実行します。「間隔」とどちらか一方を指定します。
   */
  time?: string | null;
  /**
   * 「時刻」で実行する曜日です。すべてオフにすると毎日実行します。
   */
  days?: Weekday[];
  /**
   * この分数ごとに実行します（5 分以上）。「時刻」とどちらか一方を指定します。
   */
  interval_minutes?: number | null;
  /**
   * オフにすると実行しません。
   */
  enabled?: boolean;
}
