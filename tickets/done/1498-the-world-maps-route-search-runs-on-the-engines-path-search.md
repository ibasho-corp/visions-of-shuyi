---
id: "1498"
title: "The world map's route search runs on the engine's path::search"
type: infra
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 1498 — The world map's route search runs on the engine's path::search

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #903 (engine ticket 2117).

The engine added eight-way moves, point-to-point A* (`find_path`) and,
under them, one generic A* in `shuyi_core::path::search` over any `Ord +
Copy` node and cost, breaking ties by the node's order and returning
`Found` with the path. Eight-way moves and `find_path` are not for the
game (four-way movement, `docs/design/controls.md`; a unit's path is
inside its reach, which the kit's `Reach::path_to` already answers).
But `crates/core/src/worldmap.rs`'s private `WorldMap::search` is a
hand-written fewest-roads breadth-first search (a `VecDeque`, a
`came_from` Vec searched linearly, its own path rebuild) that
`WorldMap::route` calls twice and the bots reach through `route`
(`crates/bots/src/arrival.rs`). `movement.rs` and `ai.rs` already use
`shuyi_core::path`.

## Nick input

None.

## Scope

**In:**
- Replace `WorldMap::search`'s body with `path::search` over place ids
  (`&str`), each open road costing 1, a zero heuristic, the neighbours
  closure applying `through` (a place other than `from` that may not be
  passed through has no neighbours); rebuild the `Vec<String>` from
  `Found`.

**Out (do not do):**
- The AI's and the delve's walks: they go to many goals at once, a
  flow field's job.

## Implementation steps

1. Read `cargo shuyi docs path::search`.
2. Replace the search; expected about 35 lines removed, 20 added.
3. Ties: among routes of equal length the engine breaks ties by node
   order (the place id), where the BFS took the roads' file order. Run
   `crates/core/src/worldmap/tests.rs`' route tests and the bots'
   records; if a route changes, keep the old order (number places in
   road order as the node) or take the new one and say so.
4. Delete the `VecDeque` import if nothing else uses it; add an
   engine-friction row for the removal.

## Acceptance criteria

- [x] `WorldMap::search` calls `path::search`; no hand-written BFS is left.
- [x] The route tests pass; a test pins the tie rule chosen.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing route tests and one tie test.

## Completion notes

`WorldMap::search` is now one call of `shuyi_core::path::search` over
place ids (`&str`): each open road costs 1, the heuristic is 0 (a
Dijkstra that stops at the goal), and the neighbours closure gives a
place other than `from` that may not be passed through no neighbours.
The route comes from `Found::path_to`. The `VecDeque` import is gone.
14 production lines added, 25 removed (the ticket guessed 20 and 35).

**Ties:** the new tie rule is accepted. Of two routes as short, the
army now takes the one through the places whose ids sort first. The
old search took the roads' order in the file. The new test
`of_two_routes_as_short_the_army_takes_the_one_whose_places_sort_first`
pins it (`west` is listed first, `north` wins). The world map tests,
the bots' records and the UI playthroughs all pass unchanged, so no
recorded route changed. `search`'s doc comment states the rule.

Engine friction row added (`docs/engine/friction.md`): net −11, a
refactor, accepted.

GDD: no system change.

### For the Act 1 playtest (1064)

Nothing for the playtest: the world map's routes are the same except
between two routes of equal length, where the one through
alphabetically first place ids now wins; no authored map's recorded
route changed.
