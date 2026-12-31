//! Author a long blend and render a set at one playback speed.

mod common;

use common::{dermixen, json, ok};
use dermixen_core::{Beats, Bpm, Decibels, EnvelopeNode, Mix, Seconds};
use dermixen_media::{WavDepth, decode, write_wav};
use dermixen_testkit::synth;
use std::{fs, path::Path};

fn read(dir: &Path) -> Mix {
    Mix::from_json(&fs::read_to_string(dir.join("set.dmx")).unwrap()).unwrap()
}

#[test]
#[ignore = "custom blend"]
fn the_rise_starts_at_the_given_beat_and_leaves_the_previous_transition_alone() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let audio = synth::kicks(Bpm(120.0), Seconds::ZERO, Seconds(210.0));
    write_wav(&dir.join("a.wav"), &audio, WavDepth::Int16).unwrap();
    ok(&dermixen(dir, &[], &["mix", "new", "set.dmx"]));
    for outro in ["160", "208"] {
        ok(&dermixen(
            dir,
            &[],
            &[
                "mix", "add", "set.dmx", "a.wav", "--bpm", "120", "--intro", "0", "--outro", outro,
                "--preset", "beatmix",
            ],
        ));
    }
    let mut before = read(dir);
    let custom = EnvelopeNode {
        at: Beats(17.0),
        value: Decibels(-4.25),
    };
    before.tracks[1].volume.insert(custom).unwrap();
    fs::write(dir.join("set.dmx"), before.to_json()).unwrap();
    ok(&dermixen(
        dir,
        &[],
        &[
            "mix",
            "add",
            "set.dmx",
            "a.wav",
            "--bpm",
            "120",
            "--intro",
            "128",
            "--blend-bars",
            "48",
            "--swap-beats",
            "96",
            "--hold-mids",
        ],
    ));
    let mix = read(dir);
    assert_eq!(mix.tracks[0], before.tracks[0]);
    let (outgoing, incoming) = (&mix.tracks[1], &mix.tracks[2]);
    assert!(outgoing.volume.nodes().contains(&custom));
    assert_eq!(incoming.anchors.intro, Beats(128.0));
    let rise = incoming.volume.nodes();
    assert_eq!(rise[0].at, Beats(128.0));
    assert_eq!(rise[0].value, Decibels::SILENCE);
    assert_eq!(rise.last().unwrap().at, Beats(320.0));
    assert_eq!(rise.last().unwrap().value, Decibels::UNITY);
    assert_eq!(incoming.eq.low.value_at(Beats(223.0)), Decibels::SILENCE);
    assert_eq!(incoming.eq.low.value_at(Beats(224.0)), Decibels::UNITY);
    assert!(incoming.eq.mid.value_at(Beats(223.0)).0 < 0.0);
    assert_eq!(incoming.eq.mid.value_at(Beats(320.0)), Decibels::UNITY);
    assert_eq!(outgoing.eq.low.value_at(Beats(304.0)), Decibels::SILENCE);
    assert_eq!(outgoing.volume.value_at(Beats(303.0)), Decibels::UNITY);
    assert_eq!(outgoing.volume.value_at(Beats(400.0)), Decibels::SILENCE);
}

#[test]
#[ignore = "fixed playback tempo"]
fn a_constant_mix_tempo_changes_the_pitch_of_each_unlocked_track() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    ok(&dermixen(dir, &[], &["mix", "new", "set.dmx"]));
    let add = |name: &str, bpm: &str| {
        ok(&dermixen(
            dir,
            &[],
            &[
                "mix",
                "add",
                "set.dmx",
                name,
                "--bpm",
                bpm,
                "--intro",
                "0",
                "--outro",
                "12",
                "--no-keylock",
                "--preset",
                "beatmix",
                "--bars",
                "1",
            ],
        ));
    };
    for (name, bpm, hz) in [("a.wav", "120", 440.0), ("b.wav", "150", 660.0)] {
        write_wav(
            &dir.join(name),
            &synth::sine(hz, 0.2, Seconds(8.0)),
            WavDepth::Int16,
        )
        .unwrap();
        add(name, bpm);
    }
    let before = read(dir);
    let curve = before.timeline().unwrap().curve;
    assert_ne!(
        curve.bpm_at_beat(Beats(12.0)),
        curve.bpm_at_beat(Beats(16.0))
    );
    ok(&dermixen(
        dir,
        &[],
        &["mix", "set-tempo", "set.dmx", "105.55"],
    ));
    let after = read(dir);
    for (a, b) in before.tracks.iter().zip(&after.tracks) {
        assert_eq!(a.grid, b.grid);
        assert_eq!(a.anchors, b.anchors);
        assert_eq!(a.volume, b.volume);
        assert_eq!(a.eq, b.eq);
        assert!(!b.keylock);
    }
    ok(&dermixen(dir, &[], &["render", "set.dmx", "mix.wav"]));
    let rendered = decode(&dir.join("mix.wav")).unwrap();
    for (start, hz, bpm) in [(1, 440.0, 120.0), (11, 660.0, 150.0)] {
        let crossings = rendered.audio.frames[start * 44100..(start + 1) * 44100]
            .windows(2)
            .filter(|pair| pair[0][0] < 0.0 && pair[1][0] >= 0.0)
            .count();
        assert!((crossings as f64 - hz * 105.55 / bpm).abs() < 1.1);
    }
    add("a.wav", "120");
    let shown = json(&dermixen(dir, &[], &["mix", "show", "set.dmx", "--json"]));
    assert_eq!(shown["fixed_bpm"], 105.55);
    let timeline = read(dir).timeline().unwrap();
    for beat in 0..=40 {
        assert_eq!(
            timeline.curve.bpm_at_beat(Beats(f64::from(beat))),
            Bpm(105.55)
        );
    }
}
