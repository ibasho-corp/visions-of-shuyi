---
id: "1440"
title: "Element states and marks on screen, and the reaction in the forecast"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1091", "1439"]
nick_input: decision
completed: 2026-12-17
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

- [x] Snapshot tests of the map scene's text with each of the six
      states and a marked unit.
- [x] A snapshot test of a forecast with a reaction line.
- [x] A Harness test: aiming Ice at a wet tile shows it frozen.
- [x] `cargo shuyi frame-png` pictures in the PR: each state and a mark
      in the glyph and Playdate looks, and the forecast (the picture
      look's are 1535's and 1536's).
- [x] The GDD's controls part has the trigger layer.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: the scene's text, the forecast.
- Integration: a Harness test of a tile cast's aiming.
- Look tests (cells and colours) only with the skins
  (`crates/ui/src/map_view/glyph*`).

## Completion notes

**The decision** took seven rounds of moving mockups with Nick
(2026-12-12 to 12-17), on Chapter 1's grass, with ByteWright's drawn
effects. Every pick and his words are in `look-and-feel.md`, *Element
states, marks and reactions on the map*, and `controls.md` (*Bindings*,
*Default buttons*, *The trigger layer*), with the README's row and
`magic.md`'s open question closed. Nick also said: "we can always make
engine changes as needed" (the ripples' final pick needs some).

**Split before coding** (ADR-0101): the picks need engine drawing
features (a picture drawn only over another's pixels, an adding paint, a
mask's edge), a new setting and key, and a controller trigger layer. This
PR keeps the decision and the parts that need none of them:

- **The scene:** each tile's stored state as a game-painted layer
  (`map_view::scene::states`, marks `~ ^ = % # &` in its text) and each
  unit's mark (`UnitView::mark`, `mark=fire`).
- **The glyph and Playdate looks** (`map_view::states`,
  `glyph/units.rs`, `playdate/units.rs`), the agent's starting rule.
- **The flash:** a tile flashes once when its terrain or state changes.
- **The forecast:** core's `AttackPreview::tiles` (what an elemental
  hit does to the tile under its target, `TileReactionPreview`) and the
  pair reactions become rows among the notes
  (`screens/battle/forecast/reactions.rs`, words in `ui.ron`).
- **The aim:** core's `BattleState::preview_tiles`, a dry run of the
  cast on a copy of the battle, shows the tile under the cursor as the
  cast would really leave it (state and terrain), with a preview line
  (`Wet ground → Frozen ground`).

Follow-ups filed: **1535** the states' pictures (with the engine
features, asked before its engine ticket), **1536** marks and reaction
bursts with their names, **1537** characters' own elements on the map
with the setting and the `2` / `9` key, **1538** the controller's
trigger layer and its guide. 1478 is now blocked by 1537 and teaches the
toggle; 1441 points at 1537 and 1536.

**Deviations.**
- The states are not a field of the engine's `TileView`: they are layers
  of the scene this game's skins take off and paint, as 1278's dark
  floors (`// engine-friction: engine#3286`, a dated line in 1458).
- The reaction is a row per part, every row after a side's first
  starting `· `, not one ` · `-joined line: a note is one row of 26 cells
  and the joined line was cut off.
- Only the tile under the cursor shows the dry run; the other target
  tiles still show the spell's own terrain change (one copy of the battle
  per target change, not per target).
- 1091's Harness test of Fire on a frozen tile now sees the melt while
  aiming (it asserted the reverse, as 1440's to show).
- The picture look shows no state or mark until 1535 and 1536 (as
  before this ticket).
- PR pictures: the glyph and Playdate looks; the Playdate's mark is its
  look test only (driving a cast on the Playdate's buttons wasn't worth
  the picture).

**Engine friction:** estimate 700 production lines, measured 615 (0.9×),
under 2×. One workaround, the engine's known one (engine#3286, noted in
1458).

**PR size:** about 2,570 changed lines: the decision docs and four
follow-up tickets are a fifth of it, the tests a third. Would split cleanly into the
decision with its tickets, then the code.

GDD: Part 5 (status), Part 7 (*Element states, marks and reactions*),
Part 8 (keys, buttons and the trigger layer) updated, private branch
`t1440-element-states-and-marks-on-screen`.

### For the Act 1 playtest (1064)

*The agent's starting rules*, where the design is silent:

- **The glyph look's states**, a glyph on both cells of the tile in a
  colour, its ground washed towards it so the state shows under a unit:
  wet `~` blue, burning `^` fire, frozen `▒` as ice, steam `░` white,
  charged `*` gold, oily `•` dim. The Playdate changes only the glyph.
- **A mark in the glyph look** is a 3 × 3 pixel square in the tile's
  top-left corner, in the element's colour (Fire red, Ice and Water
  blue, Lightning gold, Wind green, Oil brown); on the Playdate, in the
  letters' ink.
- Only a state a tile holds of its own is drawn; water's wetness and
  ice's frost are the terrain's own pictures.
- A unit on wet ground counts as marked with Water but shows no mark:
  the wet ground shows it.
- **The forecast's words:** `Vaporize ×1.5` / `· wet ground steams`;
  the counter's first row starts `Counter:`; a bump reads `off if it
  can't stand: 5`; a tile is named by its own state (`wet ground`), else
  its terrain (`forest`).
- A tile flashes once when its terrain or its state changes, a state
  running out included.
- To judge: whether the reaction rows, under the totals, are noticed when
  a fight has several notes, and whether the glyph look's oil and steam are told
  apart at a glance.
