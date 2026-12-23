---
id: "1616"
title: Long looped sounds load when first played, not before the title
type: infra
milestone: M8 Release
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1616 — Long looped sounds load when first played, not before the title

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The game loads and decodes every file of every sound cue before the title
takes a key, and holds the decoded sound for the whole session (the
engine's `Player::load`, `crates/platform/src/audio/player.rs`). Six
40-second loops are most of it: the cues `bed_meadow_river`,
`bed_dawn_fire`, `bed_river_leaves`, `bed_crows_river` and
`bed_hall_night` (`assets/audio/ambience/`), and `title_campfire`
(`assets/audio/sfx/campfire_02.ogg`).

- Together they are 3.18 MB of the 4.37 MB web pack (CI, 2026-12-21), and
  the web start waits for the whole pack (`when_files_arrived` in
  `crates/ui/src/start.rs`). Without them the pack is about 1.2 MB: about
  1 s less to download at 25 Mbit/s, by size alone.
- Decoded, they are about 21 MB of the 23 MB of sound held in memory. At
  most two of them sound at once.
- Chapters 2–8 (1336–1342) add their own beds, each of which would cost
  every player the same at every start.

Music and voice clips already stream from folders beside the game; sound
cues can't. Background: ADR-0026 (audio cues and files), ADR-0132 (beds).

## Nick input

No design question: nothing sounds different. **This needs an engine
change: Nick's OK first**, asked in one sentence with the
`engine-change` skill (§2). If he says no, use the fallback under *Scope*.

## Scope

**In:**
- **The engine change** (`engine-change` skill): a looped sound cue may
  say in the audio manifest that it streams. Its file is in a folder
  shipped beside the game, is opened (on the web, fetched) at its first
  start, is fed like a music track instead of decoded whole, and is let go
  when it stops. It keeps what a decoded looped cue has: its handle,
  group, volume, `ducks`, pause, stop with a fade, and a loop with no gap.
  - Simplest folder: the existing `music/`. The web build, the exports
    and the web package budget already treat it as "fetched when played".
  - **A late arrival fades in.** The game raises a bed's volume from 0 to
    full in 0.5 s from the request (`play` in `crates/ui/src/ambience.rs`),
    whether or not the file has arrived. A file that arrives after that
    must not cut in at full volume: it starts with a short ramp.
  - The engine mixes at most six streams (`STREAMS` in
    `crates/app/src/audio/in_house.rs`). Check the worst case: two music
    tracks and two beds crossfading, and a voice.
  - engine#3253's `SoundBed` (game ticket 1414) sits above this and plays
    a cue by its handle; it must work with a streamed cue unchanged.
- **The game half:** the six cues marked, their files moved, and
  everything that lists or reads them updated (steps below).
- **Fallback if the engine change is refused or can't loop without a
  gap:** record why in this ticket's Completion notes and leave the cues
  as they are. Don't write a second audio player in the game.

**Out (do not do):**
- Any change to which sounds play, when, or how loud.
- Short sounds: they stay decoded at start, so they play at once.
- The Playdate playing beds (it plays none, ADR-0132 §4), and 0924.
- 1414's move onto the engine's `SoundBed`. **Either order:** it edits
  `ambience.rs`, this ticket the manifest and the files.
- The chapters' own beds. **Either order with 1336–1342:** a bed already
  imported when this is worked is moved with the six.
- The title drawing while sounds load (1614), the wasm (1617): either order.

## Implementation steps

1. Ask for the OK, make the engine change, and move the pin
   (`engine-change` §7).
2. Mark the six cues in `assets/audio/audio.ron` **and** in the private
   copy, `assets-private/content/audio/audio.ron` (the `content-change`
   skill: a private pull request and its pin file).
3. Move the six files. Change `assets-src/audio/import.py`, which writes
   them, and the loops' paths in `assets/audio/README.md`,
   `docs/design/audio.md` and `assets-src/audio/README.md`. The script
   also reads the finished crackle as a layer of two beds (`FIRE`).
4. `shuyi.ron`: take the six out of every `allowed_pack_entries` list
   (the full game's and each edition's) and add them to the matching
   `allowed_files` lists, with the full game's second line per file under
   `Visions of Shuyi.app/Contents/Resources/`. The tests in
   `crates/tools/src/game_tools/tests.rs` compare these lists.
5. `every_music_file_is_in_the_music_folder`
   (`crates/content/src/audio.rs`) checks the streamed files too, and a
   new test refuses a cue of the `ambience` group that doesn't stream, so
   a later chapter's bed can't go back into the pack.
6. The Playdate (`crates/tools/src/playdate_audio.rs`) still bakes
   `campfire_02`, read from the new place, and still leaves out the
   `ambience` group. Take the line `audio/ambience/` out of
   `crates/content/playdate-bundle.txt`: a line that matches no file stops
   the build.
7. Amend ADR-0026 (*Where the files live*) and ADR-0132 §2.
8. Record before and after in `docs/targets.md`: the pack's size, from
   CI's `export` job, and the bytes of decoded sound held at the title,
   added up from the files' lengths (16-bit samples at 44.1 kHz). The
   `bench` job can't show the second: it plays with no sound device. If
   1617 has re-timed the start, time it again the same way; if not, 1617
   does.

Expected size: about 40 production lines in the game, 80 of tests, and
the lists. The engine's part is sized in its own ticket.

## Acceptance criteria

- [ ] CI's web package has none of the six loops in `trpg-app.pack`, and
      the pack is under 1.5 MB (if no other files were added since).
- [ ] The desktop and web packages of the full game and of each edition
      hold the six files beside the program.
- [ ] The audio-request tests of the title, battle, camp, dialogue and
      world map screens pass unchanged.
- [ ] In a browser, with the six files' requests delayed by 2 s, the
      title answers keys before the crackle is heard, and a late bed fades
      in without a jump. After a loop's end is reached no gap is heard in
      the recorded output (the engine's test compares samples).
- [ ] A missing loop file is a warning and silence, never a crash.
- [ ] The Playdate package holds the same sounds as before.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Engine: a streamed looped cue starts by handle, loops with no gap,
  pauses, changes volume, ducks, stops with a fade and is freed; a late or
  missing file.
- Unit: the manifest test of step 5; the Playdate's bake jobs.
- Integration: the export and disclosure list tests; the screens'
  existing audio tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
