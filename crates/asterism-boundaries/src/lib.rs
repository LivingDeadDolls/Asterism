//! crate の依存の向きを、表（`boundaries.toml`）と `cargo metadata` で検査する（DESIGN §3.3）。
//! 本体のコードからは使わない。検査は tests/ が動かす。

pub mod check;
pub mod graph;
pub mod table;
