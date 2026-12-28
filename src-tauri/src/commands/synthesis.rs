use std::path::PathBuf;
use std::time::Instant;

use serde::Serialize;

use tauri::State;

use crate::error::{AppError, AppResult};
use crate::inference::clone::{self, CloneEngine};
use crate::inference::engine::SynthesisParams;
use crate::inference::generic_onnx::GenericOnnxEngine;
use crate::inference::kokoro::KokoroEngine;
use crate::inference::piper::PiperEngine;
use crate::inference::vits::VitsEngine;
use crate::state::{AppState, AudioData};

#[tauri::command(async)]
pub fn load_model(state: State<'_, AppState>, model_id: String) -> AppResult<()> {
    // Check if already loaded
    {
        let loaded = state.loaded_model_id.lock().unwrap();
        if loaded.as_deref() == Some(&model_id) {
            return Ok(());
        }
    }

    state.generation.cancel();

    if model_id == clone::MODEL_ID {
        let engine = CloneEngine::load(state.voice_worker.clone())?;
        *state.loaded_engine.lock().unwrap() = Some(Box::new(engine));
        *state.loaded_model_id.lock().unwrap() = Some(model_id);
        return Ok(());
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

#[tauri::command(async)]
pub fn unload_model(state: State<'_, AppState>) -> AppResult<()> {
    state.generation.cancel();
    *state.loaded_engine.lock().unwrap() = None;
    *state.loaded_model_id.lock().unwrap() = None;
    Ok(())
}

#[derive(Serialize)]
pub struct SynthesisResult {
    sample_rate: u32,
    duration_secs: f32,
    first_audio_secs: f32,
    /// False when the user stopped it part way.
    complete: bool,
}

/// Plays each piece of audio as soon as it is made.
#[tauri::command(async)]
pub fn synthesize(state: State<'_, AppState>, params: SynthesisParams) -> AppResult<SynthesisResult> {
    let started = Instant::now();
    let ticket = state.generation.begin();
    state.audio_player.lock().unwrap().stop();

    // An older request still running sees that it is stale and lets go of the engine.
    let mut engine_guard = state.loaded_engine.lock().unwrap();
    let engine = engine_guard.as_mut().ok_or(AppError::NoModelLoaded)?;
    let sample_rate = engine.sample_rate();

    if state.generation.is_current(ticket) {
        // Without an output device the audio can still be exported.
        let _ = state.audio_player.lock().unwrap().start();
    }

    let mut samples = Vec::new();
    let mut first_audio_secs = 0.0;
    engine.synthesize_stream(&params.text, &params, &mut |piece| {
        // Checked under the player lock, so that nothing is queued after a stop.
        let mut player = state.audio_player.lock().unwrap();
        if !state.generation.is_current(ticket) {
            return false;
        }
        if samples.is_empty() {
            first_audio_secs = started.elapsed().as_secs_f32();
        }
        player.append(&piece, sample_rate);
        samples.extend(piece);
        true
    })?;

    let result = SynthesisResult {
        sample_rate,
        duration_secs: samples.len() as f32 / sample_rate as f32,
        first_audio_secs,
        complete: state.generation.is_current(ticket),
    };
    // Keep the audio for replay and export.
    *state.last_audio.lock().unwrap() = Some(AudioData {
        samples,
        sample_rate,
    });
    Ok(result)
}
