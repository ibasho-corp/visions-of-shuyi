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
  `units.sort_by_key(… place.row …)` is that order: if
  `pieces::paint` doesn't take it over, key each unit's sprites by
  their foot (`base` is already the tile) and drop the sort, with the
  snapshots unchanged.
- 2026-12-17, 1535: `paint_pictures` became `paint_units`, which with a
  set of tiles and a mask (`paint_outlines`) draws only the outlines of
  the units there, over the steam drawn on them since: each unit's
  outline and picture mark the mask unseen, and its outline is drawn on
  the mask's edge alone (engine#4127's masks). engine#3250 doesn't
  cover this pass, and needn't: it stays the game's, built on the kit's
  `outline_dests` and placement when `pieces::paint` takes the rest.

## Nick input

None. Nothing the player sees changes: the sprite look's frames are the
same.

## Scope

**In:**
- Move the pin past engine 3250, if it isn't already (`engine-change`
  skill §7, with the `engine-pin` skill's review).
- `paint_pictures` builds one `PieceLook` per unit and calls
  `pieces::paint`. The kit's functions replace:
  - `unit_dest`, `outline_dests`, `offset_px` and `toward`;
  - `Place` and `place`;
  - the three opacities.
- `paint_marks` uses `pieces::place` for its tile, row and `under`.
- What stays the game's:
  - the picture lookup (`picture_ids`, the lead by gender);
  - `unit_frame` (facing × walking frame);
  - `outline_color`;
  - the HP bar and the effect marks with their bounce.

**Out (do not do):**
- the glyph and Playdate skins' units (they draw letters, not tall
  pictures);
- any change to the look: the clip stays on, the outline stays four
  sprite items.

## Implementation steps

1. Write the estimate: about 160 lines removed, 40 added (building
   `PieceLook`s).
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
- [ ] The engine-friction line is in the PR body.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing sprite skin tests and snapshots, unchanged in what they
  show.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
