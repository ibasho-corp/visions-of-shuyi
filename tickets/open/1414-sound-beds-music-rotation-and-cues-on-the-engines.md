---
id: "1414"
title: "Sound beds, camp and world map music, and the battle's queued cues on the engine's SoundBed, Rotation and CueQueue"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3253"]
nick_input: none
completed:
---

# 1414 — Sound beds, music rotation and queued cues on the engine's

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
three generic sound schedules in the game. Together they are about 228
production lines, for about 40 of the game's own (5.7×):
- **the shared sound bed**: `crates/ui/src/ambience.rs`, ticket 1332;
  called from the battle, camp, dialogue and world map screens;
- **the rotation of tracks**, with a quiet gap: `CampMusic` in
  `screens/camp/music.rs` (0027), started by `start_music` in
  `screens/camp.rs` and by `tick_music` in `screens/world_map.rs`;
- **sound cues due after a delay**: `CueQueue` in
  `screens/battle/event_sounds.rs`.

Engine ticket 3253 (`ibasho-corp/shuyi-engine`) builds them as
`audio::SoundBed`, `audio::Rotation` and `audio::CueQueue`. The marked
items carry `// engine-friction: engine#3253, moves (game 1414 deletes it)`.

**The two rotations start differently.** Camp plays the pool `camp` of
`audio.ron`, with 5 s of quiet between tracks (`QUIET_S` in
`camp/music.rs`). The world map plays one track, a cue its map file names
(`music:`), with 30 s of quiet (`QUIET_S` in `world_map.rs`); no pool holds
it. engine#3253 plans only `Rotation::from_pool`, so the world map needs a
`Rotation` built from given cues.

**What stays the game's:**
- `town_music` (`world_map.rs`): it picks a town's own cue from the map
  file, which nothing in engine#3253 replaces. Its marker is wrong.
- The Playdate plays no bed (`AmbiencePlayer::off()`, set by
  `use_playdate_skins` in `screen.rs`). engine#3253's `SoundBed::off()` is
  the plain constructor, a bed player with nothing playing yet, not one
  that never plays.

**For the engine step (Nick's OK first, the `engine-change` skill):**
engine#3253 needs a `Rotation` constructor that takes a list of cues, which
`from_pool` then uses, and a clear name for a bed player that never plays.

Amended 2026-12-22 (full audit): the world map's track, `town_music` and
the Playdate's switch were corrected
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None. Every fade, gap and delay keeps its value
(`docs/design/audio.md`, *Starting values*).

## Scope

**In:**
- Move the pin past engine 3253, if it isn't already (`engine-change`
  skill §7).
- `AmbiencePlayer`, `play` and `leave` go onto `SoundBed`, kept in
  `Shuyi::ambience`. `bed()` (which bed goes with which ambience and
  light) and the `AMBIENCE` volume check stay.
- The Playdate still plays no bed: keep that switch in the game, a flag
  beside the bed that the `on` check in `ambience::play` reads, unless the
  engine's `SoundBed` has one.
- `CampMusic`, `MusicCue` and `ask` go onto `Rotation`, with `FADE_IN_MS`,
  `FADE_OUT_MS` and each screen's own quiet time as its `RotationTimes`:
  - camp: `Rotation::from_pool`, 5 s;
  - the world map: the engine's constructor from a list of cues, with the
    map's one cue, 30 s. If the engine has only `from_pool` by then, add a
    one-track pool per world map track to `audio.ron`: the public
    `assets/audio/audio.ron` and the private repository's
    `content/audio/audio.ron` (the `content-change` skill).
- `town_music` stays as it is, without its `engine-friction` marker.
- `CueQueue` becomes the engine's. `event_sounds`' cue table (which
  event makes which cue) stays.

**Out (do not do):**
- any change in what is heard, or when;
- the title's song clock, which follows the music
  (`screens/title/song.rs`; another sweep row).

## Implementation steps

1. Write the estimate: about 190 lines removed, 35 added.
2. Move the pin; replace each marked piece with its tests green:
   - `ambience/tests.rs`;
   - `camp/music.rs`'s tests;
   - `event_sounds.rs`' tests.

   Tests the engine now covers may go: say which.

## Acceptance criteria

- [ ] `grep -rn "engine#3253" crates/ui/src` finds nothing.
- [ ] The camp, world map, battle and dialogue tests that read
      `AudioQueue` requests pass unchanged: camp is quiet for 5 s between
      tracks, the world map for 30 s, and an open town plays its own cue.
- [ ] A game on the Playdate's skins still starts no bed (a test).
- [ ] The engine-friction line is in the PR body.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing audio-request tests of those screens, unchanged.
- Unit: `ambience::play` on the Playdate's skins asks for no sound, unless
  a test covers it already.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
