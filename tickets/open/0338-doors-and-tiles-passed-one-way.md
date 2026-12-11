---
id: "0338"
title: "Doors and tiles that are passed only one way"
type: feature
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["0097"]
nick_input: none
completed:
---

# 0338 — Doors and tiles that are passed only one way

## Context

Nick (2026-11-22): "doors (one way, not from side only front)". 0097
decided (2026-12-05, `docs/design/terrain.md`, *Barricades, doors and
ledges*) three kinds of door, each map picking per door: a **through
door** (only straight through, both ways, never from its sides), a
**one-way door** (only from its front, never back in) and a **locked
door** (nobody passes until a unit next to it opens it as its action;
then it stays open for good as a through door). Everyone obeys them,
enemies too, and **fliers pass a door exactly as units on foot do**
(they can't fly over one). Plus **ledges**: hop down, never climb, for
all but fliers, who cross both ways. Who may open a locked door is open
(1474 asks Nick before Act 1 uses one): build the open action for a
unit the data marks, with no unit marked yet. Today's impassable `door`
stays for scenery. Act 1 uses doors and ledges (Chapters 3–5, placed by
1474), so this is on the Act 1 critical path. Today `door` is impassable to
everyone (`assets/data/terrain.ron`); move costs are per tile and
movement type (`crates/core/src/terrain.rs`, `move_cost`), with no
direction. 0491 makes Chapter 4's doorways look like doors (either
order: if 0491 is done first, its door tiles get the new rule here).

## Nick input

None: 0097 answered. Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- Core: an edge rule — entering or leaving a tile allowed only in the
  directions its data names (per tile kind, and per placement on the map
  for facing). Pathfinding (`crates/core`), ranges, the AI and the bots
  all use it.
- Data: the door's directions in `terrain.ron`; the facing in the map
  format (a door in a north–south wall faces east–west).
- UI: the move range shows it; the terrain window says how it's passed;
  every map skin draws the door facing its way.
- Ledges, with the one-way rule (fliers exempt).
- The locked door: an open command and a `DoorOpened` event that swaps
  it to a through door; who may open it is a data flag (no unit has it
  until 1474's answer).

**Out (do not do):** barricades (0337); door keys as items and which
units open locked doors (1474 asks Nick); currents (0099); placing doors
and ledges in Act 1's battles (1474).

## Implementation steps

1. Core: directional entry in `move_cost`'s caller (the pathfinder), with
   unit and property tests.
2. Content: data and map format, validation (a door's facing must sit in
   a wall line).
3. UI: info text, skins.
4. AI and bots: tests on a staged map in `assets-test/`.

## Acceptance criteria

- [ ] Core tests: a through door is crossed only straight through; a
      one-way door only from its front; a locked door by nobody until
      opened, then as a through door; a ledge only downward (fliers
      both ways); fliers obey doors like units on foot.
- [ ] Property: every path the pathfinder returns respects every tile's
      directions.
- [ ] `frame-png` pictures of doors facing both ways in all skins.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, property (core); bot test on the staged map; view tests.

## Lesser targets

Playdate: one-bit door tiles in two facings. GBA: no target.

## Completion notes

