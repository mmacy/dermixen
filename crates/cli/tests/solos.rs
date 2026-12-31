//! Solo auditions keep the time and level of a deck in the full mix.

mod common;

use std::fs;
use std::path::Path;

use common::{dermixen, json, ok};
use dermixen_core::{
    Anchors, BeatGrid, Beats, Bpm, Decibels, Envelope, EnvelopeNode, EqEnvelopes, Mix, Samples,
    Seconds, TempoNode, Track,
};
use dermixen_media::{WavDepth, decode, hash_file, write_wav};
use dermixen_testkit::synth;

fn volume(points: &[(f64, f64)]) -> Envelope {
    Envelope::from_nodes(
        points
            .iter()
            .map(|&(at, db)| EnvelopeNode {
                at: Beats(at),
                value: Decibels(db),
            })
            .collect(),
    )
    .unwrap()
}

/// The first track owns the tempo nodes in the overlap. The second enters at
/// local beat two and fades out at beat eight, before the file ends.
fn fixture(dir: &Path, keylock: bool) -> Mix {
    let track = |name: &str, frequency, bpm| {
        let path = dir.join(name);
        let duration = Seconds(6.0);
        let audio = synth::sine(frequency, 0.2, duration);
        write_wav(&path, &audio, WavDepth::Int16).unwrap();
        Track {
            hash: hash_file(&path).unwrap(),
            path,
            length: duration.to_samples(),
            grid: BeatGrid {
                bpm: Bpm(bpm),
                first_beat: Samples(4410),
            },
            anchors: Anchors {
                intro: Beats(2.0),
                outro: Beats(6.0),
            },
            keylock,
            gain: Decibels(2.0),
            tempo: vec![],
            volume: Envelope::new(),
            eq: EqEnvelopes::default(),
        }
    };
    let mut a = track("a.wav", 330.0, 105.55);
    let mut b = track("b.wav", 760.0, 142.0);
    if keylock {
        a.tempo.push(TempoNode {
            at: Beats(11.0),
            bpm: Bpm(136.0),
        });
    }
    b.volume = volume(&[(2.0, -90.0), (4.0, -3.0), (7.0, -3.0), (8.0, -90.0)]);
    b.eq.mid = volume(&[(0.0, -35.0)]);
    let mut mix = Mix::new();
    mix.tracks = vec![a, b];
    fs::write(dir.join("set.dmx"), mix.to_json()).unwrap();
    mix
}

#[test]
#[ignore = "solo renders"]
fn a_solo_matches_the_same_span_of_a_mix_with_its_neighbor_muted() {
    for keylock in [true, false] {
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path();
        let mix = fixture(dir, keylock);
        let tl = mix.timeline().unwrap();
        let at =
            |beat| (tl.curve.time_at(tl.tracks[1].origin + Beats(beat)) - tl.start()).to_samples();
        let from = at(2.0);
        let length = at(8.0) - from;
        let mut reference = mix.clone();
        reference.tracks[0].volume = volume(&[(0.0, -90.0)]);
        reference.tracks[1].volume = Envelope::new();
        reference.tracks[1].eq = EqEnvelopes::default();
        fs::write(dir.join("reference.dmx"), reference.to_json()).unwrap();
        ok(&dermixen(
            dir,
            &[],
            &[
                "render",
                "reference.dmx",
                "reference.wav",
                "--from",
                &from.to_seconds().0.to_string(),
                "--for",
                &length.to_seconds().0.to_string(),
            ],
        ));
        let solo = json(&dermixen(
            dir,
            &[],
            &["render", "set.dmx", "solo.wav", "--solo", "2", "--json"],
        ));
        assert_eq!(solo["position"], 2);
        assert_eq!(solo["hash"], mix.tracks[1].hash.to_string());
        assert_eq!(solo["length_samples"], length.0);
        assert_eq!(
            Seconds(solo["from_seconds"].as_f64().unwrap()).to_samples(),
            from
        );
        assert!(
            dir.join(solo["path"].as_str().unwrap())
                .ends_with("solo.wav")
        );
        let expected = decode(&dir.join("reference.wav")).unwrap().audio;
        let actual = decode(&dir.join("solo.wav")).unwrap().audio;
        assert_eq!(actual.len(), expected.len());
        assert!(expected.frames.iter().any(|frame| frame[0].abs() > 0.05));
        assert!(
            actual
                .frames
                .iter()
                .zip(&expected.frames)
                .all(|(a, b)| a == b)
        );
        assert_eq!(
            fs::read_to_string(dir.join("set.dmx")).unwrap(),
            mix.to_json()
        );
        for track in &mix.tracks {
            assert_eq!(hash_file(&track.path).unwrap(), track.hash);
        }
    }
}

#[test]
#[ignore = "solo renders"]
fn a_batch_numbers_solos_and_refuses_to_reuse_the_output_directory() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mix = fixture(dir, false);
    let args = ["render", "set.dmx", "solos", "--solos", "--json"];
    let batch = json(&dermixen(dir, &[], &args));
    let solos = batch["solos"].as_array().unwrap();
    assert_eq!(solos.len(), 2);
    for (i, solo) in solos.iter().enumerate() {
        assert_eq!(solo["position"], i + 1);
        assert_eq!(solo["hash"], mix.tracks[i].hash.to_string());
        let path = dir.join(format!("solos/{:02}.wav", i + 1));
        assert_eq!(
            path.canonicalize().unwrap(),
            dir.join(solo["path"].as_str().unwrap())
                .canonicalize()
                .unwrap()
        );
        let audio = decode(&path).unwrap().audio;
        assert_eq!(solo["length_samples"], audio.len().0);
        assert_eq!(
            Seconds(solo["length_seconds"].as_f64().unwrap()).to_samples(),
            audio.len()
        );
    }
    let first = dir.join("solos/01.wav");
    fs::write(&first, b"keep").unwrap();
    assert!(!dermixen(dir, &[], &args).status.success());
    assert_eq!(fs::read(first).unwrap(), b"keep");
    for target in ["a.wav", "b.wav", "set.dmx"] {
        let before = fs::read(dir.join(target)).unwrap();
        assert!(
            !dermixen(dir, &[], &["render", "set.dmx", target, "--solo", "2"])
                .status
                .success()
        );
        assert_eq!(fs::read(dir.join(target)).unwrap(), before);
    }
}

#[test]
fn batch_skips_a_muted_track_and_preserves_track_numbers() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let mut mix = fixture(dir, false);
    mix.tracks[0].volume = volume(&[(0.0, -90.0)]);
    fs::write(dir.join("set.dmx"), mix.to_json()).unwrap();
    let batch = json(&dermixen(
        dir,
        &[],
        &["render", "set.dmx", "solos", "--solos", "--json"],
    ));
    assert_eq!(batch["solos"].as_array().unwrap().len(), 1);
    assert_eq!(batch["solos"][0]["position"], 2);
    assert!(!dir.join("solos/01.wav").exists());
    for flags in [
        &["--solo", "0"][..],
        &["--solo", "1"],
        &["--solo", "3"],
        &["--solo", "2", "--solos"],
        &["--solo", "2", "--for", "1"],
        &["--solos", "--handover", "2"],
    ] {
        let mut args = vec!["render", "set.dmx", "bad"];
        args.extend_from_slice(flags);
        assert!(!dermixen(dir, &[], &args).status.success());
        assert!(!dir.join("bad").exists());
    }
}
