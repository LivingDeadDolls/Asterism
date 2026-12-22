# asterism-command

役割: responsibility（責務の crate）。

## 責務

コマンドの登録簿（ID・説明・処理の対応）、名前空間つきの ID の検査、`when` 式（VS Code と同じ演算子）の読み取りと評価。コマンドの中身は知らない（DESIGN §3.2 の 4）。

## 持ってよい依存

- workspace の crate: `asterism-kernel` だけ
- 外部: `serde_json`、`regex`。I/O は入れない

## 触ってよい範囲

- この crate の中。`when` 式の規則を変えたら、`tests/when-cases.json` を直す。同じファイルを `ui/src/domain/when.test.ts` も読むので、TypeScript の評価器（`ui/src/domain/when.ts`）も合わせて直す
- コマンドの説明の型（`CommandSpec`）とエラーの型は kernel にある。責務の crate はこの crate に依存せずにコマンドを差し出すため
- 引数の検証は受け取る側の serde に任せる。JSON Schema の検証器は入れない
