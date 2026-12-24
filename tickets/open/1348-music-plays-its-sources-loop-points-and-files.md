---
id: "1348"
title: "Two battle tracks play their intro once and then their loop"
type: feature
milestone: M1 Engine
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1241"]
nick_input: none
completed:
---

# 1348 — Two battle tracks play their intro once and then their loop

## Context

A music cue can name a loop region (`loop_start_ms`, `loop_end_ms`, both or
neither; engine ADR-0137): the track plays from its start to the region's end
once, then goes round the region, and the music clock follows it. The game's
sound has run on the backend that plays regions since 1241, and it is the
engine's only one since the pin move of 2026-12-24 (engine #1115).
No cue uses one yet.

Two tracks' sources give a loop point (`docs/design/audio.md` and the credit
notes in the private `content/audio/audio.ron`; no other does):

| Cue | Now | The source's loop |
| --- | --- | --- |
| `battle_night_siege` (`battle_music.ogg`) | only the loop: `MUSIC_CUTS` in `assets-src/audio/import.py` cuts away the 4.6 s intro | `Battle_1.ogg` (1:36): at 1:28.6 back to 0:04.6 |
| `battle_bittersweet` (`battle_mla.ogg`) | the whole file, round and round | `battle.flac`: back to sample 378000 |

Chapter 5's battle plays the first. No battle or scene names the second yet
(checked 2026-12-22), so its half is data ready for the battle that does.

Amended 2026-12-22 (full audit): cut to the two tracks that have a loop point,
and shipping MP3 or FLAC sources dropped
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None: the loops are the ones each source gives. Whether a track sounds right
with its intro is left for the Act 1 playtest (1064).

## Scope

**In:**
- **`battle_night_siege`:** remove `battle_music.ogg` (and its comment) from
  `MUSIC_CUTS`, import the whole `Battle_1.ogg`, and give the cue
  `loop_start_ms: 4600, loop_end_ms: 88600`.
- **`battle_bittersweet`:** on the `battle_mla.ogg` there is, `loop_start_ms`
  = 378000 ÷ the source's sample rate × 1000, rounded down (8571 if
  `battle.flac` is 44.1 kHz: read the rate, the import resamples to
  44.1 kHz), and `loop_end_ms` the loop's end: the last whole millisecond of
  the file (77027 of 77028) unless the source's page says otherwise.
- Both cues' `length_ms` and both credit notes, and the night siege's row in
  `docs/design/audio.md` if it says only the loop plays.
- A test of the music clock going round the region (*Tests required*).
- **The Playdate's bake keeps only the loop stretch** of a cue with a region
  (below).

**Out (do not do):**
- Shipping a source file as it came (MP3, FLAC or Ogg): `import.py` levels
  every track to one loudness (`gain_for`), and a raw file would skip that.
- Choosing new music, or a track's volume.
- The Playdate going round a region itself (engine 3334, open).
- Adding tracks to the Playdate build (1260).

## Implementation steps

1. Edit `MUSIC_CUTS`; run `import.py` for `battle_music.ogg` only (its
   docstring says how, and what it needs). It fetches the original by address
   and checks its hash. The Ogg goes in the public `music/`, not the private
   repository.
2. Change the two cues and notes in the private `content/audio/audio.ron`
   through the `content-change` skill (a private pull request and its pin
   file). `every_music_file_is_in_the_music_folder`
   (`crates/content/src/audio.rs`) names the `length_ms` to write.
3. Write the clock's test. The engine's sound backend goes round the region
   and reports where it is, and the clock shows that report; the headless
   Harness has no backend and wraps at the whole length, so don't use
   `Harness::wait` for it, and leave the Harness as it is.
4. The Playdate: neither cue is in `crates/content/playdate-music.txt`, so
   today's `.pdx` doesn't change. Once 1260 lists them, the file player would
   go round the whole file, intro included. So in `jobs`
   (`crates/tools/src/playdate_audio.rs`), for a cue with a region, replace
   the job's bytes with a mono 16-bit WAV of the region's frames only
   (`bake::decode` gives the samples, `LoopRegion::frames` the range), and
   end the job's `name` in `.wav`, by which the bake picks its decoder. Leave
   a comment naming engine 3334 as what replaces it.
5. Play both on the desktop build and listen to the join. A cue's region is
   rounded to the millisecond. If a join clicks, write the exact frames as the
   Ogg's `LOOPSTART` and `LOOPLENGTH` tags from `import.py` and leave the
   cue's two fields out (they would win over the tags); then the bake must
   read the tags too, so do it only if needed.

Expected size: about 150 lines, mostly tests.

## Acceptance criteria

- [ ] `battle_night_siege` starts with its 4.6 s intro, and goes round
      0:04.6 to 1:28.6 without it.
- [ ] `battle_bittersweet` plays from its start, then goes round from the
      author's loop point.
- [ ] `battle_music.ogg` is imported whole and levelled like the others, and
      `every_music_file_is_in_the_music_folder` passes.
- [ ] The Playdate's bake of a cue with a region holds only the region.
- [ ] `cargo shuyi check --target all` and the Playdate export pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Content: both cues load with their regions (a test of the real content,
  ADR-0118).
- The music clock: with the real `battle_night_siege` cue, feed the game the
  platform's reports round the join (`Game::set_music_playing` at 2 s, 88.5 s,
  then 4.6 s); the clock reads 2, 88.5, 4.6, on a track as long as the whole
  file. The backend's own way round is tested in the engine
  (`crates/app/src/audio/in_house/tests.rs`).
- Unit (`crates/tools`): the bake's job for a stand-in cue with a region has
  the region's number of frames; one without a region is unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick. What is left to judge by ear goes
under `### For the Act 1 playtest (1064)`.)*
