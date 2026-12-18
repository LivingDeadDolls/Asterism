# asterism-approval

役割: responsibility（責務の crate）。

## 責務

エージェントの権限要求（`PermissionRequest`）に、承認ルールと承認モードで答える（DESIGN §5）。純粋関数だけ。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ。ほかの責務の crate には依存しない
- 外部: `serde_json`（権限の要求の `rawInput` からコマンドを取り出す `extract`）、`serde`、`schemars`、`globset`。I/O は入れない

## 触ってよい範囲

- この crate の中だけ。評価の順番や一致の規則を変えたら、DESIGN §5 と `evaluate.rs` のテストを合わせる
- 判定を使う側（今は `asterism-core` の `approval::decide`。設定の型をこの crate の型に詰め替えて `evaluate` を呼ぶ）は、この crate の公開している型と `evaluate` だけを見る。ルールの型を変えたら、`asterism-config` の `model/approval.rs` も同じ形に直す
