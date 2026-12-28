//! Speaks with the real models. Put the catalog's files in `<dir>/<model id>/`, then
//! `TTS_MODELS_DIR=<dir> TTS_OUT=<dir> cargo test --release -- --ignored real_models --nocapture`

use std::path::PathBuf;
use std::time::Instant;

use crate::audio::export::export_wav;
use crate::inference::engine::{SynthesisParams, TtsEngine};
use crate::inference::kokoro::KokoroEngine;
use crate::inference::piper::PiperEngine;
use crate::models::manifest::ModelManifest;

const TEXT: &str = "The quick brown fox jumps over the lazy dog. \
    Please call Stella, and ask her to bring these things from the store: \
    six spoons of fresh snow peas, five thick slabs of blue cheese, and a snack for her brother Bob. \
    We also need a small plastic snake and a big toy frog for the kids.";

#[test]
#[ignore]
fn real_models_speak() {
    let models = PathBuf::from(std::env::var("TTS_MODELS_DIR").expect("TTS_MODELS_DIR"));
    let out = PathBuf::from(std::env::var("TTS_OUT").expect("TTS_OUT"));
    let catalog: Vec<ModelManifest> =
        serde_json::from_str(include_str!("../../catalog.json")).unwrap();

    for model in catalog {
        let dir = models.join(&model.id);
        let started = Instant::now();
        let mut engine: Box<dyn TtsEngine> = match model.engine.as_str() {
            "piper" => Box::new(PiperEngine::load(&dir, model.voices.clone(), model.name).unwrap()),
            _ => Box::new(KokoroEngine::load(&dir, model.voices.clone(), model.name).unwrap()),
        };
        let load = started.elapsed().as_secs_f32();

        for voice in &model.voices {
            let params = SynthesisParams {
                model_id: model.id.clone(),
                voice_id: voice.id.clone(),
                text: TEXT.to_string(),
                speed: 1.0,
            };
            let started = Instant::now();
            let mut first = None;
            engine
                .synthesize_stream(TEXT, &params, &mut |_| {
                    first.get_or_insert_with(|| started.elapsed().as_secs_f32());
                    true
                })
                .unwrap();
            let first = first.expect("no audio");
            let started = Instant::now();
            let audio = engine.synthesize(TEXT, &params).unwrap();
            let took = started.elapsed().as_secs_f32();
            println!(
                "BENCH {} {} load={load:.2}s first={first:.2}s synth={took:.2}s audio={:.1}s realtime={:.1}x",
                model.id,
                voice.id,
                audio.duration_secs,
                audio.duration_secs / took
            );
            let path = out.join(format!("{}--{}.wav", model.id, voice.id));
            export_wav(&audio.audio_data, audio.sample_rate, &path).unwrap();
        }
    }
}
