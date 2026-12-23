---
id: "1051"
title: "The enemy AI thinks far less per command and makes the same choices (shorter pauses on the Playdate)"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: setup
completed:
---

# 1051 — The enemy AI thinks less per command, with the same choices

## Context

**Done before the Act 1 playtest** (re-gated 2026-10-21, 0129): Act 1's
later battles field more enemies than Chapter 1's. The bots' Playdate
timing run (0512) checks the result.

1026 measured on Nick's Playdate in October (ADR-0070): the first enemy
phase of Chapter 1's battle, 14 enemies, thinks for 1,162 ms in all, 226 ms
for the slowest decision, as a short pause before each enemy acts. The AI
has changed since (0528, kegs, dark floors), so treat those as the last
device numbers, not as today's cost. The same phase takes under 2 ms on a
PC: **desktop and web players gain next to nothing**; the gain is the
Playdate's.

Why it is slow, from `crates/core/src/ai.rs`: `next_command` makes a new
`Planner`, with empty caches, for every command, and runs `decide` for every
unit still to act.
- **Flow fields** (the walks to the targets, `walk` and `raid`) are built
  again for each command, though the units they lead to rarely move in that
  phase. In a model of 7 real battles they are 77% of the tile-cost calls.
- **Full plans for units that won't act.** A unit with no attack is ranked by
  its flow distance alone, yet its reach, arms and approach are worked out
  too: 105 decisions in a 14-enemy phase.
- **Forecasts.** `BattleState::bonuses` (`battle/skills.rs`) works out every
  ally's `usable_skills` before it looks at the distance: 20 to 22 skill
  work-outs per forecast, though only two skills are ally auras, both of
  radius 2.

ADR-0004: `core` is deterministic, and **the AI's choices must stay
identical** (the bots, play records and replays depend on it). 1627 and 1682
change the AI's scores and name this ticket in their `blocks`, so the
choices kept are the corrected ones. 1630 changes routes; either order works.

Amended 2026-12-22 (full audit): the Scope is now ordered steps, safest
first, with keeping decisions between commands left to a follow-up
([report](../../docs/research/2026-12-22-full-audit.md)).

## Nick input

**Setup** (a measurement, not a check): the enemy phases of 1057's shared
bench run; no run of this ticket's own if 1057 is still open. If 1057 is
done, Nick sideloads its bench build once more with this change.

## Scope

**In**, in this order, each step measured alone and every choice the same:

0. **Read the profile first.** Take the Callgrind output of the bench's
   `battle-enemy-turn` costliest frame (5,142,103 instructions on the
   Playdate target on 2026-12-20, budget 2,000,000) and split it into flow
   fields, path searches, forecasts and allocation. Put the split in the PR.
   If it contradicts the order below, do the biggest first.
1. **Forecasts.**
   - Work out the widest ally-aura radius once, when the skill table is built
     (0 with no aura), so a battle loaded from a save has it too. In
     `bonuses`, skip an ally farther than that before calling
     `usable_skills`. That is about 2 to 6 skill work-outs per forecast.
   - In `best_attack`, build a tile's path (`reach.path_to`) once per tile,
     and only when a target is in reach from it.
2. **Flow fields kept for the phase**, in a planner value the caller owns
   (the battle screen, the bots' `play_others`, `BaselineBot`). Key them by
   their whole inputs (goals, tiles, movement type), compared whole, as
   `crates/bots/src/persona/memo.rs` does, so that a rewind or a load can't
   leave a stale one. Share that code if it can move to `core` cleanly.
   `next_command(state, weights)` stays as the one-off form.
3. **Rank first, plan the winner.**
   - A unit is an attack candidate if a target its side sees is within its
     Mov (`move_points`; 0 if `Stationary`) plus the longest reach of its
     `arms`, arts and actives included, in Manhattan distance.
     This is safe because every step costs at least 1 (the terrain loader
     refuses a `move_cost` of 0). Run today's whole `decide` on candidates only.
   - A candidate may still not attack (a healer, a wounded green unit): its
     decision ranks as today. If no unit attacks, compare flow distances,
     then ids, and run `decide` on the winner alone.
   - The quick rank must be the one `decide` gives: the raid flow for a
     raider while a house stands, the distance to the exit on an escape map,
     and no decision for a unit `decide` answers `None` for.
   - `utility` asks for the danger zone only when the attack has a stance or
     a move after it.

   Steps 2 and 3 together, modelled: 5.6 to 8.1 times fewer tile-cost calls a
   phase. That is a count, not a time: promise none.
4. **Only if the bench or the device still shows a pause:** decide one unit a
   frame while the phase banner, the camera's pan and the highlight play. The
   state is already final then, because `apply_ai` applies a command before
   it shows it. Not during a fight. If the animation ends first, finish the
   rest at once. Drop the work on every `apply` and on a rewind. Each stepped
   frame may cost an extra 10 to 16 ms on the device: measure the pan's
   frame rate too.

**Optional, each measured alone, no gain promised:** stop at a branch with no
chance in `Walk::strike`; `state.check` instead of a cloned battle in
`next_command`'s `debug_assert` (debug builds and tests only).

**Out (do not do):**
- Changing what the AI decides, its values or difficulty.
- Threads or anything non-deterministic.
- Keeping close-fight decisions from one command to the next. If the numbers
  still ask for it, file a follow-up with the list below.

### What makes kept work stale

Guidance for whatever is kept beyond an exactly keyed flow field. **When in
doubt, replan.** A decision reads:
- any unit's position, HP, effects, equipment or stance, and its coming or
  going (reinforcements, triggers), on either side;
- terrain and tile states, blocked tiles, kegs and their lit fuses;
- auras and supports of units near either fighter;
- the houses still standing (raiders, evacuation) and the exit area;
- the walking distance at which a `Guard` wakes (0528);
- on a dark floor, what a side sees: replan after any move;
- the danger zone: an acting enemy's own move changes it, because it closes
  tiles to the units the zone is made from.

A Wait can change the battle too (a raider burns a house, a fuse runs down):
compare the state before and after, never the command alone.

**Slicing (engine#3009):** don't wait for it. Its `Think` trait spreads a
decision over frames, and the enemy AI is its first real user. Keep the
planner's state in a value of its own, one unit a step, so that `impl Think`
is a few lines later; if the pin is past it, implement `Think` in step 4.

**Carve (1114):** either order works. If the AI moved with the tactics kit
to the engine, change it there.

## Implementation steps

1. Read ADR-0004, the module docs of `crates/core/src/ai.rs`, `movement.rs`
   (`search`) and 0537's completion notes (its equality tests are a model).
2. **The oracle first**, test-only: a fresh `Planner` for every command that
   runs `decide` on every ready unit, as today's `next_command` does. It
   shares `decide`, so no second copy of the AI. It proves steps 2 to 4 only;
   step 1 and the optional ones need their own tests (below).
3. The steps of the Scope, a commit each. If they pass about 2,000 changed
   lines, step 4 gets its own ticket.
4. Record per phase, with `core`'s `search-count` feature and a test-only
   counter, the decisions made and the path searches run. At most 2 searches
   per enemy is a target to report against, not a gate.
5. Measure the bots' share again (`next_command` was about 6% of a
   `bot-wins` line before 0537 made the rest cheaper).

## Acceptance criteria

- [ ] Whole phases give the same commands as the oracle, over generated
      states and the bots' play records.
- [ ] Every recorded win replays byte for byte; no bot result changes.
- [ ] The PR has the profile's split, and per step the bench's
      `battle-enemy-turn` (costliest frame and mean), decisions and searches
      per phase; `docs/targets.md` has the new row.
- [ ] The device's phase total and slowest decision are in the notes, beside
      October's 1,162 ms and 226 ms, or the notes say that 1057's run has
      them to come.
- [ ] If step 4 was done: the pan's and highlight's frame times with and
      without it. If not: the numbers that made it unneeded.
- [ ] All gates in the `run-gates` skill pass (mutation testing in CI).

## Tests required

- Property: the same command sequence as the oracle. Chapter 1's recorded
  phases have none of the newer systems, so generate states with kegs, a dark
  floor, a village with raiders, a beast, healers, green units with items,
  waking Guards and an escape map.
- Property: `bonuses` equals the old version (kept as a test-only function)
  with auras at distances 0 to 4 and a unit with a mastered class's skill.
- Unit: a kept flow field is not reused after its target moved, a tile
  changed or a rewind.
- The existing AI tests pass unchanged (they cover the optional steps).
- If step 4 was done: stepping gives `next_command`'s answer, also when
  finished early, and `apply` and a rewind drop it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
