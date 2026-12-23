---
id: "1329"
title: "Decide: Chapter 6's ambient sounds"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: ["0852", "1398"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1329 — Decide: Chapter 6's ambient sounds

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

**1322** decided the ambient sound palette: a sound bed per place, which
may follow the map's light. This ticket picks, for Chapter 6 only, which
bed each place gets, so the chapters differ from each other and each fits
its story.

Split from the chapter's single ambience ticket (2026-11-26) so the
sounds don't wait for the hit particles' decision (1323): 1329 picks
the sound beds, 1367 the drifting effects, moving tiles and map
touches. One round with Nick may still ask both if both are ready.

Chapter 6's places:

- **Battles:** The Ashfields (0852): a burnt plain between two armies, with
  echoes (fire elementals); the skirmishes *The Burnt Mill* and *Brennish
  Outriders* (1090).
- **The town** of Cairnford (`cairnford` in `worldmaps/act1.ron`).
- **The chapter's scenes.** `ch06.dlg` names no `@place` yet: 0852 adds the
  scenes' place maps. List them here by id once it is done, with each
  scene that plays over the battle's map (`@place battle`).

A scene with no `@place` is drawn on black and plays no bed. Each place's
mood, time of day and beats are in the chapter's beat sheet and script (the
private repository's `story/` and `content/`, ADR-0117; `cargo shuyi
private-assets`).

The battle is 0852's (open), so this decision waits for
it: the pictures are of the real map.

The skirmishes are 1090's (open). Either order works: if 1090 isn't
done, decide them from 1090's descriptions and say so in the answer;
the build (1340) waits for 1090.

The game plays one looped bed at a time (1332), named by a battle's file, a
scene's map, the world map, a town or camp, and, inside a scene, by
`@ambience` (1383).

The 00xx block is full (0099), so this decision takes a 13xx number.
Several chapters may be asked in one round with Nick; each ticket's PR
records only its own chapter.

**Ask 1398 first:** it decides whether this chapter's sounds come before the
Act 1 playtest (1064).

Amended 2026-12-22 (full audit): the town added,
the options cut to what the game can play, and the method made Chapter 1's
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Decision** (`ask-nick`; expect one round, as Chapter 1's took, 1324). One
listening page, made as 1324's was. For each place: a `frame-png` frame of
it (picture look, cropped per ADR-0118), its music, and its bed split into
**layers**, one kind of sound per layer, each with an on/off and a volume
slider, plus a slider for the music. Every place starts from a suggested
mix; Nick sets the mix he wants. "The same as" a bed the game already has
(quick for him, no new file) and "none" are answers for every place.
Cairnford has one more case: a town with no bed of its own plays the world
map's, so "none" there means that one.

Rules Nick already gave (`audio.md`, *Ambience* and *Chapter 1's beds*):

- **No passing calls**, and never in a battle (1322; 1344 asks again
  later). A bird or a bell is heard only as part of a bed's recording.
- The layers match what the map shows moving: a river or leaves only where
  they are on the map.
- Every recording is scanned for steady tones (a hum or a buzz, narrow
  peaks under 700 Hz) **before** he hears it, as 1335's notes describe.

The agent's starting list to show, **not decided**:

- the battle: wind over a dead plain; perhaps the two armies far off (drums, horns), only as part of the bed's own recording, low and steady
- The Burnt Mill: a wheel creaking in a dry race; Brennish Outriders: wind on a hill
- Cairnford: the same as Millhaven's bed (1327), or a quieter one
- the scenes' places: from the beat sheet, reusing a bed above where the ground is alike

Questions, per place:

1. The mix (or "the same as", or "none").
2. For a battle or a scene: whether the bed follows the light. (The world
   map, towns and camp always play one bed.)
3. For a scene: the place's bed, or one of its own (`@ambience`).

Plus "describe your own". A bed that **changes during a battle** (a turn, a
trigger) isn't built: offer it only where the beat sheet has a big turn, and
with its cost, a feature of about 400 lines (an estimate) before the
chapter's sounds can land. If he picks it, file that feature ticket
(`write-ticket`; if another chapter's exists, add this chapter to it) and
put it in 1340's `blocked_by`. Every comparison to another game is checked
before it is shown.

## Scope

**In:** the listening pages (throwaway, never committed); Nick's picks in
the private repository's `story/design/` (its audio part, through the
`content-change` skill), with a public line in `docs/design/audio.md`
that names this ticket and says only what isn't story; 1340 adjusted
to the picks.

**Out (do not do):** drifting effects, moving tiles, touches and
creatures (1367); building anything (1340, and the player 1332);
other chapters; music cues (0071, 0742); passing calls (1344); changing
the script (dialogue writing is paused, AGENTS.md rule 3).

## Implementation steps

1. Read 1322's answer (`audio.md`, *Ambience*) and Chapter 6's beat
   sheet and script.
2. For each place, pick recordings for its layers (CC0 / CC-BY 4.0 only,
   ADR-0013), scan them for steady tones and drop or filter what hums;
   build the listening page.
3. Ask; record the picks as 1335's table does: place id, where it plays,
   each layer (recording, author, dB), the whole bed's offset.
4. Bring the build (1340) up to date in the same PR:
   - the ids of its battles, scene places and town, with each pick; "Story
     moments" in its Scope becomes: scenes' own beds, by `@ambience`; a
     change during a battle is not in that ticket;
   - the data: each battle file's `ambience:`, `ambience.ron`'s `places`,
     and Cairnford's `ambience` in `worldmaps/act1.ron`;
   - the steps 1335 settled: one premixed 40 s loop per new mix, through
     `BEDS` in `assets-src/audio/import.py`, and a line for each new file
     in every pack list of `shuyi.ron` that names
     `audio/ambience/hall_night.ogg`;
   - the content test: a table of place id to bed, and its places come off
     the pending list of 1338's all-places test (if 1338 is done by then).

## Acceptance criteria

- [ ] Every place listed above, and every scene place 0852 added, has a
      recorded mix, "the same as" or "none", by id, Nick's words quoted, and every
      sound named with its author, page and license.
- [ ] 1340 lists exactly those picks by id, and is up to date as step 4 says.
- [ ] If Nick picked a change during a battle, its feature ticket exists and
      is in 1340's `blocked_by`.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

What the Playdate plays follows 1322's answer; this ticket only notes a
place that should differ there.

## Completion notes
