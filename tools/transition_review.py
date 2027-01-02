"""Prepare an offline review of the handovers in a finished Dermixen draft."""

import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


def focus(dx, mix, track, position, start, end):
    """Find an incoming bass exchange on the render clock, or use the overlap center."""
    lows = track["eq"]["low"]
    for left, right in zip(lows, lows[1:]):
        if left["db"] > -12 or right["db"] < -3:
            continue
        # The end of a low EQ ramp may be just before the downbeat.
        command = [
            dx,
            "mix",
            "show",
            mix,
            "--track",
            str(position),
            "--beat",
            str(right["beat"]),
            "--json",
        ]
        seconds = json.loads(subprocess.check_output(command))["cue"]["seconds"]
        if start <= seconds <= end:
            return seconds, "Bass swap"
    return (start + end) / 2, "Midpoint" if start < end else "Cut"


def transitions(dx, mix, tracks, layout, tags):
    """Pair consecutive audible tracks, retaining original positions across muted decks."""

    def label(track):
        metadata = tags.get(track["hash"]) or {}
        title = metadata.get("title") or Path(track["path"]).stem
        artist = metadata.get("artist")
        return f"{artist} – {title}" if artist else title

    audible = [t for t in layout["tracks"] if t["audible_start_seconds"] is not None]
    if len(audible) < 2:
        raise ValueError("Transition review needs at least two audible tracks")
    for outgoing, incoming in zip(audible, audible[1:]):
        a, b = outgoing["position"], incoming["position"]
        start = incoming["audible_start_seconds"]
        end = outgoing["audible_end_seconds"]
        center, kind = focus(dx, mix, tracks[b - 1], b, start, end)
        if start > end:
            kind = "Gap"
        yield dict(
            outgoing=a,
            incoming=b,
            before=label(outgoing),
            after=label(incoming),
            start=max(0, min(start, end) - 10),
            end=min(layout["length_seconds"], max(start, end) + 10),
            center=center,
            kind=kind,
        )


def build(dx, mix, output, review, tracks, tags, audio):
    """Write a self-contained player and one continuous mix for instant seeking."""
    layout = json.loads(subprocess.check_output([dx, "mix", "show", mix, "--json"]))
    review["transitions"] = list(transitions(dx, mix, tracks, layout, tags))
    if audio:
        if audio.suffix.lower() not in {".mp3", ".wav"}:
            raise ValueError("Choose an MP3 or WAV render")
        report = json.loads(
            subprocess.check_output(
                [
                    "ffprobe",
                    "-v",
                    "error",
                    "-select_streams",
                    "a:0",
                    "-show_entries",
                    "stream=duration",
                    "-of",
                    "json",
                    audio,
                ]
            )
        )
        if (
            not report["streams"]
            or abs(
                float(report["streams"][0].get("duration", "inf"))
                - layout["length_seconds"]
            )
            > 0.25
        ):
            raise ValueError(
                "Audio duration does not match the draft. Use a full render."
            )
        with audio.open("rb") as stream:
            review["id"] += "-" + hashlib.file_digest(stream, "sha256").hexdigest()
    review["file"] = "mix" + (audio.suffix.lower() if audio else ".mp3")
    output.parent.mkdir(exist_ok=True, parents=True)
    with tempfile.TemporaryDirectory(dir=output.parent) as folder:
        work = Path(folder)
        target = work / review["file"]
        if audio:
            shutil.copyfile(audio, target)
        else:
            subprocess.run([dx, "render", mix, target], check=True)
        template = (
            Path(__file__)
            .with_name("transition_review.html")
            .read_text(encoding="utf-8")
        )
        data = json.dumps(review).replace("<", r"\u003c")
        (work / "Auditioner.html").write_text(
            template.replace("REVIEW_DATA", data), encoding="utf-8"
        )
        (work / "Review.json").write_text(
            json.dumps(review, indent=2) + "\n", encoding="utf-8"
        )
        output.mkdir()
        for artifact in work.iterdir():
            artifact.rename(output / artifact.name)
