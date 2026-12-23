---
id: "1326"
title: "Decide: Chapter 3's ambient sounds"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["1398"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1326 — Decide: Chapter 3's ambient sounds

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

**1322** decided the ambient sound palette: a sound bed per place, which
may follow the map's light. This ticket picks, for Chapter 3 only, which
bed each place gets, so the chapters differ from each other and each fits
its story.

Split from the chapter's single ambience ticket (2026-11-26) so the
sounds don't wait for the hit particles' decision (1323): 1326 picks
the sound beds, 1364 the drifting effects, moving tiles and map
touches. One round with Nick may still ask both if both are ready.

1398 comes first: it asks whether the Act 1 playtest waits for this chapter's
sounds at all.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the places by id, only sounds the game can play, and the method that worked
for Chapter 1 (1324, 1335).

Chapter 3's places: Greywater Abbey (0849): a causeway to an island abbey,
walls, the scriptorium, the reliquary; and the chapter's scenes. By id, every
one needs an answer:

- the battle `ch03`, and the two scenes over its map (`ch03_prebattle`,
  `ch03_register`);
- the scene places `greywater_boathouse`, `greywater_causeway`,
  `greywater_kitchen` and `veyne_yard`.

Each place's mood, time of day and beats are in the chapter's beat sheet and
script (the private repository's `story/` and `content/`, ADR-0117; `cargo
shuyi private-assets`).

The 00xx block is full (0099), so this decision takes a 13xx number.
Several chapters may be asked in one round with Nick; each ticket's PR
records only its own chapter.

## Nick input

**Decision** (`ask-nick`; expect one round). For each place, a listening
page as for 1324: a `frame-png` frame of the place (picture look, cropped
per ADR-0118), its music, and its bed split into layers. **Each layer holds
one kind of sound** and has an on/off and a volume slider; the music has a
slider too. The page opens on a suggested mix, and Nick sets his own. Match
the layers to what moves on the map (water, trees, fire). "None" and "the
same as" a bed the game already has (Chapter 1's are in `docs/design/audio.md`,
*Chapter 1's beds*) are valid answers, and the second adds no file. The
agent's starting list to show, **not decided**:

- the battle: the water round the causeway, and wind
- the scene in the scriptorium, on the battle's map: stillness (a quiet
  room), or the battle's bed
- the boathouse and the causeway: water close by, wood creaking softly as
  part of the recording, or the battle's bed again
- the kitchen: a hearth, or stillness
- the yard: one of Chapter 1's beds, or wind

1322's answer (2026-11-23): a bed per place, which may follow the
map's light; **no passing calls for now, and never in a battle**
(1344 asks again later).

Questions, per place: the bed and its mix, and whether it follows the light.
Plus "describe your own". Every comparison to another game is checked before
it is shown.

**A bed that changes.** A scene over the battle's map may have its own bed,
by an `@ambience` directive (1383). Nothing can change a bed **during a
battle** (a turn, a trigger, a death): a bed that turns to stillness as the
fight moves indoors isn't built. Offer that only with its cost, a feature of
its own that comes before 1337. If he picks it, file the feature ticket
(`write-ticket`) and add it to 1337's `blocked_by`.

## Scope

**In:** the listening pages (throwaway, never committed); Nick's picks in
the private repository's `story/design/` (its audio part, through the
`content-change` skill), with a public line in `docs/design/audio.md`
that names this ticket and says only what isn't story; 1337 adjusted
to the picks.

**Out (do not do):** drifting effects, moving tiles, touches and
creatures (1364); building anything (1337, and the player 1332);
other chapters; music cues (0071, 0742); passing calls (1344); changing
the script (dialogue writing is paused, AGENTS.md rule 3).

## Implementation steps

1. Read 1322's answer (`audio.md`, *Ambience*) and Chapter 3's beat
   sheet and script.
2. Pick candidate recordings (CC0 / CC-BY 4.0 only, ADR-0013) for each
   layer. Scan every one for steady tones (hum, buzz) before Nick hears it,
   as 1335's completion notes describe: he hears them, and
   rejected one recording for it in Chapter 1. Build the listening pages.
3. Ask, and record the picks as 1335's table does: the place's id, its
   layers with their dB, and an offset for the whole bed.
4. Bring 1337 up to date, not only its picks:
   - the same place ids;
   - story moments are the scenes' `@ambience` only, not "set by the battle's
     triggers";
   - one premixed 40 s loop per place through `BEDS` in
     `assets-src/audio/import.py`;
   - each new file added to `shuyi.ron`'s pack lists, everywhere Chapter 1's
     `audio/ambience/` files are listed;
   - its content test is a table of place id to bed, extending
     `crates/ui/tests/it/ch01_ambience.rs`, and fails on a place of the
     chapter's scripts (`@place`) with neither a bed nor a recorded "none".

## Acceptance criteria

- [ ] Every id listed in Context has a recorded bed, "the same as" one, or
      "none", with Nick's words quoted and every sound named with its license.
- [ ] 1337 lists exactly those picks and the changes of step 4.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

What the Playdate plays follows 1322's answer; this ticket only notes a
place that should differ there.

## Completion notes
