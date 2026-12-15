use crate::model::Config;

/// 設定ファイルの JSON Schema。エディタの補完と、設定画面の自動生成に使う。
pub fn config_schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(Config)).expect("スキーマは JSON にできる")
}
