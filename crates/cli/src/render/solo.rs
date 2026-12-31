//! Clean auditions of individual tracks on the mix's shared clock.

use std::fs;
use std::ops::Range;
use std::path::PathBuf;

use dermixen_core::{ContentHash, Envelope, EqEnvelopes, Mix, Samples};
use serde::Serialize;

use super::{Args, check_hashes, refuse_a_mix_too_long_for_a_wav, write_audio};
use crate::analyze::print_json;
use crate::show::length_text;
use crate::text::{note, say};

#[derive(Serialize)]
struct Solo {
    position: usize,
    hash: ContentHash,
    path: String,
    from_seconds: f64,
    length_samples: i64,
    length_seconds: f64,
}

#[derive(Serialize)]
struct Batch {
    solos: Vec<Solo>,
}

struct Audition {
    index: usize,
    span: Range<Samples>,
    path: PathBuf,
}

/// Measure the original envelopes before clearing them for the auditions.
fn auditions(args: &Args<'_>, document: &Mix) -> Result<Vec<Audition>, String> {
    let count = document.tracks.len();
    if let Some(position) = args.solo
        && !(1..=count).contains(&position)
    {
        return Err(crate::document::no_such_track(args.mix, position, count));
    }
    let timeline = document
        .timeline()
        .ok_or("the mix has no tracks to render")?;
    let opening = timeline.start();
    let mut jobs = Vec::new();
    let width = count.to_string().len().max(2);
    for (index, track) in document.tracks.iter().enumerate() {
        let position = index + 1;
        if args.solo.is_some_and(|requested| requested != position) {
            continue;
        }
        let Some(span) = crate::timing::audible_range(&timeline, index, track, opening) else {
            if args.solos {
                note!("skipping track {position} because it is muted throughout the mix");
                continue;
            }
            return Err(format!("track {position} is muted throughout the mix"));
        };
        let path = if args.solos {
            args.out.join(format!("{position:0width$}.wav"))
        } else {
            args.out.to_owned()
        };
        refuse_a_mix_too_long_for_a_wav(&path, span.end - span.start)?;
        jobs.push(Audition { index, span, path });
    }
    if jobs.is_empty() {
        return Err("the mix has no audible tracks".to_owned());
    }
    Ok(jobs)
}

/// Check the sources once for the batch. Each render loads only its own source.
pub(super) fn run(args: &Args<'_>, mut document: Mix) -> Result<(), String> {
    let jobs = auditions(args, &document)?;
    if args.solos {
        check_hashes(&document.tracks, args.mix)?;
    } else {
        check_hashes(
            std::slice::from_ref(&document.tracks[jobs[0].index]),
            args.mix,
        )?;
    }
    if args.solos {
        fs::create_dir(args.out).map_err(|problem| {
            format!(
                "cannot create {}: {problem}. Give a new directory for --solos",
                args.out.display()
            )
        })?;
    }
    let mut solos = Vec::new();
    for Audition { index, span, path } in jobs {
        let track = &mut document.tracks[index];
        track.volume = Envelope::new();
        track.eq = EqEnvelopes::default();
        let from_seconds = span.start.to_seconds().0;
        let length = write_audio(&document, &path, span, Some(index))?;
        if !args.json {
            say!(
                "wrote track {} to {} ({} long)",
                index + 1,
                path.display(),
                length_text(length.to_seconds())
            );
        }
        solos.push(Solo {
            position: index + 1,
            hash: document.tracks[index].hash,
            path: path.display().to_string(),
            from_seconds,
            length_samples: length.0,
            length_seconds: length.to_seconds().0,
        });
    }
    if args.json {
        if args.solos {
            print_json(&Batch { solos });
        } else {
            print_json(&solos[0]);
        }
    }
    Ok(())
}
