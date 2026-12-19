//! ターミナル（PTY）のセッション: タスクとパネルごとのシェルの持ち主、出力の末尾、前面のコマンド（DESIGN §2「PTY」）。
//! PTY そのものは port（`pty::Pty`）越しに呼ぶ。実装は asterism-adapter-pty。

pub mod agent;
mod approval_screen;
pub mod commands;
pub mod env;
pub mod pty;
pub mod saved;
pub mod signals;
pub mod subagents;
pub mod terminals;

#[cfg(test)]
mod tests;
