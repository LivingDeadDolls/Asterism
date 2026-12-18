# asterism-boundaries

役割: tool（開発用の道具）。

## 責務

依存の表（`boundaries.toml`）と `cargo metadata` を突き合わせ、許していない依存の向きが入ったら `cargo test` を落とす（DESIGN §3.3）。

## 持ってよい依存

- workspace の crate: なし（本体の crate に依存しない）
- 外部: `serde`、`serde_json`、`toml`

## 触ってよい範囲

- 新しい crate を作ったら `boundaries.toml` に役割と uses を足す。uses を足すときは、役割の規則（roles）に合っているかを先に見る
- 例外（exceptions）を増やすときは、理由を表のコメントに書き、`tests/workspace.rs` の固定値も直す
