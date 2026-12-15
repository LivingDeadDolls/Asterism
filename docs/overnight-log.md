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
