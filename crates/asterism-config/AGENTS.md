# asterism-config

役割: responsibility（責務の crate）。

## 責務

設定のモデル、4 階層の合成、検証（壊れた値と不明なキーを警告にして捨てる）、JSON Schema の出力（DESIGN §4）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ。ほかの責務の crate への依存は足さない。承認ルールの型（`model/approval.rs`）は、判定の crate（`asterism-approval`）と同じ形のものをここにも持つ（K3 の案 A）。形を変えるときは両方を直す（`asterism-core` の `tests/approval.rs` が、2 つのスキーマが同じことを確かめる）
- 外部: `serde`、`serde_json`、`schemars`、`toml`、`globset`（承認ルールの glob が書けるかの検証だけ）。ファイルの読み書きと監視はしない（`asterism-adapter-config-fs` の仕事）

## 触ってよい範囲

- この crate の中。スキーマを変えたら `cargo run -p asterism-config --bin export-schema -- ui/src/domain/config` と `pnpm gen:config-types` を回す
- `bin/export-schema` は CI が使うので名前を変えない
