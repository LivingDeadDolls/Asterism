# asterism-cli

役割: cli。バイナリの名前は `asterism`。

## 責務

`asterism` コマンド。`status`・`commands [--json]`・`run <コマンド ID> [引数]` は、起動中のアプリへソケット（asterism-protocol）でつなぐ。`config get / set / validate / schema` はアプリなしで、設定の crate を直接使う。`secret exec / set` はアプリなしで、キーチェーン（asterism-adapter-macos）を読み書きする。

## 持ってよい依存

- workspace の crate: `asterism-kernel`、`asterism-protocol`、`asterism-config`、`asterism-adapter-config-fs`、`asterism-adapter-macos`
- `asterism-core`・`asterism-ade`・tauri には依存しない（依存の表が推移的にも禁止している）。アプリの中身は protocol 越しにだけ見る

## 触ってよい範囲

- 終了コード（`exit.rs`）を変えない: 0 成功 / 1 コマンドの失敗・設定の警告 / 2 使い方の誤り / 3 アプリが起動していない。スクリプトとエージェントが頼る
- サブコマンドを足したら `usage.rs` の説明と `tests/cli.rs` を足す
- 手で試すときは必ず `ASTERISM_HOME` を一時ディレクトリに向ける（`config set` が実物の `~/.asterism` に書くため）
