# Asterism 設計書

個人開発向けの軽量な ADE（Agent Development Environment）。git worktree 単位でタスクを隔離し、複数の AI エージェントを並列に動かす。

この文書は、2026-12-15 の設計インタビュー（Round 1〜5）で確定した内容の最終版である。途中で撤回された案は載せていない。

## 1. ゴール

| 柱 | 中身 |
|---|---|
| 軽さ | Electron を使わず、OS 標準の WebView で動かす。数値目標は §7 |
| 使い勝手 | タスクごとに git worktree を作って隔離し、エージェントを並列に動かす |
| UI/UX | 思考とツール呼び出しのストリーム、承認カード、行単位の Diff、タブと分割で組めるレイアウト |
| カスタマイズ性 | Orca と T3 Code を上回る。設定でどこまで変えられるかは §6 |

## 2. 確定した方針

| 項目 | 決定 |
|---|---|
| 対象 | macOS のみ、自分専用（public リポジトリ、MIT） |
| 土台 | Tauri v2（WKWebView）+ Svelte 5 + Tailwind |
| エージェントとの接続 | **既定は TUI。** エージェントの CLI（`claude`・`codex` など）を、そのタスクのターミナルのタブでそのまま動かす。Asterism は、起動時にエージェントのフック（Claude Code の `--settings` で渡す `PermissionRequest`・`PreToolUse`（Asterism の deny だけを返す）・`Stop`・`Notification` など。利用者の設定ファイルは書き換えない）と、端末に出る合図（OSC 9 / OSC 777 / ベル）で、承認待ち・ターンの終わりを知る。チャット（ACP v1、Rust の公式 SDK）の実装は残すが、表示は後でプラグインにする（2026-12-16、利用者の決定で変更。前は「ACP に一本化」） |
| アダプタ（チャット） | 設定ファイルに書いた起動コマンドで起動する（例: `npx @agentclientprotocol/claude-agent-acp`）。Node は手元にあるものを使う |
| ACP の client capability | `fs/*` と `terminal/*` は宣言しない。ファイル操作とコマンド実行はエージェント自身に任せる |
| PTY | worktree ごとのシェルと、エージェントの TUI（2026-12-16 変更。前は「シェル専用。エージェントの TUI は表示しない」） |
| アプリを閉じたとき | エージェントも一緒に止める。チャットは次回 `session/load` で会話を再開する。TUI は、ターミナルの出力の末尾とエージェントのセッションを残し、次に開いたときにタブと出力を戻して「再開」（続きから・分岐して）を出す。押すまでエージェントは動かさない（2026-12-16、利用者の決定。§9-8）。入力待ちのまま使われていない TUI のエージェントも同じ形で止める（休止。設定 `terminal.hibernate_after_minutes`）。常駐プロセスは作らない |
| 承認 | サイドバーのバッジと macOS の通知で知らせる（チャットではタイムライン内の承認カードも）。既定のモードは Supervised。TUI では、起動時に差し込んだフックが Asterism の承認ルール（§5）で allow / deny を返し、決まらないものはエージェント自身の確認に任せる。エージェントの権限のモードは、Asterism の承認モードに合わせて起動時に渡す。`allow_always` を覚えるのはエージェント側 |
| Diff | レビュー画面は worktree のベースに対する `git diff`。ツールカードは ACP の `diff` を使う。ターン単位の差分は作らない |
| Diff の色 | 自前の描画に highlight.js（必要な言語だけ、遅延読み込み）で色を付ける。hunk ごとに変更前・変更後の側をまとめて色を付けて行に割り戻す。4000 行・1 行 1000 文字を超えるものは色なし |
| ソース管理 | コミットのメッセージは、設定 `scm.commit_message.command`（既定 `claude -p --model haiku --tools "" --strict-mcp-config --no-session-persistence`）に、指示と縮めた差分を標準入力で渡して作る（コミットはしない。秘密を含みやすいファイルと、承認ルールの deny のパスの中身は渡さない）。競合は `scm.status` の `conflicts`・`operation` に出し、`scm.resolve`・`scm.abort`・`scm.continue` で解決する。片方を捨てる操作と中止は確認してから行い、競合が残っている間の全部コミットは断る |
| エディタ | エクスプローラーの右クリック（設定 `layout.menus.explorer_context`）から外部のエディタで開く。設定 `editor.command`（`{path}` は絶対パス、書かなければ末尾に足す）があればタスクのターミナルの新しいタブで動かし、無ければ macOS の既定のアプリで開く。新しいファイル・フォルダ・名前の変更は `scm.create`・`scm.rename`（作業ツリーの外と `.git` を断り、上書きしない）、削除はゴミ箱へ |
| サブエージェント | ターミナルで動く Claude Code のフック（SubagentStart・SubagentStop、Agent / Task ツールの PreToolUse・PostToolUse、SessionEnd）から、ターミナルごとに一覧（種類・説明・始まりと終わり・状態・最後の発言・記録の場所。上限 50、セッションが変わったら空）を持ち、`terminal.list` の各行で返す。変わったら `terminal-subagents` を配る。記録は `agentHistory.subagentTranscript` で `subagents/agent-*.jsonl` だけを読む。知らせの無いエージェントは空 |
| エージェントの一覧 | アクティビティバー（窓の左端の縦のアイコンの列。受信箱の上）とコマンド `agents.open`。全タスクのターミナルのエージェントを、承認待ち → 作業中 → 入力待ちの順に、タスク・エージェント・状態・経過時間で出し、押すとそのタブへ移る |
| メニューバー | トレイのアイコン（`appearance.tray`、既定 true）に承認待ちの数と一覧（ターミナルと会話）、開く・終了。数え直すのは状態・承認・設定が変わったときだけ（§7） |
| クラッシュ | `<ASTERISM_HOME>/crashes/<UTC 日時>-<出どころ>.txt`（出どころは rust か ui）に書くだけで、外へは送らない（版・OS・メッセージ 1000 文字まで・バックトレース）。次に起動したとき、増えた分を受信箱で知らせる |
| 自動更新 | GitHub Releases の `latest.json` と Tauri の updater。`plugins.updater` に公開鍵と取りに行く先があるビルドだけ確かめる（リリース用の `src-tauri/tauri.updater.conf.json` を `--config` で重ねる）。手順は docs/release.md |
| 音声入力 | 作らない。macOS の音声入力に任せる |
| 半透明と背景画像 | 設定 `appearance.translucency`（`enabled`・`opacity`・`image`・`image_opacity`・`image_blur`）。ウィンドウはいつも透明で作り、オンのときだけ macOS のすりガラス（effects の sidebar）を付ける。色の変数は変えず、透けさせる面（サイドバー・タブ列・右パネル・ターミナル・空のワークスペース）だけを `color-mix` で半透明にし、メニュー・ダイアログ・ポップアップは不透明のまま。半透明のターミナルは DOM で描く（addon-webgl の薄い文字の問題が直るまで）。背景画像は Asterism のホームの `backgrounds/` に中身から決めた名前でコピーし、設定にはファイル名だけを書く（古い画像は消さない） |
| 永続化 | SQLite に、プロジェクト・worktree・セッション・`session/update` イベント（追記のみ）・承認履歴を保存する |
| worktree | 置き場所は `~/.asterism/worktrees/<repo>/<task>`、ブランチ名は `asterism/<slug>`。セットアップは `.asterism.toml` に書く。削除は確認を取ってから行い、未 push のコミットがあれば止める |
| 画面 | タブと分割で組む型（Orca 寄り）。タブの種類は Terminal（エージェントの TUI もここ）/ Diff / Preview（Chat は後でプラグイン）。左にタスクのサイドバー、右にエクスプローラー・ソース管理・サイドチャット・サブエージェントを切り替えるパネル。設定はポップアップ（後ろをぼかして暗くする）。設定画面はグローバルの値だけを読み書きし（左に分類、右に日本語の名前と説明の行。細かい項目は「今の値 ＞」で下の画面へ）、リポジトリごとの値はプロジェクトの「⋯」から開く「プロジェクトの設定」で変える。そこにはスキーマで `x-project` の印を付けた項目と、そのリポジトリで値を決めている項目だけを並べる（「プロジェクト」の分類はここにだけ出す）。タスクの階層は画面から書かない |
| ブラウザ（エージェント用） | Asterism には入れない。Playwright / Chrome DevTools / Cua などの MCP サーバーを、ACP のセッションを作るとき（チャット）と、ターミナルで起動するとき（Claude Code は `--mcp-config` の JSON、Codex は `-c mcp_servers.<名前>`）にエージェントへ渡す。設定は `mcp.servers`（起動コマンド・引数・環境変数、`agents` でエージェントごとの有効化、`enabled`） |
| ブラウザ（人が見るプレビュー） | v0.1 に入れる。「Preview」タブとして、Tauri の子 WebView（OS 標準の WKWebView）で開発中のアプリ（localhost）を表示する。ブラウザは同梱しない。子 WebView の API（`Window::add_child`）は Tauri の `unstable` feature が必要。まだ作っていない |
| 別ウィンドウ | タスクのカードを右クリックして「新しいウィンドウで開く」を選ぶと、そのタスクの作業画面（タブ一式と右パネル）だけを、サイドバーのない別ウィンドウに出す（VS Code の「エディターを新しいウィンドウに移動」に近い）。ウィンドウはタスクごとに 1 つ。別ウィンドウにあるタスクはメインでは開かず、カードを押しても ⌘1〜⌘9 でも、そのウィンドウを前に出す。カードには別ウィンドウの印を出し、ウィンドウを閉じたら消す |
| CLI | 状態の持ち主は Rust の core。GUI（Tauri）と CLI（`asterism` コマンド）は、どちらも core につなぐ側にする（Orca と同じ形）。core は GUI のプロセスの中で動かし、起動中はローカルのソケットで CLI からの操作を受け付ける。設定の読み書き・検証・スキーマの出力など、アプリなしでできるものは CLI 単体で動く。常駐プロセスは作らない（core を独立したプロセスにして SSH 先でも動かす形は、後から足せる） |
| リポジトリ | 1 つのリポジトリの中で crate を分ける。目的は責務の分離と、変更の影響範囲を閉じ込めること。境界は機械に守らせる（CI で依存の向きを検査する、CLI と ADE の約束は `asterism-protocol` だけにする、crate ごとに AGENTS.md を置く） |
| プラグイン | 将来入れる。仕組みそのものはまだ作らないが、土台は P0 から考慮する（§3.7） |
| エディタ | 入れない。後から足せるように、ファイルを開く操作は 1 つのコマンド（`file.open`、引数はパスと行）にまとめ、開く先（タブの種類）を差し替えられるようにしておく。エクスプローラー・Diff・チャットのツールカードは、このコマンドを呼ぶだけにする |
| リポジトリの設定 | 他人のリポジトリの `.asterism.toml` も信頼する。制限モード（VS Code の Workspace Trust）は作らない。clone してきたリポジトリに書かれた allow ルール・セットアップ・フックも、そのまま効く |
| 作る順番 | MCP サーバーの設定を先に作り、Preview タブはその後 |
| git init | Asterism から git init したら、続けて空の最初のコミット（`Initial commit`）を作る。設定 `project.initial_commit` で切れる。git なしのプロジェクトでは、タスク作成の「場所」欄を出さない |
| 対応済みにする | タスクのカードのチェックで対応済みにする。そのとき「同時に削除するもの」を「削除しない / ワークツリーのみ削除 / ワークツリーとローカルブランチを削除」から選べる（ブランチはワークツリーで使っている間は消せないため、この 3 つ）。設定 `worktree.cleanup` が ask なら「削除しない」、auto なら「ワークツリーとローカルブランチを削除」を初めから選び、never なら聞かずに対応済みにする |
| タブの名前 | Terminal は起動したコマンド名（claude など）かプロファイル名（zsh など）。同じ名前が重なったら「zsh 2」のように番号を付ける。PTY ができたら、前面で動いているコマンド名に追従させる |
| 作文ツール（Writing Tools） | チャットの入力欄だけ残し、ほかでは切りたい。ただし今は手段がない（§9） |
| バージョン | リリースまでは v0.1。この文書に書いた機能は、すべてリリース前に作る範囲 |

Round 4 の Q2〜Q4（アーキテクチャ、境界の強制、設定の仕組み）は、ユーザーが明示的に回答しなかったため、推奨案を採用した。

## 3. アーキテクチャ（ヘキサゴナル / Ports & Adapters + 責務ごとの crate）

守るルールは [AGENTS.md](AGENTS.md) にある。目的は、責務を分けて、変更の影響範囲を閉じ込めること（§2「リポジトリ」）。

### 3.1 Rust の crate 構成

```
asterism-kernel        共通の最小限: ID・イベント・エラーの型だけ。ロジックは持たない
  ↑ どの crate もこれだけは使ってよい
責務の crate（互いに依存しない。I/O なし。自分の port を trait として持つ）
  asterism-task        タスク・プロジェクト・並び順・対応済み
  asterism-worktree    ワークツリーとブランチの作成・状態・片付け
  asterism-scm         ワークツリーのベースに対する差分・状態・コミット・push
  asterism-forge       リポジトリのホスト（GitHub）: PR の作成と状態・Issue の一覧
  asterism-session     エージェントとの会話（ACP のセッション）
  asterism-terminal    ターミナル（PTY）のセッション: タスクとパネルごと、付け直し、前面のコマンド
  asterism-approval    承認の判定
  asterism-config      設定のモデル・階層の合成・検証・JSON Schema（承認ルールの型は approval と同じ形を別に持つ）
  asterism-command     コマンドの登録・引数・when 式
  ↑
adapter の crate（責務の crate の port を実装する。外の世界と話すのはここだけ）
  asterism-adapter-git       git（worktree と scm の port）
  asterism-adapter-sqlite    状態の DB（task・session・worktree の記録）
  asterism-adapter-pty       PTY（portable-pty）
  asterism-adapter-acp       ACP の公式 SDK でエージェントを起動・会話
  asterism-adapter-gh        gh コマンド（forge の port。トークンは持たない）
  asterism-adapter-hooks     フックの run（sh）と webhook（curl）
  asterism-adapter-codex     Codex に、起動の引数で渡すフックの信頼の印を出させる（app-server の hooks/list）
  asterism-adapter-config-fs 設定ファイルの読み書き・監視・テーマ・プロファイル
  asterism-adapter-repo-fs   リポジトリのファイル
  ↑
asterism-core          組み立て役。責務の crate と adapter をつなぎ、イベントを配る。自分ではロジックを持たない
  ↑
asterism-protocol      CLI と ADE の間の約束（ソケットでやり取りする要求と応答の型）。core の中身は見せない
  ↑
asterism-ade（GUI。Tauri。core を中で動かし、ソケットを開く）   asterism-cli（`asterism` コマンド）

検査だけの crate: asterism-boundaries（依存の表と cargo metadata を突き合わせる。cargo test で動く）
```

### 3.2 結合させないための規則

1. **責務の crate は、別の責務の crate に依存しない。** 依存してよいのは `asterism-kernel` だけ。Cargo の依存関係なので、コンパイラが守る。
2. **責務をまたぐ処理はイベントでつなぐ。** 例: タスクを対応済みにする → task が `TaskMarkedDone` を出す → core が worktree に渡す → worktree が片付ける。task は片付けのことを知らない。
3. **外の世界（git・SQLite・PTY・ACP・ファイル）は port の向こうに置く。** port（trait）は、それを使う責務の crate の中に定義する。実装は adapter の crate に置き、依存の向きは常に「adapter → 責務の crate」。
4. **コマンドは責務ごとに登録する。** 各責務の crate が自分のコマンドを提供し、`asterism-command` は中身を知らずに受け取る。コマンドを足しても、触るのはその責務の crate だけ。
5. **公開するものを最小にする。** 既定は `pub(crate)`。外に出すのは port・コマンド・イベントだけ。
6. **CLI と ADE がつながるのは `asterism-protocol` だけ。** CLI は ADE の中身も core の中身も知らない。protocol には版番号を持たせ、互換性のテストを置く。

### 3.3 境界を機械に守らせる

- **依存の表を CI で検査する。** 許した依存の向きを表に書き、`cargo metadata` を見るテストで、表にない依存が入ったら落とす（例: `asterism-cli` の依存に `tauri` が入る、責務の crate どうしが依存する）。
- **crate ごとに AGENTS.md を置く。** その crate の責務、持ってよい依存、触ってよい範囲を書く。エージェントに作業させるときの影響範囲もここで絞る。
- フロント側は dependency-cruiser で同じことを守る（§3.5）。

### 3.4 影響範囲と、実行時の流れの見え方

- **変更の影響範囲**: 責務の crate どうしが依存しないので、ある責務の crate を変えて影響しうるのは、その crate と、それを組み立てる core だけ。コンパイラが保証する。
- **実行時の流れ**: イベントの受け手は、core の 1 か所（イベントと受け手の対応表）にまとめ、テストで固定する。「ある操作をしたら何が起きるか」はそこを見れば分かる。
- **イベントの約束**: イベントの型は kernel に置く。型を変えれば受け手もコンパイルエラーになる。型を変えずに意味（出すタイミングや条件）だけを変えるときは、対応表で受け手を確かめ、受け手のテストも直す。

### 3.5 フロント（ui/src）

```
ui/src/
  domain/              型と純粋関数（設定の型は JSON Schema から生成する）
  ports/               interface（ConfigPort、AgentPort など）
  adapters/            ports の実装（tauri / fake / browser）
  app/                 組み立てと状態（store）
  features/            画面。ports だけを使う。features 同士は import しない（workspace と shell を除く）
  components/          見た目だけの共有部品（アイコンなど）
```

- 依存は外側から内側への一方向に限る。dependency-cruiser が強制する。
- `@tauri-apps/*`（api と plugin）を import してよいのは `ui/src/adapters/tauri/` だけ。
- features の分け方は、Rust の責務の crate とそろえる（タスク・ワークツリー・会話・承認・設定）。どの責務を触ったときにどこまで影響するかを、両側で一致させる。

### 3.6 その他

- 空の crate は先に作らない。必要になったフェーズで作る（PLAN.md）。
- フロントの設定の型は、Rust が出力した JSON Schema から生成する（`ui/scripts/gen-config-types.mjs`）。IPC の型を作る `tauri-specta` は、まだ Tauri v2 用が rc（2026-12 時点で `2.0.0-rc.30`）なので、P1 で採否を決める。

### 3.7 プラグインの土台

プラグインは将来入れる。P0 からは次の形を守り、後から仕組みを足しても core を作り直さずに済むようにする。

- **プラグインは別のプロセスで動かし、`asterism-protocol` でつなぐ。** CLI と同じ口を使う。core の中に他人のコードを読み込まない。プラグインが落ちても core は落ちない。
- **足せるもの（予定）**: コマンド、イベントの受け手、設定のスキーマ（`plugins.<名前>` の下）、パネル（WebView）。
- **P0 で守ること**:
  - コマンドとイベントの登録を、core の中からも protocol 越しの外からも、同じ形でできるようにする。
  - コマンド ID に名前空間を持たせる（`task.markDone`、プラグインは `<名前>.<コマンド>`）。
  - コマンドの引数は JSON Schema で書く。パレット・CLI・プラグインが同じ情報を見る。
  - protocol に版番号を持たせる（§3.2 の 6）。

## 4. 設定の仕組み

- 形式は TOML。コメントを書けて、手で編集しやすい。
- 階層は 4 つ。後のものが前のものを上書きする。

  | 階層 | 場所 |
  |---|---|
  | 既定値 | Rust のコード |
  | グローバル | `~/.asterism/config.toml`（設定プロファイルを選んでいれば `~/.asterism/profiles/<名前>.toml`。選択は `~/.asterism/profiles.toml`） |
  | リポジトリ | `<repo>/.asterism.toml` |
  | タスク | `~/.asterism/tasks/<repo>/<task>.toml` |

  タスク階層の置き場所は仮決め（§9 の未決事項 1）。配色テーマは `~/.asterism/themes/<名前>.toml`。
- 合成は TOML のテーブルのまま行い、キーごとに「どの階層の値か」を記録する。設定画面では、その記録から「値を変えた項目」（行の ↻ で戻せる）と、グローバルの画面で「リポジトリで上書きしている項目」（<プロジェクト> で上書き中の札。押すとそのプロジェクトの設定へ）を出す。項目の日本語の名前はスキーマの title（Rust の `#[schemars(title)]`）に持たせる。
- 配列は後の階層が丸ごと置き換える。例外は `approval.rules` と `keybindings.bindings` で、全階層の分を連結する。
- 検証では、壊れた値と不明なキーだけを捨てて警告に出し、残りは使う。
- 設定画面とファイル編集は同じ TOML ファイルを読み書きする。書き戻しは `toml_edit` を使い、コメントと書式を残す。書き込みは一時ファイルを作ってから rename する。
- ファイル監視でホットリロードする。監視するのはディレクトリ単位（エディタは rename で保存するため）。アプリ自身が書き込んだ変更は内容のハッシュで見分けて無視する。
- JSON Schema は `cargo run -p asterism-config --bin export-schema` で出力する。taplo などのエディタで補完が効く。
- シークレットは設定ファイルに書かない。値に `keychain:<名前>` と書くと、macOS のキーチェーンの汎用パスワード（サービス `asterism`・アカウント `<名前>`）を指す。エージェントと MCP サーバーの環境変数は、起動するときに同梱の CLI（`asterism secret exec`。`<home>/agent-hooks/secret-exec` から呼ぶ）が読んで入れ、値はコマンド行にもファイルにも出さない。webhook の URL も同じ書き方で、送る直前に読む。値は `asterism secret set <名前>` で書く。`keychain:` でない環境変数の値は、ターミナルのコマンド行に載る。

## 5. 承認ルール

```toml
[[approval.rules]]
agent   = "*"          # エージェント名（glob）
kind    = "execute"    # ACP の tool kind（省略すると条件にしない）
command = "npm test*"  # コマンドに対する glob
paths   = ["src/**"]   # locations に対する glob
action  = "allow"      # allow / deny / ask
locked  = false        # true にできるのはグローバルの deny だけ
```

評価は次の順で行う。実装は `crates/asterism-approval/src/evaluate.rs` の純粋関数（設定の型からの詰め替えは `asterism-core` の `approval`）。

1. グローバル階層の `locked = true` の deny に一致したら拒否する。下の階層のルールでは外せない。
2. タスク → リポジトリ → グローバルの順に見て、最初に一致したルールの action を採用する。
3. どれにも一致しなければ、承認モードで決める。

   | モード | 判定 |
   |---|---|
   | supervised | ask |
   | auto_accept_edits | edit なら allow（作業フォルダの外のパスを含むときは ask）、それ以外は ask |
   | full_access | allow |

一致の判定には次の規則がある。

- `paths` は、allow のときはすべての location が glob に一致する必要がある。deny と ask は 1 つでも一致すればよい。deny と ask の `xxx/**` は、フォルダ `xxx` 自身への要求（中を読む・探す）にも一致する。allow は広げない。
- **allow は、シェルの制御記号（`&&` `||` `;` `|` `` ` `` `$(` `=(` `>` `<` と改行・`\r`）を含むコマンドには一致しない**。`npm test*` が `npm test && rm -rf ~` に一致する事故を防ぐため。deny と ask は、制御記号を含むコマンドにも一致する。
- `command` を指定したルールは、コマンドを持たない要求には一致しない。

## 6. カスタマイズ性（Orca / T3 Code を上回る点）

既存ツールの設定を棚卸しした結果、どれにもなかった、または弱かった点を、すべて設定のスキーマに入れる。

| # | 既存ツールの弱点 | Asterism の設定 | モックでの状態 |
|---|---|---|---|
| 1 | 承認がプリセットしかない | `approval.rules`（§5） | 評価まで実装済み |
| 2 | タスク単位で上書きできない | 4 つ目の階層（タスク） | 実装済み |
| 3 | イベントにユーザーのフックを付けられない | `hooks` | 実装済み（チャットの会話のイベント） |
| 4 | 通知を条件で分けられない | `notifications.rules` | 実装済み（チャットの会話のイベント） |
| 5 | worktree の命名にテンプレートがない | `worktree.root` / `name_template` / `branch_template` | タスク作成の初期値に使う |
| 6 | ホットリロードとスキーマ公開が揃っていない | ファイル監視 + JSON Schema | 実装済み |
| 7 | 外部の diff ツールを使えない | `diff.external_tool` | 実装済み |
| 8 | ACP の mode / model の既定値を宣言できない | `agents.profiles.<名前>.default_mode` など | スキーマと画面のみ |
| 9 | レイアウトを宣言できない | `layout.default` / `layout.presets` | 実装済み |
| 10 | 設定と状態が混ざっている | 設定は TOML だけ。状態は SQLite（モックでは localStorage） | 実装済み |
| — | キーバインド | `keybindings.bindings`（`when` 式あり、階層ごとに連結） | 実装済み |
| — | テーマ | `appearance`（CSS 変数とユーザー CSS）、`appearance.color_theme`・`theme_overrides`・`file_icons`（`themes/<名前>.toml`） | 実装済み |
| — | 画面の部品 | `layout.menus`（`tab_new`・`task_context`・`project_context`・`toolbar`）、`layout.sidebar`（`width`）、`layout.right_panel.views`、`appearance.task_card_meta`、`terminal.tab_title` | 実装済み |
| — | ユーザーコマンド | `terminal.commands`（新しいターミナルのタブで流す） | 実装済み |
| — | エージェント別の上書き | `agents.profiles.<名前>.overrides`（4 階層の後ろに同じ順で重ねる） | 実装済み |

カテゴリは appearance / keybindings / layout / project / agents / approval / worktree / notifications / terminal / diff / hooks / timeline。

## 7. 軽さ

- 計測の対象は Asterism 本体（Rust と WebView のプロセス群）だけ。ACP のアダプタとエージェントの CLI は含めない。
- 目標は次の 3 つ。
  - アイドル時の phys_footprint の合計が 150MB 以下（macOS がアプリの使用量として数える値。RSS の合計は共有ライブラリを重ねて数えるので使わない。2026-12-16、利用者の決定で RSS 合計から変更）
  - 起動から操作できるまで 1 秒以内
  - 5 体が並列でストリームを流しても描画が詰まらない
- フロントに保持するイベントはセッションごとに最新 N 件まで（`timeline.max_events_in_memory`）。それより古いものは SQLite から必要なときに読む。
- Diff は、表示しているファイルの分だけ計算する。
- xterm.js は WebGL で描画する（2026-12-16 変更。前は DOM）。ブロック文字・罫線を xterm.js が自分で描くので、行の間にすき間が出ない（DOM ではフォントの字形を使うため、Claude Code のキャラクターなどが崩れた）。Orca も同じ形。WKWebView で WebGL の描画が壊れる問題（xterm.js #5816、macOS 26.5 beta の Safari で報告）は、この変更のときの Mac では起きなかった。WebGL が使えない・途中で失われたときは DOM に戻す。

## 8. モック（現状）

- 2026-12-16 時点。状態の持ち主は Rust の core（タスク・プロジェクト・並び順・対応済み・配置・会話の記録・ワークツリーの記録は SQLite）。CLI（`asterism`）からソケットで操作できる。
- 本物: 設定、承認の判定、ワークツリー（git）、ターミナル（PTY）、ワークツリーを持つタスクの Diff・ソース管理・ファイル一覧（git）、PR と Issue（`gh`）、チャットの会話（ACP）、フック、通知、Preview タブ、ターミナルの Claude Code のサブエージェント。
- 見本（fake adapter）のまま: 最初から入っている見本のタスクの会話・Diff・ソース管理・サブエージェント、ワークツリーを持たないタスクの Diff・ソース管理・ファイル一覧。
- 本番の構成から簡略化しているところ:
  - 見本のリポジトリ（`~/.asterism/demo/`）
- 同じフロントはブラウザでも開ける。その場合、設定は既定値を読むだけで、保存はできない。core は偽物（`FakeCoreAdapter`）。
- 確認したいことは次の 2 つ。
  - ターミナルのタブで日本語 IME が使えるか。韓国語 IME では入力が落ちる不具合がある（xterm.js #6284）
  - 5 タスクを並列でストリーミングしたときに描画が滑らかか

## 9. 未決事項

1. **タスク階層の設定の置き場所。** 仮決めは `~/.asterism/tasks/<repo>/<task>.toml`。worktree の中に置くと、エージェントがその設定を書き換えられてしまう。
2. ~~リポジトリの `.asterism.toml` を信頼するかどうか。~~ 決定: 信頼する（§2「リポジトリの設定」）。
3. **承認ルールの `command` の抜き出し方。** ACP の `rawInput` の形式はエージェントごとに違う。アダプタごとの抜き出し方を決めるには、実物を確かめる必要がある。
4. **ACP v2 への移行時期。**
5. **`tauri-specta` を採用するかどうか。**（§3.6、PLAN の P1 で決める）
6. **承認ルールの `paths` を照合する前に、パスをどう正規化するか。** ACP の `locations` が絶対パスで届くと、相対パスで書いた glob（`src/**`）には一致しない。worktree からの相対パスに直してから照合する必要がある。なお `..` を含むパスには、すでに allow を一致させないようにしている。
7. **作文ツール（Writing Tools）を切る手段。** 入力欄ごとに切る HTML 属性は見つからない（`writingsuggestions` は入力候補の機能で、作文ツールとは別）。WebView 全体なら `WKWebViewConfiguration.writingToolsBehavior = .none` で切れるが、これは WebView を作る前に設定する必要がある。Tauri 2 / wry 0.58 にはその設定項目がない。wry に設定項目が入るのを待つか、パッチを当てるかを決める。
8. ~~TUI のエージェントの再開の仕方。~~ 決定: 出力を戻して「再開」ボタンを出す。押したら `claude --resume <id>`・`codex resume <id>` で続きから（分岐は `--fork-session`・`codex fork`）。セッション ID は Claude Code はフックの `session_id`、Codex はセッションのファイル（`~/.codex/sessions`）から（§2「アプリを閉じたとき」、2026-12-16）。
9. **端末の合図 OSC 7501 の使い方。** Codex は `state=working|idle|blocked:kind=permission|clear` を自分から送る（2026-12-16 に実物で確かめた）。Claude Code は端末に問い合わせ（`7501;?`）、答えがあるときだけ送る。問い合わせへの答え方は未確認。
