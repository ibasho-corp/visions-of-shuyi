---
id: "1522"
title: "The battle map zooms 4× and 2×"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["0267"]
blocks: ["1064"]
nick_input: none
completed: 2026-12-16
---

# 1522 — The battle map zooms 4× and 2×

## Context

Ticket 0267 made the PC console 160 × 45 cells, a 1280 × 720 picture
(ADR-0145), so the game is drawn at × 1 on 1280 × 720, × 1.5 on 1080p,
× 2 on 1440p and × 3 on 4K. Nick (2026-12-15): "I want 720 and 1080 and
4K to be pixel sharp ... I want the sprites to look best". A picture
drawn at an even zoom inside the console lands on whole screen pixels at
all of those (× 1.5 of 2 is 3); one drawn at 1× doesn't at 1080p.

Shown the options side by side (the artifact *Sharp sprites: three
options*), he picked the map at **4×** (about 16 × 10 tiles on screen,
close to a GBA Fire Emblem; 64 px tiles at 720p, 96 at 1080p, 192 at
4K), the zoom key switching to **2×** to see more. Today the zooms are
1× and 2× (`settings::MapZoom`, `look-and-feel.md` *Zoom*, ticket 0439),
and 1× is soft at 1080p. What shows around a map smaller than the view
when zoomed out is ticket 1523's decision.

## Nick input

None: the zooms were his pick (0267). Verified by tests and `frame-png`
pictures at 1280 × 720 and 1920 × 1080; what is left to judge by
playing goes on the Act 1 playtest's checklist (1064).

## Scope

**In:**
- `MapZoom` becomes `X2` and `X4`, a new player starting at `X4`; a
  saved `X1` loads as `X2`, a saved `X2` as `X4` (the same "step" the
  player picked), with a settings test.
- Every map skin's picture parts at 4×: tiles, units, HP bars, effect
  arrows, the cursor's marks, the path, the ranges, the edge arrows,
  drifting effects and critters (they grow together, as today's 2×).
- The fight scene's pictures at 4× (`screens/battle/stage/glyph.rs`
  `ZOOM`) if 0267 didn't already, so a fight fills the taller scene.
- The cinematic's map shots: each shot's zoom on the 1280-pixel console
  (`cinematic::console_zoom` and the shots' files) so they show as much
  of the map as on the old console, at an even zoom.
- Guides' picture regions (private `content/data/guide_pictures.ron`)
  re-found at the new zoom, as 0267 did (stage each region's moment,
  match the old crop).
- `look-and-feel.md` (*Zoom*), `options.md` (*Map zoom*), the GDD's
  part that names the zooms.
- Snapshots re-recorded, each looked at.

**Out (do not do):**
- The glyph map look (its tile is two font cells: the key does nothing).
- The Playdate (its own skin and zoom).
- What fills the view around a small map (1523).

## Implementation steps

1. `settings.rs`: the two zooms and their migration; `map_skin` and
   the skins' `at_zoom`.
2. The sprite skin's sizes from the zoom (`map_view/sprite*.rs`), then
   effects, the cursor, the path, ranges.
3. The fight scene and the cinematic's shot zooms.
4. Guides' regions, docs, GDD, snapshots, pictures.

## Acceptance criteria

- [x] A new player's battle opens at 4×; the zoom key switches 4× ↔ 2×;
  an old save's zoom loads as the step it was.
- [x] At 1920 × 1080 every map sprite pixel is 6 (4×) or 3 (2×) screen
  pixels (a test on the scene's sprite rects: whole multiples of the zoom).
- [x] `frames::guard_tests` pass; the PR shows the battle, ranges, a
  menu over the map and a fight at 1280 × 720 and 1920 × 1080.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the zoom migration; sprite rects at each zoom.
- Snapshot / integration: `map_zoom` tests, the storyboard's sprite
  snapshots, re-recorded battle snapshots.

## Completion notes

- **The zooms**: `MapZoom` is `X2` and `X4`, a new player at `X4`. The
  settings file is version 5; a save of version 1 to 4 kept the step the
  player picked (1 or 2) and loads as the same step (2× or 4×,
  `MapZoom::from_step`), then saves as version 5. Tests: the migration
  at every old version, the round trip, a zoom out of range.
- **The map skin**: the engine's sprite skin already takes any zoom
  (`with_zooms`), so tiles, units, HP bars, effect arrows, the cursor's
  marks, the path, ranges, edge arrows, drifting effects and trees grow
  to 4× with no change of their own. A skin built from a tileset is at
  the art's own size, which is now none of the player's zooms, so
  `MapSkin` gained `can_zoom` (the "can this look zoom" checks used
  `zoom().is_some()`) and `at_art_size` (the cinematic's shots, which
  zoomed to the old 1×). New property test: every picture the skin
  paints is its art times the zoom at either zoom
  (`every_picture_is_its_art_times_the_zoom`); the units' test covers
  2× and 4×.
- **The fight**: drawn at 4× on a stage the map view's whole height
  (`STAGE_ROWS` is `MAP_VIEW.h`), the backdrop's middle 320 of 336
  columns and 148 rows round the ground filling it exactly (one sprite,
  no mirrored strips), feet on the backdrop's ground row. The moves'
  distances are in the pictures' pixels times the zoom (`art`), so the
  run-up, dodge, shake and sink keep their size against the pictures;
  the Playdate's stage keeps its 2× (`offset_at`), unchanged. A burst's
  glyph-look marks spread by the sheet's size at the stage's zoom.
- **The cinematic's map shots**: unchanged. 0267 already put each shot
  at an even zoom on the 1280-pixel console (2× stays, 3× and 4× are
  4×, the engine's largest backdrop zoom), and the shots draw the map
  at the art's size whatever the player's zoom (now `at_art_size`).
  The shot files keep the zooms written for the 800-pixel console: the
  Playdate derives its own from them (3× and 4× to 2×), which rewriting
  them in the PC's zooms would lose. Its fights are the real stage, now
  4× (the storyboard's two fight snapshots re-recorded). Its whole-field
  shot (2×) sits in black on the wider screen: a line added to 1523.
- **Guides' pictures** (deviation): a picture's map is staged at 2×
  whatever the player's zoom (`PICTURE_ZOOM`). At 4× Guides' 22 × 12 box
  holds about 3 × 3 tiles, too few for a unit and the enemy it attacks,
  and `tutorial.md` says a picture is about 8 × 6 tiles; staged at one
  zoom, the regions no longer shift with the player's setting (before,
  a zoomed-out player saw crops found at 2×). So 0267's map regions
  stand; re-found by staging their moments: the zoom topic's (it now
  zooms in and back out: (25, 22) at 4×) and the three fight regions,
  which at 4× show the part of the target where the blow lands
  ((99, 10) on the brigand, (38, 7) on the sergeant). In the private
  pull request.
- **Tests**: the old `X1`/`X2` tests moved to the same step at `X2`/`X4`;
  `test_wide` is 20 columns (wider than the view at 4×, narrower at
  2×); two tests that need every unit in view play zoomed out (the
  leftovers fleeing; the layered tileset against the glyph skin, its
  margins left out of the comparison). Snapshots re-recorded, each
  looked at (public and private).
- **Docs**: `look-and-feel.md` (*Zoom*, the cursor on picture tiles,
  the edge arrows, the combat screen, bursts), `options.md` (*Map
  zoom*), `controls.md` (*Zoom map*), `tutorial.md` (the zoom loop, the
  pictures' zoom), `playdate.md` (its fighters' size).
- Lines added to 0072 (the zooms it asks about), 1461 (a fighter at 4×
  won't fit even at half size), 1462, 1523 (the cinematic's black) and
  1525 (re-shoot after this).
- Engine friction: estimate about 120 production lines (planned while
  reading, not written in the ticket before the first code: a slip),
  measured 96 added (`cargo xtask code-lines`): under 2×; no workaround,
  no third copy, no budget missed. PR size: about 1,150 changed lines.
- GDD: Part 7 (*Lighting and zoom*, the cursor, *The combat scene*),
  Part 8 (the Zoom map key, the toggles row, the cursor, the Options
  table) and Part 6 (*Guides*) updated, in the private pull request with
  this PR's pin file.

### For the Act 1 playtest (1064)

- The battle map opens at 4× (about 16 × 10 tiles); Q zooms out to 2×,
  where Chapter 1's map fits with black around it until 1523.
- Fights fill the whole map view at 4×, the backdrop's sky cut a little
  at the top; the moves are twice as many screen pixels as before.
- *The agent's starting rule*: Guides' pictures show the map at 2×
  whatever the player's zoom, and a fight in them shows the part of the
  target where the blow lands, not both fighters.
