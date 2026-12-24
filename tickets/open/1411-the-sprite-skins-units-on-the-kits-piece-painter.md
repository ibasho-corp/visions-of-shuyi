---
id: "1411"
title: "The sprite skin's units on the kit's piece painter: the clip mask, the row order and the glide go"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3250"]
nick_input: none
completed:
---

# 1411 — The sprite skin's units on the kit's piece painter

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
that the sprite skin's unit painter is mostly generic.
`crates/ui/src/map_view/sprite/units.rs` has 292 production lines. Of
those, 162 stand any picture taller than its tile on the tile's foot,
draw by row, cut it so it never covers a unit on the tile above (the
clip mask, Nick's look from 0039 and 0436), glide it between two tiles
and fade or flash it. Engine ticket 3250 (`ibasho-corp/shuyi-engine`) moves
that into the grid kit as `grid::pieces`. The marked items carry
`// engine-friction: engine#3250, moves (game 1411 deletes it)`.

- 2026-12-03, 1455: `paint_pictures` picks a unit's picture through the
  new `unit_picture` (a rider on foot gets its class's picture on foot,
  a named character its own first). Only the picture lookup changed,
  which engine#3250 leaves with the game ("the lookup of a piece's
  picture"): still covered.
- 2026-12-04, the pin move to `0839c3e5`: the frame keeps its items in
  draw order by a sort key (engine 3282, PR #822): `Sprite::with_sort`
  and `Sprite::sorted_by_foot` (the bottom row of `base`, else `dest`)
  place a sprite in its layer as it is added. `paint_pictures`' own
  `units.sort_by_key(… place.row …)` is that order.
- 2026-12-24, the pin move to `d71b3ed3`: a keyed sprite is now put in
  order once a frame, by `GlyphBuffer::seal` (engine 4120), not as it is
  added. If `pieces::paint` doesn't take the row order over, keep the sort,
  and don't key the units' sprites. A key
  by the foot, or in the band `SortKey::UNITS` (engine 3289), is above the
  default key, so the units would be drawn over what is added after them
  at the default: the path's arrowhead (the kit's own), the HP bars and
  marks, the touches, the critters and the drifting effects. Every unit's
  snapshot line would gain ` sort=` too. If `pieces::paint` keys its
  pieces itself, check those same items before taking it. The kit's cursor
  and threat marks are keyed `SortKey::UI` and stay on top either way.
- 2026-12-17, 1535: `paint_pictures` became `paint_units`, which with a
  set of tiles and a mask (`paint_outlines`) draws only the outlines of
  the units there, over the steam drawn on them since: each unit's
  outline and picture mark the mask unseen, and its outline is drawn on
  the mask's edge alone (engine#4127's masks). engine#3250 doesn't
  cover this pass, and needn't: it stays the game's, built on the kit's
  `outline_dests` and placement when `pieces::paint` takes the rest.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the map zooms since 1522 (2026-12-16), after engine#3250 was written.
`units.rs` works out a unit's picture, its four outline copies, its HP bar
and its marks at the art's own size (`Grid::art_tile`) and places them with
`Grid::zoomed`. engine#3250's text never mentions zoom: built as written,
`pieces::paint` would draw unscaled units with a one-pixel outline on a
zoomed map.

## Nick input

None for the look: nothing the player sees changes, and the sprite look's
frames are the same. One engine step waits for Nick's OK (the
`engine-change` skill): engine#3250, still open, must place and outline
pieces at the grid's zoom, which any zoomed tile map needs:

- `foot_dest` and `outline_dests` work on the art tile; a picture's size,
  `foot_px` and the outline's one pixel are art pixels;
- `pieces::paint` and `pieces::place` scale them by the grid's zoom, and a
  piece's walking offset stays in console pixels;
- a unit test at zoom 2.

## Scope

**In:**
- Check that engine#3250, as built, scales by the grid's zoom (*Nick
  input*). If it doesn't, stop: the ticket stays blocked.
- Move the pin past engine 3250, if it isn't already (`engine-change`
  skill §7, with the `engine-pin` skill's review).
- `paint_pictures` (its loop is `paint_units`) builds one `PieceLook` per
  unit and calls `pieces::paint`. The kit's functions replace:
  - `unit_dest`, `outline_dests`, `offset_px` and `toward`;
  - `Place` and `place`;
  - the three opacities.
- `paint_marks` uses `pieces::place` for its tile, row and `under`.
- What stays the game's:
  - the picture lookup (`picture_ids`, the lead by gender);
  - `unit_frame` (facing × walking frame);
  - `outline_color`;
  - the HP bar, the effect marks with their bounce and the element marks,
    placed with `Grid::zoomed` as today;
  - `paint_outlines`, the pass over the steam.

**Out (do not do):**
- the glyph and Playdate skins' units (they draw letters, not tall
  pictures);
- any change to the look: the clip stays on, the outline stays four
  sprite items.

## Implementation steps

1. Measure `units.rs` again before coding (`cargo xtask code-lines`):
   1522, 1535, 1536 and 1537 changed it since the 292 and 162 lines above.
   Then write the estimate: on the old count, about 160 lines removed, 40
   added (building `PieceLook`s).
2. Move the pin, then swap the marked items for the kit's one at a time,
   keeping `map_view/sprite/units.rs`'s tests green.
3. Tests that call the deleted helpers directly (`place_*`,
   `offset_px_*`) move to reading the sprite items in the buffer, or
   are dropped where the engine's ported tests now cover them. Say which
   in the completion notes.

## Acceptance criteria

- [ ] `grep -n "engine#3250" crates/ui/src` finds nothing.
- [ ] The sprite skin's frame snapshots in `crates/ui/src/map_view/`
      don't change.
- [ ] The sprite frames at 2× and 4× are unchanged:
      `at_each_zoom_units_and_their_marks_are_that_many_times_the_size`
      passes unchanged, and so do the `it__map_zoom__` snapshots of
      `crates/ui/tests/it/snapshots/`.
- [ ] The engine-friction line is in the PR body.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing sprite skin tests and snapshots, unchanged in what they
  show.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
