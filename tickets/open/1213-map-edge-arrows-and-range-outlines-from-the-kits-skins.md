---
id: "1213"
title: "Map edge arrows and the danger zone's outline from the kit's skins"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3203"]
nick_input: none
completed:
---

# 1213 — Map edge arrows and the danger zone's outline from the kit's skins

## Context

The game/engine boundary audit of 2026-11-03 found that 0449's arrows
at the map's edges (`docs/design/look-and-feel.md`, *Arrows at the map's
edges*) are painted by the game. The kit's skins don't paint
`MapScene::more`, so the game paints it from its unit painters'
`paint_over`. That code is `map_view/edges.rs`, `GlyphUnits::paint_over`
and `edge_arrow` in `map_view/glyph.rs`, and `SpriteUnits::paint_over`,
`EDGE_GAP`, `edge_src` and `edge_dest` in `map_view/sprite.rs`. The
Playdate skin draws the danger zone as its outline in `OneBitUnits::paint_under`
(`map_view/playdate/marks.rs`, `danger_edges`). None of this names a game
concept.

[engine#3203](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3203-the-kits-skins-paint-edge-arrows-and-a-range-as-its-outline.md)
adds the painting to the kit: `GlyphStyle.edges` (`EdgeArrows`, `EdgeShow`),
`SpriteSkin::with_edge_marks` (`EdgeMarks`) and `GlyphStyle.outline`
(`RangeOutline`). This ticket moves the game onto them. Needed first.

What `paint_over` and `paint_under` also paint is this game's and stays:
the effects drifting over the map (clouds and weather,
`paint_drifts`, 1316 and 1550), the powder kegs (`glyph::paint_kegs`,
1443) and the eyes in the dark (`map_view/darkness.rs`).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the steps no longer delete those painters, and the edge marks reach the
skins with moving tiles.

## Nick input

None. The looks don't change: Nick's B2 fade (full to 35% and back once
a second, in the cursor's color) and the dashed danger edge
(`docs/design/playdate.md`) stay as the game's settings. Tests and the
snapshots prove it.

## Scope

**In:**
- The engine pin past engine#3203's merge.
- The kit's options set on `GLYPH`, `ONE_BIT` and the sprite skin. The
  game's arrow and outline painters are deleted.

**Either order with 1178:** if 1178 is done, `OneBitUnits::paint_over`
paints the Playdate's arrows. Delete it and set `ONE_BIT`'s `edges` to
the look 1178 recorded in `docs/design/playdate.md` (steady:
`EdgeShow::Steady`; blinking: `EdgeShow::Blink { period_ms: 1000 }`), in
the palette's ink 1178 used. If not, set `ONE_BIT`'s `edges: None` (no
arrows, as today), and 1178 sets it.

**Either order with 1076:** if 1076 is done and drew the exit area as
an outline in `map_view/playdate/marks.rs`, add `range::EXIT` to
`ONE_BIT`'s `RangeOutline` (if its thickness or ink differs from the
danger edge's, keep its painter and say why in the Completion notes). If
it chose another mark, or isn't done, nothing to do (1076 can use the
outline option).

**Out (do not do):**
- When the battle screen sets `more`, and the camera (0449's, 0072's).
- Any change to how the arrows or the outline look.
- The drifting effects, the kegs, the darkness and the tile states.

## Implementation steps

1. Move the engine pin past engine#3203's merge (`cargo xtask
   engine-pin`, the `engine-pin` skill's review of the PRs it passes),
   unless an open `engine-pin` PR has done so.
2. `map_view/glyph.rs`: `GLYPH` is styled with `edges: Some(EdgeArrows
   { glyphs: ['→', '↓', '←', '↑'], color: UiColor::Cursor.name(), show:
   EdgeShow::Fade { period_ms: PULSE_MS, faintest: FAINTEST } })` on top
   of `GlyphStyle::PLAIN`. `PULSE_MS` and `FAINTEST` move here from
   `edges.rs`, still *Tunable*. Delete `edge_arrow` and
   `GlyphUnits::paint_over`, unless something else is painted there by
   then: in that case only the arrow loop goes.
3. `map_view/sprite.rs`:
   - `sprite_on` takes the edge marks' image (`Option<ImageId>`) and,
     when there is one, sets `with_edge_marks(EdgeMarks::new(id,
     EDGE_BOXES, 1, <GLYPH's show>))` on `grid` **before**
     `moving::moving_skins(&grid, …)`, which clones it. Set after, a
     tileset with moving tiles would lose its arrows.
   - `MapSkin` keeps the image beside `sprite_glyph`, because
     `at_art_size` and `with_marks` (`map_view/skin.rs`) build the skin
     again through `sprite_on`. `skin_named` (`map_view.rs`) passes
     `content.images.id(EDGE_MARKS_PATH)`.
   - `EDGE_BOXES` holds `edge_src`'s four boxes in `Dir::ALL` order.
   - **Keep `SpriteUnits::paint_over`**, with only
     `self.paint_drifts(false, …)` when the tileset has terrain tiles.
     Its glyph-terrain branch goes with `GlyphUnits::paint_over` (the
     skin's glyph style paints those arrows). Delete `EDGE_GAP`,
     `edge_src`, `edge_dest` and the arrow loop.
4. `map_view/playdate.rs`: `ONE_BIT` gets `outline: Some(RangeOutline {
   ranges: &[range::DANGER], px: DANGER_EDGE })` and keeps `skip`.
   `DANGER_EDGE` moves here. **Keep `OneBitUnits::paint_under`**, with
   only `paint_kegs`. Delete its danger-edge loop and `marks.rs`; from
   `marks/tests.rs` keep the test of the cursor's corner marks
   (`the_cursor_is_the_pcs_corner_marks_flipping_what_they_cover`), in
   `playdate/tests.rs`. Set `edges` as the 1178 clause says.
5. Leave the `paint_over` of `map_view/darkness.rs` and
   `map_view/states.rs`: they forward to the units' painter, and the
   drifting effects need them. The darkness one then paints the eyes, so
   today eyes are over an arrow on the same tile; the kit paints its
   arrows after `paint_over`, so an arrow would be over the eyes. Add a
   test with darkness, open eyes and `more` set on one tile that fixes
   the order. Keep today's order if the kit allows it; if not, take the
   kit's and say so in the Completion notes.
6. Delete `map_view/edges.rs` and its `mod`. Fix the module docs that
   name it.
7. Tests: keep one test per skin that the game's settings reach the
   frame. That is the glyph arrow's cell in the cursor's color at 0 and
   500 ms, the sprite arrow from `EDGE_MARKS_PATH` above the HP bar (also
   on a skin with moving tiles, and after `with_marks`), and the danger
   edge's rectangles. Delete the placement and fade tests. The engine has
   them now.
8. `docs/engine/boundary.md`: the `map_view/glyph*`, `map_view/sprite*`
   and `map_view/playdate*` rows say the kit paints the arrows and the
   outline.

Expected size: about 130 production lines removed and 40 added (three
style settings, the boxes, the image kept and passed in). About 250 test
lines removed. Measure with `cargo xtask code-lines`.

## Acceptance criteria

- [ ] `crates/ui/src/map_view/edges.rs` and `map_view/playdate/marks.rs`
      are gone, and no `paint_over` in `crates/ui/src/map_view` paints an
      edge arrow.
- [ ] The snapshots and tests of the drifting effects, the kegs and the
      darkness are unchanged.
- [ ] A tileset with moving tiles still shows its edge arrows, before and
      after a threat-arrow or range style is picked in Options.
- [ ] Every map snapshot (glyph, sprite, sprite units, Playdate) is
      unchanged, or changes only in the order of the arrows' sprite items.
- [ ] The kept tests of step 7 and the order test of step 5 pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: step 7's tests and step 5's through `MapSkin::paint`.
- Property: each skin's paints-only-the-area property with `more` set
  still holds.
- Snapshot: the existing map snapshots, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
