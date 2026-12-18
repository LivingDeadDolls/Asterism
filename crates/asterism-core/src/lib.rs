//! 組み立て役（DESIGN §3.1）。責務の crate と adapter をつなぎ、イベントを配る。ロジックは持たない。

pub mod approval;
pub mod core;
mod dispatch;
pub mod legacy_demo;
mod routes;

pub use dispatch::Subscriber;
