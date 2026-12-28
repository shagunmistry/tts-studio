import base64
import io
import json
import tempfile
import types
import unittest
from pathlib import Path

import numpy as np
import soundfile as sf

import tts


class FakeModel:
    """Stands in for the 3 GB model: two pieces of audio for each text chunk."""

    def generate(self, **kwargs):
        for level in (0.25, 0.5):
            yield types.SimpleNamespace(audio=[level, level])



class VoiceEngineTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        tts.VOICES_DIR = Path(self.tmp.name) / "voices"

    def clip(self, seconds=5, level=0.3):
        path = Path(self.tmp.name) / f"in-{seconds}-{level}.wav"
        t = np.linspace(0, seconds, int(24000 * seconds), endpoint=False)
        sf.write(path, level * np.sin(2 * np.pi * 220 * t), 24000)
        return path

    def test_chunks_keep_all_words_and_stay_short(self):
        text = "One sentence here. " * 60 + "\n\nLast paragraph."
        chunks = tts.chunk_text(text)
        self.assertEqual(" ".join(chunks).split(), text.split())
        self.assertTrue(all(len(c) <= tts.CHUNK_CHARS for c in chunks))

    def test_add_list_delete(self):
        voice = tts.add_voice("My Voice", self.clip(), "hello there")
        self.assertEqual(voice["id"], "my-voice")
        self.assertEqual([v["name"] for v in tts.list_voices()], ["My Voice"])
        tts.delete_voice("my-voice")
        self.assertEqual(tts.list_voices(), [])

    def test_rejects_silence_short_clip_and_missing_transcript(self):
        for args in [(self.clip(level=0.0), "words"), (self.clip(seconds=1), "words"), (self.clip(), " ")]:
            with self.assertRaises(ValueError):
                tts.add_voice("x", *args)
        self.assertEqual(tts.list_voices(), [])

    def test_voice_id_cannot_leave_voices_dir(self):
        with self.assertRaises(ValueError):
            tts.delete_voice("../..")

    def fake_voice(self):
        tts.add_voice("me", self.clip(), "hello there")
        self.addCleanup(setattr, tts, "_model", tts._model)
        tts._model = FakeModel()

    def serve(self, **request):
        replies = io.StringIO()
        line = json.dumps({"cmd": "synthesize", "voice": "me", "text": "One.\nTwo.", **request})
        tts.serve([line], replies)
        return [json.loads(reply) for reply in replies.getvalue().splitlines()]

    def test_speak_streams_every_piece_with_pauses(self):
        self.fake_voice()
        pieces = list(tts.speak("me", "One.\nTwo.", stream=True))
        pause = tts.SAMPLE_RATE // 4
        self.assertEqual([len(p) for p in pieces], [2, 2, pause + 2, 2])

    def test_serve_sends_chunks_then_a_reply(self):
        self.fake_voice()
        replies = self.serve()
        self.assertEqual(len(replies), 5)
        first = np.frombuffer(base64.b64decode(replies[0]["chunk"]), dtype="<i2")
        self.assertEqual(first.tolist(), [8192, 8192])
        self.assertTrue(replies[-1]["ok"])

    def test_serve_stops_when_cancelled(self):
        self.fake_voice()
        flag = Path(self.tmp.name) / "cancel"
        flag.touch()
        self.assertEqual(self.serve(cancel=str(flag)), [{"ok": True, "data": {}}])


if __name__ == "__main__":
    unittest.main()
