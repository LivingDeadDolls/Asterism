# asterism-scm

役割: responsibility（責務の crate）。

## 責務

ソース管理: ワークツリーのベースに対する差分（`scm.changes`・`scm.diff`）、状態（`scm.status`）、ファイルごとのステージ（`scm.stage`・`scm.unstage`。作業ツリーの外を指すパスは断る）、コミット（`scm.commit`。`amend` で直前のコミットを直す。`stagedId`（呼ぶ側が `scm.status` で読んだステージ済みの中身の印。`git diff-index --cached --raw`・HEAD・場所・ブランチを縮めたもの。status は一覧を読む前後で印を比べ、変わっていれば読み直す）が今と違えば断る）、push（`scm.push`）、作業ツリーのファイルの一覧（`scm.files`。空のフォルダは末尾に `/` を付ける。エクスプローラー）と、ファイル・フォルダの作成と名前の変更（`scm.create`・`scm.rename`。`files.rs` の port `TreeFiles`。上書きせず、作業ツリーの外・`.git` を指すパスは断る）（PLAN P6）。git の出力の読み取り（`parse`: `-z` の名前の一覧・`status --porcelain=v1 -z`・unified diff）もここで持つ。

比べる先は「ベース（ワークツリーを作ったときの分岐元）と HEAD の分岐点」→ HEAD → 空のツリー（コミットが無いブランチ）の順。まだ git に追加していないファイル（エージェントが作ったばかりのもの）も変更として出す（インデックスは触らない）。

git は port（`git::ScmGit`）越しに呼ぶ。実装は asterism-adapter-git。作業ツリーのパスとベースは呼ぶ側が明示で渡す（タスクやワークツリーの記録は読まない）。

衝突の解決（`conflicts`: `scm.resolve`・`scm.abort`・`scm.continue`）。衝突したファイルは `scm.status` の `conflicts` に出し、`changes` には入れない。衝突していないファイルを片方の版で上書きしない。衝突が残っている間の全部コミット（`add -A`）は断る。

コミットのメッセージを作る（`commit_message`: `scm.commitMessage`）。ステージ済み（無ければ全部）の差分を縮めて（`--stat` とファイルごとの頭の方）、呼ぶ側が渡したコマンドに標準入力で渡す。コマンドは port（`commit_message::CommandRunner`）越しに動かす。秘密を含みやすいファイル（`SECRET_FILES`）と呼ぶ側が渡した `exclude` の中身は渡さない。コミットはしない。

PR と Issue（GitHub）はここに入れない（別の port にする。PLAN P6）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（git・ファイル・プロセスは adapter）

## 触ってよい範囲

- この crate の中。書き換える操作（コミット・push）は、コマンドで明示されたときだけ。force の push はしない
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
