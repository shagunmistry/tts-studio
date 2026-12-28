# Engine Optimization Implementation Plan

> **For agentic workers:** execute natively, task by task, with superpowers:test-driven-development. No subagents. Do not commit: the user has not asked for commits.

**Goal:** Sound starts playing soon after the user presses Synthesize, and each engine setting is backed by a measurement on this Mac.

**Architecture:** Engines push audio chunk by chunk into a sink; the app appends each chunk to the playing audio. A generation counter cancels stale work. The voice worker streams chunks as JSON lines.

**Tech Stack:** Rust (`ort`, `rodio`), Python (`mlx-audio` 0.6.13), React.

**Spec:** the four-step order agreed in conversation (correctness, benchmark, streaming, model tuning). Correctness is done.

## Global Constraints
- Target: M1 Pro, 16 GB. espeak-ng stays a separate process.
- Change a default only if it is measurably faster and transcribes no worse (Whisper word error rate).

## Review Focus
- Stop pressed during generation: no more audio arrives, and the next request works.
- Synthesize pressed twice quickly: only the newer request is heard.
- Voice model slower than real time: playback must not stutter without the user knowing why.
- Voice worker error halfway through a stream: error shown, worker still usable.
- Model switched during generation: the window does not freeze.

### Task 1: Chunked synthesis in the engines
**Files:** `inference/engine.rs`, `piper.rs`, `kokoro.rs`, `vits.rs`, `generic_onnx.rs`, `text.rs`
**Produces:** `TtsEngine::synthesize_stream(&mut self, text: &str, params: &SynthesisParams, sink: &mut dyn FnMut(Vec<f32>) -> bool) -> AppResult<()>` (sink returns false to cancel); provided `synthesize()` collects it. `text::speech_chunks(text, max_chars) -> Vec<String>` cuts a long first sentence at its first clause so audio starts sooner.
- [ ] Tests: `collects_streamed_chunks`, `stops_when_the_sink_says_so`, `cuts_a_long_first_sentence_at_a_clause`; watch fail; implement; pass.

### Task 2: Play while generating
**Files:** `audio/player.rs`, `commands/synthesis.rs`, `commands/audio.rs`, `state.rs`, `SynthesisPage.tsx`, `useSynthesis.ts`, `types/synthesis.ts`
**Produces:** `AppState::generation: AtomicU64`; `AudioPlayer::{start(), append(&[f32], u32)}`; command result `{ sample_rate, duration_secs, first_audio_secs }` (no samples sent to the UI); `unload_model` runs off the main thread; Stop cancels generation.
- [ ] Test: `a_newer_request_cancels_the_older_one`; watch fail; implement; `cargo test` and `npm run build` pass.

### Task 3: Streamed voice cloning
**Files:** `voice_engine/tts.py`, `test_tts.py`, `inference/clone.rs`
**Produces:** `tts.speak(voice_id, text, stream)` yields float32 arrays. Worker replies `{"chunk": <base64 LE i16>}` lines, then `{"ok": ...}`. Request field `cancel` is a path; the worker stops when it exists.
- [ ] Tests (Python, fake model): `speak_streams_every_chunk_with_pauses`, `serve_sends_chunks_then_a_reply`, `serve_stops_when_cancelled`; Rust: `reads_chunks_until_the_reply` against a fake worker script; watch fail; implement; pass.

### Task 4: Tune Kokoro and Piper
**Files:** `inference/e2e_tests.rs` (benchmark), `catalog.json`, engine session setup
- [ ] Measure model variants (fp32, fp16, q8f16, int8), threads (2, 4, 6, 8) and first-run warm-up; check word error rate.
- [ ] Apply only the winners; rerun all voices.

### Task 5: Measure and tune voice cloning
**Files:** `voice_engine/tts.py`
- [ ] With a synthetic reference voice outside `~/.tts-studio`, measure time to first audio, real-time factor and peak memory for the current model and smaller ones.
- [ ] Choose model and streaming interval from the numbers; record results below.

## Results

All five tasks done, 2026-12-28, on an M1 Pro (release build).

**Kokoro, 18 s passage, 4 threads:** fp32 5.14 s, fp16 5.19 s, q8f16 12.33 s, int8 12.32 s. Kept fp32.

**Threads (generation time, s):**

| Model | 2 | 4 | 6 | 8 |
|---|---|---|---|---|
| Kokoro | 8.80 | 5.14 | 4.21 | 4.12 |
| Piper Lessac | 1.12 | 0.74 | 0.62 | 0.64 |
| Piper LibriTTS | 7.12 | 3.70 | 3.08 | 3.04 |

Set to 6. A warm-up run changed nothing measurable, so none was added.

**First audio after streaming:** Amy 0.14 s, Lessac 0.11 s, LibriTTS 0.54 s, Kokoro 0.77–0.83 s.

**Voice cloning, 7.8 s of speech, interval 2.0 s:**

| Model | First audio | Time / audio length | Peak memory |
|---|---|---|---|
| 1.7B 8-bit (kept) | 1.61 s | 0.66 | 5.0 GB |
| 1.7B 4-bit | 1.45 s | 0.60 | 4.2 GB |
| 0.6B 8-bit | 1.17 s | 0.52 | 3.9 GB |

**Interval on 1.7B 8-bit:** 2.0 → 1.61 s first audio; 1.0 → 1.12 s; 0.5 → 0.88 s; 0.32 → 0.77 s. No gaps at any. Set to 0.5.

Whisper transcribed every cloned clip with no errors. It does not measure how much the voice sounds like the speaker.
