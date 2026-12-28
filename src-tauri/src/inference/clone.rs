//! Voice cloning. The model runs in a Python worker (`voice_engine/tts.py serve`)
//! that takes one JSON request per line and answers with one JSON reply per line,
//! after any number of `{"chunk": ...}` lines of audio.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};

use base64::prelude::{Engine as _, BASE64_STANDARD};
use serde_json::{json, Value};

use crate::error::{AppError, AppResult};
use crate::inference::engine::{Sink, SynthesisParams, TtsEngine};
use crate::models::manifest::{InstalledModel, ModelManifest, ModelSource, VoiceInfo};

pub const MODEL_ID: &str = "qwen3-tts-clone";
const SAMPLE_RATE: u32 = 24000;

fn engine_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../voice_engine")
}

struct Process {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The worker starts on first use and is restarted if it dies.
#[derive(Default)]
pub struct VoiceWorker(Option<Process>);

fn spawn(mut command: Command) -> AppResult<Process> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let stdin = child.stdin.take().expect("piped stdin");
    let stdout = BufReader::new(child.stdout.take().expect("piped stdout"));
    Ok(Process { child, stdin, stdout })
}

/// Little-endian 16-bit PCM to samples.
fn decode(chunk: &str) -> AppResult<Vec<f32>> {
    let bytes = BASE64_STANDARD
        .decode(chunk)
        .map_err(|e| AppError::Inference(format!("Bad audio from the voice engine: {e}")))?;
    Ok(bytes
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
        .collect())
}

impl VoiceWorker {
    fn start() -> AppResult<Process> {
        let dir = engine_dir();
        let python = dir.join(".venv/bin/python");
        if !python.exists() {
            return Err(AppError::Other(
                "Voice engine is not set up. Run `uv sync` in voice_engine/.".to_string(),
            ));
        }
        let mut command = Command::new(python);
        command.arg(dir.join("tts.py")).arg("serve");
        spawn(command)
    }

    pub fn request(&mut self, request: &Value) -> AppResult<Value> {
        self.stream(request, &mut |_| {})
    }

    /// Sends a request and hands over each chunk of audio that comes before the reply.
    pub fn stream(
        &mut self,
        request: &Value,
        on_chunk: &mut dyn FnMut(Vec<f32>),
    ) -> AppResult<Value> {
        if self.0.is_none() {
            self.0 = Some(Self::start()?);
        }
        let process = self.0.as_mut().expect("worker just started");

        let mut sent = writeln!(process.stdin, "{request}");
        loop {
            let mut line = String::new();
            let read = sent.and_then(|_| process.stdout.read_line(&mut line));
            sent = Ok(());
            if !matches!(read, Ok(n) if n > 0) {
                self.0 = None;
                return Err(AppError::Other(
                    "Voice engine stopped unexpectedly. See the terminal for details.".to_string(),
                ));
            }

            let mut reply: Value = serde_json::from_str(&line)?;
            if let Some(chunk) = reply["chunk"].as_str() {
                on_chunk(decode(chunk)?);
            } else if reply["ok"] == true {
                return Ok(reply["data"].take());
            } else {
                let error = reply["error"].as_str().unwrap_or("unknown error");
                return Err(AppError::Other(error.to_string()));
            }
        }
    }

    pub fn is_running(&self) -> bool {
        self.0.is_some()
    }
}

/// The model entry shown in the app once at least one voice has been saved.
pub fn installed_model() -> Option<InstalledModel> {
    let voices_dir = dirs::home_dir()?.join(".tts-studio").join("voices");
    let mut voices: Vec<VoiceInfo> = std::fs::read_dir(voices_dir)
        .ok()?
        .filter_map(|entry| {
            let text = std::fs::read_to_string(entry.ok()?.path().join("profile.json")).ok()?;
            let profile: Value = serde_json::from_str(&text).ok()?;
            Some(VoiceInfo {
                id: profile["id"].as_str()?.to_string(),
                name: profile["name"].as_str()?.to_string(),
                language: "cloned".to_string(),
                quality: "high".to_string(),
            })
        })
        .collect();
    if voices.is_empty() {
        return None;
    }
    voices.sort_by(|a, b| a.name.cmp(&b.name));

    Some(InstalledModel {
        manifest: ModelManifest {
            id: MODEL_ID.to_string(),
            name: "My Voice (Qwen3-TTS)".to_string(),
            engine: "clone".to_string(),
            description: "Voice cloning with Qwen3-TTS 1.7B Base 8-bit on MLX.".to_string(),
            size_mb: 3100,
            sample_rate: SAMPLE_RATE,
            voices,
            files: Vec::new(),
            source: ModelSource {
                repo_id: "mlx-community/Qwen3-TTS-12Hz-1.7B-Base-8bit".to_string(),
                revision: "main".to_string(),
            },
        },
        path: engine_dir().to_string_lossy().to_string(),
        installed_at: String::new(),
    })
}

pub struct CloneEngine {
    worker: Arc<Mutex<VoiceWorker>>,
}

impl CloneEngine {
    /// Loads the model, downloading it (about 3 GB) the first time.
    pub fn load(worker: Arc<Mutex<VoiceWorker>>) -> AppResult<Self> {
        worker.lock().unwrap().request(&json!({ "cmd": "load" }))?;
        Ok(Self { worker })
    }
}

impl Drop for CloneEngine {
    fn drop(&mut self) {
        let mut worker = self.worker.lock().unwrap();
        if worker.is_running() {
            let _ = worker.request(&json!({ "cmd": "unload" }));
        }
    }
}

impl TtsEngine for CloneEngine {
    fn name(&self) -> &str {
        "Qwen3-TTS voice clone"
    }

    fn voices(&self) -> Vec<VoiceInfo> {
        installed_model().map(|m| m.manifest.voices).unwrap_or_default()
    }

    fn synthesize_stream(
        &mut self,
        text: &str,
        params: &SynthesisParams,
        sink: &mut Sink,
    ) -> AppResult<()> {
        // The worker stops between chunks once this file exists.
        let cancel = std::env::temp_dir().join(format!("tts-studio-cancel-{}", std::process::id()));
        let _ = std::fs::remove_file(&cancel);
        let mut wanted = true;
        let result = self.worker.lock().unwrap().stream(
            &json!({
                "cmd": "synthesize",
                "voice": params.voice_id,
                "text": text,
                "cancel": cancel,
            }),
            &mut |piece| {
                if wanted && !sink(piece) {
                    wanted = false;
                    let _ = std::fs::write(&cancel, "");
                }
            },
        );
        let _ = std::fs::remove_file(&cancel);
        result.map(|_| ())
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_worker(script: &str) -> VoiceWorker {
        let mut command = Command::new("/bin/sh");
        command.args(["-c", script]);
        VoiceWorker(Some(spawn(command).unwrap()))
    }

    #[test]
    fn reads_chunks_until_the_reply() {
        // "AEAAwA==" is the samples 16384 and -16384.
        let mut worker = fake_worker(
            r#"while read line; do echo '{"chunk":"AEAAwA=="}'; echo '{"chunk":"AEAAwA=="}'; echo '{"ok":true,"data":{}}'; done"#,
        );
        for _ in 0..2 {
            let mut pieces = Vec::new();
            worker.stream(&json!({}), &mut |piece| pieces.push(piece)).unwrap();
            assert_eq!(pieces, vec![vec![0.5, -0.5], vec![0.5, -0.5]]);
        }
    }

    #[test]
    fn keeps_the_worker_after_an_error_part_way() {
        let mut worker = fake_worker(
            r#"while read line; do echo '{"chunk":"AEAAwA=="}'; echo '{"ok":false,"error":"boom"}'; done"#,
        );
        let error = worker.stream(&json!({}), &mut |_| {}).unwrap_err();
        assert_eq!(error.to_string(), "boom");
        assert!(worker.is_running());
    }

    /// Needs the model and a saved voice: `CLONE_TEST_VOICE=<id> cargo test -- --ignored`
    #[test]
    #[ignore]
    fn speaks_through_the_worker() {
        let voice_id = std::env::var("CLONE_TEST_VOICE").expect("CLONE_TEST_VOICE");
        let mut engine = CloneEngine::load(Arc::default()).unwrap();
        let params = SynthesisParams {
            model_id: MODEL_ID.to_string(),
            voice_id,
            text: "Testing the app's voice engine.".to_string(),
            speed: 1.0,
        };
        let output = engine.synthesize(&params.text, &params).unwrap();
        assert!(output.duration_secs > 0.5);

        let missing = SynthesisParams { voice_id: "nobody".to_string(), ..params };
        assert!(engine.synthesize(&missing.text, &missing).is_err());
    }
}
