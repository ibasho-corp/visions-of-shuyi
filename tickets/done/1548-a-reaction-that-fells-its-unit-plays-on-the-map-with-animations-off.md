---
id: "1548"
title: "A reaction that fells its unit plays on the map with animations off"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
blocks: ["1064"]
nick_input: none
completed: 2026-12-19
---

# 1548 — A reaction that fells its unit plays on the map with animations off

## Context

Found by 1546 (2026-12-19). With combat animations off, 1546 keeps each
pair reaction a command sets off in `Effects::reactions`
(`screens/battle/effects.rs`) and plays it at its blow's turn among the
map's hit stars (1334's `BLOW_STEP_S`). The burst and the rising name
ride on the struck unit's `UnitView::reaction` (`add_all_units`,
`react_on_map` in `screens/battle/mod.rs`).

But when the fight fells that unit, it leaves the map at once (the fight
isn't played, so it doesn't fade), and there is no unit view to carry the
reaction: **the reaction doesn't show at all**. 1546's tests keep the
Quick Battle's brigand alive for this reason (`reaction_tests.rs`,
`field`: 20 more HP); without them the mage's Fire on the brigand
marked with Ice (melt, then a follow-up) kills it and nothing plays.

`look-and-feel.md`, *When a reaction fires*, puts the burst "on the
struck unit" and the name rising over it. *The agent's starting rule:*
when the unit fell, they play on the tile it stood on, the same way, with
no unit drawn there (it has gone, as every fall does with animations
off).

## Nick input

None. Verified by tests on the real path (animations off before the
command); the starting rule goes on 1064's checklist.

## Scope

**In:**
- With combat animations off, a kept reaction whose unit is no longer on
  the map still plays its burst and rising name for `REACTION_MS` on the
  tile where the unit was struck, at its blow's turn.
- Through the map scene and every map skin (ADR-0038): the picture skin's
  burst (`map_view/sprite/reactions.rs`) and the glyph skin's name
  (`screens/battle/glyph.rs`, `paint_reaction_names`), both reading the
  scene.
- `reaction_tests.rs`: a test with the brigand felled (the field without
  the extra HP), reading the scene.

**Out (do not do):** the stage's reactions (animations on); a felled
unit's fade or fall with animations off; new art.

## Implementation steps

1. Failing test first: the melt with the brigand at its own HP, animations
   off before the cast: the scene carries the melt on the brigand's tile
   for `REACTION_MS`.
2. Keep the struck tile with the kept reaction (`MapReaction`; the
   blow's `pos` from `Playback::landed`).
3. Give the scene a place for a reaction on a tile with no unit (e.g. a
   list of `(Pos, ReactionView)` beside the units) and have both skins
   paint from it as they paint a unit's; a reaction whose unit is on the
   map stays on the unit.
4. Expected size: about 40 production lines (1546's map reaction and
   1334's touches are the comparable code).

## Acceptance criteria

- [x] A test: with combat animations off before the command, a melt that
      fells the brigand shows its burst and name on its tile for
      `REACTION_MS`, then stops.
- [x] 1546's tests still pass.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Scripted: the battle screen with animations off from the start
  (ADR-0007), reading the scene, never cells; a skin's test of the look
  beside the skin.

## Completion notes

- `MapReaction` keeps the tile its blow struck (`Playback::reactions_landed`
  now gives each reaction its blow's `pos`). While a kept reaction plays
  and its unit is neither standing nor down on the map, the battle's view
  lists it in `BattleView::reactions` as `(Pos, ReactionView)`; a reaction
  whose unit is on the map stays on the unit (1546).
- Both skins paint from that list as from a unit's: the picture skin's
  bursts (`map_view/sprite/reactions.rs`, through `MapOver::reactions` and
  `SpriteUnits`) and the glyph name (`paint_reaction_names`).
- Deviation from step 3: the list sits on the battle's view beside its
  scene, through `MapOver`, as 1334's touches do, not on the scene itself:
  the scene is the kit's `MapScene`, which has no slot for it (1316's
  engine-friction note on `TouchView`; the same shape, no new marker).
- Tests: `with_combat_animations_off_a_melt_that_fells_its_unit_plays_on_its_tile`
  and `a_fallen_units_reaction_names_itself_over_its_tile` (`reaction_tests.rs`,
  the brigand at its own HP, animations off before the cast),
  `a_melt_that_puts_its_unit_down_plays_on_the_unit_not_its_tile` (a unit
  that goes down stays on the map, so its reaction stays on it), and
  `a_reaction_on_a_fallen_units_tile_plays_there` beside the sprite skin.
- GDD: no system change.

### For the Act 1 playtest (1064)

- *The agent's starting rule:* with combat animations off, a reaction
  that fells its unit plays its burst and rising name on the tile the
  unit stood on, the same way as on a unit, with no unit drawn there.
