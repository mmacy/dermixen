"""Check which kick patterns justify a grid correction."""

import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from synth import track, write_wav  # noqa: E402
from test_grid_check import BPM, HALF_BEAT, run  # noqa: E402


class GridConfidence(unittest.TestCase):
    """Exercise the JSON and text reports with the same synthetic recordings."""

    def report(self, samples, *, reliable, first=0.5):
        """Read one report and check whether the tool offers a correction."""
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "clip.wav"
            write_wav(path, samples)
            args = (path, "--bpm", BPM, "--first-beat", first, "--to", 176)
            code, out = run(*args, "--json")
            self.assertEqual(code, 0, out)
            result = json.loads(out)
            self.assertEqual(result["checks"], 22)
            self.assertLessEqual(result["inliers"], result["detections"])
            self.assertLessEqual(result["detections"], result["checks"])
            self.assertAlmostEqual(result["inlier_fraction"], result["inliers"] / 22)
            self.assertIs(result["reliable"], reliable, result)
            if not reliable:
                self.assertIsNone(result["correction"])
                _, text = run(*args)
                self.assertNotIn("--first-beat ", text)
                self.assertNotIn("tempo fits", text)
            return result

    def test_stable_offset_has_a_correction(self):
        result = self.report(track(BPM, 78, 0.5), reliable=True, first=0.58)
        self.assertAlmostEqual(result["correction"]["bpm"], BPM, delta=0.02)
        self.assertAlmostEqual(result["correction"]["first_beat"], 0.5, delta=0.04)
        self.assertFalse(result["competing_onsets_ms"])

    def test_a_short_run_before_a_long_break_is_too_little_evidence(self):
        short = track(BPM, 78, 0.5, kick_beats=lambda i: i < 16, bass_beats=lambda i: False)
        result = self.report(short, reliable=False)
        self.assertGreaterEqual(result["detections"], 2)
        self.assertLessEqual(result["detections"], 4)
        self.assertEqual(result["reason"], "insufficient")

    def test_silence_has_no_detections(self):
        quiet = track(BPM, 78, 0.5, gain=lambda i: 0)
        result = self.report(quiet, reliable=False)
        self.assertEqual(result["detections"], 0)
        self.assertEqual(result["reason"], "insufficient")

    def test_two_regular_pulses_are_ambiguous(self):
        kicks = track(BPM, 78, 0.5)
        other = track(BPM, 78, 0.5 + HALF_BEAT, bass_beats=lambda i: False)
        result = self.report(0.6 * (kicks + other), reliable=False)
        self.assertGreaterEqual(len(result["competing_onsets_ms"]), 2)
        self.assertEqual(result["reason"], "ambiguous")

    def test_an_isolated_displacement_does_not_shift_the_grid(self):
        kicks = track(BPM, 78, 0.5, kick_beats=lambda i: not 64 <= i < 80)
        late = track(BPM, 78, 0.6, kick_beats=lambda i: 64 <= i < 80, bass_beats=lambda i: False)
        result = self.report(0.7 * (kicks + late), reliable=True)
        self.assertLess(result["inliers"], result["detections"])
        self.assertAlmostEqual(result["correction"]["bpm"], BPM, delta=0.02)
        self.assertAlmostEqual(result["correction"]["first_beat"], 0.5, delta=0.04)

    def test_frequent_disagreements_with_the_line_preclude_a_correction(self):
        """Even a sweep on every check can leave the fitted line unsupported."""
        import numpy as np

        sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
        import grid_check

        beats = np.arange(22) * 8
        offsets = np.array([0, 110, -85, 45, -140, 165, -30, 85, -45, 150, -75] * 2)
        report, _ = grid_check.assess(beats, offsets, [[x] for x in offsets], 22, 0.5, 425)
        self.assertEqual(report.detections, 22)
        self.assertLess(report.inliers, 11)
        self.assertEqual(report.reason, "inconsistent")
        self.assertFalse(report.reliable)
        self.assertIsNone(report.correction)
