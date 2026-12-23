---
id: "1641"
title: "The loader refuses battles won at once, delve floors that can't be built and map places that never open"
type: bug
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1641 — The loader refuses battles won at once, delve floors that can't be built and map places that never open

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). `crates/content`
refuses a content file with a clear mistake and names the entry
(ADR-0005). These mistakes still load clean, and show only in play:

- **Battles** (`Checker::objective`, `battle.rs`; `check_triggers`,
  `trigger.rs`). `Rout` and `WayDown` are won as soon as no
  `Faction::Enemy` unit is on the map (`BattleState::judge`), and
  `BattleState::new` asks that before the first phase: with no enemy
  placed, only beasts or green units, or only reinforcements still to
  come, the battle is won before turn 1. A seize tile, exit or hole may lie
  on tiles nobody can enter. `Seize(by_lord: true)` loads with no lord
  among the slots. A `TurnStart` trigger on turn 0, or after the
  battle's last turn, never fires; a *reinforcement* on turn 0 is already
  refused.
- **Delves** (`build`, `delve.rs`). `level` isn't checked against the
  level cap, so a level of 120 loads and then every floor fails to build
  while the game runs. Sizes from 8×8 are accepted, but the floor maker
  can't fill the smallest: in a Python copy of `plan_floor` (thousands of
  floors, a party of 6, 5 enemies), 8×8 had no hole on 19 % of floors, no
  enemy on 76 % and too few party tiles on 6 %, and 8×10 was short of
  enemies on about 19 %. 10×8, 10×10 and 14×10 were clean. Units without a
  tile are dropped without a word, and a missing hole turns the floor into
  a `Rout`.
- **World maps** (`check_condition`, `check_look`, `worldmap.rs`).
  `Cleared("x")` is accepted for any place, but only a battle place is ever
  cleared (`Campaign::clear_node`), so a place or shop stock waiting on a
  town, a delve or itself never opens. Two places on one cell and a road
  turning off the map load too.

**Nothing in today's content fails**, public or private: these are guards
for the people writing the next files. They are most useful before the
hunts and lairs (1279, 1280), but nothing waits on them and either order
works.

## Nick input

None.

## Scope

**In:** the checks below, a test for each, and the `README.md` lists of what
is checked.

**Out (do not do):**
- `BattleState::judge`'s rules: what a `Rout` means with a beast on the map
  is a design question for 1280, if it comes up.
- A condition for "this delve was beaten" (1279 or 1280, if their design
  wants it).
- Two party members with the same map label on a delve floor: it can't
  happen with today's army.
- Longer circles of places waiting on each other.
- The floor maker itself (`crates/core/src/delve/floor.rs`).

## Implementation steps

Write each case as a failing test first.

1. **`Checker::objective`**, which also needs the placed players and the raw
   enemies:
   - `Rout` or `WayDown`: at least one entry of `enemies` whose `faction` is
     `Enemy` (read the raw entries, so that an entry with another mistake
     doesn't give a second error). **Generated delve floors are exempt**:
     `battle::floor` runs the same checker before the enemies that followed
     the party are added. Give `Checker` a flag that `floor` sets.
   - Seize tile: some slot's class can enter it, by
     `terrain.move_cost(tile, class.movement_type)` as `Checker::place`
     does; with `by_lord`, a lord's class. Exit and hole: some slot's class
     can enter at least one tile of the area. Skip this when the tile or
     area is already reported as off the map.
   - `by_lord`: some slot's unit has `is_lord`.
2. **`check_triggers`**: `TurnStart` on turn 0 is refused ("turns start at
   1"). On a turn after the last one it is refused as never firing: the
   last turn is the objective's turn limit, `Survive`'s turns or
   `WayDown`'s count. Pass the last turn in as an `Option` (`build_on` in
   `battle.rs` is the one caller, after it has the objective).
3. **`delve::build`**: `level` at most `ClassTable::level_cap` (add the class
   table to `DelveRefs`; built in `crates/content/src/lib.rs`), and `size` at
   least 10 wide and 8 high. `a_delve_file_is_checked` pins today's size
   message, so its expected text changes.
4. **Planned floors**, as a content test and not at start-up, so that the
   game's start does no extra work: a helper that plans 32 seeds of every
   floor of a delve (`trpg_core::plan_floor`, `Carried::default()`) and
   names the first that lacks a tile for each of the largest party, a hole
   on a floor that isn't the last, or the asked number of enemies. A
   delve's authored `last` floor is skipped. The test runs it over every
   delve of the loaded content.
5. **`check_condition`**: refuse `Cleared` of the place itself, and of a
   place that isn't a battle (`NodeKind::is_battle`) unless its own
   `opens_when` holds `NotBuilt`: Act 1 waits on several unbuilt battles
   that way. It is called for `opens_when` and for a shop's `later` stock;
   the self check is for `opens_when` only (a battle place has no shop).
   It needs the map's nodes in place of the set of ids.
6. **`check_look`**: two places with the same position (name both), and a
   road's `via` cell outside `size`. Check only the cells between a road's
   two ends: the ends are places and are checked already.
7. Update "Rules checked by the loader" in `assets/battles/README.md` and the
   **Checked** paragraph of `assets/worldmaps/README.md`.

Expected size: about 100 production lines.

## Acceptance criteria

- [ ] Each case below gives one error that names the entry: a `Rout` with no enemies, with only a beast, and with only a reinforcement; a `Seize` on a wall; an `Escape` area all wall; `by_lord` without a lord; a `TurnStart` on turn 0 and on one past the turn limit.
- [ ] A generated last delve floor with no planned enemy still builds.
- [ ] A delve of level 100 and one of 8×8 are refused; 10×8 and 14×10 are accepted; the planned-floors helper reports a 14×10 delve that asks for far more enemies than fit.
- [ ] `Cleared` of a town, a delve and the place itself are refused; `Cleared` of a battle and of an `Empty` place marked `NotBuilt` are accepted.
- [ ] Two places on one cell and a road turning outside the map are refused.
- [ ] The real content (`cargo shuyi private-assets` first) and the test files load unchanged. A file that fails is a finding to report, not a reason to loosen the check.
- [ ] The two READMEs list the new checks. The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `crates/content/src/battle/tests.rs` (its `errors` helper changes
  one part of a valid battle), `trigger.rs`'s tests, `delve/tests.rs`
  (`problems`) and `worldmap/tests.rs` (`problems`), one test per rule.
- Content: the planned floors of every delve (step 4); the existing test
  that loads all assets.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
