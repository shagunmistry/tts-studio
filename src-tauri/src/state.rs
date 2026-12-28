use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::audio::player::AudioPlayer;
use crate::inference::clone::VoiceWorker;
use crate::inference::engine::TtsEngine;
use crate::models::manifest::ModelManifest;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub models_dir: String,
    pub default_export_format: String,
    pub default_speed: f32,
    pub theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        let models_dir = dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".tts-studio")
            .join("models");
        Self {
            models_dir: models_dir.to_string_lossy().to_string(),
            default_export_format: "wav".to_string(),
            default_speed: 1.0,
            theme: "dark".to_string(),
        }
    }
}

/// Numbers each synthesis request, so that older ones know to stop.
#[derive(Default)]
pub struct Generation(AtomicU64);

impl Generation {
    pub fn begin(&self) -> u64 {
        self.0.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn cancel(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    pub fn is_current(&self, ticket: u64) -> bool {
        self.0.load(Ordering::SeqCst) == ticket
    }
}

pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub catalog: Vec<ModelManifest>,
    pub loaded_engine: Mutex<Option<Box<dyn TtsEngine>>>,
    pub loaded_model_id: Mutex<Option<String>>,
    pub audio_player: Mutex<AudioPlayer>,
    pub generation: Generation,
    pub last_audio: Mutex<Option<AudioData>>,
    pub voice_worker: Arc<Mutex<VoiceWorker>>,
}

pub struct AudioData {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

impl AppState {
    pub fn new(catalog: Vec<ModelManifest>, settings: AppSettings) -> Self {
        Self {
            settings: Mutex::new(settings),
            catalog,
            loaded_engine: Mutex::new(None),
            loaded_model_id: Mutex::new(None),
            audio_player: Mutex::new(AudioPlayer::new()),
            generation: Generation::default(),
            last_audio: Mutex::new(None),
            voice_worker: Arc::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_newer_request_cancels_the_older_one() {
        let generation = Generation::default();
        let first = generation.begin();
        assert!(generation.is_current(first));
        let second = generation.begin();
        assert!(!generation.is_current(first));
        assert!(generation.is_current(second));
        generation.cancel();
        assert!(!generation.is_current(second));
    }
}
