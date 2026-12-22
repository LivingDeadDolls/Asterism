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
- 設定の項目を足したら `#[schemars(title = "…")]` で日本語の名前を付ける（設定画面はキーの代わりにこれを出す。無いと `ui` の `schema.test.ts` が落ちる）。説明は doc コメントに書く。列挙の値の doc コメントは選択肢の名前になる
- プロジェクトの設定（リポジトリの階層）に並べる項目には `extend("x-project" = true)` を付ける（例: `#[schemars(title = "承認の方法", extend("x-project" = true))]`）
- 説明の doc コメントは、1 行目が設定画面にいつも出す文、2 行目以降が「詳しく」で開く補足。キー・TOML の例・引数・when 式の文脈は 2 行目以降に書く。`` `…` `` は画面で等幅になる
- 数値の単位は説明に書かず `extend("x-unit" = "px")` を付ける（欄の横に出る）。列挙の配列で選んだ順番に意味があるもの（表示する順など）は `extend("x-ordered" = true)` を付ける（チェックボックスに ↑↓ が付く）
- 設定画面は項目を定義の順に並べる（`Cargo.toml` の serde_json の `preserve_order` による）。よく使う項目を先に書く
