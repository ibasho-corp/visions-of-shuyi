---
id: "1385"
title: "The chapel bell rings in Chapter 1's yard scene"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1383", "1335"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1385 — The chapel bell rings in Chapter 1's yard scene

## Context

In Chapter 1's first scene (`ch01_intro`, the yard at dawn) the chapel
bell starts an hour early, and that is the turn of the scene. Asked
whether a story moment should change the sound, Nick (1324, 2026-11-26):
"sure, we can have the bell ring. but dont let it block implementing the
rest of the ambience now." The example he answered was the dawn chorus
stopping when the bell rings; 1324 records both (the private
repository's `story/design/audio.md`, *Chapter 1's ambience*).

The yard's bed is one file with the dawn chorus and the fire already mixed
(`dawn_fire`, 1335), and the fire is drawn on the map (1384). So `@ambience
none` would also silence a fire the player sees: stopping the chorus needs a
second bed that holds only the fire.

The game has no directive for a sound effect at a point of a scene. A
scripted bell is not a passing call (1344: random sounds at random gaps); it plays once, at one line.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the
chorus stops without the fire, and the bell stays silent when its line is skipped. Both blockers are
done; it waits only on the answer below.

## Nick input

**Decision** (`ask-nick`, one short round): which bell, on a listening
page over the yard's frame and its bed (1335), with a slider. Start from
the two heard in 1322: TollBell.wav (daytripper,
[73678](https://freesound.org/s/73678/), CC0, one toll, heard softened)
and Bells_distant_in_town.wav (ivolipa,
[266525](https://freesound.org/s/266525/), CC0, "too loud and long for a
call", which may suit a story moment), plus one or two new CC0 bells,
each checked for hum or buzz first. Also ask: one toll or a few, and
whether the dawn chorus stops with it (recorded as yes; confirm; the fire
goes on either way).

## Scope

**In:**
- A directive that plays a sound effect once at that point of a scene
  (`@sound <cue>`): a new `Stage` variant beside `Stage::Ambience` in
  `crates/content/src/dialogue.rs`, parsed, printed and checked like it. Its
  `kind()` is `None`, as `Stage::Opening`'s is. The cue must be in
  `audio.ron`'s `sfx` group.
- It rings only when its line is reached by reading: silent when the scene is
  skipped past it, when the log jumps, and when a preview starts at a later
  text box.
- If he confirms that the chorus stops: a second bed with only the fire layer,
  at the same level as in `dawn_fire` (`BEDS` in
  `assets-src/audio/import.py`), added to the private `ambience.ron` and
  named by `@ambience <id>` at the bell's line.
- `ch01_intro` (in the private `dialogue/ch01.dlg`): the bell at the line
  where it starts, and that `@ambience`. Directives only, no words changed
  (allowed during the dialogue pause, the `story-writing` skill).
- The bell imported, levelled and credited.

**Out (do not do):**
- Passing calls (1344); other scenes' sounds; any script line.

## Implementation steps

1. Ask (above); record the answer under 1324's section in the private
   `story/design/audio.md`.
2. Add the directive. Don't copy the engine's `@music`: it keeps the last cue
   the scene passed, read or skipped, so a skipped bell would still ring. Copy
   how `Stage::Opening` is held until its text box is up (`opening_due` and
   `take_opening` in `crates/ui/src/dialogue.rs`; `start_box`, the skip and
   `jump` in `crates/ui/src/screens/dialogue.rs`, which throw a passed one
   away). Play it through the sound-effect volume.
3. Import the bell, and the fire's bed if confirmed; add the directives to
   `ch01_intro` (the `content-change` skill: a private branch and its pin
   file, ADR-0135).

Expected size: about 90 production lines for the directive (1383's
`@ambience` took 91).

## Acceptance criteria

- [ ] Nick's bell pick recorded with his words.
- [ ] Playing `ch01_intro` to the bell's line plays the bell once (1332's
      audio fake) and, if confirmed, changes the bed to the fire alone.
- [ ] Skipping the scene past that line, or jumping in the log, plays no bell.
- [ ] An unknown cue in the directive is a content error with file and
      line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the directive's parse and check.
- Integration: the scene plays the bell once at its line.
- Integration, one each: a skip past the line stays silent; a log jump stays
  silent.

## Lesser targets

The Playdate plays sound effects; the bell plays there too.

## Completion notes
