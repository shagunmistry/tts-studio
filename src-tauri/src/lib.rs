mod audio;
mod commands;
mod error;
mod inference;
mod models;
mod python;
mod state;

use models::manifest::ModelManifest;
use state::{AppSettings, AppState};

fn load_catalog() -> Vec<ModelManifest> {
    let catalog_str = include_str!("../catalog.json");
    serde_json::from_str(catalog_str).unwrap_or_else(|e| {
        eprintln!("Failed to parse catalog.json: {}", e);
        Vec::new()
    })
}

fn load_settings() -> AppSettings {
    let config_path = dirs::home_dir()
        .unwrap_or_default()
        .join(".tts-studio")
        .join("settings.json");

    if config_path.exists() {
        if let Ok(json) = std::fs::read_to_string(&config_path) {
            if let Ok(settings) = serde_json::from_str(&json) {
                return settings;
            }
        }
    }

    AppSettings::default()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let catalog = load_catalog();
    let settings = load_settings();

    // Ensure models directory exists
    let models_dir = std::path::PathBuf::from(&settings.models_dir);
    std::fs::create_dir_all(&models_dir).ok();

    let app_state = AppState::new(catalog, settings);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(app_state)
        .invoke_handler(tauri::generate_handler![
            commands::models::list_available_models,
            commands::models::list_installed_models,
            commands::models::download_model,
            commands::models::delete_model,
            commands::models::search_huggingface_models,
            commands::models::check_hf_model_compatibility,
            commands::models::download_hf_model,
            commands::models::download_and_convert_hf_model,
            commands::python::check_python_environment,
            commands::synthesis::load_model,
            commands::synthesis::unload_model,
            commands::synthesis::synthesize,
            commands::audio::play_audio,
            commands::audio::stop_audio,
            commands::audio::export_audio,
            commands::voices::voice_request,
            commands::settings::get_settings,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running TTS Studio");
}
