---
id: "1440"
title: "Element states and marks on screen, and the reaction in the forecast"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["1091", "1439"]
nick_input: decision
completed:
---

# 1440 — Element states and marks on screen, and the reaction in the forecast

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles*)
decided six tile states (wet, burning, frozen, steam, charged, oily),
marks on units like Genshin's, and that **the forecast always shows the
reaction** before the player commits, like Into the Breach (Nick:
"Always"), e.g. `Melt ×1.5 · river freezes · rooted`. 1091 builds the
states and 1439 the marks, in the rules only. This ticket puts them on
screen. Nick took the reaction table as a starting set to "trim or add
in practice during playtest or if some vfx too complicated", so a
reaction whose picture can't be found is reported, not invented.

Today: the map is the kit's scene (`MapScene`, `TileView`, `RangeLayer`
in `crates/ui/src/map_view/scene.rs`), painted by the glyph, sprite and
Playdate skins (`map_view/skin.rs`); `burning`, `burnt` and `ice` are
terrains with their own pictures; a terrain change flashes
(`TerrainFlash`); the forecast (`screens/battle/forecast.rs`,
`ForecastView::notes`) reads `AttackPreview`
(`crates/core/src/battle/arts.rs`); aiming a tile cast shows the
terrain a tile would become (`TileView::becomes`).

Since 1442 (2026-12-11): named characters carry an innate element and
resist their own, so the player must be able to see a unit's element
(Nick: "we will need some UI mark either on battle map or on hover in
unit info panel or both to show element if we're doing defenses").
1441 adds the element's line to the unit info screen and the side
panel; whether the map shows a mark too, and the picture of each
element beside its name, is asked here.

**Split (2026-12-17).** Nick's picks (seven rounds, recorded in
`look-and-feel.md`, *Element states, marks and reactions on the map*,
and `controls.md`, *The trigger layer*) need engine drawing features
(a mask, an adding paint, a mask's edge), a new setting and key, and a
controller trigger layer: far past one PR. This ticket keeps the
decision, the scene, the glyph and Playdate looks, the flash, the
forecast and the tile cast's aiming. The picture look moved to **1535**
(the states) and **1536** (marks and reaction bursts); a character's own
element on the map with its setting and key to **1537**; the trigger
layer to **1538**.

## Nick input

**Decision** (asked before building, `ask-nick`, with picture-look
mockups): the picture of each state on a tile (wet ground, steam,
charged, oily; frozen wet ground beside today's ice; burning as today),
the mark over a unit, the moment a reaction happens, and how a unit's
own element shows (a mark on the map, on the side panel and unit info,
or both; 1442). Search the
bought packs first (`assets-private/library/`, ByteWright's effects
already in use, 1323), then free ones under ADR-0013. Nick wants drawn
animation over faked motion and accepts bought art (`look-and-feel.md`,
*Moving tiles and effects*). Render the picture look only; say in one
line what the glyph look uses (the font's glyphs) and record it as the
agent's starting rule. Nothing after merge: verified by snapshot tests
and `cargo shuyi frame-png` pictures in the PR.

## Scope

**In:**
- The decision (done: the design docs above, and the GDD's controls
  part for the trigger layer).
- The six states on the battle map in the map scene, and each unit's
  mark and own element in `UnitView`, with the scene's text.
- The glyph and Playdate looks of the states and the marks (the font's
  glyphs; the Playdate's patterns), as the agent's starting rule.
- A flash when a state changes, as a terrain change flashes.
- The forecast's reaction line in `ForecastView::notes` (words in
  `assets/lang/`), and aiming a tile cast showing the state a tile would
  get.

**Out (do not do):**
- The picture look of the states (1535), of the marks and reaction
  bursts (1536).
- A character's own element on the map, its setting and key (1537), and
  the controller's trigger layer (1538).
- The unit info and side panel line of a unit's element (1441).
- Kegs on screen (1443).
- Changing a rule.

## Implementation steps

Expected size (ADR-0092): about **700 production lines**: the scene
~150, three skins ~350, the forecast ~120, the flash ~80. Comparable:
0410's look of tile casts and 1323's particles. PR about 1,900 with
tests, this file and the data. If the pictures need an engine change
(a per-tile mark under units, a looping effect on one tile), follow
`engine-change` and ask first, as it says; and split the work before
coding if it won't fit (the states first, the marks and the forecast
second).

1. Run the decision with Nick (above); record his words and picks in
   `look-and-feel.md` under a new *Element states* section and in the
   `docs/design/README.md` row.
2. `TileView` gets the tile's state; `MapScene` gets each unit's mark.
   Tests of what happened read the scene, never cells.
3. Each map skin paints them: sprite items from asset files in the
   picture look, the font's glyphs in the glyph look, patterns on the
   Playdate.
4. `TerrainFlash` covers a state change; the reaction effect plays from
   1091's and 1439's events.
5. The forecast: `AttackPreview`'s reaction (1439) becomes a line in
   `ForecastView::notes`, in the words Nick picked; the tile cast's
   aiming shows the state after.
6. `cargo shuyi frame-png` pictures of each state, a mark and the
   forecast, cropped to the panel (ADR-0118: no real map).

## Acceptance criteria

- [ ] Snapshot tests of the map scene's text with each of the six
      states and a marked unit.
- [ ] A snapshot test of a forecast with a reaction line.
- [ ] A Harness test: aiming Ice at a wet tile shows it frozen.
- [ ] `cargo shuyi frame-png` pictures in the PR: each state and a mark
      in the glyph and Playdate looks, and the forecast (the picture
      look's are 1535's and 1536's).
- [ ] The GDD's controls part has the trigger layer.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: the scene's text, the forecast.
- Integration: a Harness test of a tile cast's aiming.
- Look tests (cells and colours) only with the skins
  (`crates/ui/src/map_view/glyph*`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
