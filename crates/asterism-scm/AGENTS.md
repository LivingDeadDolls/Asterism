# asterism-scm

役割: responsibility（責務の crate）。

## 責務

ソース管理: ワークツリーのベースに対する差分（`scm.changes`・`scm.diff`）、状態（`scm.status`）、ファイルごとのステージ（`scm.stage`・`scm.unstage`。作業ツリーの外を指すパスは断る）、コミット（`scm.commit`。`amend` で直前のコミットを直す）、push（`scm.push`）、作業ツリーのファイルの一覧（`scm.files`。空のフォルダは末尾に `/` を付ける。エクスプローラー）と、ファイル・フォルダの作成と名前の変更（`scm.create`・`scm.rename`。`files.rs` の port `TreeFiles`。上書きせず、作業ツリーの外・`.git` を指すパスは断る）（PLAN P6）。git の出力の読み取り（`parse`: `-z` の名前の一覧・`status --porcelain=v1 -z`・unified diff）もここで持つ。

比べる先は「ベース（ワークツリーを作ったときの分岐元）と HEAD の分岐点」→ HEAD → 空のツリー（コミットが無いブランチ）の順。まだ git に追加していないファイル（エージェントが作ったばかりのもの）も変更として出す（インデックスは触らない）。

git は port（`git::ScmGit`）越しに呼ぶ。実装は asterism-adapter-git。作業ツリーのパスとベースは呼ぶ側が明示で渡す（タスクやワークツリーの記録は読まない）。

PR と Issue（GitHub）はここに入れない（別の port にする。PLAN P6）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（git・ファイル・プロセスは adapter）

## 触ってよい範囲

- この crate の中。書き換える操作（コミット・push）は、コマンドで明示されたときだけ。force の push はしない
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
