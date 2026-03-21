use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::audio::player::AudioPlayer;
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

pub struct AppState {
    pub settings: Mutex<AppSettings>,
    pub catalog: Vec<ModelManifest>,
    pub loaded_engine: Mutex<Option<Box<dyn TtsEngine>>>,
    pub loaded_model_id: Mutex<Option<String>>,
    pub audio_player: Mutex<AudioPlayer>,
    pub last_audio: Mutex<Option<AudioData>>,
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
            last_audio: Mutex::new(None),
        }
    }
}
