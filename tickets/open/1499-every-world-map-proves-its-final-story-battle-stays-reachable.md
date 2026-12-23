---
id: "1499"
title: "Every world map proves its final story battle stays reachable: the engine's no-dead-ends check in the content tests"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1499 — Every world map proves its final story battle stays reachable: the engine's no-dead-ends check in the content tests

## Context

Found by the engine pin move of 2026-12-13 (`670e4f93` → `c9b95f1a`, issue #1012), reading engine PR #901 (engine ticket 2171).

The engine added `shuyi_core::search::check_no_dead_ends` and
`check_no_dead_ends_keyed`: from every state reachable from the start,
the goal can still be reached, or the answer is a shortest line into a
proven dead end. The game's only reachability check of a world map,
`crates/content/src/worldmap.rs`'s `unreachable`, asks whether a road
leads to each place once every condition holds. The rules
(`crates/core/src/worldmap.rs`) let a place close for good (a side
quest whose character died, `NodeCondition::Alive`), open only in some
chapters (`Chapter`), wait on story flags (`Flag`), and never let the
army pass an unwon guarding battle. A map whose road to the final story
battle runs through such a place is a softlock the static check misses:
0512's "a node that can't be entered", found today only by bots playing
Act 1.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the check must allow for places that aren't built yet. On Act 1's map the
`final_node` and the chain of places before it are `kind: Empty` with
`NotBuilt` in `opens_when`. `WorldMap::holds` makes `NotBuilt` always false,
and `Campaign::clear_node` ignores a place that isn't a battle, so a plain
check would answer `DeadEnd` at the start. That is content still to come,
not a bug.

## Nick input

None.

## Scope

**In:**
- A small `TurnRules` (and `SearchKey`, leaving out what doesn't change
  the answer) over a `WorldMap` and the parts of a `Campaign` its
  conditions read. Commands: travel, enter, win the battle here, set a
  flag either way, lose a side quest's character. Every battle is
  assumed won when entered; a flag or a character's survival is a choice
  explored both ways; the goal is the map's `final_node` cleared.
- **A place that isn't built counts as a battle still to come.** When a
  place's `opens_when` holds `NotBuilt`, the wrapper drops that one
  condition, keeps the others, and lets entering the place clear it,
  whatever its kind. Once the place's own ticket removes `NotBuilt`, its
  real kind is used, so the test gets stricter by itself.
- **Chapters move as in the game.** A `StoryBattle` opens only while
  `campaign.chapter` is its own chapter (`WorldMap::is_open`). Winning one
  sets the campaign's chapter to that chapter's `next`, as the flow does
  through `clear_node`'s `chapter` argument; a chapter with no `next` leaves
  it as it is.
- **The key leaves out what nothing reads**: a cleared place that no
  condition and no guarding battle depends on, so that optional places don't
  multiply the states.
- A content test running `check_no_dead_ends_keyed` on every world map
  file (public and, when checked out, `assets-private/content/`),
  failing on `DeadEnd` with its line of places and on `LimitReached`.
- 0512's *Softlocks* bullet names this test as the world map's proof of
  "a node that can't be entered".

**Out (do not do):**
- Battles: their state space (rolls, many units) is too big for the
  check.
- Checking single conditions when a map loads (a place that can never
  open): 1641. This ticket checks the whole route; either order works.

## Implementation steps

1. Read `cargo shuyi docs check_no_dead_ends` and the book's page on
   search.
2. Write the wrapper in a test module of `trpg-content` (or `trpg-core`
   if the rules crate is the better home; no I/O either way); expected
   about 150 lines of code, 140 of tests, 30 of docs.
3. Run it on every map; a real dead end found is a content bug: file it
   (`write-ticket`), don't change the map here. An empty line in `DeadEnd`
   means that the start itself can't reach the goal: check the wrapper
   before you file a content bug.

## Acceptance criteria

- [ ] The test passes on every world map, or each failure has a filed
  ticket and an allow entry naming it.
- [ ] A test map built to close its only road (a side quest's character
  lost) fails with the line of places.
- [ ] Act 1's map passes with its unbuilt places as they are, with no allow
  entry for `NotBuilt`.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the wrapper on a hand-built dead-end map and a good one.
- Unit: a map whose final place is `NotBuilt` passes when its other
  conditions can hold, and fails when they can't.
- Unit: a second chapter's story battle opens only after the first is won.
- Integration: every world map file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
