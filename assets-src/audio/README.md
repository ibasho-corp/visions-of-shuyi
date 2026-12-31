# Audio sources

| Path | What |
| ---- | ---- |
| `sound-audition.html` | The listening page Nick chose the game's sounds on (0020). Recipes for the sounds we make ourselves (0213) |
| `levelup-audition.html` | The listening page Nick chose the EXP bar and level-up sounds on (0605), with a mock level up at the game's timings. Recipes of `cargo xtask sfx`'s level-up set |
| `voice-cast.html` | A listening page Nick chose the voices on (0043); the other, `voice-audition.html`, plays the story's lines, so it is in the private repository, `assets-private/story/audio/` (0159). Their clips and portraits aren't in the repository |
| `voice-refs/` | The voices of the AI clips the game no longer ships, one reference clip per cast entry (ADR-0107, ADR-0149) |
| `import.py` | Downloads the chosen third-party music and sounds and makes the game files (0214, ADR-0027) |
| `originals/` | The downloads. **Git-ignored**: `import.py` fetches them again and checks each one's SHA-256 |

## Rebuilding the third-party audio

Needs Python 3 and ffmpeg. On Windows, with MSYS2:

```bash
C:/msys64/usr/bin/pacman.exe -S mingw-w64-x86_64-ffmpeg
python assets-src/audio/import.py          # download, convert, loudness-match
python assets-src/audio/import.py --check  # print each output's loudness
python assets-src/audio/import.py new_sunrise_v1.ogg  # redo only the named outputs
```

It writes `music/*.ogg`, `assets/audio/sfx/*.ogg` and the places' beds,
`assets/audio/ambience/*.ogg`. Which cue uses which
file, and every credit: `assets/audio/audio.ron`. To add a work, add its
download (URL and SHA-256) and its conversion to the lists at the top of
`import.py`, then a cue and a credit in `audio.ron` and a row in
`THIRD_PARTY_ASSETS.md`.

A new music track, or one whose cut changes, also needs its length in
`audio.ron` (`length_ms`, ADR-0037). `cargo test -p trpg-content` fails
until it is right and prints the value to write
(see [`assets/audio/README.md`](../../assets/audio/README.md)).

## What the script does

For each **music** track (`MUSIC` in `import.py`):

1. Takes the original, or the named file from its zip (the loop file where
   the source has one: `SV_loop.mp3`, `Father's Scabbard - Loop.wav`).
2. An optional cut (`MUSIC_CUTS`): `new_sunrise_v1` loses the original's first
   3 s of near-silence (`atrim=start=3.0,asetpts=PTS-STARTPTS,afade=t=in:d=0.05`);
   `the_fallen` gains 12 s of silence at its end (`apad=pad_dur=12`), the pause
   between two rounds of the looped `defeat` cue (0809); `a_slave_to_no_one`
   (5:51) keeps its first 4:30, faded out over the last 6 s
   (`atrim=end=270,asetpts=PTS-STARTPTS,afade=t=out:st=264:d=6`, 0850);
   `battle_music` is the stretch its source page gives as the loop,
   0:04.6 to 1:28.6 (`atrim=start=4.6:end=88.6,asetpts=PTS-STARTPTS`, 0851).
3. Refuses a game file over 4.5 minutes (ADR-0026's memory budget), after the cut.
4. Measures its loudness with `ffmpeg -af [<cut>,]aresample=44100:resampler=soxr,apad=whole_dur=0.5,ebur128=peak=true:framelog=info -f null -`.
5. Encodes: `ffmpeg -i <src> -map_metadata -1 -vn -af [<cut>,]aresample=44100:resampler=soxr,volume=<gain>dB -ac 2 -ar 44100 -c:a libvorbis -q:a 5 music/<name>.ogg`.

For each **sound** (`SFX`):

1. Filters: an optional cut (only `step_mounted`: `atrim=start=0.895:end=1.035,asetpts=PTS-STARTPTS,afade=t=out:st=0.105:d=0.035`),
   a stereo-to-mono mix (`pan=mono|c0=0.5*c0+0.5*c1`), `aresample=44100:resampler=soxr`,
   and a leading-silence trim (`silenceremove=start_periods=1:start_threshold=-50dB`).
   Tails are never cut (Nick wanted the magic crits whole).
2. Measures loudness as above, after those filters.
3. Encodes: `ffmpeg -i <src> -map_metadata -1 -af <filters>,volume=<gain>dB -ac 1 -ar 44100 -c:a libvorbis -q:a 6 assets/audio/sfx/<name>.ogg`.

For each **bed** (`BEDS`, the places' ambience: ADR-0132, ticket 1335):

1. Each layer: a 42 s stretch of its recording (or of a game sound that
   is already a loop, repeated: the title's crackle), its own filters (a
   high-pass against hum and rumble, Nick hears steady tones: `LOW_CUT`,
   `CREEK_CUT`, `MAINS_NOTCH`), mono, levelled to −20 LUFS integrated like
   a music track, then set by its dB (the mixes Nick set in 1324,
   `docs/design/audio.md`, *Chapter 1's beds*), written to
   `originals/beds/`.
2. The layers summed, the 2 s after the first 40 s faded into its start so
   it loops without a seam, and a limiter 3 dB under full scale (its
   sample peaks miss the true peak and the encoder's).
3. Encoded as the sounds are, mono. A place's whole-bed offset is its
   cue's `volume` in `audio.ron` (90 is 6 dB under).

Before a new layer goes in, scan it for steady narrow peaks under 700 Hz
(hum, an insect's buzz): Nick rejected the 1322 meadow for one, even
filtered.

**Gain** (ADR-0027): linear, to −20 LUFS integrated for music and −18 LUFS
momentary maximum for sounds, but never pushing the true peak above
−1 dBTP. A few quiet sounds stop short of the target because of that
ceiling (see the ticket 0214 completion notes).
