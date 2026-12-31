# Check a transition by ear

A transition is a stretch of the mix, and both `render` and `play` take a span, so you can hear one transition without rendering the whole mix.

## Find where the transition is

```sh
dermixen mix show set.dmx
```

```text
  1  VARIOUS ARTISTS - FILL YOUR HEAD WITH PHANTASM VOL.2 - 07 L.S.C. - Big Brain.mp3   145.00 bpm    +3.7 dB  intro       32  outro      960  0:00.0 to 7:53.5
  2  202 Total Eclipse & Simon Posford - Sound Is Solid (Remix).mp3   139.85 bpm    -6.7 dB  intro       64  outro      816  6:10.5 to 12:55.8
2 tracks, 12:55.8 long, 34214245 samples
```

The last two times on each line mark the beginning and end of the track's file. The files overlap from 6:10.5 to 7:53.5. To locate the point where the anchors meet, ask for the time of track 2's intro beat.

```sh
dermixen mix show set.dmx --track 2 --beat 64 --json
```

Read `cue.seconds` for the time in the rendered mix. The command accounts for tempo changes and the position of beat zero in each file. Here the anchors meet at about 6:37. The second track starts rising before that point and reaches full level after it. The first track plays underneath until its file ends at 7:53.5.

## Follow the fades or center on a beat

```sh
dermixen render set.dmx blend.wav --handover 2 --audible --before 10 --after 15
```

This clip starts ten seconds before track 2 rises above the silence threshold and ends fifteen seconds after track 1 fades to silence or reaches the end of its file. `mix show --json` reports those boundaries in `audible_start_seconds` and `audible_end_seconds`. The command uses volume and gain, so silence in the source recording still counts toward the clip.

To hear one minute on either side of a bass change at beat 160 of track 2, center the clip on that beat.

```sh
dermixen render set.dmx swap.wav --handover 2 --center-beat 160 --for 2:00
```

## Render the span to a file

```sh
dermixen render set.dmx transition.wav --from 6:00 --for 2:00
```

`--from` is where to start and `--for` how much to render, each as minutes and seconds like `6:00` or `6:00.5`, or as seconds like `360`. The tracks that end before the span begins, or start after it ends, are never decoded. The frames written are the frames a render of the whole mix contains at those positions. For a track without keylock they are those samples exactly. For a track with keylock they are the same music, with the beats where the whole render puts them and the levels the whole render's. An excerpt sounds as the transition sounds in the whole mix.

## Play the span through the speakers

```sh
dermixen play set.dmx --from 6:00 --for 2:00
```

The command decodes the tracks that sound at the start of the span, about a third of a second for each seven-minute MP3, then plays through the default audio device and returns when the last frame has been played. One line every ten seconds on standard error says where in the mix the sound has reached. The line printed at the end says how much was played and either `no underruns` or how many times the device needed frames that weren't ready. An underrun is heard as a gap, never as different audio.

## Prove that play and render agree

```sh
dermixen play set.dmx --from 6:00 --for 2:00 --capture played.wav
dermixen render set.dmx rendered.wav --from 6:00 --for 2:00
cmp played.wav rendered.wav
```

`--capture` writes the frames the device would have played to a file instead of playing them. The two files contain identical samples, which is the rule that what you preview is what you render, checked from the command line.

## Check it in the window

Open the mix with `dermixen open set.dmx`, click the ruler a little before the transition, and press the space bar. The window plays the same render path. [Editing a mix in the window](../tutorials/editing-a-mix-in-the-window.md) covers playing and moving the playhead.
