//! Render-relative track windows, cue times and handover clips.

mod common;

use common::{dermixen, json, ok};
use dermixen_core::{
    Anchors, BeatGrid, Beats, Bpm, Decibels, Envelope, EnvelopeNode, Mix, Samples, TempoNode, Track,
};
use dermixen_media::{Audio, WavDepth, hash_file, write_wav};
use std::path::Path;

fn track(dir: &Path, seconds: usize, intro: f64, outro: f64, marker: Option<usize>) -> Track {
    let path = dir.join(if marker.is_some() {
        "marker.wav"
    } else {
        "silent.wav"
    });
    let mut audio = Audio {
        frames: vec![[0.0; 2]; seconds * 44_100],
    };
    if let Some(sample) = marker {
        audio.frames[sample] = [0.75; 2];
    }
    write_wav(&path, &audio, WavDepth::Int16).unwrap();
    Track {
        hash: hash_file(&path).unwrap(),
        path,
        length: audio.len(),
        grid: BeatGrid {
            first_beat: Samples(11_025),
            bpm: Bpm(120.0),
        },
        anchors: Anchors {
            intro: Beats(intro),
            outro: Beats(outro),
        },
        keylock: false,
        gain: Decibels::UNITY,
        volume: Envelope::new(),
        eq: Default::default(),
        tempo: vec![],
    }
}

fn levels(nodes: &[(f64, f64)]) -> Envelope {
    Envelope::from_nodes(
        nodes
            .iter()
            .map(|&(beat, db)| EnvelopeNode {
                at: Beats(beat),
                value: Decibels(db),
            })
            .collect(),
    )
    .unwrap()
}

fn near(value: &serde_json::Value, expected: f64) {
    assert!(
        (value.as_f64().unwrap() - expected).abs() <= 1.0 / 44_100.0,
        "{value} versus {expected}"
    );
}

#[test]
#[ignore = "Audible windows and track cues"]
fn cue_inside_a_ramp_locates_the_rendered_pulse() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let mut first = track(dir, 16, 0.0, 12.0, None);
    first.volume = levels(&[(0.0, -90.0)]);
    first.tempo.push(TempoNode {
        at: Beats(12.0),
        bpm: Bpm(120.0),
    });
    // The pulse is at local beat 8.5, 4.5 seconds into the file.
    let mut second = track(dir, 16, 4.0, 24.0, Some(198_450));
    second.tempo.push(TempoNode {
        at: Beats(16.0),
        bpm: Bpm(150.0),
    });
    second.volume = levels(&[
        (0.0, -120.0),
        (4.0, 0.0),
        (5.0, -90.0),
        (6.0, -90.0),
        (7.0, 0.0),
        (16.0, 0.0),
        (20.0, -120.0),
    ]);
    let mut mix = Mix::new();
    mix.tracks.extend([first, second]);
    std::fs::write(dir.join("set.dmx"), mix.checked_json().unwrap()).unwrap();
    let report = json(&dermixen(
        dir,
        &[],
        &[
            "mix", "show", "set.dmx", "--track", "2", "--beat", "8.5", "--json",
        ],
    ));
    let muted = &report["tracks"][0];
    assert_eq!(
        muted.get("audible_start_seconds"),
        Some(&serde_json::Value::Null)
    );
    assert_eq!(
        muted.get("audible_end_seconds"),
        Some(&serde_json::Value::Null)
    );
    let incoming = &report["tracks"][1];
    near(&incoming["start_seconds"], 4.0);
    // The threshold crossings at local beats 1 and 19 bracket an internal gap.
    near(&incoming["audible_start_seconds"], 4.75);
    near(
        &incoming["audible_end_seconds"],
        6.25 + 12.0 * 120.0 / 270.0 + 3.0 * 60.0 / 150.0,
    );
    let cue = &report["cue"];
    assert_eq!(cue["position"], 2);
    assert_eq!(cue["beat"], 8.5);
    ok(&dermixen(dir, &[], &["render", "set.dmx", "out.wav"]));
    let mut wav = hound::WavReader::open(dir.join("out.wav")).unwrap();
    let peak = wav
        .samples::<i16>()
        .step_by(2)
        .map(|sample| sample.unwrap().unsigned_abs())
        .enumerate()
        .max_by_key(|&(_, value)| value)
        .unwrap();
    assert!(peak.1 > 1000);
    assert!((cue["seconds"].as_f64().unwrap() * 44_100.0 - peak.0 as f64).abs() < 4.0);
}

#[test]
#[ignore = "Audible and centered handovers"]
fn a_long_rise_and_a_muted_tail_define_the_clip() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let mut first = track(dir, 240, 0.0, 80.0, None);
    first.volume = levels(&[(176.0, 0.0), (336.0, -90.0)]);
    let mut second = first.clone();
    second.anchors = Anchors {
        intro: Beats(32.0),
        outro: Beats(400.0),
    };
    second.volume = levels(&[(32.0, -90.0), (288.0, 0.0)]);
    let mut mix = Mix::new();
    mix.tracks.extend([first, second]);
    std::fs::write(dir.join("set.dmx"), mix.checked_json().unwrap()).unwrap();
    let render = |options: &[&str]| {
        let mut args = vec!["render", "set.dmx", "out.wav", "--handover", "2", "--json"];
        args.extend_from_slice(options);
        json(&dermixen(dir, &[], &args))
    };
    let full = render(&["--audible", "--before", "5", "--after", "8"]);
    near(&full["handover"]["from_seconds"], 35.25);
    near(&full["handover"]["rise_seconds"], 5.0);
    near(&full["handover"]["outgoing_end_seconds"], 133.0);
    near(&full["length_seconds"], 141.0);
    let centered = render(&["--center-beat", "128", "--for", "120"]);
    near(&centered["handover"]["from_seconds"], 28.25);
    near(&centered["handover"]["center_seconds"], 60.0);
    near(&centered["length_seconds"], 120.0);
}
