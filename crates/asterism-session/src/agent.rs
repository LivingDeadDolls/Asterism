//! エージェント（ACP）の port。実装は asterism-adapter-acp（この crate は I/O を持たない）。

use std::{path::PathBuf, sync::Arc};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 起動するエージェント。
#[derive(Debug, Clone, PartialEq)]
pub struct AgentSpec {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    /// 作業フォルダ（タスクのワークツリー）
    pub cwd: PathBuf,
    /// セッションを作るときにエージェントへ渡す MCP サーバー（設定 `mcp.servers`）
    pub mcp_servers: Vec<McpServerSpec>,
    /// 選んだモデルと推論の強さ（None はエージェントの既定）。エージェントが出した設定の選択肢（ACP の `configOptions`）に当てる
    pub model: Option<String>,
    pub effort: Option<String>,
}

/// stdio で動く MCP サーバー（ACP の `session/new`・`session/load` の `mcpServers`）。
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
pub struct McpServerSpec {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    /// 環境変数。`keychain:<名前>` の値はそのまま渡します（`asterism secret exec` で包んだ command が起動するときに読みます）
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
}

/// 権限の選択肢。
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PermissionChoice {
    pub id: String,
    pub name: String,
    /// `allow_once` / `allow_always` / `reject_once` / `reject_always`
    pub kind: String,
}

/// エージェントが求めた権限（ACP の `session/request_permission`）。
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionAsk {
    pub title: Option<String>,
    /// ACP の tool kind（`execute`・`edit` など）
    pub kind: Option<String>,
    /// エージェントが渡した生の入力（コマンドの取り出しに使う。形はエージェントごとに違う）
    pub raw_input: Option<Value>,
    /// 対象のパス（ACP の `locations`）
    pub paths: Vec<String>,
    pub options: Vec<PermissionChoice>,
}

/// 権限の答え。`None` は取り消し（cancelled）。
pub type Reply = Box<dyn FnOnce(Option<String>) + Send>;

/// エージェントから届くもの。
pub enum AgentEvent {
    /// 接続とセッションができた（`loaded` は `session/load` で戻したか）
    Ready { agent_session: String, loaded: bool },
    /// エージェントの発言の塊
    Text(String),
    /// エージェントの思考の塊
    Thought(String),
    /// ツール呼び出しの始まりか更新（ACP の `tool_call` / `tool_call_update`。更新では変わった項目だけ入る）
    Tool { id: String, kind: Option<String>, title: Option<String>, status: Option<String> },
    /// 権限を求められた。`reply` で 1 度だけ答える
    Permission { ask: PermissionAsk, reply: Reply },
    /// ターンが終わった（`end_turn`・`cancelled` など）
    TurnEnd { stop_reason: String },
    /// 失敗（起動・送信・プロトコル）
    Failed(String),
    /// 会話は続く知らせ（選んだモデルを当てられなかったなど）。記録にお知らせの行（notice）を書くだけで、ターンの状態は変えない
    Notice(String),
    /// エージェントのプロセスが終わった
    Exit,
}

pub type AgentSink = Arc<dyn Fn(AgentEvent) + Send + Sync>;

/// 動いているエージェント 1 つ。
pub trait AgentHandle: Send {
    /// 発言を送る（ターンの終わりは待たない。届いたものは AgentSink に来る）
    fn prompt(&self, text: &str) -> Result<(), String>;
    fn cancel(&self);
    /// 止める（プロセスグループごと）
    fn stop(&mut self);
}

pub trait AgentRuntime: Send + Sync {
    /// 起動して接続し、`load` があれば `session/load` で戻す（できなければ新しいセッション）。
    fn start(&self, spec: &AgentSpec, load: Option<&str>, sink: AgentSink) -> Result<Box<dyn AgentHandle>, String>;
}
