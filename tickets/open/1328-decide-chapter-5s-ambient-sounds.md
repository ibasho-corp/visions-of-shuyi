---
id: "1328"
title: "Decide: Chapter 5's ambient sounds"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1398"]
blocks: ["1064"]
nick_input: decision
completed:
---

# 1328 — Decide: Chapter 5's ambient sounds

## Context

Nick (2026-11-23) wants the game to have more life, taking from Stardew
Valley's small touches (drifting petals, hit particles, birdsong) without
copying a life sim, "chapter by chapter". His full words are in 1322.

**1322** decided the ambient sound palette: a sound bed per place, which
may follow the map's light. This ticket picks, for Chapter 5 only, which
bed each place gets, so the chapters differ from each other and each fits
its story.

Split from the chapter's single ambience ticket (2026-11-26) so the
sounds don't wait for the hit particles' decision (1323): 1328 picks
the sound beds, 1366 the drifting effects, moving tiles and map
touches. One round with Nick may still ask both if both are ready.

Chapter 5's places, by id (in the private `content/`: a battle's id is its
file in `battles/`, a scene place's is its map in `maps/`):

- **Battles:** `ch05` (The Envoy's House, 0851: a harbor-front house held
  at night against Hounds from the docks and rooftops), and the skirmishes
  `salt_road` (The Salt Road) and `smugglers_cove` (Smugglers' Cove)
  (1071). `ch05_eve` and `ch05_prebattle` are scenes over `ch05`'s map:
  the battle's bed, or one of their own.
- **Scene places** (the script's `@place` maps): `south_road`,
  `envoys_house`, `saltmere_quay`, `north_road_post`.
- **The town** of Saltmere (`saltmere` in `worldmaps/act1.ron`).
- **The side quests** `side_company_ledger` and `side_letters_home` (1072):
  each is a battle and, under the same id, the place of its scenes.
  `side_letters_home` opens once `ch05` is won. `side_company_ledger`
  opens **earlier, in Chapter 4**, once `aldwater` is won; it is asked
  here only to keep the two together.

A scene with no `@place` is drawn on black and plays no bed. Each place's
mood, time of day and beats are in the chapter's beat sheet and script (the
private repository's `story/` and `content/`, ADR-0117; `cargo shuyi
private-assets`).

The game plays one looped bed at a time (1332), named by a battle's file, a
scene's map, the world map, a town or camp, and, inside a scene, by
`@ambience` (1383).

The 00xx block is full (0099), so this decision takes a 13xx number.
Several chapters may be asked in one round with Nick; each ticket's PR
records only its own chapter.

**Ask 1398 first:** it decides whether this chapter's sounds come before the
Act 1 playtest (1064).

Amended 2026-12-22 (full audit): places listed by id, the town and the side quests added,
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
Saltmere has one more case: a town with no bed of its own plays the world
map's, so "none" there means that one.

Rules Nick already gave (`audio.md`, *Ambience* and *Chapter 1's beds*):

- **No passing calls**, and never in a battle (1322; 1344 asks again
  later). A bird or a bell is heard only as part of a bed's recording.
- The layers match what the map shows moving: a river or leaves only where
  they are on the map.
- Every recording is scanned for steady tones (a hum or a buzz, narrow
  peaks under 700 Hz) **before** he hears it, as 1335's notes describe.

The agent's starting list to show, **not decided**:

- `ch05`: water lapping at the quay, ropes and timbers creaking; night, so no gulls (crickets, or nothing)
- `salt_road`: wind over salt flats; `smugglers_cove`: surf in a cave, drips
- `envoys_house`: the harbor heard through the walls; `saltmere_quay`: the same water as `ch05`
- `south_road`, `north_road_post`: the same as a road's bed the game has by then (Chapter 4's, 1327), or wind
- Saltmere: a harbor town's bustle in one recording while it is open
- the side quests: the same as a bed already made for similar ground, or "none"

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
put it in 1339's `blocked_by`. Every comparison to another game is checked
before it is shown.

## Scope

**In:** the listening pages (throwaway, never committed); Nick's picks in
the private repository's `story/design/` (its audio part, through the
`content-change` skill), with a public line in `docs/design/audio.md`
that names this ticket and says only what isn't story; 1339 adjusted
to the picks.

**Out (do not do):** drifting effects, moving tiles, touches and
creatures (1366); building anything (1339, and the player 1332);
other chapters; music cues (0071, 0742); passing calls (1344); changing
the script (dialogue writing is paused, AGENTS.md rule 3).

## Implementation steps

1. Read 1322's answer (`audio.md`, *Ambience*) and Chapter 5's beat
   sheet and script.
2. For each place, pick recordings for its layers (CC0 / CC-BY 4.0 only,
   ADR-0013), scan them for steady tones and drop or filter what hums;
   build the listening page.
3. Ask; record the picks as 1335's table does: place id, where it plays,
   each layer (recording, author, dB), the whole bed's offset.
4. Bring the build (1339) up to date in the same PR:
   - the same list of ids, with each pick; "Story moments" in its Scope
     becomes: scenes' own beds, by `@ambience`; a change during a battle
     is not in that ticket;
   - the data: each battle file's `ambience:` (the two side quests' too),
     `ambience.ron`'s `places`, and Saltmere's `ambience` in `worldmaps/act1.ron`;
   - the steps 1335 settled: one premixed 40 s loop per new mix, through
     `BEDS` in `assets-src/audio/import.py`, and a line for each new file
     in every pack list of `shuyi.ron` that names
     `audio/ambience/hall_night.ogg`;
   - its places come off the pending list of 1338's all-places test (if 1338 is done by then).

## Acceptance criteria

- [ ] Every place listed above has a
      recorded mix, "the same as" or "none", by id, Nick's words quoted, and every
      sound named with its author, page and license.
- [ ] 1339 lists exactly those picks by id, and is up to date as step 4 says.
- [ ] If Nick picked a change during a battle, its feature ticket exists and
      is in 1339's `blocked_by`.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (a decision).

## Lesser targets

What the Playdate plays follows 1322's answer; this ticket only notes a
place that should differ there.

## Completion notes
