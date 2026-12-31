//! Positions on the render clock for track cues and volume changes.

use std::ops::Range;

use dermixen_core::{Beats, Decibels, EnvelopeNode, Samples, Seconds, Timeline, Track};

/// The first to last audible interval, in output frames. The end is exclusive.
///
/// Evaluate only the sections inside the file. Between volume nodes the
/// envelope is linear in beats, so find each crossing in beats before
/// converting it to a time on the possibly changing tempo curve.
pub(crate) fn audible_range(
    timeline: &Timeline,
    index: usize,
    track: &Track,
    opening: Seconds,
) -> Option<Range<Samples>> {
    let start = track.grid.beat_at_position(Samples::ZERO);
    let end = track.grid.beat_at_position(track.length);
    let boundary = |at| EnvelopeNode {
        at,
        value: track.volume.value_at(at),
    };
    // The engine mutes a block if its volume alone or its level after
    // applying gain is at or below the silence floor.
    let floor = Decibels::SILENCE.0 - track.gain.0.min(0.0);
    let mut left = boundary(start);
    let mut first = None;
    let mut last = None;
    for right in track
        .volume
        .nodes()
        .iter()
        .copied()
        .filter(|node| start < node.at && node.at < end)
        .chain(std::iter::once(boundary(end)))
    {
        let a = left.value.0;
        let b = right.value.0;
        if a > floor || b > floor {
            let crossing = || Beats(left.at.0 + (right.at.0 - left.at.0) * ((floor - a) / (b - a)));
            first.get_or_insert_with(|| if a > floor { left.at } else { crossing() });
            last = Some(if b > floor { right.at } else { crossing() });
        }
        left = right;
    }
    let frame = |beat| {
        (timeline.curve.time_at(timeline.tracks[index].origin + beat) - opening).to_samples()
    };
    let range = frame(first?)..frame(last?);
    (!range.is_empty()).then_some(range)
}

/// The time of a local beat, measured from the start of the render.
pub(crate) fn cue_time(
    timeline: &Timeline,
    index: usize,
    beat: f64,
    flag: &str,
) -> Result<Seconds, String> {
    let placed = timeline.tracks[index];
    let start = placed.grid.beat_at_position(Samples::ZERO);
    let end = placed.grid.beat_at_position(placed.length);
    if !(start.0..end.0).contains(&beat) {
        return Err(format!(
            "{flag} {beat} falls outside track {}. Give a beat from {} up to but excluding {}",
            index + 1,
            start.0,
            end.0
        ));
    }
    Ok(timeline.curve.time_at(placed.origin + Beats(beat)) - timeline.start())
}
