use serde::Serialize;
use tauri::{AppHandle, State};

use crate::{
    app::{error::CmdResult, state::AppState},
    commands::with_db,
    promo::refresh::LAST_REFRESHED,
    storage::{
        paths,
        settings::{self, Settings},
    },
};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub data_dir: String,
    pub last_refreshed: Option<String>,
}

#[tauri::command]
pub async fn app_info(app: AppHandle, state: State<'_, AppState>) -> CmdResult<AppInfo> {
    let version = app.package_info().version.to_string();
    with_db(state, move |db| {
        Ok(AppInfo {
            version,
            data_dir: paths::data_dir().to_string_lossy().into_owned(),
            last_refreshed: settings::read_value(&db, LAST_REFRESHED)?,
        })
    })
    .await
}

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> CmdResult<Settings> {
    with_db(state, |db| settings::load(&db)).await
}

#[tauri::command]
pub async fn save_settings(state: State<'_, AppState>, settings: Settings) -> CmdResult<Settings> {
    with_db(state, |db| settings::save(&db, settings)).await
}

/// Opens the data folder in Finder.
#[tauri::command]
pub async fn reveal_data_dir() -> CmdResult<()> {
    std::process::Command::new("/usr/bin/open").arg(paths::data_dir()).status()?;
    Ok(())
}
