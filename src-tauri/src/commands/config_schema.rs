#[tauri::command]
pub fn config_schema() -> serde_json::Value {
    asterism_config::schema::config_schema()
}
