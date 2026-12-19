use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// エクスプローラーの右クリックメニューから開く、外部のエディタです。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Editor {
    /// ファイルを開くコマンドです（例: `code {path}`）。空にすると既定のアプリで開きます。
    /// `{path}` はファイルの絶対パスに置き換わります（書かなければ末尾に追加します）。
    /// タスクのターミナルの新しいタブで実行するため、`nvim` などターミナルのエディタも使えます。例: `"code {path}"`・`"cursor"`・`"zed"`。
    /// 空のときは macOS の `open` で開きます（ターミナルは開きません）。
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(title = "外部のエディタ")]
    pub command: Option<String>,
}
