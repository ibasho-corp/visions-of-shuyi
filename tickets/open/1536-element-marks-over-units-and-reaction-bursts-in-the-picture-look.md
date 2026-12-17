---
id: "1536"
title: "Element marks over units and reaction bursts with their names, in the picture look"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1440"]
blocks: ["1064"] # marks and reactions start in Chapter 1 and Nick plays the picture look
nick_input: none
completed:
---

# 1536 — Element marks over units and reaction bursts, in the picture look

## Context

1440 (2026-12-17) decided with Nick (`docs/design/look-and-feel.md`,
*Element states, marks and reactions on the map*): a unit's mark is the
runes pack's looping 16 px element mark, small in its tile's top-left
corner at half the map's pixel size (Nick: "6 B"); when a pair reaction
fires, its burst from the effects pack plays on the struck unit with the
reaction's name rising over it (Nick: "7 A"), on the map with combat
animations off and on the fight's stage with them on, where the name
joins the hit text (`MELT -15`). The table of bursts is in the design
section. 1440 put each unit's mark in the map scene (`UnitView`) and
drew it in the glyph and Playdate looks.

## Nick input

None: decided by 1440. Verified by tests and `frame-png` pictures in
the PR, cropped to the panel (ADR-0118).

## Scope

**In:**
- The mark over a unit in the sprite skin's unit painter
  (`crates/ui/src/map_view/sprite/units.rs`, beside the effect arrow's
  `paint_marks`): the sheet's frames by the scene's clock, half size, the
  tile's top-left; dimmed for a unit that has acted, as the arrow is.
- The reaction's burst and name: from `Event::MarkReacted` on the map
  (with combat animations off, beside 1323's one-frame star) and on the
  stage (`screens/battle/stage/bursts.rs`), the name's words in
  `assets/lang/` (the reaction ids `melt`, `vaporize`, `overload`,
  `ignite`, `frozen`, `charged`, `brittle`, `washed_off`, `swirl`), the
  name in the hit text. The brittle effect's name in the unit info
  replaces its id (1439 left it as `brittle`).
- The sheets in the private art (`assets-private/game/effects/marks/`,
  `.../bursts/`; `content-change`), their data beside
  `assets/data/bursts.ron`, and their credits (both ByteWright packs:
  *Spell Circles & Runes* gets a row of its own in
  `THIRD_PARTY_ASSETS.md` and `credits.ron`).
- The Playdate keeps today's flash and shake (1323): no burst there.

**Out (do not do):**
- The scene's data and the glyph and Playdate looks of marks (1440).
- Tile states' pictures (1535).
- A unit's own element on the map (1537).

## Implementation steps

Expected size (ADR-0092): about **450 production lines**: the mark ~80,
the bursts on map and stage ~200, the name and hit text ~100, data ~70.
Comparable: 1333's bursts and 1323's map star. PR about 1,300.

1. The sheets, their data and credits.
2. The mark in `paint_marks`.
3. The burst and the name from the events, on the map and the stage.
4. Look tests with the skins; a Harness test that a reaction plays its
   burst and name (reading the stage's view, not cells).

## Acceptance criteria

- [ ] A look test: a marked unit's mark at the tile's top-left, by the
      clock, dimmed when acted.
- [ ] A Harness test: a melt shows its burst and `MELT` in the hit text.
- [ ] `frame-png` pictures of a mark and of each reaction's burst.
- [ ] `every_bought_file_has_a_credit` passes.
- [ ] The GDD part this changes is updated, or none changes (a look).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Look tests with the skins; a Harness test of a reaction's playback.

## Completion notes

*(Filled in by the session that completes the ticket.)*
