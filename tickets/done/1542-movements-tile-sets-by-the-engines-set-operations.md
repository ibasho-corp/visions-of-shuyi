---
id: "1542"
title: "Movement's tile sets by the engine's set operations (`difference_with`)"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-17
---

# 1542 — Movement's tile sets by the engine's set operations (`difference_with`)

## Context

Found by the pin move of 2026-12-17 (issue #1065), which passes engine
2197 (engine PR #1007). That ticket made the engine's
`shuyi_core::grid::TileSet` work word by word: `union_with` now ORs
whole words, `iter` steps by `trailing_zeros`, the strike area sets its
rows as bit spans, and two new operations came with it,
`intersect_with` and `difference_with`. The game's `movement::TileSet`
is a re-export of that type (`crates/core/src/movement.rs`), so the
danger zone's union and every `strike_area` call are already faster at
the new pin, with no edit.

Two functions of `crates/core/src/movement.rs` still copy one set into
another a tile at a time to take tiles out:

- `attack_tiles` builds `out` from the strike area minus
  `reach.stoppable()`, by a loop of `filter(|&to| !stoppable.contains(to))`
  and `insert`.
- `area_tiles` copies the strike area less `center`, with the comment
  "a TileSet has no remove", which is no longer true.

`difference_with` does both jobs in one call.

## Nick input

None.

## Scope

**In:**
- `attack_tiles`: `let mut area = threat::strike_area(stoppable,
  &[(min, max)]); area.difference_with(stoppable); area`.
- `area_tiles`: the strike area `difference_with` a one-tile set of
  `center`, or keep the loop if that reads worse (say which in the
  Completion notes); drop the "has no remove" comment either way.
- Search `crates/` for any other loop that unions, intersects or
  subtracts two `TileSet`s tile by tile, and switch it the same way.
  Places to look first: `crates/core/src/ai.rs`,
  `crates/core/src/battle/sight.rs`, `crates/core/src/battle/skills.rs`,
  `crates/ui/src/screens/battle/dark.rs`,
  `crates/ui/src/screens/battle/threat.rs`,
  `crates/bots/src/persona/memo.rs`.

**Out (do not do):**
- Which tiles any set holds, or the order `iter` gives them: recorded
  battles and bot runs must replay the same.
- `reachable` and `Reach` (ticket 1419).
- The threat planner (ticket 1420).

## Implementation steps

Expected size (ADR-0092): about 10 production lines removed (two copy
loops and their comment) and about 4 added, plus whatever the search
finds.

1. Switch `attack_tiles` and `area_tiles` as above.
2. Search the crates listed under **In** (and the rest of `crates/`)
   for loops of `contains` + `insert` over two sets; switch each.
3. Run the gates.

## Acceptance criteria

- [x] `attack_tiles` takes `difference_with`, with no copy loop.
- [x] `area_tiles` takes `difference_with`, or the notes say why the
      loop stayed; the "has no remove" comment is gone.
- [x] `crates/core`'s movement and threat tests pass unchanged.
- [x] The replay and bots' recorded-run tests pass unchanged.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing movement and threat tests, unchanged.
- Property: none new.
- Snapshot / integration: the replay and recorded-run tests, unchanged.

## Completion notes

- `attack_tiles` is the strike area `difference_with` the stoppable
  tiles; no copy loop.
- `area_tiles` is the strike area `difference_with` a one-tile set of
  `center`. The engine's `TileSet` still has no public `remove` (its
  `clear` is private), so the one-tile set is the way; it reads as
  plainly as the loop did. The "has no remove" comment is gone.
- The search over `crates/` found one more copy loop:
  `crates/ui/src/screens/battle/mode.rs`'s move mode built its red attack
  tiles as each range's `attack_tiles` minus the blue ones, a tile at a
  time; now it unions the ranges' sets and takes `difference_with` the
  moves once. Same tiles.
- Left alone: `reachable`'s `stoppable` and `Reach::passable` (ticket
  1419, Out); `stopping_tiles`, `visible_to_with`, the AI's target sets
  and the skills' search insert tiles from units or positions, not from
  another set.
- No set's tiles or `iter` order changed: `iter` goes by position, so
  the recorded runs replay the same.

GDD: no system change.

Nothing for the playtest: a refactor with the same tiles.
