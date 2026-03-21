use std::path::Path;

use ort::session::Session;
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{SynthesisOutput, SynthesisParams, TtsEngine};
use crate::models::manifest::VoiceInfo;

#[derive(Deserialize, Default)]
struct GenericAudioConfig {
    #[serde(default = "default_sample_rate")]
    sample_rate: u32,
}

fn default_sample_rate() -> u32 {
    22050
}

#[derive(Deserialize, Default)]
struct GenericConfig {
    #[serde(default)]
    audio: Option<GenericAudioConfig>,
    #[serde(default)]
    sampling_rate: Option<u32>,
}

pub struct GenericOnnxEngine {
    session: Session,
    voices: Vec<VoiceInfo>,
    name: String,
    sample_rate: u32,
    num_inputs: usize,
}

impl GenericOnnxEngine {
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

        let num_inputs = session.inputs().len();

        // Try to determine sample rate from config
        let config_path = model_dir.join("config.json");
        let sample_rate = if config_path.exists() {
            if let Ok(s) = std::fs::read_to_string(&config_path) {
                if let Ok(config) = serde_json::from_str::<GenericConfig>(&s) {
                    config
                        .audio
                        .map(|a| a.sample_rate)
                        .or(config.sampling_rate)
                        .unwrap_or(22050)
                } else {
                    22050
                }
            } else {
                22050
            }
        } else {
            22050
        };

        Ok(Self {
            session,
            voices,
            name,
            sample_rate,
            num_inputs,
        })
    }

    fn text_to_ids(&self, text: &str) -> Vec<i64> {
        // Basic char-to-ordinal tokenization as fallback
        let mut ids = Vec::new();
        ids.push(0); // BOS/pad
        for ch in text.chars() {
            ids.push(ch as i64);
            ids.push(0); // inter-char padding
        }
        ids
    }
}

impl TtsEngine for GenericOnnxEngine {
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
        let seq_len = ids.len();

        let input_ids = ort::value::Tensor::from_array(([1, seq_len], ids))
            .map_err(|e| AppError::Inference(format!("Failed to create input tensor: {}", e)))?;

        let input_lengths = ort::value::Tensor::from_array(([1], vec![seq_len as i64]))
            .map_err(|e| AppError::Inference(format!("Failed to create lengths tensor: {}", e)))?;

        let length_scale = 1.0 / params.speed;
        let scales = ort::value::Tensor::from_array(([3], vec![0.667f32, length_scale, 0.8f32]))
            .map_err(|e| AppError::Inference(format!("Failed to create scales tensor: {}", e)))?;

        // Adapt inputs based on what the model expects
        let outputs = match self.num_inputs {
            1 => {
                self.session
                    .run(ort::inputs![input_ids])
                    .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?
            }
            2 => {
                self.session
                    .run(ort::inputs![input_ids, input_lengths])
                    .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?
            }
            _ => {
                self.session
                    .run(ort::inputs![input_ids, input_lengths, scales])
                    .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?
            }
        };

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
