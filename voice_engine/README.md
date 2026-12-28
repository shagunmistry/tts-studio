# Voice engine

Clones a voice from a short clip with [Qwen3-TTS 1.7B Base (8-bit, MLX)](https://huggingface.co/mlx-community/Qwen3-TTS-12Hz-1.7B-Base-8bit).
Runs on Apple Silicon only. TTS Studio uses it for the Voices page; it also works on its own.

```bash
uv sync                                  # one-time setup
uv run tts.py record me                  # read the script aloud
uv run tts.py speak me "Hello there" --play
uv run tts.py batch me lines.txt         # output/001.wav, 002.wav, ...
uv run tts.py add me clip.m4a "exact words in the clip"
uv run tts.py voices
uv run python -m unittest test_tts
```

The model (about 3 GB) downloads on first use. Voices are saved in
`~/.tts-studio/voices/`, outside the repo.

The app finds this folder by its path at build time, so it works from a source
checkout (`npm run tauri dev`), not as a standalone packaged app.
