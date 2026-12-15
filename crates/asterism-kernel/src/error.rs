use serde::{Deserialize, Serialize};

/// コマンドが失敗した理由。CLI と画面にそのまま出せる文にする。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// そのコマンド ID は登録されていない
    NotFound,
    /// 引数が引数のスキーマに合わない
    InvalidArgs,
    /// `when` が成り立たないので実行できない
    Disabled,
    /// 実行したが失敗した（対象がない、など）
    Failed,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CommandError {}
