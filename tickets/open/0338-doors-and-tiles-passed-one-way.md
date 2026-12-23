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
direction. Chapter 4's tiles are 0491's (their look) and
1474's (their rule); this ticket changes no Act 1 map. If 0491's door
pictures are in, reuse them here.

**The pathfinder knows no direction, and neither does the engine's.** The
rule depends on the step from tile A to tile B, but the engine's
`path::reachable`, `path::flow_field` and `GoalDistance::distance` take only
the cost of entering a tile. The game builds that cost in five places:
`search` in `crates/core/src/movement.rs` (with `path_cost` beside it, which
checks a drawn path), `raid_flow` and `walk` in `crates/core/src/ai.rs`,
`Goals::distance` in `crates/bots/src/persona.rs` and `seize_walk` in
`crates/bots/src/record.rs`. If only the first learns directions, enemies and
bots measure the way through the closed side of a door, or up a ledge, and
walk to a dead end.

- **1630** gives the AI and the bots one cost function for a step onto a tile
  (beside `BattleMap::move_cost`). Either order: if it is done, build on that
  function; if not, make the shared one here and add a line to 1630.
- **1419** moves `movement::search` onto the engine's reach with stopping
  tiles. Either order: the one done second keeps both the stops and the
  directions.

**Forced and extra steps know no direction either.** They don't use the
pathfinder: `push_step` and `move_after_paths`
(`crates/core/src/battle/skills.rs`) and the landing search of a unit bumped
off a melted tile (`crates/core/src/battle/elements.rs`) ask
`enterable(pos, movement type)`, and a kicked keg asks `keg_ground`
(`kick_end`, `kegs.rs`). None of them knows a direction, so a push could
send a unit the wrong way through a one-way door, and Vault could climb a
ledge.

**The action menu needs a small change first.** `MenuEntry`
(`crates/ui/src/screens/battle/mode.rs`) repeats core's ten `ActionKind`s,
paired by hand in `TILE_ENTRIES`. `MenuEntry::of` turns a kind missing
from that table into `Wait`: a new kind for opening a door would compile
and show as a second Wait that ends the unit's turn.

Amended 2026-12-22 (full audit): the menu step, the forced steps, the
engine step, who owns Chapter 4's tiles, and the size
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

No design question: 0097 answered. His OK is asked first for the engine
change (step 0). Nothing to check after merge: verified by tests,
`frame-png` pictures and the bots; what's left to judge in play goes on
1064's checklist.

## Scope

**In:**
- The action menu holds core's `ActionKind` itself (step 1), before the
  open action is added.
- Core: an edge rule — entering or leaving a tile allowed only in the
  directions its data names (per tile kind, and per placement on the map
  for facing). It is **one shared core function** of (from, to, movement
  type) that gives the step's cost, or none. Every path search of the
  Context's list reads it.
- **Every forced or extra step asks the same edge rule as walking:** a
  push (Shove and the push spells, `push_step`) and its landing beside a
  fire, the landing search after a bump, the move after an attack (Vault,
  Swoop: `move_after_paths`) and a kicked keg's slide (`kick_end`, as a
  unit on foot). A refused step counts as **blocked**: a pushed unit stays
  and takes the collision damage, a keg stops. A unit on the far side of the
  refused step is not struck (*the agent's starting rule*). The bump's search keeps
  today's nearest free tile when no tile is reached without a refused step.
  - Fliers cross ledges both ways but obey doors, pushed or not.
  - Pushed **down** a ledge, a unit lands below with no extra damage;
    pushed **up** one, it is blocked (*the agent's starting rule*; put it
    on 1064's checklist). Record it in `terrain.md`, *Barricades, doors and
    ledges*. A push that does more is 1699's question.
- Data: the door's directions in `terrain.ron`; the facing in the map
  format (a door in a north–south wall faces east–west).
- UI: the move range shows it; the terrain window says how it's passed;
  every map skin draws the door facing its way.
- Ledges, with the one-way rule (fliers exempt).
- The locked door: an open command and a `DoorOpened` event that swaps
  it to a through door; who may open it is a data flag (no unit has it
  until 1474's answer).

**Out (do not do):** barricades (0337); door keys as items and which
units open locked doors (1474 asks Nick); currents (0339); any Act 1 map:
placing doors and ledges (1474) and the look of Chapter 4's doorways (0491).

## Implementation steps

**Expected size** (ADR-0101): about 700 production lines and 900 of tests,
plus docs and the staged map: close to the plan of 2,000. Estimate again
before coding. If it passes about 2,000, first split off the **locked door**
(the open command, `DoorOpened`, the who-may-open flag, and step 1's menu
change with its two criteria) into its own ticket with `write-ticket`,
blocked by this one. This ticket then keeps the direction rule, through
doors, one-way doors and ledges. 1474 waits for the new ticket only if Nick
places a locked door.

0. The engine. This needs an engine change (Nick's OK first, the
   `engine-change` skill): grid path searches and the goal-distance cache
   accept a rule for the step from one tile to the next, not only a cost for
   each tile. If he says yes, add the engine ticket to `blocked_by`. If he
   says no, write a game-side search in `crates/core`, marked
   `// engine-friction:` as `search` in `movement.rs` is today.
1. The menu, with no change on screen (about 40 production lines fewer):
   - `MenuEntry` becomes `Attack`, `Arts`, `Magic`, `Skill`, `Item`,
     `Equip` and `Tile(ActionKind)`; `TILE_ENTRIES`, `of()` and `kind()`
     go. `item()` matches every `ActionKind` for its text key, and
     `enabled()` answers true for `Tile(_)`.
   - `step_action_menu` matches every entry and every kind by name, with
     no wildcard: its last arm (`list => open_list(…)`) names `Arts`,
     `Magic`, `Skill`, `Item` and `Equip`. The compiler then points here
     when core gains a kind.
   - Tests that name `MenuEntry::Wait` and the like name
     `MenuEntry::Tile(ActionKind::Wait)`. No snapshot moves.
2. Core: the edge rule in the one shared function of (from, to, movement
   type), with unit and property tests. Read it in all five places of the
   Context and in `path_cost`. In `search`, the step onto a stopping tile is
   worked out apart from the walk: it asks the rule too. Then call it beside
   every use of `enterable` that is a step from one tile to the next (search
   for `enterable` and `keg_ground`; the one in `mount.rs` isn't a step).
   In `push_step`, a unit pushed at a fire may now have no tile to land on:
   it stays on `from` and takes the damage. Today's code relies on there
   always being one, and would report no landing as a clean push onto the
   fire.
3. Content: data and map format, validation (a door's facing must sit in
   a wall line).
4. UI: info text, skins.
5. AI and bots: tests on a staged map in `assets-test/`, where the shortest
   way by tile distance runs through a one-way door's wrong side and a longer
   way is open.
6. `docs/design/terrain.md`, and *Barricades, doors and ledges* in GDD part 3
   (`assets-private/gdd/`) where its text would now be wrong.

## Acceptance criteria

- [ ] `TILE_ENTRIES` is gone, and `step_action_menu` has no wildcard arm
      over entries or kinds.
- [ ] A unit marked in test data that stands next to a locked door has one
      entry to open it in the action menu, and one Wait.
- [ ] Core tests: a through door is crossed only straight through; a
      one-way door only from its front; a locked door by nobody until
      opened, then as a through door; a ledge only downward (fliers
      both ways); fliers obey doors like units on foot.
- [ ] Core tests: `a_push_against_a_one_way_door_is_blocked` (and a kicked
      keg stops there too), `a_push_down_a_ledge_lands_below_and_up_is_blocked`,
      `vault_does_not_climb_a_ledge`.
- [ ] Property: every path the pathfinder returns respects every tile's
      directions.
- [ ] On the staged map, an enemy and a bot whose shortest tile distance runs
      through a one-way door's wrong side take the real way round (one test
      each).
- [ ] No path search in `crates/core/src/ai.rs`, `crates/bots/src/persona.rs`
      or `crates/bots/src/record.rs` builds its own cost from
      `TerrainTable::move_cost`.
- [ ] `frame-png` pictures of doors facing both ways, in the picture look and
      the Playdate skin, are in the private repository's `pictures/`, linked
      from the PR.
- [ ] GDD part 3 says how doors and ledges are passed, walking and pushed
      (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, property (core); bot test on the staged map; view tests;
  the action menu beside a locked door.

## Lesser targets

Playdate: one-bit door tiles in two facings. GBA: no target.

## Completion notes

