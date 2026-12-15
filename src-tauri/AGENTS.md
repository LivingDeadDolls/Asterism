# asterism-ade（ディレクトリは src-tauri）

役割: ade（GUI）。

## 責務

組み立て（composition root）と、Tauri コマンドの薄い窓口だけ。1 コマンド 1 ファイル（`src/commands/`）。

## 持ってよい依存

- workspace の crate: 依存の表（`crates/asterism-boundaries/boundaries.toml`）の uses に書いたもの。`asterism-cli` には依存しない
- 外部: `tauri` とそのプラグイン

## 触ってよい範囲

- ロジックは書かない。判定・変換・状態の操作が要るなら、責務の crate か adapter の crate に書いてここから呼ぶ
- Tauri コマンドを足したら `lib.rs` の `generate_handler!` に足し、フロントは `ui/src/adapters/tauri/` からだけ呼ぶ
