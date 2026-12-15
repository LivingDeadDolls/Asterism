//! どの crate も使ってよい共通の最小限（ID・イベント・エラー・コマンドの説明の型）。ロジックは持たない。

pub mod command;
pub mod error;
pub mod event;
pub mod id;
pub mod layer;
