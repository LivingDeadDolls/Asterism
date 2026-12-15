//! CLI（とプラグイン）と ADE の間の約束（DESIGN §3.2 の 6）。要求と答えの型、版番号、ソケットの場所、
//! 1 行 1 JSON の送り受け。core の中身は見せない（core には依存しない）。

pub mod client;
pub mod frame_io;
pub mod message;
pub mod server;
pub mod socket_path;
