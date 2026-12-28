use std::path::{Path, PathBuf};

use tauri::ipc::Channel;
use tauri::State;

use crate::error::{AppError, AppResult};
use crate::models::downloader::{download_model_files, DownloadProgress};
use crate::models::huggingface::{check_compatibility, fetch_hf_models, HfModelInfo, HuggingFaceSearchResult};
use crate::models::manifest::{InstalledModel, ModelFile, ModelManifest, ModelSource, VoiceInfo};
use crate::models::registry::scan_installed_models;
use crate::python::converter::convert_to_onnx;
use crate::python::env_manager::ConversionProgress;
use crate::state::AppState;

#[tauri::command]
pub fn list_available_models(state: State<'_, AppState>) -> AppResult<Vec<ModelManifest>> {
    Ok(state.catalog.clone())
}

#[tauri::command]
pub fn list_installed_models(state: State<'_, AppState>) -> AppResult<Vec<InstalledModel>> {
    let settings = state.settings.lock().unwrap();
    let models_dir = PathBuf::from(&settings.models_dir);
    let mut installed = scan_installed_models(&models_dir)?;
    installed.extend(crate::inference::clone::installed_model());
    Ok(installed)
}

#[tauri::command]
pub async fn download_model(
    state: State<'_, AppState>,
    model_id: String,
    on_progress: Channel<DownloadProgress>,
) -> AppResult<()> {
    let manifest = state
        .catalog
        .iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| AppError::ModelNotFound(model_id.clone()))?
        .clone();

    let models_dir = {
        let settings = state.settings.lock().unwrap();
        PathBuf::from(&settings.models_dir)
    };

    let dest = models_dir.join(&model_id);
    download_model_files(&manifest, &dest, on_progress).await
}

#[tauri::command]
pub fn delete_model(state: State<'_, AppState>, model_id: String) -> AppResult<()> {
    let models_dir = {
        let settings = state.settings.lock().unwrap();
        PathBuf::from(&settings.models_dir)
    };

    let model_dir = models_dir.join(&model_id);
    if model_dir.exists() {
        std::fs::remove_dir_all(&model_dir)?;
    }

    // Unload if this model was loaded
    let mut loaded_id = state.loaded_model_id.lock().unwrap();
    if loaded_id.as_deref() == Some(&model_id) {
        *state.loaded_engine.lock().unwrap() = None;
        *loaded_id = None;
    }

    Ok(())
}

#[tauri::command]
pub async fn search_huggingface_models(
    query: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
) -> AppResult<HuggingFaceSearchResult> {
    let offset = offset.unwrap_or(0);
    let limit = limit.unwrap_or(50).min(100);
    fetch_hf_models(query, offset, limit).await
}

#[tauri::command]
pub async fn check_hf_model_compatibility(repo_id: String) -> AppResult<HfModelInfo> {
    check_compatibility(&repo_id).await
}

pub fn sanitize_repo_id(repo_id: &str) -> String {
    repo_id.replace('/', "--")
}

#[tauri::command]
pub async fn download_hf_model(
    state: State<'_, AppState>,
    repo_id: String,
    on_progress: Channel<DownloadProgress>,
) -> AppResult<()> {
    let info = check_compatibility(&repo_id).await?;

    if info.compatibility == "incompatible" {
        return Err(AppError::Other(
            "This model has no compatible ONNX files".to_string(),
        ));
    }

    let model_id = sanitize_repo_id(&repo_id);
    let models_dir = {
        let settings = state.settings.lock().unwrap();
        PathBuf::from(&settings.models_dir)
    };
    let dest = models_dir.join(&model_id);

    if dest.join("manifest.json").exists() {
        return Err(AppError::Other("Model is already downloaded".to_string()));
    }

    let files: Vec<ModelFile> = info
        .files
        .iter()
        .map(|f| {
            // Use just the filename (strip subdirectory prefix) for local storage
            let name = f
                .path
                .rsplit('/')
                .next()
                .unwrap_or(&f.path)
                .to_string();
            ModelFile {
                name,
                url: f.url.clone(),
                size_bytes: f.size,
            }
        })
        .collect();

    let total_size_mb = info.total_size_bytes / 1_000_000;

    let manifest = ModelManifest {
        id: model_id.clone(),
        name: repo_id
            .rsplit('/')
            .next()
            .unwrap_or(&repo_id)
            .to_string(),
        engine: info.compatibility.clone(),
        description: format!("Downloaded from HuggingFace: {}", repo_id),
        size_mb: total_size_mb,
        sample_rate: if info.compatibility == "kokoro" {
            24000
        } else {
            22050
        },
        voices: vec![VoiceInfo {
            id: "default".to_string(),
            name: "Default".to_string(),
            language: "en".to_string(),
            quality: "medium".to_string(),
        }],
        files,
        source: ModelSource {
            repo_id: repo_id.clone(),
            revision: "main".to_string(),
        },
    };

    download_model_files(&manifest, &dest, on_progress).await?;

    // Post-download: try to read .onnx.json to get actual sample_rate
    if info.compatibility == "piper" {
        if let Some(config_file) = std::fs::read_dir(&dest)
            .ok()
            .and_then(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .find(|e| {
                        e.path()
                            .to_string_lossy()
                            .ends_with(".onnx.json")
                    })
            })
        {
            if let Ok(content) = std::fs::read_to_string(config_file.path()) {
                if let Ok(config) = serde_json::from_str::<serde_json::Value>(&content) {
                    if let Some(sr) = config
                        .get("audio")
                        .and_then(|a| a.get("sample_rate"))
                        .and_then(|v| v.as_u64())
                    {
                        // Re-read manifest, update sample_rate, rewrite
                        let manifest_path = dest.join("manifest.json");
                        if let Ok(manifest_str) = std::fs::read_to_string(&manifest_path) {
                            if let Ok(mut m) =
                                serde_json::from_str::<ModelManifest>(&manifest_str)
                            {
                                m.sample_rate = sr as u32;
                                if let Ok(updated) = serde_json::to_string_pretty(&m) {
                                    let _ = std::fs::write(&manifest_path, updated);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

#[tauri::command]
pub async fn download_and_convert_hf_model(
    state: State<'_, AppState>,
    repo_id: String,
    on_progress: Channel<ConversionProgress>,
) -> AppResult<()> {
    let model_id = sanitize_repo_id(&repo_id);
    let models_dir = {
        let settings = state.settings.lock().unwrap();
        PathBuf::from(&settings.models_dir)
    };
    let dest = models_dir.join(&model_id);

    if dest.join("manifest.json").exists() {
        return Err(AppError::Other("Model is already downloaded".to_string()));
    }

    std::fs::create_dir_all(&dest)?;

    // Report start
    let _ = on_progress.send(ConversionProgress {
        model_id: model_id.clone(),
        stage: "downloading".to_string(),
        progress_pct: 2,
        message: "Starting conversion...".to_string(),
        error: None,
    });

    // Run conversion (handles Python env provisioning + optimum export)
    let engine = convert_to_onnx(&dest, &repo_id, &on_progress, &model_id).await?;

    // Create manifest for the converted model
    let total_size: u64 = std::fs::read_dir(&dest)
        .ok()
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .map(|e| e.metadata().map(|m| m.len()).unwrap_or(0))
                .sum()
        })
        .unwrap_or(0);

    let manifest = ModelManifest {
        id: model_id.clone(),
        name: repo_id
            .rsplit('/')
            .next()
            .unwrap_or(&repo_id)
            .to_string(),
        engine: engine.clone(),
        description: format!("Converted from HuggingFace: {}", repo_id),
        size_mb: total_size / 1_000_000,
        sample_rate: 22050,
        voices: vec![VoiceInfo {
            id: "default".to_string(),
            name: "Default".to_string(),
            language: "en".to_string(),
            quality: "medium".to_string(),
        }],
        files: vec![],
        source: ModelSource {
            repo_id: repo_id.clone(),
            revision: "main".to_string(),
        },
    };

    let manifest_json = serde_json::to_string_pretty(&manifest)?;
    std::fs::write(dest.join("manifest.json"), manifest_json)?;

    // Patch sample rate from config if available
    patch_manifest_sample_rate(&dest, &engine)?;

    Ok(())
}

fn patch_manifest_sample_rate(dest: &Path, engine: &str) -> AppResult<()> {
    let manifest_path = dest.join("manifest.json");

    let sample_rate = match engine {
        "piper" => {
            let config_file = std::fs::read_dir(dest)
                .ok()
                .and_then(|entries| {
                    entries
                        .filter_map(|e| e.ok())
                        .find(|e| e.path().to_string_lossy().ends_with(".onnx.json"))
                });
            config_file.and_then(|cf| {
                let content = std::fs::read_to_string(cf.path()).ok()?;
                let config: serde_json::Value = serde_json::from_str(&content).ok()?;
                config.get("audio")?.get("sample_rate")?.as_u64().map(|v| v as u32)
            })
        }
        "vits" | "onnx_generic" => {
            let config_path = dest.join("config.json");
            if config_path.exists() {
                std::fs::read_to_string(&config_path).ok().and_then(|content| {
                    let config: serde_json::Value = serde_json::from_str(&content).ok()?;
                    config.get("audio")?.get("sample_rate")?.as_u64().map(|v| v as u32)
                        .or_else(|| config.get("sampling_rate")?.as_u64().map(|v| v as u32))
                })
            } else {
                None
            }
        }
        _ => None,
    };

    if let Some(sr) = sample_rate {
        if let Ok(manifest_str) = std::fs::read_to_string(&manifest_path) {
            if let Ok(mut m) = serde_json::from_str::<ModelManifest>(&manifest_str) {
                m.sample_rate = sr;
                if let Ok(updated) = serde_json::to_string_pretty(&m) {
                    let _ = std::fs::write(&manifest_path, updated);
                }
            }
        }
    }

    Ok(())
}
