use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// 外部のエディタ（エクスプローラーの右クリックの「外部のエディタで開く」）
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Editor {
    /// 開くコマンド。`{path}` はファイルの絶対パスに置き換わる（書かなければ末尾に足す）。
    /// タスクのターミナルの新しいタブで動かす（`nvim` などターミナルのエディタも使える）。例: `"code {path}"`・`"cursor"`・`"zed"`。
    /// 省略すると macOS の既定のアプリで開く（`open`。ターミナルは開かない）
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "エディタのコマンド")]
    pub command: Option<String>,
}
