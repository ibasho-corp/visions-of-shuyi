---
id: "1357"
title: "Moving tiles through the engine's tile motion"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 1357 — Moving tiles through the engine's tile motion

## Context

1315 (2026-11-24) gave the battle map's tiles frames. The kit's sprite
skin (`shuyi_ui::grid::sprite`) paints one picture per cell and knows no
frames, so the game works round it:
`crates/ui/src/map_view/sprite/moving.rs` builds, for each frame in
which a cell moves, a copy of the kit's skin whose look has each moving
cell's picture swapped for its frame then (`frame_skin`), and
`MapSkin::paint` paints with it. It is marked
`// engine-friction: engine#2359, moves (game 1357 deletes it)`.

Engine ticket 2359 gives the grid kit exactly this: `TileMotion` (a
still picture's rectangle to a clip and a phase), `SpriteSkin::
with_motion`, and the ground painting each rectangle through it at
`MapScene::clock_ms`, with per-tile phases. It shipped in engine PR
#1029, which the pin move of 2026-12-17 passes:
`shuyi_ui::grid::motion::{TileMotion, TilePhase}` (`TileMotion::new`,
`insert(still, clip, phase)`, `from_set`, `picture`), and
`SpriteSkin::with_motion`, which sends every ground rectangle (terrain
pictures and their tint wash, corner layers, tile layers, placed
pictures such as the lamps) through the motion at its tile and
`MapScene::clock_ms`. `SpriteSkin::new` is unchanged. The engine knows
no graphics tier and leaves the clock to the screen (its `clock_ms`
doc: a screen holds it while idle motion is off).

**2026-11-27, from 1378:** a look's props (Chapter 1's lamps) move too:
`TileFrames::look_at` (`trpg_content::tileset::frames`) swaps
`Look::props` with the rest, so `frame_skin` paints a lamp's frame, and
a moving cell drawn only as a prop moves at the prop's size (16 × 32).
`moving.rs` itself only gained tests. engine#2359 covers it: its
Context says its frames apply to `Look::props` as to the other
rectangles; its `TileMotion` keys clips by still rectangle, which a
prop's 16 × 32 rectangle is.

## Nick input

None.

## Scope

**In:**
- ~~Move the pin past engine#2359 (`engine-pin` skill).~~ (done by the
  pin move of 2026-12-17)
- Build the kit's `TileMotion` from the tileset's `frames`
  (`trpg_content::tileset::TileFrames`) and give it to the sprite skin
  with `with_motion`: for each `MovingTile` of `tileset.frames` that
  moves on `ctx.platform.graphics`, `TileMotion::insert(tile.still, <an
  AnimationClip of its frames and ms>, TilePhase::Together)` (`Together`
  keeps 1315's rule: every water tile shows one frame at a time). Delete
  `moving.rs`'s `frame_skin`, `MapSkin::sprite_glyph` and
  `with_sprite_glyph`, and the swap in `MapSkin::paint_drifting` (not
  `paint`, which only calls it).
- Keep the game's rules: a cell's first frame on a tier below its
  `motion.lowest` (`ctx.platform.graphics`) and while idle motion is off.
  2359's skin doesn't see the tier or idle motion: the game hands it a
  motion with only the cells that move on this tier, and paints at
  clock 0 (or with an empty motion) while idle motion is off.

**Out (do not do):**
- New moving tiles; trees (1356).
- Units' idle and walk clips as data (`UnitClips`, also in engine PR
  #1029): the game's units use `walk::idle_frame` and `gait`, which
  `UnitClips::default()` equals; a unit sheet with its own timing gets
  its own ticket.
- `TilePhase::ByTile` (tiles out of step): a look change, Nick's call.

## Implementation steps

1. ~~Check engine#2359 is done and the pin passes it.~~ (done by the
   pin move of 2026-12-17, engine PR #1029)
2. Replace the workaround; keep `moving.rs`'s tests (moved where the new
   code is) passing unchanged.
3. Run the gates and `cargo shuyi bench`.

## Acceptance criteria

- [x] No `engine#2359` marker is left in the game.
- [x] 1315's skin tests pass unchanged (water frames at fixed times,
      idle motion off, the lesser tiers, every zoom).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Look: 1315's, unchanged.

## Completion notes

The battle map's moving tiles (the water, the lamps) now play through the
engine's `TileMotion` (engine#2359, PR #1029). `moving.rs` builds, from
the tileset's `frames`, one motion per graphics tier
(`tile_motion`: each cell whose `motion.lowest` the tier plays, its frames
as an `AnimationClip`, `TilePhase::Together`), and `MapSkin::sprite_on`
keeps one kit skin per tier at which anything moves (`moving_skins`).
`MapSkin::paint_drifting` paints with the skin of `ctx.platform.graphics`
while idle motion is on, and with the still skin otherwise
(`MapSkin::grid_in`). `frame_skin`, `with_sprite_glyph` and the swap in
`paint_drifting` are gone, with all three `engine#2359` markers.

Deviations:
- `MapSkin::sprite_glyph` stays: since 1522 `at_art_size` builds the
  picture skin again from it (the cinematic's shots), which 1357's text
  predates. Its doc now says so; it no longer has anything to do with
  moving tiles. `with_sprite_glyph` became `with_sprite(glyph, moving)`.
- The skins are built once with the map skin, not each frame: the old
  copy built a whole `SpriteSkin` (its look cloned) every frame in which
  a cell moved.
- `TileFrames::look_at` and `moves_at` (`trpg_content`) are no longer
  called by the game, but stay: the content tests of 1315 and 1378 test
  the frames' rule through them.
- 1315's six skin tests in `moving.rs` are unchanged, bodies and names.
- Ticket 1407's Out line and the two `docs/engine/friction.md` rows now
  say 1357 adopted the engine's motion.

GDD: no system change.

Nothing for the playtest: the moving tiles look and time exactly as
before (the same tests pin each frame at each time, tier and zoom).
