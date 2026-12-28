use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{intra_threads, Sink, SynthesisParams, TtsEngine};
use crate::inference::phonemes::phonemize;
use crate::inference::text::speech_chunks;
use crate::models::manifest::VoiceInfo;

#[derive(Deserialize)]
struct PiperConfig {
    audio: PiperAudioConfig,
    phoneme_id_map: HashMap<String, Vec<i64>>,
    #[serde(default)]
    inference: PiperInferenceConfig,
    espeak: PiperEspeakConfig,
    #[serde(default)]
    num_speakers: u32,
    #[serde(default)]
    speaker_id_map: HashMap<String, i64>,
}

#[derive(Deserialize)]
struct PiperEspeakConfig {
    voice: String,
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
            .with_intra_threads(intra_threads())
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

    fn speak(&mut self, text: &str, params: &SynthesisParams) -> AppResult<Vec<f32>> {
        let phonemes = phonemize(text, &self.config.espeak.voice, false)?;
        let ids = phoneme_ids(&phonemes, &self.config.phoneme_id_map);
        let seq_len = ids.len();
        let inference = &self.config.inference;

        // Input tensor: [1, seq_len] of i64
        let input_ids = ort::value::Tensor::from_array(([1, seq_len], ids))
            .map_err(|e| AppError::Inference(format!("Failed to create input tensor: {}", e)))?;

        // Input lengths: [1] with value seq_len
        let input_lengths = ort::value::Tensor::from_array(([1], vec![seq_len as i64]))
            .map_err(|e| AppError::Inference(format!("Failed to create lengths tensor: {}", e)))?;

        // Scales: [3] — noise_scale, length_scale, noise_w
        let scales = ort::value::Tensor::from_array((
            [3],
            vec![
                inference.noise_scale.unwrap_or(0.667),
                inference.length_scale.unwrap_or(1.0) / params.speed,
                inference.noise_w.unwrap_or(0.8),
            ],
        ))
        .map_err(|e| AppError::Inference(format!("Failed to create scales tensor: {}", e)))?;

        // Models with several speakers take a fourth input naming one.
        let outputs = if self.config.num_speakers > 1 {
            let speaker = self.config.speaker_id_map.get(&params.voice_id).copied();
            let speaker = ort::value::Tensor::from_array(([1], vec![speaker.unwrap_or(0)]))
                .map_err(|e| AppError::Inference(format!("Failed to create speaker tensor: {}", e)))?;
            self.session
                .run(ort::inputs![input_ids, input_lengths, scales, speaker])
        } else {
            self.session
                .run(ort::inputs![input_ids, input_lengths, scales])
        }
        .map_err(|e| AppError::Inference(format!("Inference failed: {}", e)))?;

        // Output shape: [1, 1, num_samples]
        let (_shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| AppError::Inference(format!("Failed to extract output: {}", e)))?;
        Ok(data.to_vec())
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

    fn synthesize_stream(
        &mut self,
        text: &str,
        params: &SynthesisParams,
        sink: &mut Sink,
    ) -> AppResult<()> {
        let chunks = speech_chunks(text, 400);
        if chunks.is_empty() {
            return Err(AppError::Other("Text is empty".to_string()));
        }

        let pause = self.config.audio.sample_rate as usize / 5;
        for (i, chunk) in chunks.iter().enumerate() {
            let mut samples = if i == 0 { Vec::new() } else { vec![0.0; pause] };
            samples.extend(self.speak(chunk, params)?);
            if !sink(samples) {
                break;
            }
        }
        Ok(())
    }
}

/// Piper's layout: start, then every symbol, each followed by padding, then end.
fn phoneme_ids(phonemes: &str, map: &HashMap<String, Vec<i64>>) -> Vec<i64> {
    let ids_of = |key: &str| map.get(key).map(Vec::as_slice).unwrap_or_default();
    let pad = ids_of("_");
    let mut ids = [ids_of("^"), pad].concat();
    for c in phonemes.chars() {
        if let Some(found) = map.get(&c.to_string()) {
            ids.extend_from_slice(found);
            ids.extend_from_slice(pad);
        }
    }
    ids.extend_from_slice(ids_of("$"));
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(entries: &[(&str, i64)]) -> HashMap<String, Vec<i64>> {
        entries.iter().map(|(k, v)| (k.to_string(), vec![*v])).collect()
    }

    #[test]
    fn pads_after_every_symbol_including_the_start() {
        let ids = phoneme_ids("ab?", &map(&[("_", 0), ("^", 1), ("$", 2), ("a", 3), ("b", 4)]));
        // "?" is not in the map, so it is skipped.
        assert_eq!(ids, vec![1, 0, 3, 0, 4, 0, 2]);
    }
}
