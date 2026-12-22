use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::CommandError;

/// コマンドの説明。パレット・キー割り当て・CLI・プラグインが同じものを見る（DESIGN §3.7）。
/// 責務の crate は asterism-command に依存せず、この型で自分のコマンドを差し出す。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandSpec {
    /// 名前空間つきの ID。例: `task.markDone`（プラグインは `<名前>.<コマンド>`）
    pub id: String,
    /// パレットに出す名前
    pub title: String,
    /// 引数の JSON Schema（引数を取らないコマンドは `{"type":"object"}`）
    pub args: Value,
    /// 実行できる条件（`when` 式）。省略すると常に実行できる
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// パレットに出さない（ほかの仕組みから呼ぶためのもの）
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
}

/// コマンドの実行結果。成功なら JSON の値（何も返さないなら null）。
pub type CommandOutcome = Result<Value, CommandError>;
