"""Voice cloning with Qwen3-TTS on Apple Silicon.

Used two ways: as a command line tool, and as a worker process for TTS Studio
(`serve`, one JSON request per line on stdin, one JSON reply per line on stdout).
"""

import argparse
import base64
import json
import logging
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import numpy as np
import soundfile as sf

MODEL_ID = "mlx-community/Qwen3-TTS-12Hz-1.7B-Base-8bit"
VOICES_DIR = Path.home() / ".tts-studio" / "voices"
SAMPLE_RATE = 24000
CHUNK_CHARS = 160
# Seconds of audio in each streamed piece: smaller starts sooner. On an M1 Pro, 0.5 halved
# the wait for first audio compared with 2.0 and still generated faster than real time.
STREAM_SECONDS = 0.5
# Read aloud when recording a voice. Keep each under 15 seconds at a relaxed pace.
# The first has names from several languages; it is the default.
SCRIPT = (
    "Good morning, everyone! Priya and Arjun are joining from Bengaluru, and Zhang Wei "
    "is calling from Shenzhen. Thank you, Fatima and José, for the thorough update. "
    "Which question should we tackle first?"
)
SCRIPTS = [
    SCRIPT,
    "The morning light came through the kitchen window while I made coffee. "
    "I like to read a few pages before the day gets busy, don't you?",
]

_model = None


# Voices

def slugify(name):
    slug = re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")
    if not slug:
        raise ValueError("Voice name needs at least one letter or number")
    return slug


def voice_dir(voice_id):
    if slugify(voice_id) != voice_id:
        raise ValueError(f"Invalid voice id: {voice_id}")
    return VOICES_DIR / voice_id


def list_voices():
    return [json.loads(p.read_text()) for p in sorted(VOICES_DIR.glob("*/profile.json"))]


def add_voice(name, audio_path, transcript):
    """Save a reference clip and its transcript as a voice. Replaces a same-named voice."""
    transcript = transcript.strip()
    if not transcript:
        raise ValueError("A transcript of the clip is required")
    voice_id = slugify(name)
    with tempfile.TemporaryDirectory() as tmp:
        wav = Path(tmp) / "ref.wav"
        # afconvert ships with macOS and reads m4a, mp3, wav, aiff and more.
        done = subprocess.run(
            ["/usr/bin/afconvert", "-f", "WAVE", "-d", f"LEI16@{SAMPLE_RATE}", "-c", "1",
             str(audio_path), str(wav)],
            capture_output=True, text=True,
        )
        if done.returncode != 0:
            raise ValueError(f"Could not read audio file: {done.stderr.strip()}")
        samples, rate = sf.read(wav, dtype="float32")
        seconds = len(samples) / rate
        if not 3 <= seconds <= 30:
            raise ValueError(f"Clip is {seconds:.1f}s long; use 3 to 30 seconds (5 to 15 is best)")
        if np.abs(samples).max() < 0.02:
            raise ValueError(
                "Clip is silent or nearly silent. Check the microphone, and allow access in "
                "System Settings > Privacy & Security > Microphone."
            )
        target = voice_dir(voice_id)
        target.mkdir(parents=True, exist_ok=True)
        shutil.copy(wav, target / "ref.wav")
    profile = {"id": voice_id, "name": name.strip(), "transcript": transcript,
               "seconds": round(seconds, 1)}
    (target / "profile.json").write_text(json.dumps(profile, indent=2))
    return profile


def delete_voice(voice_id):
    shutil.rmtree(voice_dir(voice_id))


# Recording

class Recorder:
    def __init__(self):
        import sounddevice as sd

        self.blocks = []
        self.stream = sd.InputStream(
            samplerate=SAMPLE_RATE, channels=1, dtype="float32",
            callback=lambda data, *_: self.blocks.append(data.copy()),
        )
        self.stream.start()

    def stop(self, path):
        self.stream.stop()
        self.stream.close()
        audio = np.concatenate(self.blocks) if self.blocks else np.zeros((0, 1))
        sf.write(path, audio, SAMPLE_RATE)


# Speech

def chunk_text(text):
    """Split into pieces of at most CHUNK_CHARS, preferring sentence ends."""
    chunks = []
    for paragraph in filter(None, (p.strip() for p in text.split("\n"))):
        current = ""
        for sentence in re.split(r"(?<=[.!?;:])\s+", paragraph):
            words = [sentence] if len(sentence) <= CHUNK_CHARS else sentence.split()
            for piece in words:
                if current and len(current) + 1 + len(piece) > CHUNK_CHARS:
                    chunks.append(current)
                    current = ""
                current = f"{current} {piece}".strip()
        if current:
            chunks.append(current)
    return chunks


def _expected_warning(record):
    """mlx-audio loads the tokenizer with transformers, which does not know this model type."""
    return "model of type `qwen3_tts`" not in record.getMessage()


def load():
    global _model
    if _model is None:
        import mlx.core as mx
        from mlx_audio.tts.utils import load_model

        # Keeps peak memory down on 16 GB machines.
        mx.set_cache_limit(10**9)
        logging.getLogger("transformers.configuration_utils").addFilter(_expected_warning)
        _model = load_model(MODEL_ID)
    return _model


def speak(voice_id, text, stream=False):
    """Yield the speech as float32 pieces, in order. With `stream`, each arrives as it is made."""
    folder = voice_dir(voice_id)
    if not (folder / "profile.json").exists():
        raise ValueError(f"No voice called '{voice_id}'")
    transcript = json.loads((folder / "profile.json").read_text())["transcript"]
    chunks = chunk_text(text)
    if not chunks:
        raise ValueError("There is no text to speak")
    pause = np.zeros(SAMPLE_RATE // 4, dtype=np.float32)
    options = {"stream": True, "streaming_interval": STREAM_SECONDS} if stream else {}
    for number, chunk in enumerate(chunks):
        first = True
        for result in load().generate(
            text=chunk, ref_audio=str(folder / "ref.wav"), ref_text=transcript, **options
        ):
            audio = np.array(result.audio, dtype=np.float32)
            if first and number:
                audio = np.concatenate([pause, audio])
            first = False
            yield audio


def synthesize(voice_id, text, out_path):
    samples = np.concatenate(list(speak(voice_id, text)))
    sf.write(out_path, samples, SAMPLE_RATE, subtype="PCM_16")
    return len(samples) / SAMPLE_RATE


def encode(samples):
    """Base64 of little-endian 16-bit PCM."""
    pcm = (np.clip(samples, -1.0, 1.0) * 32767).round().astype("<i2")
    return base64.b64encode(pcm.tobytes()).decode("ascii")


# Worker for the desktop app

def serve(requests=None, replies=None):
    if replies is None:
        # Libraries print to stdout; keep it clean for replies.
        replies = os.fdopen(os.dup(1), "w")
        os.dup2(2, 1)
    recorder = None
    global _model

    for line in requests or sys.stdin:
        try:
            req = json.loads(line)
            cmd, data = req["cmd"], {}
            if cmd == "list":
                data = {"voices": list_voices(), "scripts": SCRIPTS}
            elif cmd == "add":
                data = add_voice(req["name"], req["path"], req["transcript"])
            elif cmd == "delete":
                delete_voice(req["id"])
            elif cmd == "record_start":
                if recorder is None:
                    recorder = Recorder()
            elif cmd == "record_stop":
                if recorder is None:
                    raise ValueError("Not recording")
                with tempfile.TemporaryDirectory() as tmp:
                    clip = Path(tmp) / "clip.wav"
                    active, recorder = recorder, None
                    active.stop(clip)
                    data = add_voice(req["name"], clip, req["transcript"])
            elif cmd == "load":
                load()
            elif cmd == "unload":
                _model = None
                if "mlx.core" in sys.modules:
                    sys.modules["mlx.core"].clear_cache()
            elif cmd == "synthesize":
                for audio in speak(req["voice"], req["text"], stream=True):
                    # The app creates this file when the user presses Stop.
                    if req.get("cancel") and os.path.exists(req["cancel"]):
                        break
                    print(json.dumps({"chunk": encode(audio)}), file=replies, flush=True)
            else:
                raise ValueError(f"Unknown command: {cmd}")
            reply = {"ok": True, "data": data}
        except Exception as error:
            reply = {"ok": False, "error": str(error)}
        print(json.dumps(reply), file=replies, flush=True)


# Command line

def main():
    parser = argparse.ArgumentParser(description="Clone your voice and speak text with it.")
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("serve", help="run as the TTS Studio worker")
    sub.add_parser("voices", help="list saved voices")
    record = sub.add_parser("record", help="record a voice from the microphone")
    record.add_argument("name")
    add = sub.add_parser("add", help="create a voice from an audio file")
    add.add_argument("name")
    add.add_argument("audio")
    add.add_argument("transcript", help="the exact words in the clip")
    speak = sub.add_parser("speak", help="speak text")
    speak.add_argument("voice")
    speak.add_argument("text")
    speak.add_argument("-o", "--out", default="speech.wav")
    speak.add_argument("--play", action="store_true")
    batch = sub.add_parser("batch", help="one WAV per non-empty line of a text file")
    batch.add_argument("voice")
    batch.add_argument("file")
    batch.add_argument("-o", "--out-dir", default="output")
    args = parser.parse_args()

    if args.cmd == "serve":
        serve()
    elif args.cmd == "voices":
        for v in list_voices():
            print(f"{v['id']}\t{v['seconds']}s\t{v['name']}")
    elif args.cmd == "record":
        print(f"\nRead this aloud in your normal voice:\n\n  {SCRIPT}\n")
        input("Press Enter to start recording...")
        recorder = Recorder()
        input("Recording. Press Enter when you finish...")
        with tempfile.TemporaryDirectory() as tmp:
            clip = Path(tmp) / "clip.wav"
            recorder.stop(clip)
            print(f"Saved voice '{add_voice(args.name, clip, SCRIPT)['id']}'")
    elif args.cmd == "add":
        print(f"Saved voice '{add_voice(args.name, args.audio, args.transcript)['id']}'")
    elif args.cmd == "speak":
        seconds = synthesize(args.voice, args.text, args.out)
        print(f"Wrote {args.out} ({seconds:.1f}s)")
        if args.play:
            subprocess.run(["/usr/bin/afplay", args.out])
    elif args.cmd == "batch":
        lines = [l.strip() for l in Path(args.file).read_text().splitlines() if l.strip()]
        out_dir = Path(args.out_dir)
        out_dir.mkdir(parents=True, exist_ok=True)
        for number, line in enumerate(lines, 1):
            path = out_dir / f"{number:03d}.wav"
            synthesize(args.voice, line, path)
            print(f"[{number}/{len(lines)}] {path}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, FileNotFoundError) as error:
        sys.exit(str(error))
