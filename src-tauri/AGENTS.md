# asterism-ade（ディレクトリは src-tauri）

役割: ade（GUI）。

## 責務

組み立て（composition root）と、Tauri コマンドの薄い窓口だけ。

- `src/commands/`: フロントから呼ぶ窓口。1 コマンド 1 ファイル。`core_commands` / `core_run` は core（asterism-core）への口
- `src/core_events.rs`: core のイベントを全ウィンドウに `core-event` として配る
- `src/socket.rs` と `src/socket_handler.rs`: CLI の口（asterism-protocol のソケット）を開き、要求を core の呼び出しに変える。開けなくてもアプリは落とさない
- `src/tray.rs`: メニューバーのアイコン（承認待ちの数と一覧。設定 `appearance.tray`）
- `src/updater.rs`: 自動更新を使うかの判定（`plugins.updater` に公開鍵と取りに行く先があるときだけ。リリースの手順は `docs/release.md`）
- クラッシュの手元保存: panic hook は `lib.rs` の最初で付け、書くのは asterism-adapter-macos の `crash`
- `src/state.rs`: アプリが生きている間持つもの（設定のパス、core、ファイル監視、ソケット）。core はタスクの状態を `<ASTERISM_HOME>/state.db` に保存する。開けなければメモリだけで続ける

## 持ってよい依存

- workspace の crate: 依存の表（`crates/asterism-boundaries/boundaries.toml`）の uses に書いたもの。`asterism-cli` には依存しない
- 外部: `tauri` とそのプラグイン

## 触ってよい範囲

- ロジックは書かない。判定・変換・状態の操作が要るなら、責務の crate か adapter の crate に書いてここから呼ぶ
- Tauri コマンドを足したら `lib.rs` の `generate_handler!` に足し、フロントは `ui/src/adapters/tauri/` からだけ呼ぶ
- **CLI のサイドカー（`bundle.externalBin`）は `tauri.bundle.conf.json` にだけ書く。** 基本の `tauri.conf.json` に入れると、サイドカーのない checkout で `cargo build` / `cargo test` / `tauri dev` が落ちる。`pnpm tauri build` は `ui/scripts/tauri.mjs` が `--config` で足す
