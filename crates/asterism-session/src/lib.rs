//! エージェントとの会話（DESIGN §3.1）。今はセッションごとの追記だけの記録（`session/update` に当たる出力・利用者の発言・
//! 承認への答え）を持つ。I/O を持たない。保存は port（`log::SessionLog`）の向こう。
//! ACP のセッションそのもの（起動・`session/load`）は P5 でここに足す。

pub mod commands;
pub mod log;
