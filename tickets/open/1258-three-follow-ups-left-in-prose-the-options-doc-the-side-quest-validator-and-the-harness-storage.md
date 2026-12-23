---
id: "1258"
title: "Three follow-ups left in prose: the options doc, the side-quest validator and the Harness's storage"
type: bug
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1258 — Three follow-ups left in prose: the options doc, the side-quest validator and the Harness's storage

## Context

The retro of 2026-11-08 found three things that PRs noted and left with
no ticket, against `AGENTS.md`'s no-unticketed-work rule. Amended 2026-12-22 (full
audit): item 2 says what is really missing, and item 3 is answered ([report](../../docs/research/2026-12-22-full-audit.md)).

1. **`docs/design/options.md` contradicts the game.** 0826's completion
   notes (#542) say the doc "still says the log's row 'isn't shown'
   until the game has voices; this ticket's step 3 says the rows stay,
   so they do". The doc's *Voices in the dialogue log* bullet still
   says "until the game has voices there is nothing for
   it to turn off, so it isn't shown". The game shows it: `Row::LogVoice`
   (`crates/ui/src/screens/options.rs`) is always on the PC's screen, and
   `PC_ONLY` there leaves it out on the Playdate.
2. **The validator doesn't know a side quest's scenes can count on their
   character.** 1072's notes (#545) say Tamsin's and Aske's lines before
   their own battle sit in `@if` blocks like everyone else's, though the
   place opens only while that character is alive. The load order those
   notes blame is no longer in the way: `worldmap::place_scenes`
   (`crates/content/src/worldmap.rs`) reads the maps' places for the
   dialogue check, and `Cast::with_places`
   (`crates/content/src/dialogue/presence.rs`) already uses them (1071).
   What is missing is each place's `Alive(..)` condition: `place_scenes`
   returns only the `SideQuest` and drops `opens_when`. The next side quests
   (1083, 1084) will write the same needless `@if` blocks.
3. **Nothing says how a test's Harness starts on a given storage** (noted by
   1245's PR #569: the engine's `Harness::start` takes none). The ways in
   exist at the pin:
   - A test of screens uses the game's own `Harness::with_storage`
     (`crates/ui/src/harness.rs`), with an earlier run's `into_storage`.
   - A test of a real launch sets the storage on the start, with the engine's
     `Start::before_load`: it runs on the `Setup`, whose `storage` and
     `last_crash` are public. The last crash was read from the platform's
     empty storage by then, so read it again with
     `shuyi_platform::crash::offer_last_crash`.

   `launch` in `crates/ui/tests/it/crash_reports.rs` runs the app's first two
   frames by hand instead.

## Nick input

None.

## Scope

**In:**
- The options doc's bullet says what the game does (0826's step 3): the
  row is shown with the other voice options, with or without voice files,
  and is left out on the Playdate.
- Teach the dialogue validator a place's own character: `place_scenes`
  returns each place's `Alive` characters with its battle's scenes, and
  `Cast::with_places` makes them certain in the **intro scenes only**. A
  victory scene can't count on them: they can fall in the battle.
- In the same work, drop the `@if` blocks this makes needless, in
  `side_ledger_intro` and `side_letters_intro` only: three each, those for
  the place's own character. The check reports a leftover one as an error
  (`settled`), so this private edit (the `content-change` skill: a private
  pull request and its pin file) lands with the code. The lines inside stay
  word for word: dialogue writing is paused (rule 3).
- `launch` in `crash_reports.rs` on the engine's `Harness::start` with
  `before_load`, and both ways written in `crates/ui/README.md`, *Writing a
  Harness test*. Not in the `shuyi-test` skill: it is copied from the engine
  and never edited here.

**Out (do not do):**
- New options or new side quests.
- `@if` blocks in the battles' trigger scenes and the victory scenes, and
  those for any other character: they stay.
- An engine change for the Harness: none is needed.

## Implementation steps

1. Edit `docs/design/options.md`.
2. The validator:
   - Confirm first that the character can't be lost while the army waits on
     the place. `TravelTo` tests `WorldMap::is_open`, but
     `is_unwon_battle` and `Enter` (`crates/core/src/worldmap.rs`) don't
     test it again for a place the army already stands on. Random groups
     appear only on cleared battle places, so the army should have to leave,
     and be refused on the way back, to lose someone; check that, and
     loading a save, and write what you found in the completion notes. If
     there is a way, stop and say so there: the `@if` blocks are then
     needed.
   - Write the failing tests, then give `place_scenes` a small struct or a
     pair (the `SideQuest`, the `Alive` characters from `opens_when`) and add
     them to the enemies `with_places` makes certain for the intro scenes.
     Its other callers are `crates/content/src/lib.rs`,
     `crates/content/src/dialogue/tests/presence.rs` and
     `crates/ui/src/dialogue/tests.rs`.
   - Edit the two private intro scenes, and the comments at the top of their
     two files that say the place's own character's lines before the battle
     are in `@if` blocks.
3. In `launch`, build the start as
   `start(TITLE, Ok(Startup::Title)).before_load(move |setup| { setup.storage = storage; setup.last_crash = offer_last_crash(setup.storage.as_mut()); })`
   and run it with `shuyi_platform::harness::Harness::start`. This was read
   in the engine's code, not run: if it doesn't work, leave `launch` as it is,
   name it in the README as the way, and write why in the completion notes.
   Then the README's lines.

## Acceptance criteria

- [ ] The options doc's bullet matches the game (`grep -n "isn't shown"
      docs/design/options.md` finds nothing).
- [ ] A place's intro scene that names its `Alive` character without `@if`
      passes the check, and one with an `@if` for them is an error (tests).
- [ ] The same place's victory scene still needs the `@if` (a test).
- [ ] `side_ledger_intro` and `side_letters_intro` have no `@if` for their
      place's own character, and every line in them is unchanged.
- [ ] `the_start_after_a_crash_says_so_once` passes with `launch` on
      `Harness::start` (or the notes say why it can't), and
      `crates/ui/README.md` says how to start a Harness with a storage.
- [ ] The private pull request's pin file is in this PR.
- [ ] This changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the validator with a place's own character, in its intro and in its
  victory scene.
- Integration: `crash_reports.rs`, its assertions unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
