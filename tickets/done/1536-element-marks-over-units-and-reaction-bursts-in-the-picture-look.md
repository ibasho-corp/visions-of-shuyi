---
id: "1536"
title: "Element marks over units and reaction bursts with their names, in the picture look"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: done
blocked_by: ["1440"]
blocks: ["1064"] # marks and reactions start in Chapter 1 and Nick plays the picture look
nick_input: none
completed: 2026-12-17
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

- [x] A look test: a marked unit's mark at the tile's top-left, by the
      clock, dimmed when acted.
- [x] A Harness test: a melt shows its burst and `MELT` in the hit text.
- [x] `frame-png` pictures of a mark and of each reaction's burst.
- [x] `every_bought_file_has_a_credit` passes.
- [x] The GDD part this changes is updated, or none changes (a look).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Look tests with the skins; a Harness test of a reaction's playback.

## Completion notes

- **The mark** (`crates/ui/src/map_view/sprite/units.rs`, `paint_marks`):
  the runes pack's 16 px loop for the unit's element, 8 × 8 of the map's
  pixels in its tile's top-left corner, by the scene's clock, dimmed once
  it has acted; the lesser tiers and idle motion off hold its first frame.
- **The reaction**: core's `Event::MarkReacted` now carries the reaction's
  id. The playback (`screens/battle/playback/reacted.rs`) ties it to the
  strike that set it off (the other side's first hit landed on the marked
  unit), keeps the used-up mark showing until that hit lands, and names
  the hit: `MELT -16` (`MELT CRITICAL! -n` on a critical). On the stage its
  burst plays over the hit's (`stage/bursts.rs`); with combat animations
  off, on the map (`map_view/sprite/reactions.rs`: `Feet` under the unit,
  the rest over it at its middle) with its name rising over the unit (the
  battle screen's painter, like the heal numbers). The brittle effect's
  name in the unit info is the reaction's.
- **Data**: `bursts.ron` gains `reactions` (by id) and `marks` (by
  element); the sheets are copied by `tools/effects/reactions.py` into
  the private art (ibasho-corp/visions-of-shuyi-assets, branch
  `t1536-element-marks-reaction-bursts`, pin file
  `assets-private.d/t1536-element-marks-reaction-bursts.rev`); credits:
  a row each in `THIRD_PARTY_ASSETS.md`, and *Spell Circles & Runes* its own
  in `credits.ron`.
- **Deviations**: 1323's one-frame map star is 1334's and isn't built
  yet, so the map burst stands on its own. The name's words were already
  in `assets/lang/` (1440's forecast); the playback writes them in
  capitals. The steam and the arc loop (the pack's own flag) for the
  reaction's 1.2 s: the arc plays once in 0.3 s.
- No follow-up tickets.

GDD: no system change (a look).

### For the Act 1 playtest (1064)

- *The agent's starting rule*: the name is in the colour of the hit's
  element's mark (Fire's for a melt), bold, on the cells' black like the
  heal numbers, rising 8 px over 1.2 s; text can't fade, so it goes at
  the end instead of fading, and the black backing stands for the dark
  outline.
- *The agent's starting rule*: on the map the burst plays its first take
  at the map's pixel size; overload's 48 px explosion covers the tiles
  around, and a melt's thaw is small at the stage's 2×.
- *Tunable*: the reaction's time on the map (1.2 s) and the name's rise.
- The glyph look shows the name too (it is the battle screen's text); its
  burst is nothing new there.
