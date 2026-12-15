# 夜間作業ログ（PLAN P0）

2026-12-15 の夜から翌朝まで、確認を取らずに PLAN.md の P0 を進めた記録。パスは `~/...` で書く。

## 0. 始める前

- 変更前の main（95e042d）でチェック一式が通ることを確かめた: `cargo fmt --check` / `clippy -D warnings` / `cargo test` / スキーマの再生成で差分なし / `pnpm check` / `pnpm depcruise` / `pnpm test` / `pnpm build`。
- 毎コミット前のチェックは、ユーザー指定のものに CI と同じ「スキーマと TS 型の再生成で差分が出ないこと」と `pnpm build` を足して回す。
- 画面での確認のため、`ASTERISM_HOME` を一時ディレクトリに向けて `pnpm tauri dev` で起動した（実物の `~/.asterism` には触らない）。
  - 事実: ウィンドウは出たが、cua-driver が `screen_locked`（画面がロックされている、またはスクリーンセーバー）を返し、アクセシビリティの木も操作も取れなかった。スクリーンショットは真っ黒な枠だけ。
  - 各段の終わりにもう一度試す。ロックが続く間は、同じフロントをブラウザ（vite の dev サーバー + Playwright）で開いて、フロントの挙動だけを確かめる。この場合、設定は既定値、Tauri の adapter は使われない（DESIGN §8）。

## 仮決め

（決定ではない。朝に決めてほしいもの。各項目に理由と別の案を書く）

- **K1. `src-tauri` のディレクトリは動かさず、crate 名だけ `asterism-ade` にした**（lib 名 `asterism_ade`）。
  - 理由: PLAN は「名前を変える」とだけ書いている。ディレクトリを動かすと tauri CLI の探索・`tauri.conf.json` の相対パス・CI に波及し、動きを変えない 1 段目の範囲を超える。
  - 別の案: `crates/asterism-ade/` に移す（crates/* にそろう）。
- **K2. 依存の表は `crates/asterism-boundaries/boundaries.toml` に置き、検査は同じ crate の `cargo test` にした。**
  - 表は「役割（kernel / responsibility / adapter / core / protocol / ade / cli / tool）ごとの規則」と「crate ごとの uses（直接依存してよい workspace の crate の全部）」の 2 段。uses にない依存、役割の規則に反する依存、推移的に入った禁止の外部 crate（例: 責務の crate に tauri・notify・trash）、表にない crate を落とす。
  - 理由: CI は `cargo test --workspace` をすでに回しているので、別の仕組みを足さずに済む。
  - 別の案: `cargo-deny` の bans、xtask。
- **K3. `asterism-config` → `asterism-approval` の依存を、1 段目だけ名前付きの例外として表に書いた。**
  - 事実: 設定のモデル（`model/approval.rs`）が承認ルールの型を持ち、`rules.rs` が glob の検証を、`snapshot.rs` の `decide` が判定を呼んでいる。そのまま移すと DESIGN §3.2 の 1（責務の crate どうしは依存しない）に反する。
  - 理由: 1 段目は動きを変えない引っ越しに限るため。例外が 1 本だけであることはテストで固定した。
  - 判定（`decide`）を core に移しても、`Config` のモデルが `ApprovalRule` / `ApprovalMode` を型として持ち、JSON Schema の生成にも使うので、依存は残る。今夜は例外のまま残した。**朝に決めてほしい**:
    - 案 A: config に同じ形の型を複製し、core で承認の型に詰め替える（スキーマは変わらない。型が 2 か所になる）
    - 案 B: 承認ルールの部分スキーマを approval が出し、config のスキーマ生成時に core（か export-schema）で合成する（型は 1 か所。スキーマ生成が複雑になる）
    - 案 C: 例外として認める（DESIGN §3.2 の 1 に但し書きを足す）
    - 避けた案: 承認の型を kernel に置く（§3.1「ID・イベント・エラーの型だけ」に合わない）。

- **K4. コマンドの説明の型（`CommandSpec`）とエラーの型（`CommandError`）を kernel に置いた。**
  - 理由: DESIGN §3.2 の 4（各責務の crate が自分のコマンドを提供し、asterism-command は中身を知らずに受け取る）と 1（責務の crate どうしは依存しない）を両立するには、task などが asterism-command に依存せずにコマンドを差し出す必要がある。§3.1 の kernel は「ID・イベント・エラーの型」で、コマンドの説明は約束の型なのでここに含めた。
  - 責務の crate の差し出し方は `specs() -> Vec<CommandSpec>` と `run(状態, id, 引数の JSON) -> (結果の JSON, イベント)`。登録簿への載せ替えは core が行う。
  - 別の案: asterism-command を「kernel に近い特別な crate」として、責務の crate からの依存を許す（表に役割を 1 つ足す）。
- **K5. `when` 式の、VS Code の文書に書かれていない部分を次のように決めた**（文書で確かめたこと: 演算子の一覧、`!` > `&&` > `||` の優先順位、右辺は文脈から引かない値で、空白を含むなら `'...'`、`=~` のフラグ i・s・m・u と無視する g・y、`in` は配列の要素かオブジェクトのキー）。
  - 比較（`==` `!=` `>` など、`=~`、`in`）は 1 つの項で、`!` より強い。`!a == b` は `!(a == b)`。
  - 右辺の引用符なしの `true` / `false` は真偽値、それ以外は文字列。文脈の数値 1 と右辺の `1` は等しい。
  - キーだけの項は JavaScript の真偽（null・false・0・空文字が偽）。キーがない・型が合わない比較は偽。ただし `!=` と `not in` は真。
  - `>` などは、両辺を数値として読めなければ偽。比較演算子の前後の空白は必須にしていない（VS Code は必須）。
  - 読めない式は、評価では偽（キー割り当てが暴発しないように）、登録時は誤り。
  - `=~` は Rust の `regex` と JS の `RegExp` で書ける範囲が違う（後読み・後方参照は JS だけ）。共有の期待値には両方で書ける式だけを入れた。
  - Rust（`crates/asterism-command/src/when/`）と TS（`ui/src/domain/when.ts`）の 2 つを持つ。キー入力のたびに同期で評価する必要があるため。期待値は `crates/asterism-command/tests/when-cases.json` を両方のテストが読む。
- **K6. 引数の検証は、受け取る crate が型つきの struct に serde で読むこと（`deny_unknown_fields`）にした。** JSON Schema は schemars で出すが、説明（パレット・CLI・プラグイン向け）にだけ使う。
  - 別の案: `jsonschema` crate でスキーマに対して検証する（依存が大きい）。

- **K7. slug は画面が作って `task.add` の `slug` で渡し、重なりの解消だけを core（asterism-task）で行う。** Rust 側の `slugify`（CLI から slug なしで足したときに使う）は NFKC をかけない。
  - 理由: NFKC のために依存（`unicode-normalization`）を足すほどではない。画面からの経路は TS の slugify（NFKC あり）を使うので、差が出るのは CLI で全角英数だけの名前を付けたときだけ（`task` になる）。
  - 渡された slug は英小文字・数字・`-` だけを許す（`/` や `@repo` で ID が衝突しないように）。
  - 別の案: `unicode-normalization` を足して Rust でも NFKC をかける。

- **K8. コマンドの `when` は、キー割り当てとパレットでだけ見る。** ボタン・メニュー・CLI・ほかのコマンドから直接実行するときは見ない（VS Code の `executeCommand` と同じ）。Rust の登録簿も同じにし、`ErrorCode::Disabled` を消した（`enabled(id, ctx)` で問い合わせる）。
  - 理由: 承認カードの「許可」はサイドチャットのセッションにも使うので、今のタスクの `approvalPending` で止められると押せなくなる。CLI は画面の文脈を持たないので、`when: activeTask && taskDone` のような式で CLI からの `task.reopen` が止まってしまう。
  - 別の案: 直接実行でも `when` を見て、ボタン側に専用のコマンドを用意する。
- **K9. P0 で core が持つのは、タスクの並び順と対応済みと ID の一覧だけ。** エージェント・起動の条件・Issue などの付帯情報は画面（TaskStore の `details`）に残した。タスクの出どころは今の fake の adapter で、各ウィンドウが起動時に `task.seed`（知らないものだけを足す）で core に載せる。core のイベントが来たら、各ウィンドウが `task.list` を取り直して丸ごと置き換える。
  - 理由: advisor の助言（PLAN P0 が「対応済み」と並べ替えを core のコマンドにしているので、画面の `doneIds` を正にはできない）。付帯情報とプロジェクトの一覧まで移すのは P1（SQLite）の範囲。
  - CLI で足したタスクは、付帯情報がないので既定のエージェントで組み立てて出す（プロジェクトが一覧にないものは出さない）。画面での確認はしていない。
  - 別の案: P0 では core の状態と画面の状態を別々に持ち、P1 でまとめる。
- **K10. 対応済みにする操作は ID を 2 つに分けた。** core の `task.markDone {task, cleanup}`（片付けは聞かない。パレットには出さない）と、画面の `task.confirmDone {task?}`（片付けの確認を出し、最後に `task.markDone` を呼ぶ）。片付け（偽のワークツリーの削除）は画面側で先に済ませ、失敗したら対応済みにしない（今までの動きを保つ）。
  - 別の案: ID を 1 つにして、core の `TaskMarkedDone` の受け手（P3 の worktree）で片付ける。そのときは確認を出す場所を別に考える必要がある。
- **K11. core のコマンドを画面から呼ぶとき、引数 `task` を省いたら今開いているタスクを入れる**（中継の `app/core-commands.ts`）。パレットも同じ規則で「必須の引数が埋まる」と見なす。CLI では省けない（必須）。
- **K12. `file.open {path, line?}` の既定の開く先は Diff タブ。** そのファイルの差分の位置へ動かし、差分がなければ「差分がありません（エディタはまだないので、ここでは開けません）」と出す。開く先は `app/file-openers.ts` で名前つきで差し替えられる（`use(name)`）。設定の項目はまだ作っていない。
  - 別の案: OS の既定のアプリで開く（`open` コマンド。Rust 側に口が要る）、`editor.command`（PLAN Q3 の A）を設定に足す。
- **K13. 旧い形のコマンド ID（`task.focus.3`、`layout.apply.<名前>`）は、実行時に ID と引数へ読み替える**（`domain/command.ts` の `legacyCommand`）。既定のキー割り当ては新しい形（`task.focus` + `{ index = 3 }`）に変えた。実物の `config.toml` に旧い ID が残っていても動く。
  - 別の案: 設定の読み込み時に警告を出して読み替える（設定画面に出る）。
- **K14. 既定のキー割り当てを足した**: ⌘⇧P（`palette.commands`）、⌘P（`palette.tasks`、`!taskWindow`）、⌘K ⌘S（設定のキーバインド）。⌘1〜⌘9 に `when = "!taskWindow"` を付けた（今までは別ウィンドウでは `task.focus.*` を登録しないことで同じ動きにしていた）。
- **K15. タブの × は今までどおり確認なしで閉じる**（`tab.close {force: true}`）。キー・パレット・タブ一覧から閉じるときは、動いている途中なら確認を出す。
  - 推測: × でも確認を出すほうが一貫するが、動きを変えるので決めてほしい。
- **K16. ブラウザ用の偽の core（`adapters/fake/FakeCoreAdapter.ts`）は、Rust の asterism-task と同じ動きを TS でもう一度書いた。** 画面がロックされている間、画面の確認がブラウザでしかできないため。ずれは、Rust が書き出す `ui/src/domain/core-commands.json` を偽の core のテストが読み、全 ID を実装していること・同じ動き（並べ替え・slug の検査・重なり）をテストで固定して止める。
- **K17. 2 段のキーの 1 打目の後、3 秒で待ちを解く。** マウスを押す・ウィンドウからフォーカスが外れる、でも解く。VS Code は時間では解かないが、日本語入力の 1 打目を奪わないようにするため。

- **K18. ソケットの送り受け（`serve` / `call`）も `asterism-protocol` に置いた。** 要求を core の呼び出しに変える部分だけを ade に置いた。
  - 理由: 「CLI と ADE がつながるのは protocol だけ」（§3.2 の 6）が文字どおり保て、往復のテストを 1 つの crate で書ける。
  - 別の案: `asterism-adapter-socket` のような別の crate にする（protocol は型だけにする）。
- **K19. protocol 越しのコマンドとイベントの登録（プラグイン）は作っていない。** `Frame` をどちらの側からも要求とイベントを出せる形にしただけ。core 側の登録は、外からも中と同じ形（`ID + JSON → JSON` の処理）で載せられるようにしてある（テストあり）。DESIGN §3.7「仕組みはまだ作らない」に合わせた。
- **K20. 画面のコマンド（パレットを開く、タブを閉じるなど）は CLI から呼べない。** CLI が呼べるのは core のコマンドだけ（PLAN P0「core のコマンドは asterism run でも実行できる」）。
  - 別の案: 画面が自分のコマンドを core に外から登録し、core が `core-event` のように画面へ転送して答えを待つ（プラグインの仕組みと同じ形になる）。
- **K21. `asterism commands` はアプリが起動していないと使えない**（core の一覧はアプリの中にあるため）。`config` だけがアプリなしで動く。
  - 別の案: ビルド時に書き出した `core-commands.json` を CLI に埋め込み、アプリなしでも一覧を出す。

## 朝に直してほしい文書の箇所

- DESIGN.md §5「実装は `asterism-domain/src/approval/evaluate.rs` の純粋関数」→ 今は `crates/asterism-approval/src/evaluate.rs`。DESIGN の文面は決定を含むので書き換えていない。

## 段ごとの記録

### 1 段目: crate の引っ越しと境界の検査（動きは変えない）

- `asterism-domain` を分けた: `Layer` → `asterism-kernel`、承認 → `asterism-approval`。`asterism-config-fs` → `asterism-adapter-config-fs`、`asterism-repo-fs` → `asterism-adapter-repo-fs`。`src-tauri` の crate 名 → `asterism-ade`。すべて `git mv` で履歴を残した。
- 依存の表の検査（K2）。検査そのものの単体テスト（責務どうしの依存、uses に書いても役割で禁止、推移的な tauri、表にない crate・使っていない uses）に加え、実物の workspace でも一度赤くなるのを確かめた: `asterism-approval` に `asterism-adapter-repo-fs` を足すと「uses にない依存」と「trash が推移的に入っている」で落ちる（コミットはしていない）。
- crate ごとの AGENTS.md（kernel・approval・config・adapter-config-fs・adapter-repo-fs・boundaries・src-tauri）。ルートの AGENTS.md の Rust の依存の行を、表を見るように書き換えた。
- `cargo metadata` は `--locked` で呼ぶ（`--offline` だとキャッシュの薄い CI で、macOS 以外の依存の manifest が無くて落ちうるため）。
- 画面での確認:
  - 事実: `pnpm tauri dev` で `target/debug/asterism-ade` が起動し、ウィンドウ「Asterism」が出た（list_windows で確認）。
  - 事実: cua-driver は `screen_locked` のまま。`caffeinate -u` で画面を起こしても変わらず、スクリーンセーバーのプロセスも無いので、パスワード付きのロックと判断して解除は試していない。中身の描画と操作は確かめられていない。
  - 事実: 同じフロントをブラウザ（Playwright、vite の dev サーバー）で開き、サイドバーにプロジェクト（web-app、cli-tool）とタスクのカードが出ることを見た。ただしブラウザでは fake / static の adapter しか通らないので、Rust しか触っていない 1 段目の確認にはならない。1 段目の証拠は、起動したことと `cargo test` だけ。

### 2 段目: asterism-command・asterism-task・asterism-core

- `asterism-kernel` に `TaskId`、`Event`（TaskAdded / TaskMarkedDone / TaskReopened / TaskOrderChanged）、`Cleanup`、`CommandSpec`、`CommandError` を足した（K4）。
- `asterism-command`: 名前空間つきの ID の検査、登録簿（重複・ID・when の構文を登録時に拒む。`when` が成り立たなければ Disabled）、`when` 式（K5）。
- `asterism-task`: 一覧・並び順・対応済み（メモリ）。コマンド `task.list` / `task.add` / `task.markDone` / `task.reopen` / `task.move` と、画面が手持ちのタスクを載せるための `task.seed`（パレットに出さない。同じものを何度渡しても並び順と対応済みは変わらない）。
- `asterism-core`: 登録簿への載せ替え、イベントと受け手の対応表（`routes.rs`。受け手は今は「購読者」だけ。網羅の match とテストで固定）、外からの登録（core の中と同じ「ID + JSON → JSON」の形）。
- フロントの `when` 評価を `ui/src/domain/when.ts` に置き換えた。今ある割り当て（`approvalPending`、`terminalFocus`）も共有の期待値に入れた。値を import するために tsconfig に `allowImportingTsExtensions`（と `noEmit`）を足した。

### 3 段目: 画面の操作をすべてコマンドにする・2 段のキー・パレット

#### 画面の操作とコマンド ID の表

core のコマンド（Rust の asterism-task が実装し、画面は中継として登録簿に載せる）:

| ID | 中身 | 画面のどこから |
|---|---|---|
| `task.list` | タスクの一覧（hidden ではないが引数なし） | 起動時・イベントのたびに TaskStore が呼ぶ |
| `task.add` | タスクを足す（slug は画面が渡す） | タスク作成のダイアログ |
| `task.markDone` | 対応済みにする（片付けの選択を `cleanup` で受ける） | 対応済みの確認ダイアログ・確認が要らないとき |
| `task.reopen` | 対応済みを取り消す | カードのチェック（対応済みのとき）・右クリックの「元に戻す」 |
| `task.move` | 並べ替え | カードのドラッグ |
| `task.seed` | 手持ちのタスクを載せる（hidden） | 起動時 |

画面のコマンド（TS の登録簿。ID は名前空間つき）:

| ID | 中身 | 画面のどこから |
|---|---|---|
| `settings.open` `{category?}` | 設定を開く | 歯車・「無視した設定」・⌘,・⌘K ⌘S（keybindings）・「ターミナルの設定...」 |
| `settings.openFile` `{layer?}` | 設定ファイル（TOML）を開く | パレット（設定画面の「ファイルを開く」は開いたパスを出すのでダイアログの中のまま） |
| `task.focus` `{index?, task?}` | タスクを開く（別ウィンドウなら前に出す） | カードのクリック・⌘1〜⌘9 |
| `task.new` `{project?}` | タスク作成のダイアログ | プロジェクトの + |
| `task.confirmDone` `{task?}` | 片付けを選んで対応済みにする（確認が要らなければそのまま `task.markDone`） | カードのチェック・右クリック |
| `task.openInNewWindow` `{task?}` | 別ウィンドウで開く | カードの右クリック |
| `project.add` | フォルダを選んで追加（git でなければ確認） | 検索欄の横のフォルダのボタン |
| `project.openWorkspace` `{project?}` | プロジェクトのフォルダそのもので作業する | プロジェクト名 |
| `project.toggleTasks` `{project?, open?}` | タスク一覧の開閉 | ⌄ ボタン・⋯ メニュー |
| `project.toggleDoneTasks` `{project?}` | 「対応済み（件数）」の開閉 | 対応済みの見出し |
| `project.openConfig` `{project?}` | `.asterism.toml` を開く | ⋯ メニュー |
| `project.gitInit` `{project?}` | git init | ⋯ メニュー |
| `project.remove` `{project?}` | 削除の確認ダイアログ | ⋯ メニュー |
| `sidebar.toggle` / `rightPanel.toggle` | サイドバー・右パネルの開閉 | 右上の 2 つのアイコン |
| `rightPanel.show` `{view}` | 右パネルの表示（explorer / scm / sidechat / subagents） | 右パネルの上のアイコン |
| `sidebar.focusSearch` | 検索欄へ | パレット |
| `panel.openChat` / `panel.openDiff` / `panel.openTerminal` `{group?}` | そのタブを開く（あれば前に出す） | ⌘T・⌘⇧D・⌘⇧T・⌄ メニューの Diff |
| `terminal.new` `{group?, profile?, direction?}` | ターミナルをもう 1 つ（分割も） | タブ列の +・⌄ メニュー |
| `tab.close` `{panel?, force?}` | タブを閉じる（動いている途中なら確認） | タブの ×（`force`、今までどおり確認なし）・タブ一覧の × |
| `tab.focus` `{panel}` | タブに切り替える | タブ一覧の行 |
| `layout.reset` / `layout.apply` `{name}` | レイアウト | ⌘⇧L・キー割り当て |
| `approval.allow` / `approval.deny` `{session?, request?}` | 承認待ちに答える | 承認カードのボタン・⌘⏎・⌘⌫ |
| `worktree.remove` / `branch.delete` `{task?}` | ワークツリー・ローカルブランチの削除（確認） | 情報の区画のゴミ箱 |
| `file.open` `{path, line?}` | ファイルを開く（開く先は差し替えられる。既定は Diff タブ） | エクスプローラーのファイル行・ツールカードのファイル名・Diff の見出し |

コマンドにしなかったもの（線引き: 状態を変える操作と、画面を開く・切り替える操作だけをコマンドにする）:

- ダイアログの中のボタン（キャンセル・確定・選択肢）、設定画面の入力欄・ルールとキー割り当ての編集（フォームの中の操作）
- 入力欄そのもの（チャットの送信、検索欄の文字、タスク作成の入力）。送信は入力の中身が要るため
- その場の見た目だけの開閉（情報の区画の開閉、エクスプローラーのフォルダの開閉、設定のカテゴリ）

#### パレット・2 段のキー

- コマンドパレット（⌘⇧P、`palette.commands`）とタスクの切り替え（⌘P、`palette.tasks`）を同じ `components/QuickPick.svelte` で出す。出す行は `domain/palette.ts` の純粋関数で決める: hidden でない・when が成り立つ・必須の引数が埋まる（`task` は今のタスクで埋まる）もの。必須の引数が 1 つで値が決まっている（oneOf / enum）コマンドは値ごとの行にする（例:「右パネルの表示を切り替える: ソース管理」）。割り当てたキーを右端に出す。
- パレットの Enter は、IME の確定（`isComposing`、WebKit の `keyCode 229`）では決めない。
- 2 段のキー（`cmd+k cmd+s` → 設定のキーバインド）。続きを待つほうを優先し、待っている間の 2 打目が割り当てにないキーでも、ほかへは流さない（VS Code と同じ）。

#### 3 段目の画面での確認

- 実物のアプリ（`pnpm tauri dev`）: 起動し、`dev.log` に `panicked` はなかった。cua-driver は `screen_locked` のままで、操作はできなかった。
- ブラウザ（vite + Playwright。偽の core・fake の adapter）で確かめたこと。いずれも期待どおりだった:
  - ⌘2 で 2 番目のタスク（「一覧画面に CSV エクスポートを付けて」）に切り替わる
  - ⌘⏎ で承認待ち（`.env.local` の edit）が消え、次の承認待ち（`src/export/csv.ts`）に進む。承認カードの「許可」ボタンでも消える
  - ⌘K ⌘S で設定が「keybindings キーバインド」のカテゴリで開く
  - カードのチェック → 片付けの 3 択のダイアログ → 「対応済みにする」で「対応済み（1）」ができる（偽の core を通る）
  - プロジェクトの + でタスク作成のダイアログ、⌄ でタスク一覧の開閉
  - エクスプローラーのファイル（favicon.svg）を押す → Diff タブが開き、「差分がありません」の知らせが出る。ツールカードのファイル名（src/auth/callback.ts）を押す → Diff タブのそのファイルの差分へ
  - 右パネルの表示の切り替え、サイドバーの開閉、タブの × で Terminal タブが閉じる
  - ⌘⇧P で 32 行のパレットが開き、割り当てたキー（⌘T、⌘⇧P など）が出る。「右 ソース」で絞って Enter → 右パネルがソース管理になる
  - ⌘P で「依存」と打つと「依存パッケージを最新にして cli-tool ⌘4」の 1 行になり、Enter でそのタスクに切り替わる
- 確かめていないこと: 別ウィンドウ（ブラウザ版では開けない）、カードのドラッグでの並べ替え、Tauri の実物の経路（webview → core_run → core-event）、パレットでの日本語 IME の確定（Chromium では再現しないため）

### 4 段目: asterism-protocol と asterism-cli

- `asterism-protocol`: 1 行 1 JSON の `Frame`（`kind` が request / response / event、全部に版番号 `v` と `id`）。要求は `hello` / `commands` / `run`。答えは `hello` / `commands` / `ok` / `commandFailed` / `protocolError`。版の不一致・知らない要求・壊れた JSON は `protocolError` で返し、接続は切らない。std だけの `serve` / `call`（接続ごとにスレッド）。固定の JSON（`tests/frames.json`）で形を固定した。
- ソケットは `<ASTERISM_HOME>/asterism.sock`（パーミッション 0600）。開く前にファイルがあればつないでみて、つながれば別の起動とみなして開かない。つながらなければ古いものとして消す。パスが 103 バイトを超えるときは理由を出して開かない。開けなくてもアプリは落とさない（標準エラーに出すだけ）。
- ade: `socket_handler.rs`（要求 → core の呼び出し。ソケットなしの単体テストあり）と `socket.rs`（起動時に開く）。
- `asterism-cli`（バイナリ名 `asterism`）: `status` / `commands [--json]` / `run <ID> [key=value… | JSON]` / `config get・set（--layer、--repo、--task、--unset）・validate・schema`。終了コードは 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない。ビルドしたバイナリを偽のソケットに当てるテストがある。
- 依存の表: cli は `asterism-core`・`asterism-ade`・tauri を推移的にも持たない。protocol も core を持たない。

#### 4 段目の確認（CLI はターミナルから実際に叩いた）

`ASTERISM_HOME` を作業ツリーの `target/ah`（ソケットのパスが上限に収まる短い場所）にして `pnpm tauri dev` で起動し、スクラッチパッドのラッパー（必ずこの `ASTERISM_HOME` を付ける）から `target/debug/asterism` を叩いた。

- 起動前: `asterism status` → 「Asterism が起動していません（ソケット: …/target/ah/asterism.sock）」、終了コード 3。
- 起動後: `status` → 「Asterism は起動しています（protocol 1）」、0。
- `run task.list` → 画面が起動時に `task.seed` で載せた 5 件（web-app の 3 件、cli-tool の 2 件）が返った。**画面がロックされていても webview の JS が動き、webview → `core_run` → core の経路が通っている証拠**になった。
- `run task.markDone task=web-app/refactor-api cleanup=worktree` → 0。続く `task.list` で `"done": true`。
- `run task.add project=web-app title="Fix the CLI path"` → `web-app/fix-the-cli-path` が返る。`run task.move task=web-app/fix-the-cli-path to=web-app/fix-login` → 一覧の先頭に来た。
- `run task.reopen task=web-app/nope` → 「タスク `web-app/nope` がない」、1。`run task.add title=x` → 「引数が正しくない: missing field `project`」、1。
- `commands` → 6 件の表。`commands --json` → 引数の JSON Schema つきの配列。
- `config get terminal.font_size` → 12、`config set terminal.font_size 16` → 書いたファイルのパスを出し、`get` が 16 に。`--unset` で 12 に戻る。`config validate` → 「問題はありません」、0。`config get nope.x` → 1。`config schema` → JSON Schema。
- ソケットのファイルは 0600。`dev.log` に `panicked` なし。
- 事実: アプリを kill するとソケットのファイルは残る（`Drop` が走らない）。次の起動では、つながらない古いファイルとして消して開き直す（テストで確かめた）。
- 確かめられなかったこと: CLI で足した・対応済みにしたタスクが、開いている画面に出るか（画面を見られない。イベントで各ウィンドウが `task.list` を取り直す作りにはしてある）。付帯情報のない（CLI で足した）タスクのカードを押したときに落ちないか。推測: どちらも P1 で状態を core に集めるときに確かめるのがよい。

#### 事実: チェック用スクリプトの不具合（自分の作業の誤り）

- 毎コミット前に回していたスクリプト（スクラッチパッドの check.sh）が、`if (run)` の中で `set -e` を使っていたため、途中のコマンドが落ちても最後の `pnpm build` の結果だけで ALL_OK を出していた。コミット e4881ca の後に気づいて `&&` でつなぐ形に直した。
- 直した後に回すと、`cargo clippy` が 1 件（`asterism-command` のテストの `redundant_closure`、dba0c6a で入れたもの）で落ちた。次のコミットで直した。
- 推測: それ以前のコミット（ba58512〜e4881ca）は、fmt は毎回 `cargo fmt --all` をかけてから回し、`cargo test` / `pnpm check` / `pnpm test` / `pnpm depcruise` も途中で個別に回して通っていたので、落ちていたのは上の clippy 1 件だけと考えている。ただし、各コミットの時点で全部を回し直しては確かめていない。
- 生成物（スキーマ・`core-commands.json`）の差分検査は、index と比べるので、生成し直したものを `git add` してから回す。
- サイドバーの幅のドラッグ、プロジェクトのドラッグでの並べ替え（`ui.repoOrder`、保存しない画面の状態）。推測: P1 でプロジェクトの並びを core に持たせるときにコマンドにするのがよい
