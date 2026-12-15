# asterism-task

役割: responsibility（責務の crate）。

## 責務

タスクの一覧・並び順・対応済み。状態はメモリだけ（保存は P1 の `asterism-adapter-sqlite`）。自分のコマンド（`task.*`）を `commands::specs` と `commands::run` で差し出し、変化はイベント（kernel の `Event`）で知らせる。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ。`asterism-command` にも依存しない（組み立ては core）
- 外部: `serde`、`serde_json`、`schemars`。I/O は入れない

## 触ってよい範囲

- この crate の中。コマンドを足したら `specs` と `run` の両方に足す（テストが、すべての説明が実行できることを確かめる）
- 片付け（ワークツリーの削除）はこの crate の仕事ではない。`TaskMarkedDone` に `Cleanup` を載せるだけ
- slug の規則は `ui/src/domain/slug.ts` と同じにする
