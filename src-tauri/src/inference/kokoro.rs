use std::collections::HashMap;
use std::path::{Path, PathBuf};

use ort::session::Session;
use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::inference::engine::{intra_threads, Sink, SynthesisParams, TtsEngine};
use crate::inference::phonemes::phonemize;
use crate::inference::text::speech_chunks;
use crate::models::manifest::VoiceInfo;

const KOKORO_SAMPLE_RATE: u32 = 24000;
const STYLE_DIM: usize = 256;
const MAX_TOKENS: usize = 510;

#[derive(Deserialize)]
struct Tokenizer {
    model: TokenizerModel,
}

#[derive(Deserialize)]
struct TokenizerModel {
    vocab: HashMap<String, i64>,
}

pub struct KokoroEngine {
    session: Session,
    voices: Vec<VoiceInfo>,
    voices_dir: PathBuf,
    vocab: HashMap<String, i64>,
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
            .with_intra_threads(intra_threads())
            .map_err(|e| AppError::Inference(format!("ORT error: {}", e)))?
            .commit_from_file(&onnx_path)
            .map_err(|e| AppError::Inference(format!("Failed to load Kokoro ONNX: {}", e)))?;

        let tokenizer = std::fs::read_to_string(model_dir.join("tokenizer.json"))
            .map_err(|e| AppError::Inference(format!("Cannot read tokenizer.json: {}", e)))?;
        let tokenizer: Tokenizer = serde_json::from_str(&tokenizer)
            .map_err(|e| AppError::Inference(format!("Invalid tokenizer.json: {}", e)))?;

        Ok(Self {
            session,
            voices,
            voices_dir: model_dir.join("voices"),
            vocab: tokenizer.model.vocab,
            name,
        })
    }

    fn speak(&mut self, text: &str, voice: &[u8], british: bool, speed: f32) -> AppResult<Vec<f32>> {
        let language = if british { "en-gb" } else { "en-us" };
        let phonemes = to_kokoro(&phonemize(text, language, true)?, british);
        let tokens = token_ids(&phonemes, &self.vocab);
        let count = tokens.len() - 2;
        if count > MAX_TOKENS {
            return Err(AppError::Other(
                "A sentence is too long for Kokoro. Add some punctuation.".to_string(),
            ));
        }

        // Input IDs: [1, seq_len]
        let input_ids = ort::value::Tensor::from_array(([1, tokens.len()], tokens))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;
        // Style vector: [1, 256]
        let style = ort::value::Tensor::from_array(([1, STYLE_DIM], style_for(voice, count)?))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;
        // Speed: [1]
        let speed = ort::value::Tensor::from_array(([1], vec![speed]))
            .map_err(|e| AppError::Inference(format!("Tensor error: {}", e)))?;

        let outputs = self
            .session
            .run(ort::inputs![input_ids, style, speed])
            .map_err(|e| AppError::Inference(format!("Kokoro inference failed: {}", e)))?;
        let (_shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .map_err(|e| AppError::Inference(format!("Output extract error: {}", e)))?;
        Ok(data.to_vec())
    }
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

    fn synthesize_stream(
        &mut self,
        text: &str,
        params: &SynthesisParams,
        sink: &mut Sink,
    ) -> AppResult<()> {
        let chunks = speech_chunks(text, 250);
        if chunks.is_empty() {
            return Err(AppError::Other("Text is empty".to_string()));
        }

        let voice_info = self
            .voices
            .iter()
            .find(|v| v.id == params.voice_id)
            .ok_or_else(|| AppError::Other(format!("Unknown voice: {}", params.voice_id)))?;
        let british = voice_info.language == "en_GB";
        let voice = std::fs::read(self.voices_dir.join(format!("{}.bin", voice_info.id)))
            .map_err(|e| AppError::Inference(format!("Cannot read voice file: {}", e)))?;

        for chunk in chunks {
            if !sink(self.speak(&chunk, &voice, british, params.speed)?) {
                break;
            }
        }
        Ok(())
    }
}

/// Token 0 marks the start and the end.
fn token_ids(phonemes: &str, vocab: &HashMap<String, i64>) -> Vec<i64> {
    let sounds = phonemes
        .chars()
        .filter_map(|c| vocab.get(&c.to_string()).copied());
    std::iter::once(0).chain(sounds).chain([0]).collect()
}

/// A voice file holds one style vector for each possible token count.
fn style_for(voice: &[u8], token_count: usize) -> AppResult<Vec<f32>> {
    let row_bytes = STYLE_DIM * 4;
    let rows = voice.len() / row_bytes;
    if rows == 0 {
        return Err(AppError::Inference("Voice file is too short".to_string()));
    }
    let start = token_count.min(rows - 1) * row_bytes;
    Ok(voice[start..start + row_bytes]
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
        .collect())
}

/// Rewrites espeak's sounds into Kokoro's symbols, following the table in the
/// espeak fallback of misaki, Kokoro's own phonemizer.
fn to_kokoro(ipa: &str, british: bool) -> String {
    const COMMON: [(&str, &str); 14] = [
        ("a^ɪ", "I"),
        ("a^ʊ", "W"),
        ("d^ʒ", "ʤ"),
        ("e^ɪ", "A"),
        ("t^ʃ", "ʧ"),
        ("ɔ^ɪ", "Y"),
        ("ə^l", "ᵊl"),
        ("ʲ", ""),
        ("ɚ", "əɹ"),
        ("r", "ɹ"),
        ("x", "k"),
        ("ç", "k"),
        ("ɐ", "ə"),
        ("ɬ", "l"),
    ];
    const AMERICAN: [(&str, &str); 4] = [("o^ʊ", "O"), ("ɜːɹ", "ɜɹ"), ("ɜː", "ɜɹ"), ("ː", "")];
    const BRITISH: [(&str, &str); 2] = [("e^ə", "ɛː"), ("ə^ʊ", "Q")];

    let accent: &[(&str, &str)] = if british { &BRITISH } else { &AMERICAN };
    COMMON
        .iter()
        .chain(accent)
        .fold(ipa.to_string(), |text, (from, to)| text.replace(from, to))
        .replace('^', "")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surrounds_tokens_with_the_pad_token() {
        let vocab = HashMap::from([("a".to_string(), 43), ("b".to_string(), 44)]);
        assert_eq!(token_ids("ab#", &vocab), vec![0, 43, 44, 0]);
    }

    #[test]
    fn picks_the_style_row_matching_the_token_count() {
        let voice: Vec<u8> = (0..3 * STYLE_DIM).flat_map(|i| (i as f32).to_le_bytes()).collect();
        assert_eq!(style_for(&voice, 2).unwrap()[0], (2 * STYLE_DIM) as f32);
        // Past the last row the last one is used.
        assert_eq!(style_for(&voice, 99).unwrap()[0], (2 * STYLE_DIM) as f32);
        assert!(style_for(&[0; 12], 0).is_err());
    }

    #[test]
    fn writes_sounds_the_way_kokoro_was_trained_on() {
        assert_eq!(to_kokoro("d^ʒˈʌd^ʒ ɡˌo^ʊ ma^ɪ bˈɔ^ɪ", false), "ʤˈʌʤ ɡˌO mI bˈY");
        assert_eq!(to_kokoro("ɡˌə^ʊ", true), "ɡˌQ");
    }
}
