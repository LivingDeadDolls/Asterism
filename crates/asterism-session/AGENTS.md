# asterism-session

役割: responsibility（責務の crate）。

## 責務

エージェントとの会話（DESIGN §3.1）。今は、セッションごとの追記だけの記録（`log::SessionLog`）と、そのコマンド（`session.append` / `session.events` / `session.list`）を持つ。行は「種類（`emit` はエージェントの出力、`user` は利用者の発言、`resolve` は承認への答え）」と中身の JSON で、中身は見ない。承認の履歴は `kind = resolve` の行として読む。

ACP のセッションそのもの（エージェントの起動・`session/load` での再開）は P5 でここに足す。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない（SQLite は asterism-adapter-sqlite の `SqliteSessionLog`）

## 触ってよい範囲

- この crate の中。記録は追記だけにする（書き換え・消去のコマンドを作らない。DESIGN §2「永続化」）
- コマンドを足したら `specs` と `run` の両方に足し、`cargo run -p asterism-core --bin export-commands -- ui/src/domain` と偽の core（`ui/src/adapters/fake/FakeCoreAdapter.ts`）も合わせる
