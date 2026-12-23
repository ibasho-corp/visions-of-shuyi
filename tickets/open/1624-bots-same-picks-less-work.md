---
id: "1624"
title: The bots reach the same picks with less repeated work
type: infra
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1624 — The bots reach the same picks with less repeated work

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Every balance run
(`cargo xtask playtest`, `cargo shuyi autobalance`, CI's Playtest) plays the
personas of `crates/bots/src/persona.rs`. Ticket 0537 made a Chapter 1
Hardcore try about three times cheaper. Reading the code shows work that is
still repeated:

- **Path searches.** `PersonaHooks::classify` calls `preview_attack` for
  every legal `Act`, `Wait` included. That runs `plan_move`, a whole path
  search, before it looks at the action. `heal_need` searches again through
  `preview_heal` for a cast at a unit. One search per ready unit is enough;
  core already has `preview_attack_after(&PlannedMove, …)`.
- **Refused candidates.** `Options::actions` (`crates/core/src/legal.rs`)
  tries every item and every non-combat skill on every unit on the map, from
  every tile. `plan_item` accepts only the user or a friendly unit one tile
  away. `plan_skill` refuses any target for a buff or a heal, and accepts
  only a hostile unit one tile away for a push.
- **Finding a talk.** `PersonaBot::talk` lists every legal command before
  each decision and keeps only a `Talk`.
- **Equal copies.** The planner scores each partial turn on 6 copies for
  Hardcore, 4 for Normal and 2 for Casual, which differ only in their luck.
  Until something rolls, the copies are the same battle and get the same
  score, worked out again each time (`scoring_with`). 0537's memo
  (`persona/memo.rs`) keeps walks and threat areas, never a score.

**No speed-up is promised.** The only profile, 0537's table, is from before
its own caches, so what each item costs today is unknown. That is why step 1
measures, and why a step the profile doesn't support is dropped.

**Order with other tickets.** 1638, 1627 and 1634 change what the bots
choose; either order works, but never compare a before from one side of them
with an after from the other.

## Nick input

None.

## Scope

**In:**
- A fresh profile, then the steps below that it supports.

**Out (do not do):**
- Any change to a choice, a number, a persona's setting or a recorded win
  (`crates/bots/wins/`).
- Autobalance's armies, played again for every try: 1689.
- Engine changes. If the new profile still shows them, list these two in the
  completion notes for Nick's OK, and file nothing: the planner checks that a
  copy lists the same commands once per game in release builds, and always
  in debug (`checked_copy`); and the autobalance search stops a setting as
  soon as it can't beat the best one, cheapest entrant first.

## Implementation steps

Expected size: about 220 lines of code and 280 of tests and docs. Never run
two cargo commands at once in one worktree.

1. **Profile and keep a baseline.** Build the release tools from the
   untouched commit and keep that program outside `target/`. With it, run
   `playtest <battle> --bot <persona> --runs 1 --seed 1 --threads 1 --json
   <file>` for the three personas on `ch01`, `ch03` and `ch05`, and keep the
   files. Then, with throwaway timers that are never committed (0537's
   *Where the time goes* says how), record for a `ch01` and a `ch05`
   Hardcore try the share of time in `legal_commands`, the candidate order,
   `covers`, scoring, and `apply` with the clones. Also count the share of
   scored copies equal, but for their luck, to one already scored in the
   same decision.
2. **One path search per ready unit.** In `classify`, ask for an attack
   preview only for actions that can be one (see `plan_step` in
   `crates/core/src/battle.rs`). Add to core a way to plan many moves of a
   unit from one search, for example `plan_moves(unit)` giving a
   `PlannedMove` per tile, and `preview_heal_after`. `PersonaHooks` keeps
   one per unit and drops them in `prepare`.
3. **Candidates in reach only.** In `Options::actions` offer an item to the
   user and to units one tile from the tile; a buff or a heal with no
   target; a push to the units `plan_push` can accept. The list and its
   order stay exactly the same. Update the *Cost* part of the file's module
   docs.
4. **The talk.** Give core a function that lists only the legal talks, in
   the legal list's order, sharing `unit_commands`' code; `talk` uses it.
   With no talk left to fire (no unfired `TriggerWhen::Talk`,
   `crates/core/src/battle/triggers.rs`) it returns before any path search.
5. **Equal copies, only if at least about 40% repeat** and scoring is still
   a large share of a try. Keep the counts of the end states already scored
   in the decision. Find them by a cheap hash, then compare the whole state
   but its luck (a core method, since the luck is private). Drop them when
   the start state changes, and at a fixed count as the memo does. Below
   that share, skip this step and write the numbers down.
6. **`covers`** (survive battles only): only if the `ch05` profile shows it,
   work out each enemy's reach with the covering unit lifted off the map
   once, and search again only when the cover tile is inside it.
7. Repeat step 1's runs with the new program, base and new back to back.
   Drop any of steps 2 to 6 that saves nothing measurable. Put the
   table in the completion notes and update *The personas' cost* in
   `docs/playtesting.md`.

## Acceptance criteria

- [ ] The completion notes hold the new profile, the share of equal copies,
      and CPU seconds per try before and after for the nine runs of step 1.
- [ ] All nine JSON reports equal the baseline's but for `date`,
      `commit` and `seconds_per_try`.
- [ ] `crates/bots/wins/` and `order.fixture.txt` are unchanged.
- [ ] A test counts at most a few path searches per ready unit in one
      candidate order (core's `search-count` feature).
- [ ] Steps skipped are named with the number that ruled them out.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

The old way stays as the tests' oracle, as `legal_commands_every_tile` does
in `crates/core/src/battle/tests/bots.rs`.

- Property: the new legal list equals the list that tries every unit; the
  previews after a planned move equal the ones that search again.
- Over the recorded wins' states (as 0537's tests): the same candidate
  order and the same first talk.
- If step 5 is kept: kept counts equal fresh ones, also for two states that
  differ in one unit's HP, status or place.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
