use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::UpdaterExt;

use crate::updater::enabled;

#[derive(Serialize)]
pub struct UpdateCheck {
    /// 更新を確かめる設定があるか（公開鍵と取りに行く先。無ければ確かめていない）
    enabled: bool,
    /// 新しい版（無ければ None）
    update: Option<Found>,
}

#[derive(Serialize)]
pub struct Found {
    version: String,
    notes: Option<String>,
}

/// GitHub Releases の latest.json を見て、新しい版があるかを返す。
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateCheck, String> {
    if !enabled(app.config()) {
        return Ok(UpdateCheck { enabled: false, update: None });
    }
    let found = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(UpdateCheck { enabled: true, update: found.map(|u| Found { version: u.version, notes: u.body }) })
}

/// 新しい版を落として入れ替え、起動し直す（終わるときの片付けを通すため request_restart）。
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    if !enabled(app.config()) {
        return Err("アップデートを確認する設定がありません".into());
    }
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    let update = update.ok_or("Asterism は最新バージョンです")?;
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    app.request_restart();
    Ok(())
}
