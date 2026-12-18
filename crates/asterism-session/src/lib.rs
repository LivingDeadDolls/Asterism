//! エージェントとの会話（DESIGN §3.1）。今はセッションごとの追記だけの記録（`session/update` に当たる出力・利用者の発言・
//! 承認への答え）を持つ。I/O を持たない。保存は port（`log::SessionLog`）の向こう。
//! ACP のセッション（起動・送信・権限・`session/load`）の持ち主は `conversations`。エージェントそのものは port（`agent`）の向こう。

pub mod agent;
pub mod agent_commands;
pub mod commands;
pub mod conversations;
pub mod log;

#[cfg(test)]
mod conversations_tests;
