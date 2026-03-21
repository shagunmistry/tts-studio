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

#[derive(Debug, Clone, Serialize)]
pub struct SynthesisOutput {
    pub audio_data: Vec<f32>,
    pub sample_rate: u32,
    pub duration_secs: f32,
}

pub trait TtsEngine: Send {
    fn name(&self) -> &str;
    fn voices(&self) -> Vec<VoiceInfo>;
    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput>;
    fn sample_rate(&self) -> u32;
}
