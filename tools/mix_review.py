#!/usr/bin/env python3
"""Build an offline Auditioner from a Dermixen project and its library."""

import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import wave

import transition_review
from decoding import SAMPLE_RATE, find_dermixen


def ffmpeg(*args):
    """Run FFmpeg without replacing files or taking input from the terminal."""
    return subprocess.check_output(["ffmpeg", "-nostdin", "-v", "error", "-n", *args])


def encode_track(wav, item, out, sampler):
    """Encode a solo and append up to 30 seconds from its middle to the sampler."""
    with wave.open(str(wav), "rb") as audio:
        duration = audio.getnframes() / audio.getframerate()
        if duration < 0.2 or not any(
            any(block) for block in iter(lambda: audio.readframes(8192), b"")
        ):
            raise ValueError(f"Empty solo: {item['title']}")
    item["duration"] = round(duration)
    fade = min(1, duration / 8)
    ffmpeg(
        "-i",
        wav,
        "-af",
        f"afade=t=in:d=0.04,afade=t=out:st={duration - fade}:d={fade}",
        "-metadata",
        "artist=" + item["artist"],
        "-metadata",
        "title=" + item["title"],
        "-metadata",
        f"track={item['n']}",
        "-b:a",
        "256k",
        out / item["file"],
    )
    length = min(30, duration)
    at = (duration - length) / 2
    edge = min(0.25, length / 4)
    sampler.write(
        ffmpeg(
            "-ss",
            str(at),
            "-i",
            wav,
            "-t",
            str(length),
            "-af",
            f"afade=t=in:d={edge},afade=t=out:st={length - edge}:d={edge}",
            "-ac",
            "2",
            "-ar",
            str(SAMPLE_RATE),
            "-f",
            "s16le",
            "-",
        )
    )


def player(review):
    """Embed data as JSON while keeping track names out of HTML markup."""
    template = Path(__file__).with_name("mix_review.html").read_text(encoding="utf-8")
    return template.replace("REVIEW_DATA", json.dumps(review).replace("<", r"\u003c"))


def build(mix, output, title, library=None, *, transitions=False, audio=None):
    """Generate a new review directory for the ordered tracks of a project."""
    if output.exists():
        raise FileExistsError(output)
    if audio and not transitions:
        raise ValueError("--audio requires --transitions")
    dx = find_dermixen()
    raw = mix.read_bytes()
    doc = json.loads(raw)
    if not doc["tracks"]:
        raise ValueError("Choose a nonempty project")
    cmd = [dx, "library", "query", "--json"]
    if library:
        cmd.extend(["--library", library])
    tags = {r["hash"]: r["metadata"] for r in json.loads(subprocess.check_output(cmd))}
    review = {"title": title, "id": hashlib.sha256(raw).hexdigest()}
    if transitions:
        return transition_review.build(
            dx, mix, output, review, doc["tracks"], tags, audio
        )
    review["tracks"] = []
    playlist = ["#EXTM3U"]
    chapters = [";FFMETADATA1"]
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        command = [dx, "render", mix, work / "solos", "--solos", "--json"]
        solos = json.loads(subprocess.check_output(command))["solos"]
        output.mkdir(parents=True, exist_ok=False)
        audio = work / "sampler.pcm"
        with audio.open("wb") as sampler:
            for solo in solos:
                index = solo["position"] - 1
                track = doc["tracks"][index]
                meta = tags.get(track["hash"]) or {}
                item = dict(
                    n=index + 1,
                    file=f"{index + 1:02d}.mp3",
                    hash=track["hash"],
                    artist=meta.get("artist") or "Unknown artist",
                    title=meta.get("title") or Path(track["path"]).stem,
                )
                label = " ".join(f"{item['artist']} – {item['title']}".splitlines())
                print(f"{index + 1:02d} {label}", flush=True)
                start = sampler.tell() // 4
                encode_track(Path(solo["path"]), item, output, sampler)
                review["tracks"].append(item)
                playlist.extend([f"#EXTINF:{item['duration']},{label}", item["file"]])
                escaped = "".join(("\\" if c in "\\=;#" else "") + c for c in label)
                chapters.extend(
                    [
                        "[CHAPTER]",
                        f"TIMEBASE=1/{SAMPLE_RATE}",
                        f"START={start}",
                        f"END={sampler.tell() // 4}",
                        f"title={index + 1:02d} {escaped}",
                    ]
                )
        metadata = work / "sampler.ffmeta"
        metadata.write_text("\n".join(chapters) + "\n", encoding="utf-8")
        ffmpeg(
            "-f",
            "s16le",
            "-ar",
            str(SAMPLE_RATE),
            "-ac",
            "2",
            "-i",
            audio,
            "-f",
            "ffmetadata",
            "-i",
            metadata,
            "-map",
            "0:a",
            "-map_chapters",
            "1",
            "-metadata",
            "title=" + title + " – Quick listen",
            "-b:a",
            "256k",
            output / "Quick-listen.mp3",
        )
    (output / "All.m3u8").write_text("\n".join(playlist) + "\n", encoding="utf-8")
    (output / "Review.json").write_text(
        json.dumps(review, indent=2) + "\n", encoding="utf-8"
    )
    (output / "Auditioner.html").write_text(player(review), encoding="utf-8")


def main():
    """Build the Auditioner and its audio for one local review."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mix", type=Path)
    parser.add_argument(
        "output", type=Path, help="New folder for the Auditioner and audio"
    )
    parser.add_argument("--title", help="Mix name for the Auditioner and copied picks")
    parser.add_argument("--library", type=Path)
    parser.add_argument(
        "--transitions",
        action="store_true",
        help="Review and flag handovers in a draft mix",
    )
    parser.add_argument(
        "--audio",
        type=Path,
        help="Reuse the draft's full MP3 or WAV with --transitions",
    )
    args = parser.parse_args()
    try:
        build(
            args.mix,
            args.output,
            args.title or args.mix.stem,
            args.library,
            transitions=args.transitions,
            audio=args.audio,
        )
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Review failed: {error}\n")


if __name__ == "__main__":
    main()
