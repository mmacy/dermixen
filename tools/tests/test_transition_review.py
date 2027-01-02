"""Exercise transition review against the Dermixen render clock."""

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))
import mix_review  # noqa: E402
import transition_review as review  # noqa: E402
from synth import track, write_wav  # noqa: E402


class TransitionReviewTest(unittest.TestCase):
    def test_muted_tracks_midpoint_cut_and_gap(self):
        tracks = [{"eq": {"low": []}} for _ in range(5)]
        spans = [(0, 12), (None, None), (4, 20), (20, 30), (32, 36)]
        layout = {
            "length_seconds": 36,
            "tracks": [
                dict(
                    position=n,
                    path=f"{n}.wav",
                    hash=str(n),
                    audible_start_seconds=start,
                    audible_end_seconds=end,
                )
                for n, (start, end) in enumerate(spans, 1)
            ],
        }
        first, cut, gap = review.transitions(None, None, tracks, layout, {})
        self.assertEqual((first["outgoing"], first["incoming"]), (1, 3))
        self.assertEqual((first["start"], first["center"], first["end"]), (0, 8, 22))
        self.assertEqual(first["kind"], "Midpoint")
        self.assertEqual((cut["center"], cut["kind"]), (20, "Cut"))
        self.assertEqual((gap["center"], gap["kind"], gap["end"]), (31, "Gap", 36))
        layout["tracks"] = layout["tracks"][:2]
        with self.assertRaisesRegex(ValueError, "two audible"):
            list(review.transitions(None, None, tracks, layout, {}))

    def test_audio_requires_transition_mode(self):
        with self.assertRaisesRegex(ValueError, "--transitions"):
            mix_review.build(None, Path("unused"), "Draft", audio=Path("mix.wav"))

    @unittest.skipUnless(shutil.which("ffprobe"), "Requires ffprobe")
    def test_draft_and_saved_render_share_the_same_bass_swap(self):
        dx = mix_review.find_dermixen()
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            mix, db, wav = (
                root / "draft.dmx",
                root / "library.sqlite",
                root / "kick.wav",
            )
            write_wav(wav, track(120, 40, 0))
            subprocess.check_output([dx, "mix", "new", mix])
            for flags in (
                ["--fixed-bpm", "105.55"],
                ["--blend-bars", "8", "--swap-beats", "20"],
            ):
                subprocess.check_output(
                    [
                        dx,
                        "mix",
                        "add",
                        mix,
                        wav,
                        "--library",
                        db,
                        "--bpm",
                        "120",
                        "--intro",
                        "8",
                        "--outro",
                        "44",
                        "--no-keylock",
                        *flags,
                    ]
                )
            old = mix.read_bytes()
            expected = json.loads(
                subprocess.check_output(
                    [dx, "mix", "show", mix, "--track", "2", "--beat", "28", "--json"]
                )
            )["cue"]["seconds"]
            output = root / "transitions"
            mix_review.build(mix, output, "</script> Draft", db, transitions=True)
            manifest = json.loads((output / "Review.json").read_text())
            (row,) = manifest["transitions"]
            self.assertEqual(row["kind"], "Bass swap")
            self.assertAlmostEqual(row["center"], expected)
            self.assertLess(row["start"], expected - 10)
            self.assertGreater(row["end"], expected + 10)
            self.assertNotIn(
                "</script> Draft", (output / "Auditioner.html").read_text()
            )
            saved = root / "saved"
            mix_review.build(
                mix, saved, "Draft", db, transitions=True, audio=output / "mix.mp3"
            )
            self.assertEqual(
                json.loads((saved / "Review.json").read_text())["transitions"], [row]
            )
            self.assertEqual(
                (saved / "mix.mp3").read_bytes(), (output / "mix.mp3").read_bytes()
            )
            self.assertEqual(mix.read_bytes(), old)
            with self.assertRaises(FileExistsError):
                mix_review.build(mix, saved, "Draft", db, transitions=True)
            with self.assertRaisesRegex(ValueError, "duration"):
                mix_review.build(
                    mix, root / "wrong", "Draft", db, transitions=True, audio=wav
                )
            self.assertFalse((root / "wrong").exists())
