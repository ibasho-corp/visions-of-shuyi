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

## Nick input

None.

## Scope

**In:**
- A small `TurnRules` (and `SearchKey`, leaving out what doesn't change
  the answer) over a `WorldMap` and the parts of a `Campaign` its
  conditions read. Commands: travel, enter, win the battle here, set a
  flag either way, lose a side quest's character. Every battle is
  assumed won when entered; a flag or a character's survival is a choice
  explored both ways; the goal is the map's final story battle won.
- A content test running `check_no_dead_ends_keyed` on every world map
  file (public and, when checked out, `assets-private/content/`),
  failing on `DeadEnd` with its line of places and on `LimitReached`.
- 0512's *Softlocks* bullet names this test as the world map's proof of
  "a node that can't be entered".

**Out (do not do):**
- Battles: their state space (rolls, many units) is too big for the
  check.

## Implementation steps

1. Read `cargo shuyi docs check_no_dead_ends` and the book's page on
   search.
2. Write the wrapper in a test module of `trpg-content` (or `trpg-core`
   if the rules crate is the better home; no I/O either way); expected
   about 120 lines of code, 100 of tests, 30 of docs.
3. Run it on every map; a real dead end found is a content bug: file it
   (`write-ticket`), don't change the map here.

## Acceptance criteria

- [ ] The test passes on every world map, or each failure has a filed
  ticket and an allow entry naming it.
- [ ] A test map built to close its only road (a side quest's character
  lost) fails with the line of places.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the wrapper on a hand-built dead-end map and a good one.
- Integration: every world map file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
