"""Tests for offline track selection at the mix's playback settings."""

import io
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
import wave

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import mix_review as review  # noqa: E402
from synth import track, write_wav  # noqa: E402


class MixReviewTest(unittest.TestCase):
    @unittest.skipUnless(shutil.which("ffmpeg"), "Requires FFmpeg")
    def test_sampler_centers_long_solos_and_keeps_short_ones(self):
        rate = review.SAMPLE_RATE
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            wav = root / "solo.wav"
            for duration in (40, 8):
                with self.subTest(duration=duration):
                    with wave.open(str(wav), "wb") as audio:
                        audio.setparams((2, 2, rate, 0, "NONE", ""))
                        for second in range(duration):
                            frame = (second * 100).to_bytes(2, "little") * 2
                            audio.writeframes(frame * rate)
                    sampler = io.BytesIO()
                    item = dict(
                        n=1, title="Test", artist="Test", file=f"{duration}.mp3"
                    )
                    review.encode_track(wav, item, root, sampler)
                    length = min(duration, 30)
                    data = sampler.getvalue()
                    self.assertEqual(len(data), 4 * rate * length)
                    self.assertEqual(item["duration"], duration)
                    self.assertEqual(
                        data[rate * 4 : rate * 4 + 2],
                        (100 * (1 + (duration - length) // 2)).to_bytes(2, "little"),
                    )

    def test_metadata_stays_inside_the_player_script(self):
        title = "</script><em>Remix</em>"
        html = review.player({"title": title})
        self.assertNotIn(title, html)
        self.assertIn(r"\u003c/script>", html)

    @unittest.skipUnless(shutil.which("ffmpeg"), "Requires FFmpeg")
    def test_review_of_a_tempo_ramp(self):
        dx = review.find_dermixen()
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            mix, output = root / "test.dmx", root / "review"
            wav, db = root / "pulse.wav", root / "library.sqlite"
            write_wav(wav, track(120, 12, 0))
            subprocess.check_output([dx, "mix", "new", mix])
            subprocess.check_output(
                [
                    dx,
                    "mix",
                    "add",
                    mix,
                    wav,
                    "--bpm",
                    "120",
                    "--intro",
                    "0",
                    "--outro",
                    "16",
                    "--library",
                    db,
                ]
            )
            doc = json.loads(mix.read_text())
            deck = doc["tracks"][0]
            deck["tempo"] = [{"beat": 16, "bpm": 150}]
            deck["volume"] = [
                {"beat": 0, "db": -90},
                {"beat": 8, "db": 0},
                {"beat": 16, "db": -90},
            ]
            mix.write_text(json.dumps(doc))
            original = mix.read_bytes()
            subprocess.check_output(
                [sys.executable, review.__file__, mix, output, "--library", db]
            )
            self.assertEqual(mix.read_bytes(), original)
            manifest = json.loads((output / "Review.json").read_text())
            (item,) = manifest["tracks"]
            self.assertEqual(
                set(item), {"n", "hash", "title", "artist", "duration", "file"}
            )
            self.assertEqual(item["hash"], deck["hash"])
            self.assertEqual(item["duration"], round(16 * 120 / (120 + 150)))
            self.assertIn(item["file"], (output / "All.m3u8").read_text())
            page = (output / "Auditioner.html").read_text()
            self.assertIn(item["hash"], page)
            self.assertIn("<title>Auditioner</title>", page)
            self.assertIn("<audio controls", page)
            self.assertNotIn("Groove", page)
            self.assertNotIn("Bright", page)
            for name in (item["file"], "Quick-listen.mp3"):
                self.assertGreater((output / name).stat().st_size, 0)
            with self.assertRaises(FileExistsError):
                review.build(mix, output, "Second pass", db)

    @unittest.skipUnless(shutil.which("ffmpeg"), "Requires FFmpeg")
    def test_fixed_tempo_preserves_solo_length_and_track_number(self):
        dx = review.find_dermixen()
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            mix, db = root / "mix.dmx", root / "library.sqlite"
            wav, output = root / "pulse.wav", root / "review"
            write_wav(wav, track(140, 20, 0))
            subprocess.check_output([dx, "mix", "new", mix])
            subprocess.check_output(
                [
                    dx,
                    "mix",
                    "add",
                    mix,
                    wav,
                    "--bpm",
                    "140",
                    "--intro",
                    "0",
                    "--outro",
                    "32",
                    "--library",
                    db,
                    "--no-keylock",
                    "--fixed-bpm",
                    "105",
                ]
            )
            doc = json.loads(mix.read_text())
            deck = doc["tracks"][0]
            deck["gain_db"] = 0
            deck["volume"] = [
                {"beat": 0, "db": -90},
                {"beat": 8, "db": 0},
                {"beat": 28, "db": -90},
            ]
            muted = dict(deck, volume=[{"beat": 0, "db": -90}])
            doc["tracks"] = [muted, deck]
            mix.write_text(json.dumps(doc))
            review.build(mix, output, "Fixed tempo", db)
            (item,) = json.loads((output / "Review.json").read_text())["tracks"]
            self.assertEqual(item["duration"], 16)
            self.assertEqual(item["n"], 2)
            self.assertEqual(item["file"], "02.mp3")
            self.assertTrue((output / "02.mp3").exists())
