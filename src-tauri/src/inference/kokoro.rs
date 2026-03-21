use std::collections::HashMap;
use std::path::Path;

use ort::session::Session;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{SynthesisOutput, SynthesisParams, TtsEngine};
use crate::models::manifest::VoiceInfo;

const KOKORO_SAMPLE_RATE: u32 = 24000;

pub struct KokoroEngine {
    session: Session,
    voices: Vec<VoiceInfo>,
    voice_data: HashMap<String, Vec<f32>>,
    token_map: HashMap<String, i64>,
    name: String,
}

impl KokoroEngine {
    pub fn load(model_dir: &Path, voices: Vec<VoiceInfo>, name: String) -> AppResult<Self> {
        // Load ONNX model
        let onnx_path = model_dir.join("kokoro-v1.0.onnx");
        if !onnx_path.exists() {
            return Err(AppError::Inference("kokoro-v1.0.onnx not found".to_string()));
        }

        let session = Session::builder()
            .map_err(|e| AppError::Inference(format!("ORT error: {}", e)))?
            .with_intra_threads(4)
            .map_err(|e| AppError::Inference(format!("ORT error: {}", e)))?
            .commit_from_file(&onnx_path)
            .map_err(|e| AppError::Inference(format!("Failed to load Kokoro ONNX: {}", e)))?;

        // Load token map
        let tokens_path = model_dir.join("tokens.json");
        let token_map: HashMap<String, i64> = if tokens_path.exists() {
            let s = std::fs::read_to_string(&tokens_path)?;
            serde_json::from_str(&s)
                .map_err(|e| AppError::Inference(format!("Invalid tokens.json: {}", e)))?
        } else {
            // Fallback: basic ASCII-ish mapping
            let mut map = HashMap::new();
            for (i, c) in "abcdefghijklmnopqrstuvwxyz ".chars().enumerate() {
                map.insert(c.to_string(), i as i64 + 1);
            }
            map
        };

        // Load voice embeddings from voices.bin
        let voices_path = model_dir.join("voices.bin");
        let voice_data = if voices_path.exists() {
            load_voice_embeddings(&voices_path, &voices)?
        } else {
            HashMap::new()
        };

        Ok(Self {
            session,
            voices,
            voice_data,
            token_map,
            name,
        })
    }

    fn tokenize(&self, text: &str) -> Vec<i64> {
        let mut tokens = Vec::new();
        for ch in text.chars() {
            let key = ch.to_lowercase().to_string();
            if let Some(&id) = self.token_map.get(&key) {
                tokens.push(id);
            }
        }
        tokens
    }
}

fn load_voice_embeddings(
    path: &Path,
    voices: &[VoiceInfo],
) -> AppResult<HashMap<String, Vec<f32>>> {
    let data = std::fs::read(path)?;
    let mut map = HashMap::new();

    // voices.bin format: each voice is a 256-dim f32 vector, packed sequentially
    let style_dim = 256;
    let f32_size = 4;
    let voice_size = style_dim * f32_size;

    for (i, voice) in voices.iter().enumerate() {
        let offset = i * voice_size;
        if offset + voice_size > data.len() {
            break;
        }

        let mut embedding = Vec::with_capacity(style_dim);
        for j in 0..style_dim {
            let start = offset + j * f32_size;
            let bytes: [u8; 4] = data[start..start + 4].try_into().unwrap();
            embedding.push(f32::from_le_bytes(bytes));
        }
        map.insert(voice.id.clone(), embedding);
    }

    Ok(map)
}

impl TtsEngine for KokoroEngine {
    fn name(&self) -> &str {
        &self.name
    }

    fn voices(&self) -> Vec<VoiceInfo> {
        self.voices.clone()
    }

    fn sample_rate(&self) -> u32 {
        KOKORO_SAMPLE_RATE
    }

    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput> {
        if text.trim().is_empty() {
            return Err(AppError::Other("Text is empty".to_string()));
        }

        let tokens = self.tokenize(text);
        if tokens.is_empty() {
            return Err(AppError::Other("No tokens generated from text".to_string()));
        }

        let seq_len = tokens.len();

        // Input IDs: [1, seq_len]
        let input_ids = ort::value::Tensor::from_array(([1, seq_len], tokens))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;

        // Style vector: [1, 256]
        let style_dim = 256;
        let style_vec = if let Some(emb) = self.voice_data.get(&params.voice_id) {
            emb.clone()
        } else {
            vec![0.0f32; style_dim]
        };

        let style = ort::value::Tensor::from_array(([1, style_dim], style_vec))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;

        // Speed: [1]
        let speed = ort::value::Tensor::from_array(([1], vec![params.speed]))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;

        let outputs = self
            .session
            .run(ort::inputs![input_ids, style, speed])
            .map_err(|e| AppError::Inference(format!("Kokoro inference failed: {}", e)))?;

        let output_tensor = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| AppError::Inference(format!("Output extract error: {}", e)))?;

        let (_shape, data) = output_tensor;
        let samples: Vec<f32> = data.iter().copied().collect();
        let duration_secs = samples.len() as f32 / KOKORO_SAMPLE_RATE as f32;

        Ok(SynthesisOutput {
            audio_data: samples,
            sample_rate: KOKORO_SAMPLE_RATE,
            duration_secs,
        })
    }
}
