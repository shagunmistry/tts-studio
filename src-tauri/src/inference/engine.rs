use crate::error::AppResult;
use crate::models::manifest::VoiceInfo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesisParams {
    pub model_id: String,
    pub voice_id: String,
    pub text: String,
    pub speed: f32,
}

#[derive(Debug, Clone)]
pub struct SynthesisOutput {
    pub audio_data: Vec<f32>,
    pub sample_rate: u32,
    pub duration_secs: f32,
}

/// Takes each piece of audio as it is made. Returns false to stop generating.
pub type Sink<'a> = dyn FnMut(Vec<f32>) -> bool + 'a;

/// ONNX Runtime threads. Measured on an M1 Pro: 6 synthesizes about 20% faster
/// than 4, and 8 is no faster than 6.
pub fn intra_threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get().min(6))
}

pub trait TtsEngine: Send {
    fn name(&self) -> &str;
    fn voices(&self) -> Vec<VoiceInfo>;
    fn sample_rate(&self) -> u32;
    fn synthesize_stream(
        &mut self,
        text: &str,
        params: &SynthesisParams,
        sink: &mut Sink,
    ) -> AppResult<()>;

    /// The whole clip at once.
    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput> {
        let mut audio_data = Vec::new();
        self.synthesize_stream(text, params, &mut |piece| {
            audio_data.extend(piece);
            true
        })?;
        let sample_rate = self.sample_rate();
        Ok(SynthesisOutput {
            duration_secs: audio_data.len() as f32 / sample_rate as f32,
            sample_rate,
            audio_data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TwoPieces;

    impl TtsEngine for TwoPieces {
        fn name(&self) -> &str {
            "two"
        }
        fn voices(&self) -> Vec<VoiceInfo> {
            Vec::new()
        }
        fn sample_rate(&self) -> u32 {
            4
        }
        fn synthesize_stream(
            &mut self,
            _text: &str,
            _params: &SynthesisParams,
            sink: &mut Sink,
        ) -> AppResult<()> {
            if sink(vec![0.1, 0.2]) {
                sink(vec![0.3, 0.4]);
            }
            Ok(())
        }
    }

    #[test]
    fn collects_streamed_pieces() {
        let params = SynthesisParams {
            model_id: String::new(),
            voice_id: String::new(),
            text: "x".to_string(),
            speed: 1.0,
        };
        let output = TwoPieces.synthesize("x", &params).unwrap();
        assert_eq!(output.audio_data, vec![0.1, 0.2, 0.3, 0.4]);
        assert_eq!(output.duration_secs, 1.0);
        assert_eq!(output.sample_rate, 4);
    }
}
