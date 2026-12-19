//! リポジトリをホストするサービス（GitHub）とのやり取り: PR の作成と状態、Issue の一覧（PLAN P6）。
//! 責務の crate（I/O なし）。サービスは port（`forge::Forge`）越しに呼ぶ。実装は asterism-adapter-gh（`gh` コマンド）。

pub mod commands;
pub mod forge;
pub mod issue_ref;
