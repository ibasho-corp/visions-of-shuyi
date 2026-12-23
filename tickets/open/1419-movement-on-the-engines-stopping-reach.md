---
id: "1419"
title: "Movement's reach and drawn-path check on the engine's reach with stopping tiles and walk cost"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#2151"]
nick_input: none
completed:
---

# 1419 — Movement on the engine's stopping reach

## Context

The third engine-friction sweep (1397) found that
`crates/core/src/movement.rs` builds its own `Reach` around the
engine's `path::Reach`, to add the tiles a move may enter but not leave
(next to an enemy holding the Hold the Ford stance). It also checks a
drawn path with its own `path_cost` and `PathError`. That is about 130
code lines against about 40.

Engine ticket 2151 adds `path::reachable_with_stops`,
`Reach::is_stop`, `path::walk_cost` and `StepError` to the tactics kit.
The game keeps:
- which tiles stop;
- its closed tiles (hostile units, blocked tiles);
- its step costs by movement type;
- the budget check with its own `PathError::OverBudget`;
- which tiles a move may end on (`Reach::stoppable`): the passable and
  empty ones, plus the start.

**Who reads `PathError`.** The UI matches no variant: its one call
(`Selection::steer`, `crates/ui/src/screens/battle/mode.rs`) only asks
`.is_ok()`. The variants are read by core's tests (`movement/tests.rs`,
`battle/tests/act1_rules.rs`). So the type can take the engine's shape. The
engine's `StepError` holds an index and a kind (`Empty`, `NotAdjacent`,
`Closed`, `Stopped`); it doesn't tell a hostile unit's tile from an
impassable one.

2026-12-01 (1091): `search`'s and `path_cost`'s step cost now read
`BattleMap::move_cost` (the terrain's cost plus what a tile's element
state adds: oily ground costs 1 more). It is still the game's step-cost
closure, which engine#2151 leaves to the game: covered, nothing to add
to the engine ticket.

2026-12-05 (1443): the closed tiles now include a powder keg's
(`search` closes `map.blocked` and the kegs' tiles; `path_cost` checks
`BattleMap::blocks`). Which tiles are closed is the game's, as engine#2151
leaves it: covered, nothing to add to the engine ticket.

Amended 2026-12-22 (full audit): the readers of `PathError` and the rule of
the occupied stopping tile were corrected ([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

None.

## Scope

**In:**
- Move the pin past engine 2151 (`engine-change` skill, §7) if it isn't
  there yet.
- `movement::search` calls `reachable_with_stops` with the game's
  closures. The game's `Reach` becomes a thin newtype: the engine's reach
  and the `stoppable` set.
- **An occupied stopping tile isn't passable.** The cost closure given to
  `reachable_with_stops` returns `None` for a stopping tile that holds
  another unit, friend or foe (never for the mover's own tile). Today
  `search` skips those tiles by hand; the engine knows nothing of units, so
  without this the tile becomes passable.
- `path_cost` checks the start, calls `walk_cost`, and adds the budget
  check. Its cost closure closes the hostile units' and blocked tiles only,
  as today: it has no rule for an occupied stopping tile, so don't share
  the reach's closure.
- `PathError` becomes `Mover(MoveError)`, `WrongStart`, `Step(StepError)`
  and `OverBudget { cost, budget }` (suggested; keep a `Display` text for
  each). `Hostile` and `Impassable` both become the kind `Closed`, at the
  same index.

**Either order with 1180:** if 1180 is done, rebase on its threat
calls, which take the engine's `Reach` and fit this change. If not,
make this change alone. 1180's `attack_tiles` and `threat_*` items
take a `&Reach` either way.

**Out (do not do):**
- The threat planner (1420).
- Any change to which tiles a unit can reach or to the order of the
  paths: recorded battles must replay the same.

## Implementation steps

1. Write the engine-friction estimate first: about 100 lines removed and
   30 added.
2. Move the pin and rewrite `search` and `path_cost` on the engine's
   functions.
3. Delete the marked code (`// engine-friction: engine#2151`).
4. Run the movement tests, the Hold the Ford tests (above all
   `an_occupied_stopping_tile_cant_be_passed` in `movement/tests.rs`), and the replay tests
   of recorded battles (`trpg-bots` records, `crates/ui` act tests).

## Acceptance criteria

- [ ] `grep -rn "engine#2151" crates` finds nothing.
- [ ] Every movement test passes unchanged,
      `an_occupied_stopping_tile_cant_be_passed` included.
- [ ] The `PathError` tests change only in the variant's name (and its
      message): the same paths fail, at the same index.
- [ ] Every recorded battle replays to the same state hashes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit/replay: the existing ones.

## Completion notes

*(Filled in by the session that completes the ticket.)*
