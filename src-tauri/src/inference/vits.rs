use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{SynthesisOutput, SynthesisParams, TtsEngine};
use crate::models::manifest::VoiceInfo;

#[derive(Deserialize, Default)]
struct VitsAudioConfig {
    #[serde(default = "default_sample_rate")]
    sample_rate: u32,
}

fn default_sample_rate() -> u32 {
    22050
}

#[derive(Deserialize, Default)]
struct VitsCharactersConfig {
    #[serde(default)]
    characters: Option<String>,
    #[serde(default)]
    pad: Option<String>,
    #[serde(default)]
    eos: Option<String>,
    #[serde(default)]
    bos: Option<String>,
}

#[derive(Deserialize, Default)]
struct VitsConfig {
    #[serde(default)]
    audio: VitsAudioConfig,
    #[serde(default)]
    characters: Option<VitsCharactersConfig>,
    #[serde(default)]
    model_type: Option<String>,
}

pub struct VitsEngine {
    session: Session,
    char_to_id: HashMap<char, i64>,
    speaker_map: HashMap<String, i64>,
    voices: Vec<VoiceInfo>,
    name: String,
    sample_rate: u32,
    has_speaker_id_input: bool,
}

impl VitsEngine {
    pub fn load(model_dir: &Path, voices: Vec<VoiceInfo>, name: String) -> AppResult<Self> {
        // Find the .onnx file
        let onnx_file = std::fs::read_dir(model_dir)
            .map_err(|e| AppError::Inference(format!("Cannot read model dir: {}", e)))?
            .filter_map(|e| e.ok())
            .find(|e| {
                e.path()
                    .extension()
                    .is_some_and(|ext| ext == "onnx")
            })
            .ok_or_else(|| AppError::Inference("No .onnx file found".to_string()))?;

        let session = Session::builder()
            .map_err(|e| AppError::Inference(format!("ORT session builder error: {}", e)))?
            .with_intra_threads(4)
            .map_err(|e| AppError::Inference(format!("ORT thread config error: {}", e)))?
            .commit_from_file(onnx_file.path())
            .map_err(|e| AppError::Inference(format!("Failed to load ONNX model: {}", e)))?;

        // Check if model has speaker_id input
        let has_speaker_id_input = session
            .inputs()
            .iter()
            .any(|i| i.name().contains("speaker") || i.name() == "sid");

        // Load config.json
        let config_path = model_dir.join("config.json");
        let config: VitsConfig = if config_path.exists() {
            let s = std::fs::read_to_string(&config_path)
                .map_err(|e| AppError::Inference(format!("Cannot read config: {}", e)))?;
            serde_json::from_str(&s).unwrap_or_default()
        } else {
            VitsConfig::default()
        };

        // Build character-to-ID mapping
        let char_to_id = build_char_map(&config, model_dir)?;

        // Load speaker map if available
        let speaker_map = load_speaker_map(model_dir);

        // Build voice list from speaker map if we have speakers but no voices defined
        let voices = if voices.len() <= 1 && !speaker_map.is_empty() {
            speaker_map
                .keys()
                .map(|name| VoiceInfo {
                    id: name.clone(),
                    name: name.clone(),
                    language: "en".to_string(),
                    quality: "medium".to_string(),
                })
                .collect()
        } else {
            voices
        };

        let sample_rate = config.audio.sample_rate;

        Ok(Self {
            session,
            char_to_id,
            speaker_map,
            voices,
            name,
            sample_rate,
            has_speaker_id_input,
        })
    }

    fn text_to_ids(&self, text: &str) -> Vec<i64> {
        let mut ids = Vec::new();
        // Add padding/BOS token (typically id 0)
        ids.push(0);
        for ch in text.chars() {
            if let Some(&id) = self.char_to_id.get(&ch) {
                ids.push(id);
                // Add inter-character padding
                ids.push(0);
            }
        }
        ids
    }
}

fn build_char_map(config: &VitsConfig, model_dir: &Path) -> AppResult<HashMap<char, i64>> {
    // Try vocab.json first
    let vocab_path = model_dir.join("vocab.json");
    if vocab_path.exists() {
        if let Ok(s) = std::fs::read_to_string(&vocab_path) {
            if let Ok(map) = serde_json::from_str::<HashMap<String, i64>>(&s) {
                let mut char_map = HashMap::new();
                for (k, v) in map {
                    if let Some(ch) = k.chars().next() {
                        if k.chars().count() == 1 {
                            char_map.insert(ch, v);
                        }
                    }
                }
                if !char_map.is_empty() {
                    return Ok(char_map);
                }
            }
        }
    }

    // Try characters from config
    if let Some(ref chars_config) = config.characters {
        if let Some(ref chars_str) = chars_config.characters {
            let mut map = HashMap::new();
            // Reserve 0 for pad, start character IDs from 1
            for (i, ch) in chars_str.chars().enumerate() {
                map.insert(ch, (i + 1) as i64);
            }
            if !map.is_empty() {
                return Ok(map);
            }
        }
    }

    // Fallback: basic printable ASCII mapping
    let mut map = HashMap::new();
    let chars = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    for (i, ch) in chars.chars().enumerate() {
        map.insert(ch, (i + 1) as i64);
    }
    Ok(map)
}

fn load_speaker_map(model_dir: &Path) -> HashMap<String, i64> {
    let speaker_path = model_dir.join("speaker_ids.json");
    if speaker_path.exists() {
        if let Ok(s) = std::fs::read_to_string(&speaker_path) {
            if let Ok(map) = serde_json::from_str::<HashMap<String, i64>>(&s) {
                return map;
            }
        }
    }

    // Also try speakers.json
    let speakers_path = model_dir.join("speakers.json");
    if speakers_path.exists() {
        if let Ok(s) = std::fs::read_to_string(&speakers_path) {
            if let Ok(map) = serde_json::from_str::<HashMap<String, i64>>(&s) {
                return map;
            }
        }
    }

    HashMap::new()
}

impl TtsEngine for VitsEngine {
    fn name(&self) -> &str {
        &self.name
    }

    fn voices(&self) -> Vec<VoiceInfo> {
        self.voices.clone()
    }

    fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput> {
        if text.trim().is_empty() {
            return Err(AppError::Other("Text is empty".to_string()));
        }

        let ids = self.text_to_ids(text);
        if ids.is_empty() {
            return Err(AppError::Other("No character IDs generated from text".to_string()));
        }

        let seq_len = ids.len();

        // Discover input names from the ONNX model
        let input_names: Vec<String> = self.session.inputs().iter().map(|i| i.name().to_string()).collect();

        // Build input tensor: [1, seq_len] of i64
        let input_ids = ort::value::Tensor::from_array(([1, seq_len], ids))
            .map_err(|e| AppError::Inference(format!("Failed to create input tensor: {}", e)))?;

        // Build input lengths: [1]
        let input_lengths = ort::value::Tensor::from_array(([1], vec![seq_len as i64]))
            .map_err(|e| AppError::Inference(format!("Failed to create lengths tensor: {}", e)))?;

        // Build scales: [3] — noise_scale, length_scale, noise_w
        let length_scale = 1.0 / params.speed;
        let scales = ort::value::Tensor::from_array(([3], vec![0.667f32, length_scale, 0.8f32]))
            .map_err(|e| AppError::Inference(format!("Failed to create scales tensor: {}", e)))?;

        let outputs = if self.has_speaker_id_input && input_names.len() >= 4 {
            // Multi-speaker model: add speaker_id input
            let speaker_id = if let Some(&sid) = self.speaker_map.get(&params.voice_id) {
                sid
            } else {
                0i64
            };
            let sid_tensor = ort::value::Tensor::from_array(([1], vec![speaker_id]))
                .map_err(|e| AppError::Inference(format!("Failed to create speaker tensor: {}", e)))?;

            self.session
                .run(ort::inputs![input_ids, input_lengths, scales, sid_tensor])
                .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?
        } else {
            self.session
                .run(ort::inputs![input_ids, input_lengths, scales])
                .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?
        };

        // Output shape: typically [1, 1, num_samples]
        let output_tensor = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| AppError::Inference(format!("Failed to extract output: {}", e)))?;

        let (_shape, data) = output_tensor;
        let samples: Vec<f32> = data.iter().copied().collect();
        let duration_secs = samples.len() as f32 / self.sample_rate as f32;

        Ok(SynthesisOutput {
            audio_data: samples,
            sample_rate: self.sample_rate,
            duration_secs,
        })
    }
}
