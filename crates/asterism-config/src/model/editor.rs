use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// エクスプローラーの右クリックメニューから開く、外部のエディタです。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Editor {
    /// ファイルを開くコマンドです。`{path}` はファイルの絶対パスに置き換わります（書かなければ末尾に追加します）。
    /// タスクのターミナルの新しいタブで実行します（`nvim` などターミナルのエディタも使えます）。例: `"code {path}"`・`"cursor"`・`"zed"`。
    /// 省略すると macOS の既定のアプリで開きます（`open`。ターミナルは開きません）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "エディタのコマンド")]
    pub command: Option<String>,
}
