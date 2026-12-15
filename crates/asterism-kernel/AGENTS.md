# asterism-kernel

役割: kernel（`crates/asterism-boundaries/boundaries.toml`）。

## 責務

どの crate も使ってよい共通の最小限。ID・イベント・エラーの型と、設定の階層（`Layer`）だけを置く。

## 持ってよい依存

- workspace の crate: なし
- 外部: `serde`、`schemars` だけ。I/O（fs、tauri、DB、非同期ランタイム）は入れない

## 触ってよい範囲

- 型を足す・変えるのはよい。ロジック（判定・変換・状態）は書かない。書きたくなったら、それは責務の crate の仕事
- イベントの型を変えると受け手がコンパイルエラーになる。意味だけを変えるときは `asterism-core` の対応表で受け手を確かめる（DESIGN §3.4）
