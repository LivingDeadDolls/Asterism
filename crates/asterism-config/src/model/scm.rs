use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// ソース管理
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Scm {
    #[schemars(title = "コミットメッセージの生成")]
    pub commit_message: CommitMessage,
}

/// ソース管理ビューでコミットメッセージを生成するときの設定です。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct CommitMessage {
    /// メッセージを生成するコマンドです（ワークツリーを作業フォルダにしてシェルで実行します）。指示と差分を標準入力で渡し、標準出力を入力欄に入れます。
    #[schemars(title = "コマンド")]
    pub command: String,
}

impl Default for CommitMessage {
    fn default() -> Self {
        // 小さいモデルで、ツールは使わせない（差分は信頼できない入力。--tools は組み込みのツール、--strict-mcp-config は MCP のツール）。会話の記録も残さない（過去のセッションの一覧に混ざらないように）
        Self { command: r#"claude -p --model haiku --tools "" --strict-mcp-config --no-session-persistence"#.into() }
    }
}
