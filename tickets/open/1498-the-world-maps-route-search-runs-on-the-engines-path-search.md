---
id: "1498"
title: "The world map's route search runs on the engine's path::search"
type: infra
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `WorldMap::search` calls `path::search`; no hand-written BFS is left.
- [ ] The route tests pass; a test pins the tie rule chosen.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing route tests and one tie test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
