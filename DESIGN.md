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
| エージェントとの接続 | ACP（Agent Client Protocol）v1 に一本化する。Rust の公式 SDK を使う。v2 で廃止される API には頼らない |
| アダプタ | 設定ファイルに書いた起動コマンドで起動する（例: `npx @agentclientprotocol/claude-agent-acp`）。Node は手元にあるものを使う |
| ACP の client capability | `fs/*` と `terminal/*` は宣言しない。ファイル操作とコマンド実行はエージェント自身に任せる |
| PTY | worktree ごとのシェル専用。エージェントの TUI は表示しない |
| アプリを閉じたとき | エージェントも一緒に止める。次回は `session/load` で会話を再開する。常駐プロセスは作らない |
| 承認 | タイムライン内の承認カード、サイドバーのバッジ、macOS の通知で知らせる。既定のモードは Supervised。`allow_always` を覚えるのはエージェント側 |
| Diff | レビュー画面は worktree のベースに対する `git diff`。ツールカードは ACP の `diff` を使う。ターン単位の差分は作らない |
| 永続化 | SQLite に、プロジェクト・worktree・セッション・`session/update` イベント（追記のみ）・承認履歴を保存する |
| worktree | 置き場所は `~/.asterism/worktrees/<repo>/<task>`、ブランチ名は `asterism/<slug>`。セットアップは `.asterism.toml` に書く。削除は確認を取ってから行い、未 push のコミットがあれば止める |
| 画面 | タブと分割で組む型（Orca 寄り）。タブの種類は Chat / Diff / Terminal（と Preview）。左にタスクのサイドバー、右にエクスプローラー・ソース管理・サイドチャット・サブエージェントを切り替えるパネル。設定はポップアップ（後ろをぼかして暗くする） |
| ブラウザ（エージェント用） | Asterism には入れない。Playwright / Chrome DevTools / Cua などの MCP サーバーを、ACP のセッションを作るときにエージェントへ渡す。Asterism は MCP サーバーの設定（起動コマンド・引数・環境変数、エージェントごとの有効化）を持つだけ。設定の項目はまだない |
| ブラウザ（人が見るプレビュー） | v0.1 に入れる。「Preview」タブとして、Tauri の子 WebView（OS 標準の WKWebView）で開発中のアプリ（localhost）を表示する。ブラウザは同梱しない。子 WebView の API（`Window::add_child`）は Tauri の `unstable` feature が必要。まだ作っていない |
| 別ウィンドウ | タスクのカードを右クリックして「新しいウィンドウで開く」を選ぶと、そのタスクの作業画面（タブ一式と右パネル）だけを、サイドバーのない別ウィンドウに出す（VS Code の「エディターを新しいウィンドウに移動」に近い）。ウィンドウはタスクごとに 1 つ。別ウィンドウにあるタスクはメインでは開かず、カードを押しても ⌘1〜⌘9 でも、そのウィンドウを前に出す。カードには別ウィンドウの印を出し、ウィンドウを閉じたら消す |
| CLI | 状態の持ち主は Rust の core。GUI（Tauri）と CLI（`asterism` コマンド）は、どちらも core につなぐ側にする（Orca と同じ形）。core は GUI のプロセスの中で動かし、起動中はローカルのソケットで CLI からの操作を受け付ける。設定の読み書き・検証・スキーマの出力など、アプリなしでできるものは CLI 単体で動く。常駐プロセスは作らない（core を独立したプロセスにして SSH 先でも動かす形は、後から足せる） |
| リポジトリ | 1 つのリポジトリの中で crate を分ける。目的は責務の分離と、変更の影響範囲を閉じ込めること。境界は機械に守らせる（CI で依存の向きを検査する、CLI と ADE の約束は `asterism-protocol` だけにする、crate ごとに AGENTS.md を置く） |
| 作る順番 | MCP サーバーの設定を先に作り、Preview タブはその後 |
| git init | Asterism から git init したら、続けて空の最初のコミット（`Initial commit`）を作る。設定 `project.initial_commit` で切れる。git なしのプロジェクトでは、タスク作成の「場所」欄を出さない |
| 対応済みにする | タスクのカードのチェックで対応済みにする。そのとき「片付けない / ワークツリーだけ削除 / ワークツリーとローカルブランチを削除」から選べる（ブランチはワークツリーで使っている間は消せないため、この 3 つ）。設定 `worktree.cleanup` が ask なら「片付けない」、auto なら「両方削除」を初めから選び、never なら聞かずに対応済みにする |
| タブの名前 | Terminal は起動したコマンド名（claude など）かプロファイル名（zsh など）。同じ名前が重なったら「zsh 2」のように番号を付ける。PTY ができたら、前面で動いているコマンド名に追従させる |
| 作文ツール（Writing Tools） | チャットの入力欄だけ残し、ほかでは切りたい。ただし今は手段がない（§9） |
| バージョン | リリースまでは v0.1。この文書に書いた機能は、すべてリリース前に作る範囲 |

Round 4 の Q2〜Q4（アーキテクチャ、境界の強制、設定の仕組み）は、ユーザーが明示的に回答しなかったため、推奨案を採用した。

## 3. アーキテクチャ（ヘキサゴナル / Ports & Adapters）

守るルールは [AGENTS.md](AGENTS.md) にある。

```
crates/
  asterism-domain      純粋なドメイン（承認ルールの評価、階層 Layer）。I/O なし
  asterism-config      設定のモデル・階層の合成・検証・JSON Schema。I/O なし
  asterism-config-fs   設定の adapter（ファイルの読み書き、toml_edit での書き戻し、ファイル監視）
  asterism-repo-fs     リポジトリの中身を読む adapter（いまはアイコンの検出だけ）
src-tauri/             組み立て（composition root）と Tauri コマンドだけ
ui/src/
  domain/              型と純粋関数（設定の型は JSON Schema から生成する）
  ports/               interface（ConfigPort、AgentPort など）
  adapters/            ports の実装（tauri / fake / browser）
  app/                 組み立てと状態（store）
  features/            画面。ports だけを使う
  components/          見た目だけの共有部品（アイコンなど）
```

- 依存は外側から内側への一方向に限る。Rust 側の向きはコンパイラが、フロント側は dependency-cruiser が強制する。
- `@tauri-apps/*`（api と plugin）を import してよいのは `ui/src/adapters/tauri/` だけ。
- 実装が増えたら `asterism-adapter-{acp,git,sqlite,pty}` を追加する。空の crate は先に作らない。
- フロントの設定の型は、Rust が出力した JSON Schema から生成する（`ui/scripts/gen-config-types.mjs`）。IPC の型を作る `tauri-specta` は、まだ Tauri v2 用が rc（2026-12 時点で `2.0.0-rc.30`）なので、バックエンドに着手するときに採否を決める。

## 4. 設定の仕組み

- 形式は TOML。コメントを書けて、手で編集しやすい。
- 階層は 4 つ。後のものが前のものを上書きする。

  | 階層 | 場所 |
  |---|---|
  | 既定値 | Rust のコード |
  | グローバル | `~/.asterism/config.toml` |
  | リポジトリ | `<repo>/.asterism.toml` |
  | タスク | `~/.asterism/tasks/<repo>/<task>.toml` |

  タスク階層の置き場所は仮決め（§9 の未決事項 1）。
- 合成は TOML のテーブルのまま行い、キーごとに「どの階層の値か」を記録する。設定画面ではその記録を表示する。
- 配列は後の階層が丸ごと置き換える。例外は `approval.rules` と `keybindings.bindings` で、全階層の分を連結する。
- 検証では、壊れた値と不明なキーだけを捨てて警告に出し、残りは使う。
- 設定画面とファイル編集は同じ TOML ファイルを読み書きする。書き戻しは `toml_edit` を使い、コメントと書式を残す。書き込みは一時ファイルを作ってから rename する。
- ファイル監視でホットリロードする。監視するのはディレクトリ単位（エディタは rename で保存するため）。アプリ自身が書き込んだ変更は内容のハッシュで見分けて無視する。
- JSON Schema は `cargo run -p asterism-config --bin export-schema` で出力する。taplo などのエディタで補完が効く。
- シークレットは設定ファイルに書かない。値に `keychain:<名前>` と書いて、macOS のキーチェーンを参照する（実装はバックエンド着手時）。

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

評価は次の順で行う。実装は `asterism-domain/src/approval/evaluate.rs` の純粋関数。

1. グローバル階層の `locked = true` の deny に一致したら拒否する。下の階層のルールでは外せない。
2. タスク → リポジトリ → グローバルの順に見て、最初に一致したルールの action を採用する。
3. どれにも一致しなければ、承認モードで決める。

   | モード | 判定 |
   |---|---|
   | supervised | ask |
   | auto_accept_edits | edit なら allow、それ以外は ask |
   | full_access | allow |

一致の判定には次の規則がある。

- `paths` は、allow のときはすべての location が glob に一致する必要がある。deny と ask は 1 つでも一致すればよい。
- **allow は、シェルの制御記号（`&&` `||` `;` `|` `` ` `` `$(` `>` `<` と改行）を含むコマンドには一致しない**。`npm test*` が `npm test && rm -rf ~` に一致する事故を防ぐため。deny と ask は、制御記号を含むコマンドにも一致する。
- `command` を指定したルールは、コマンドを持たない要求には一致しない。

## 6. カスタマイズ性（Orca / T3 Code を上回る点）

既存ツールの設定を棚卸しした結果、どれにもなかった、または弱かった点を、すべて設定のスキーマに入れる。

| # | 既存ツールの弱点 | Asterism の設定 | モックでの状態 |
|---|---|---|---|
| 1 | 承認がプリセットしかない | `approval.rules`（§5） | 評価まで実装済み |
| 2 | タスク単位で上書きできない | 4 つ目の階層（タスク） | 実装済み |
| 3 | イベントにユーザーのフックを付けられない | `hooks` | スキーマと画面のみ |
| 4 | 通知を条件で分けられない | `notifications.rules` | スキーマと画面のみ |
| 5 | worktree の命名にテンプレートがない | `worktree.root` / `name_template` / `branch_template` | タスク作成の初期値に使う |
| 6 | ホットリロードとスキーマ公開が揃っていない | ファイル監視 + JSON Schema | 実装済み |
| 7 | 外部の diff ツールを使えない | `diff.external_tool` | スキーマと画面のみ |
| 8 | ACP の mode / model の既定値を宣言できない | `agents.profiles.<名前>.default_mode` など | スキーマと画面のみ |
| 9 | レイアウトを宣言できない | `layout.default` / `layout.presets` | 実装済み |
| 10 | 設定と状態が混ざっている | 設定は TOML だけ。状態は SQLite（モックでは localStorage） | 実装済み |
| — | キーバインド | `keybindings.bindings`（`when` 式あり、階層ごとに連結） | 実装済み |
| — | テーマ | `appearance`（CSS 変数とユーザー CSS） | CSS 変数は実装済み。`custom_css` はスキーマのみ |

カテゴリは appearance / keybindings / layout / project / agents / approval / worktree / notifications / terminal / diff / hooks / timeline。

## 7. 軽さ

- 計測の対象は Asterism 本体（Rust と WebView のプロセス群）だけ。ACP のアダプタとエージェントの CLI は含めない。
- 目標は次の 3 つ。
  - アイドル時の RSS 合計が 150MB 以下
  - 起動から操作できるまで 1 秒以内
  - 5 体が並列でストリームを流しても描画が詰まらない
- フロントに保持するイベントはセッションごとに最新 N 件まで（`timeline.max_events_in_memory`）。それより古いものは SQLite から必要なときに読む。
- Diff は、表示しているファイルの分だけ計算する。
- xterm.js は DOM で描画する。WKWebView では WebGL の描画が壊れる既知の問題（xterm.js #5816）があるため。

## 8. モック（現状）

- Tauri の殻の上で動き、設定だけは本物を使う。エージェント・タスク・Diff・ターミナルはフロントの fake adapter が返す。
- 承認の判定は本物。偽エージェントの権限要求は、Rust の `approval_decide` で設定のルールを使って評価する。
- 本番の構成から簡略化しているところ:
  - Diff は自前の簡易描画（`@pierre/diffs` への差し替えはシンタックスハイライトが必要になったとき）
  - レイアウトの保存先は localStorage（SQLite の adapter ができたら差し替え）
  - タスクとリポジトリは固定のデモデータ（`~/.asterism/demo/`）
- 同じフロントはブラウザでも開ける。その場合、設定は既定値を読むだけで、保存はできない。
- 確認したいことは次の 2 つ。
  - ターミナルのタブで日本語 IME が使えるか。韓国語 IME では入力が落ちる不具合がある（xterm.js #6284）
  - 5 タスクを並列でストリーミングしたときに描画が滑らかか

## 9. 未決事項

1. **タスク階層の設定の置き場所。** 仮決めは `~/.asterism/tasks/<repo>/<task>.toml`。worktree の中に置くと、エージェントがその設定を書き換えられてしまう。
2. **リポジトリの `.asterism.toml` を信頼するかどうか。** clone してきたリポジトリに、allow ルールやセットアップのコマンドが書かれていると、それだけで実行が自動で承認される。初めて読むときに確認ダイアログを出すか、リポジトリ階層では allow を無効にするかを決める必要がある。
3. **承認ルールの `command` の抜き出し方。** ACP の `rawInput` の形式はエージェントごとに違う。アダプタごとの抜き出し方を決めるには、実物を確かめる必要がある。
4. **ACP v2 への移行時期。**
5. **`tauri-specta` を採用するかどうか。**（§3）
6. **承認ルールの `paths` を照合する前に、パスをどう正規化するか。** ACP の `locations` が絶対パスで届くと、相対パスで書いた glob（`src/**`）には一致しない。worktree からの相対パスに直してから照合する必要がある。なお `..` を含むパスには、すでに allow を一致させないようにしている。
7. **作文ツール（Writing Tools）を切る手段。** 入力欄ごとに切る HTML 属性は見つからない（`writingsuggestions` は入力候補の機能で、作文ツールとは別）。WebView 全体なら `WKWebViewConfiguration.writingToolsBehavior = .none` で切れるが、これは WebView を作る前に設定する必要がある。Tauri 2 / wry 0.58 にはその設定項目がない。wry に設定項目が入るのを待つか、パッチを当てるかを決める。
