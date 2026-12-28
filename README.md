# TTS Studio

A desktop app for downloading, managing, and running local TTS models — like LM Studio, but for text-to-speech. Built with Tauri v2 (Rust) + React/TypeScript.

## Prerequisites

- **Node.js** 18+
- **Rust** (stable toolchain)
- **macOS** (primary target; cross-platform later)
- **espeak-ng** (`brew install espeak-ng`), which Piper and Kokoro use to turn text into phonemes

## Quick Start

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Install frontend dependencies
npm install

# Run in development mode (launches desktop app)
npm run tauri dev
```

### Troubleshooting

**`cargo metadata` not found when running `npm run tauri dev`**

Rust/Cargo is not installed. Install it with the `rustup` command above.

**`Permission denied` when installing Rust (`could not amend shell profile`)**

Your shell profile file (e.g. `~/.bash_profile` or `~/.zshrc`) may be owned by `root` instead of your user. Fix it with:

```bash
# Check ownership
ls -la ~/.bash_profile ~/.zshrc

# Fix ownership (replace YOUR_USERNAME with your macOS username)
sudo chown YOUR_USERNAME:staff ~/.bash_profile
sudo chown YOUR_USERNAME:staff ~/.zshrc
```

Then re-run the `rustup` installer.

## How It Works

1. **Models** — Browse available TTS models (Piper voices, Kokoro v1.0). Download them with one click; files are stored in `~/.tts-studio/models/`.
2. **Speak** — Type text, pick a downloaded model and voice, and press Generate (⌘↩). It plays sentence by sentence as it is generated; Stop (Esc) cancels. Replay it or export as WAV.
3. **Settings** — Configure models directory, default speed, etc. Persisted to `~/.tts-studio/settings.json`.

## Voice Cloning

The Voices page records your voice; Speak then lists it under "My Voice (Qwen3-TTS)".
Needs Apple Silicon and a one-time `uv sync` in `voice_engine/`. See `voice_engine/README.md`.

## Supported Models

| Model | Engine | Size | Sample Rate | Notes |
|-------|--------|------|-------------|-------|
| Piper Amy (Low) | piper | 16 MB | 22.05 kHz | English female, fast inference |
| Piper Lessac (Medium) | piper | 63 MB | 22.05 kHz | English female, good quality/speed balance |
| Piper LibriTTS (High) | piper | 75 MB | 22.05 kHz | English multi-speaker, best Piper quality |
| Kokoro v1.0 | kokoro | 330 MB | 24 kHz | 82M params, multiple voices, highest quality |

Models are downloaded from HuggingFace. The catalog is built into the app (`src-tauri/catalog.json`).

## Project Structure

```
tts_studio/
├── src-tauri/                        # Rust backend
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── catalog.json                  # Built-in model catalog
│   └── src/
│       ├── lib.rs                    # App builder, command registration
│       ├── main.rs                   # Entry point
│       ├── state.rs                  # AppState (Mutex-wrapped shared state)
│       ├── error.rs                  # Unified error type
│       ├── commands/
│       │   ├── models.rs             # list/download/delete models
│       │   ├── synthesis.rs          # load/unload/synthesize
│       │   ├── audio.rs              # play/stop/export
│       │   └── settings.rs           # get/update settings
│       ├── models/
│       │   ├── registry.rs           # Scan installed models on disk
│       │   ├── downloader.rs         # HuggingFace download with progress
│       │   └── manifest.rs           # Type definitions
│       ├── inference/
│       │   ├── engine.rs             # TtsEngine trait
│       │   ├── phonemes.rs        # Text to phonemes (espeak-ng)
│       │   ├── text.rs            # Sentence splitting
│       │   ├── piper.rs              # Piper VITS engine (ONNX)
│       │   └── kokoro.rs             # Kokoro engine (ONNX + style vectors)
│       └── audio/
│           ├── player.rs             # rodio playback
│           └── export.rs             # WAV export via hound
├── src/                              # React frontend
│   ├── main.tsx, App.tsx, index.css
│   ├── api/                          # Typed Tauri invoke() wrappers
│   ├── types/                        # TypeScript type definitions
│   ├── hooks/                        # useModels, useSynthesis, useAudioPlayer, useSettings
│   └── pages/
│       ├── SynthesisPage.tsx         # Text input, controls, playback
│       ├── ModelHubPage.tsx          # Browse/download/manage models
│       └── SettingsPage.tsx
├── package.json
├── vite.config.ts
└── index.html
```

## Architecture

**Inference** runs natively in Rust via the `ort` crate (ONNX Runtime bindings). Text is first turned into phonemes by the `espeak-ng` program, run as a separate process so its GPL code is not linked into the app. Voice cloning runs in a Python worker (see Voice Cloning).

The core abstraction:

```rust
pub trait TtsEngine: Send {
    fn name(&self) -> &str;
    fn voices(&self) -> Vec<VoiceInfo>;
    fn synthesize(&mut self, text: &str, params: &SynthesisParams) -> AppResult<SynthesisOutput>;
    fn sample_rate(&self) -> u32;
}
```

Both Piper and Kokoro implement this trait. Adding a new engine means implementing `TtsEngine` and adding an entry to `catalog.json`.

**Key Rust dependencies:**

| Crate | Purpose |
|-------|---------|
| `ort` 2.x | ONNX Runtime for model inference |
| `rodio` | Audio playback |
| `hound` | WAV file export |
| `reqwest` (stream) | Model downloads from HuggingFace |
| `tauri` v2 | Desktop app framework |
| `tauri-plugin-dialog` | Native file save dialog |

## Build for Production

```bash
npm run tauri build
```

The built app bundle will be in `src-tauri/target/release/bundle/`.

## Runtime Storage

```
~/.tts-studio/
├── settings.json
└── models/
    ├── piper-en-amy-low/
    │   ├── manifest.json
    │   ├── en_US-amy-low.onnx
    │   └── en_US-amy-low.onnx.json
    ├── kokoro-v1/
    │   ├── manifest.json
    │   ├── kokoro-v1.0.onnx
    │   ├── tokenizer.json
    │   └── voices/af_heart.bin, ...
    └── ...
```
