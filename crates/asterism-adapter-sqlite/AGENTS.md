# asterism-adapter-sqlite

役割: adapter。

## 責務

SQLite への保存。責務の crate が持つ保存の port を実装する。今は asterism-task の `TaskRepository`（タスクの並び・対応済み・付帯情報の JSON と、プロジェクト）だけ（表は `tasks`・`projects`・`layouts`・`retired_tasks`（消したタスクの ID）、1 つのトランザクションで書く）、asterism-session の `SessionLog`（表は `session_log`。追記だけ）、asterism-worktree の `RecordStore`（表は `worktrees`。タスクとワークツリーの対応）。表の版は 8。DB のパスは呼び出し側（core を組み立てる ADE）が渡す。この crate は環境変数も HOME も読まない。

## 持ってよい依存

- workspace の crate: `asterism-kernel` と、port を持つ責務の crate（`asterism-task`・`asterism-session`・`asterism-worktree`）
- 外部: `rusqlite`（`bundled` なし。macOS のシステムの SQLite を使う）、`serde_json`（付帯情報の JSON を文字列で持つため）

## 触ってよい範囲

- 表を変えたら `schema.rs` の `VERSION` を上げ、古い版からの手順を `migrate` に足す。知らない（新しい）版の DB は消さず・作り直さずに誤りを返す
- `unwrap` / `expect` を使わない（誤りは `RepositoryError` で返す。アプリはそれを見てメモリだけで続ける）
- 全体を書き直すときは 1 つのトランザクションにする（途中で失敗しても前の内容が残るように）
