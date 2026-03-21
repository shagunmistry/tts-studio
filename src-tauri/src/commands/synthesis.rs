use std::path::PathBuf;

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{SynthesisOutput, SynthesisParams};
use crate::inference::generic_onnx::GenericOnnxEngine;
use crate::inference::kokoro::KokoroEngine;
use crate::inference::piper::PiperEngine;
use crate::inference::vits::VitsEngine;
use crate::state::{AppState, AudioData};

#[tauri::command]
pub fn load_model(state: State<'_, AppState>, model_id: String) -> AppResult<()> {
    // Check if already loaded
    {
        let loaded = state.loaded_model_id.lock().unwrap();
        if loaded.as_deref() == Some(&model_id) {
            return Ok(());
        }
    }

    // Try catalog first, then fall back to manifest on disk (for HF-downloaded models)
    let manifest = if let Some(m) = state.catalog.iter().find(|m| m.id == model_id) {
        m.clone()
    } else {
        let model_dir = {
            let settings = state.settings.lock().unwrap();
            PathBuf::from(&settings.models_dir).join(&model_id)
        };
        let manifest_path = model_dir.join("manifest.json");
        let manifest_str = std::fs::read_to_string(&manifest_path)
            .map_err(|_| AppError::ModelNotFound(model_id.clone()))?;
        serde_json::from_str::<crate::models::manifest::ModelManifest>(&manifest_str)
            .map_err(|e| AppError::Other(format!("Invalid manifest: {}", e)))?
    };

    let model_dir = {
        let settings = state.settings.lock().unwrap();
        PathBuf::from(&settings.models_dir).join(&model_id)
    };

    if !model_dir.exists() {
        return Err(AppError::Other(format!(
            "Model not downloaded: {}",
            model_id
        )));
    }

    let engine: Box<dyn crate::inference::engine::TtsEngine> = match manifest.engine.as_str() {
        "piper" => Box::new(PiperEngine::load(
            &model_dir,
            manifest.voices.clone(),
            manifest.name.clone(),
        )?),
        "kokoro" => Box::new(KokoroEngine::load(
            &model_dir,
            manifest.voices.clone(),
            manifest.name.clone(),
        )?),
        "vits" => Box::new(VitsEngine::load(
            &model_dir,
            manifest.voices.clone(),
            manifest.name.clone(),
        )?),
        "onnx_generic" | "onnx_unknown" => Box::new(GenericOnnxEngine::load(
            &model_dir,
            manifest.voices.clone(),
            manifest.name.clone(),
        )?),
        other => {
            return Err(AppError::Other(format!("Unknown engine type: {}", other)));
        }
    };

    *state.loaded_engine.lock().unwrap() = Some(engine);
    *state.loaded_model_id.lock().unwrap() = Some(model_id);

    Ok(())
}

#[tauri::command]
pub fn unload_model(state: State<'_, AppState>) -> AppResult<()> {
    *state.loaded_engine.lock().unwrap() = None;
    *state.loaded_model_id.lock().unwrap() = None;
    Ok(())
}

#[tauri::command]
pub fn synthesize(state: State<'_, AppState>, params: SynthesisParams) -> AppResult<SynthesisOutput> {
    let mut engine_guard = state.loaded_engine.lock().unwrap();
    let engine = engine_guard.as_mut().ok_or(AppError::NoModelLoaded)?;

    let output = engine.synthesize(&params.text, &params)?;

    // Store audio for playback/export
    *state.last_audio.lock().unwrap() = Some(AudioData {
        samples: output.audio_data.clone(),
        sample_rate: output.sample_rate,
    });

    Ok(output)
}
