---
name: sloa
description: Author, extend, or audition a Dermixen mix in the sloa (slow Goa or slow-Goa) style. Use when the brief calls for slowed Goa trance with vinyl-style pitch changes, first-breakdown entries, and long blends.
---

# Sloa

Play Goa trance at a steady **105–106 BPM** with **key lock off**. Start at 105.5 BPM. Bring each track after the opener in at its first breakdown. Let the outgoing groove carry the breakdown. Start with **36 bars** and use **48, 64, or up to 72 bars** when the phrasing calls for more room.

Use the [library commands](../../../docs/cli.md) and [profile examples](../../../.claude/skills/mix-authoring/reading-profiles.md) from the repository root. Follow the user's brief when it overrides these defaults and preserve hand-tuned transitions.

## Choose the records

- Aim for head-nodding downtempo. Favor rounded bass, low bubbling synths, and a spacious opening. Busy parts can work well when the movement stays low and gooey.
- Audition the strongest lead passages at mix speed before committing to a track. Check the whole section you plan to play, including late peaks. A gentle breakdown or low average treble level can hide a piercing lead. If it takes over the groove, choose another record. Peak-night full-on tracks rarely suit this style.
- Default to 1994–1996 Goa and 90 minutes when the brief leaves those open. Check the original version's release year when a compilation or reissue falls outside the window. Distinguish later remixes from the original.
- Budget about five minutes of new running time per track. The first set used 18 tracks in 90 minutes and averaged 6:17 audible per track including overlaps. Treat those figures as planning estimates. Choose a fresh running order for each set.
- Start near 142 BPM in the source library. Playing a 45 at 33⅓ gives a speed ratio of `20/27`. Beatmatch each track at `mix_bpm / source_bpm` so its pitch falls with its speed. The 105–106 range applies to playback. Source tempos can differ by more than 1 BPM.
- Compare the keys heard in the overlap. The pitch change in semitones is `12 * log2(mix_bpm / source_bpm)`. Listen for tuning differences even when the original Camelot codes agree. Favor complementary parts and varied credits. Use each artist only once per set. Choose an opener with a long ambient lead-in before the kick.

## Place each blend

1. Check the source grid with `tools/grid_check.py`. Use `tools/track_profile.py sections` and `beats` to find the first breakdown after the groove is established. Look beyond beat 320 when needed. Confirm the kick drops out and identify the bass return and kick return separately. Skip brief fills. Let the opener play from its natural opening.
2. Call the incoming breakdown's first beat `B`. Start the rise at `B` and place the intro anchor at `B + 32`. For a blend of `N` bars, set `L = 4 × N` beats and reach full level at `B + L`. The standard 36-bar rise takes 144 beats, about 82 seconds. Extend the volume and EQ curves by hand for longer blends. Placing the anchor at `B` would bring the track in eight bars early.
3. Pick a phrase boundary `P` on the outgoing track for the bass change. Start with the swap `S = 64` beats into the rise, moving it to suit the incoming bass and kick. Align `P` with `B + S` by setting the outgoing outro anchor to `P - S + 32`. Trace the outgoing lead through its last complete phrase before the proposed handover. If the melody is still peaking, move the handover later. Hold back the incoming volume and mids until the line resolves. A longer fade alone can still bury the lead.
4. Keep the outgoing low end through the break and cut the incoming lows until the swap. Trade lows over roughly one beat. If bass precedes the kick, make room for that bass early. If the incoming kick drops again, delay the swap or move the outgoing phrase. Keep a single clear pulse.
5. Fade the outgoing volume from unity at `P - S` through about −2.5 dB at `P` to silence (−90 dB) at `P - S + L`. Ease down gently at first and finish the fade over the last few bars. Allow a shorter tail if the source ends sooner. Let the closer finish naturally.

For a 36-bar blend with a breakdown at beat 208, a swap 72 beats later, and an outgoing phrase at beat 800, use intro 240 and outro 760. The incoming rise spans beats 208–352 and the outgoing fade spans 728–872. The bass changes at incoming beat 280.

### Let the outgoing lead finish

Use *Overload → Delta Key* from Sloa 02 as a reference when the outgoing synth is still building. Find where its last phrase resolves, then choose the bass change and work backward to the incoming breakdown. Fit the timing to the records.

1. Move the blend later if the incoming rhythm synth would cover the peak. Here the bass change moved from beat 1162 to 1234 of *Overload*, about 41 seconds later at 105.55 BPM.
2. Start *Delta Key* at its breakdown on beat 128. For the first 12 bars, keep *Overload* at unity and hold the incoming mids at −10 dB while the incoming volume rises to −17 dB.
3. Trade lows over one beat halfway through the 48-bar rise, aligning beat 1234 with beat 224 of *Delta Key*. Leave the outgoing volume at −1.7 dB and its mids at −1.8 dB so the lead can ring out over the new bass.
4. Ease the outgoing volume to −6 dB after eight more bars, then fade through the natural tail. Let the incoming track reach unity at beat 320.

## Build and check

Use the shared [Auditioner](../mix-review/SKILL.md) for track selection once the draft plays at the intended speed. Preserve the sloa tempo, pitch changes and breakdown entries in the solos. Recheck the handovers after substitutions.

1. Work in a new [project file](../../../docs/project-file.md) or an audition copy. Use `dermixen mix add` with `--no-keylock --preset blend --intro BEAT --outro BEAT` to lay out the sources. Keep each corrected source BPM in `grid.bpm`. After placement, edit the project's volume and EQ nodes for the fades and swaps above. Replace the generated tempo ramps with a constant target at beat zero of the opener and at each later intro anchor. Check that every track has `keylock: false`. The style uses existing project fields and the standard blend as a starting point.
2. Check the actual length with `dermixen mix show MIX --json`. For an exact duration, adjust outgoing phrases first, then fine-tune the common BPM within range and recheck. Keep the breakdown entries fixed. Check the first and last audible samples because muted audio can extend the timeline.
3. Review every rendered transition by ear or on a spectrogram, from before the incoming breakdown through the end of the fade. Compare the outgoing melody against the source and check for clashes when the incoming rhythm synth enters. Retune and recheck any blend that masks or cuts off a peak. For a short audition, render two minutes centered on the bass change using `dermixen render MIX clip.mp3 --from START --for 120`, with `START` in seconds. Widen the window when needed to cover the full blend. The automatic `--handover` window follows the outgoing file to its end, which can be minutes after the fade.
4. Measure the clip with `tools/track_profile.py seconds` and check its kicks at the **mix** BPM. Listen for double kicks, a missing bassline, or clashing tones. Check the full render for clipping and verify the duration. Report the entry and bass change times separately. Keep the editable `.dmx` alongside the audio.
