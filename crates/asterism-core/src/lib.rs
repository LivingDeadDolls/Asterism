//! 組み立て役（DESIGN §3.1）。責務の crate と adapter をつなぎ、イベントを配る。ロジックは持たない。

pub mod core;
pub mod dispatch;
pub mod routes;
