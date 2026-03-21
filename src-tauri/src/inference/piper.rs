use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{SynthesisOutput, SynthesisParams, TtsEngine};
use crate::models::manifest::VoiceInfo;

#[derive(Deserialize)]
struct PiperConfig {
    audio: PiperAudioConfig,
    phoneme_id_map: HashMap<String, Vec<i64>>,
    #[serde(default)]
    inference: PiperInferenceConfig,
}

#[derive(Deserialize)]
struct PiperAudioConfig {
    sample_rate: u32,
}

#[derive(Deserialize, Default)]
struct PiperInferenceConfig {
    #[serde(default)]
    noise_scale: Option<f32>,
    #[serde(default)]
    length_scale: Option<f32>,
    #[serde(default)]
    noise_w: Option<f32>,
}

pub struct PiperEngine {
    session: Session,
    config: PiperConfig,
    voices: Vec<VoiceInfo>,
    name: String,
}

impl PiperEngine {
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

        // Find the config JSON
        let config_file = std::fs::read_dir(model_dir)
            .map_err(|e| AppError::Inference(format!("Cannot read model dir: {}", e)))?
            .filter_map(|e| e.ok())
            .find(|e| {
                let name = e.file_name().to_string_lossy().to_string();
                name.ends_with(".onnx.json")
            })
            .ok_or_else(|| AppError::Inference("No .onnx.json config found".to_string()))?;

        let config_str = std::fs::read_to_string(config_file.path())
            .map_err(|e| AppError::Inference(format!("Cannot read config: {}", e)))?;
        let config: PiperConfig = serde_json::from_str(&config_str)
            .map_err(|e| AppError::Inference(format!("Invalid config JSON: {}", e)))?;

        let session = Session::builder()
            .map_err(|e| AppError::Inference(format!("ORT session builder error: {}", e)))?
            .with_intra_threads(4)
            .map_err(|e| AppError::Inference(format!("ORT thread config error: {}", e)))?
            .commit_from_file(onnx_file.path())
            .map_err(|e| AppError::Inference(format!("Failed to load ONNX model: {}", e)))?;

        Ok(Self {
            session,
            config,
            voices,
            name,
        })
    }

    fn text_to_phoneme_ids(&self, text: &str) -> Vec<i64> {
        let mut ids = Vec::new();

        // Add BOS (beginning of sequence) — pad token
        if let Some(pad_ids) = self.config.phoneme_id_map.get("^") {
            ids.extend(pad_ids);
        }

        for ch in text.chars() {
            let key = ch.to_string();
            if let Some(phoneme_ids) = self.config.phoneme_id_map.get(&key) {
                ids.extend(phoneme_ids);
                // Add inter-phoneme padding
                if let Some(pad) = self.config.phoneme_id_map.get("_") {
                    ids.extend(pad);
                }
            }
        }

        // Add EOS
        if let Some(eos_ids) = self.config.phoneme_id_map.get("$") {
            ids.extend(eos_ids);
        }

        ids
    }
}

impl TtsEngine for PiperEngine {
    fn name(&self) -> &str {
        &self.name
    }

    fn voices(&self) -> Vec<VoiceInfo> {
        self.voices.clone()
    }

    fn sample_rate(&self) -> u32 {
        self.config.audio.sample_rate
    }

    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput> {
        if text.trim().is_empty() {
            return Err(AppError::Other("Text is empty".to_string()));
        }

        let phoneme_ids = self.text_to_phoneme_ids(text);
        if phoneme_ids.is_empty() {
            return Err(AppError::Other("No phonemes generated from text".to_string()));
        }

        let seq_len = phoneme_ids.len();

        // Input tensor: [1, seq_len] of i64
        let input_ids =
            ort::value::Tensor::from_array(([1, seq_len], phoneme_ids))
                .map_err(|e| AppError::Inference(format!("Failed to create input tensor: {}", e)))?;

        // Input lengths: [1] with value seq_len
        let input_lengths =
            ort::value::Tensor::from_array(([1], vec![seq_len as i64]))
                .map_err(|e| AppError::Inference(format!("Failed to create lengths tensor: {}", e)))?;

        // Scales: [3] — noise_scale, length_scale, noise_w
        let length_scale = self.config.inference.length_scale.unwrap_or(1.0) / params.speed;
        let scales = ort::value::Tensor::from_array(
            ([3],
            vec![
                self.config.inference.noise_scale.unwrap_or(0.667),
                length_scale,
                self.config.inference.noise_w.unwrap_or(0.8),
            ]),
        )
        .map_err(|e| AppError::Inference(format!("Failed to create scales tensor: {}", e)))?;

        let outputs = self
            .session
            .run(ort::inputs![input_ids, input_lengths, scales])
            .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?;

        // Output shape: [1, 1, num_samples]
        let output_tensor = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| AppError::Inference(format!("Failed to extract output: {}", e)))?;

        let (_shape, data) = output_tensor;
        let samples: Vec<f32> = data.iter().copied().collect();
        let duration_secs = samples.len() as f32 / self.config.audio.sample_rate as f32;

        Ok(SynthesisOutput {
            audio_data: samples,
            sample_rate: self.config.audio.sample_rate,
            duration_secs,
        })
    }
}
