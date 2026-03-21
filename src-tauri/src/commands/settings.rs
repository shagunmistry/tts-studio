use tauri::State;

use crate::error::AppResult;
use crate::state::{AppSettings, AppState};

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettings> {
    let settings = state.settings.lock().unwrap();
    Ok(settings.clone())
}

#[tauri::command]
pub fn update_settings(state: State<'_, AppState>, settings: AppSettings) -> AppResult<()> {
    // Persist to disk
    let config_dir = dirs::home_dir()
        .unwrap_or_default()
        .join(".tts-studio");
    std::fs::create_dir_all(&config_dir)?;
    let settings_path = config_dir.join("settings.json");
    let json = serde_json::to_string_pretty(&settings)?;
    std::fs::write(settings_path, json)?;

    *state.settings.lock().unwrap() = settings;
    Ok(())
}
