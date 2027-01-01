---
name: mix-review
description: Use the Auditioner for Keep/Cut track selection and transition review for any Dermixen mix style. Use when building or revising a set, auditioning a shortlist, checking a finished draft, or processing picks and flags. Skip for isolated technical edits unless the listener requests a review.
---

# Review tracks and transitions with the Auditioner

Use this listening round for every style, including [sloa](../sloa/SKILL.md). The [authoring workflow](../../../.claude/skills/mix-authoring/SKILL.md) and the brief determine how to choose, sequence and play the records. Follow an explicit request to skip review or go straight to a render.

## Prepare the listening round

1. Build a working copy with the proposed order, accurate grids, entry and exit envelopes, gain, tempo and key lock. Preserve the current mix and any approved handovers. Use a new folder for each review.
2. From the repo root run `python3 tools/mix_review.py SET.dmx REVIEW_FOLDER --title "Mix title"` with the project's audio tools environment. See the [tool instructions](../../../tools/README.md#mix_reviewpy) for dependencies and library selection.
3. Check the numbered solos against the project. They cover the portions used in the set, with neighboring decks muted and transition EQ and fades removed. Use the playback timeline to check different passages, including late leads.
4. Call the tool the **Auditioner** in every round, including replacements. Lead with local links to `Auditioner.html`, `Quick-listen.mp3` and `All.m3u8`. Keep the numbered MP3s beside the Auditioner and provide direct track links on request. The sampler gives each track a chapter with up to 30 seconds from the middle of the solo.
5. Invite the listener to use **Keep** and **Cut**, then **Copy picks** and paste the result. Accept ordinary comments or track numbers as well. Wait for their choices before committing to a final tracklist unless the brief already delegates selection.

## Act on the picks

1. Match decisions to the reviewed order and credits in `Review.json`. Save the returned picks alongside that review. Keep the source hashes so a later reorder cannot transfer a decision to the wrong record. Leave unmarked tracks undecided.
2. Preserve keeps and approved transitions wherever possible. Exclude cuts from this set. Keep approved alternates in reserve. Recheck each replacement against both neighbors, the brief, artist and release rules, and the timeline.
3. Use the Auditioner again for new candidates. Keep the original slot numbers for replacements and give optional backups distinct numbers. Include **Mix in** and **Mix out** clips for proposed replacements when the draft is ready. Carry earlier decisions forward by track identity and limit the next decision to open slots. Recheck changed blends and the actual duration before the final render. An approved solo still needs a transition check.

## Review transitions in a finished draft

1. After the track choices and blends are ready, run `python3 tools/mix_review.py SET.dmx NEW_FOLDER --transitions --title "Mix title"`. When the matching full MP3 or WAV already exists, add `--audio PATH` to reuse it. Check that the render matches this revision. Equal durations alone cannot establish that.
2. Link to the new `Auditioner.html`. The player runs through 20-second previews in order. It centers each preview on a bass swap inferred from low EQ automation or labels the midpoint, cut or gap. Full blend and Loop let the listener check the surrounding phrases. Keep the mix audio beside the page.
3. The listener can press **F** to flag a moment, add an optional note, press **T** to mark a tight blend and use **Copy flags** to share timestamps and track pairs. Unmarked transitions remain undecided. Match flags to the reviewed draft before moving any anchors.
4. Check the flagged passages and both sides of any track you adjust. Keep the original draft and prepare a fresh review for the revised mix. Short previews supplement the full handover checks.
