# asterism-kernel

役割: kernel（`crates/asterism-boundaries/boundaries.toml`）。

## 責務

どの crate も使ってよい共通の最小限。型だけを置く:

- ID: `TaskId`
- イベント: `Event`（責務をまたぐ出来事）、`EventKind`、`TaskSummary`、`Cleanup`
- エラー: `CommandError`、`ErrorCode`
- コマンドの説明: `CommandSpec`、`CommandOutcome`（責務の crate が asterism-command に依存せずに自分のコマンドを差し出すため）
- 設定の階層: `Layer`

## 持ってよい依存

- workspace の crate: なし
- 外部: `serde`、`serde_json`、`schemars` だけ。I/O（fs、tauri、DB、非同期ランタイム）は入れない

## 触ってよい範囲

- 型を足す・変えるのはよい。ロジック（判定・変換・状態）は書かない。書きたくなったら、それは責務の crate の仕事
- イベントの型を変えると受け手がコンパイルエラーになる。意味だけを変えるときは `asterism-core` の対応表（`routes.rs`）で受け手を確かめる（DESIGN §3.4）
- **`CommandSpec`・`CommandError`・`Event` は CLI とのソケット（asterism-protocol）の線に乗る。** 項目や列挙の値を消す・名前を変えるときは、protocol の `VERSION` を上げて `tests/frames.json` を直す
