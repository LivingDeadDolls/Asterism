# asterism-config

役割: responsibility（責務の crate）。

## 責務

設定のモデル、4 階層の合成、検証（壊れた値と不明なキーを警告にして捨てる）、JSON Schema の出力（DESIGN §4）。

## 持ってよい依存

- workspace の crate: `asterism-kernel`。`asterism-approval` は例外として許している（承認ルールの型を設定のモデルとスキーマに使うため。消し方は未決。依存の表のコメント参照）。ほかの責務の crate への依存は足さない
- 外部: `serde`、`serde_json`、`schemars`、`toml`。ファイルの読み書きと監視はしない（`asterism-adapter-config-fs` の仕事）

## 触ってよい範囲

- この crate の中。スキーマを変えたら `cargo run -p asterism-config --bin export-schema -- ui/src/domain/config` と `pnpm gen:config-types` を回す
- `bin/export-schema` は CI が使うので名前を変えない
