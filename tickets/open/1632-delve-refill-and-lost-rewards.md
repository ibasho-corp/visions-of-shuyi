---
id: "1632"
title: "A delve party can be refilled at a Way Out floor, and its level-ups and lair rewards aren't dropped"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1632 — A delve party can be refilled at a Way Out floor, and its level-ups and lair rewards aren't dropped

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). 1277 built the
delve's rules in `crates/core/src/delve.rs` (`docs/design/delves.md`). Three
results go wrong or missing. No player can hit them yet: no shipped world
map has a delve and its screens (1281) aren't built. Fix them before 1281
builds on these functions.

1. **A party two or more short can't be refilled.** `Campaign::swap_units`
   adds at most one unit a call, then `check_party` refuses any party
   smaller than the delve's minimum (3 or more). In Classic: a party of 3
   loses two units and reaches floor 3 with only the lord. Adding one makes
   2, so every call answers `DelveError::PartySize`. `delves.md` (*The place
   and the party*) says units can be brought down from camp there.
2. **Level-ups on arrival are lost.** `Campaign::arrive` calls `grant_exp`
   for the unused-rewind bonus and drops the events it returns.
   `DelveEvent::WayOut` holds only the floor and the EXP offered. A unit at
   90 EXP that gets 21 levels, and no screen can show it.
   `death-and-difficulty.md` (*Results screen*) asks for the usual level-up
   screen for each such unit. After an ordinary battle,
   `Campaign::apply_result` returns them in `BattleRewards`.
3. **An authored last battle's rewards vanish.** A delve's `last` may name
   any battle file. `Campaign::finish_floor` never applies its `clear_gold`,
   `clear_items` or recruits, nor records it in `battles_won` (which camp
   events wait for), and the content check says nothing.

## Nick input

`None.` `delves.md` settles the refill. It doesn't say whether a short party
*must* be refilled before going on. *The agent's starting rule*: it needn't
(as today), so an army too small to fill the party is never stuck.

## Scope

**In:**
- `crates/core/src/delve.rs`: setting the party at a stop, the arrival's
  rewards, recording a won last battle; its module docs and tests.
- `crates/content/src/delve.rs`: refusing rewards a last battle can't give;
  its tests.
- The callers in `crates/bots/tests/baseline.rs` and
  `crates/content/src/delve/tests.rs`, if a signature changes.
- `docs/design/delves.md`, *Open sub-questions*: the starting rule above.
- 1281's text, only if a name here ends up different: it already waits for
  this ticket and calls `set_party` and `WayOut`'s `rewards`.

**Out (do not do):**
- Every screen, and the gold shown in the shop during a delve (1281).
- Whether a delve's floors can be built, its size and its level (1641 edits
  the same `build` function; either order works).
- Making a lair pay clear gold, clear items or recruits: refuse them now;
  1281 (its step 2) pays them and lifts the refusal. Chests on a lair's map
  already go into the haul.

## Implementation steps

Expected size (ADR-0092): about 90 production lines, 350 changed lines with
tests and this file.

1. Write the failing tests listed below.
2. **The party.** Replace `swap_units` with
   `set_party(&mut self, def: &DelveDef, party: &[CharacterId])`, only at a
   stop. It suits 1281's picker, which toggles a whole list. It checks the
   finished list once:
   - at most `def.party.1` units, and at least
     `def.party.0.min(<the party's size now>)`: a short party may stay
     short or grow by any number, but never shrinks below the minimum;
   - each a different member of the army, a lord among them, as now.

   Give `check_party` the smallest size as a parameter; `start_delve` still
   passes `def.party.0`. Units sent home leave `left_behind`, as now.
   `DelveEvent::Swapped` holds `out` and `into` as lists. `go_on` stays
   allowed with a short party; say so in the module docs.
3. **The arrival's rewards.** Replace `bonus` in `DelveEvent::WayOut` with
   `rewards: BattleRewards` (`crates/core/src/campaign.rs`), the type the
   results screen reads: `unused_charges`, `bonus_exp`, `deployed` (the
   members before the bonus) and `events`. Everything else stays at its
   default.
   - **Ids:** `BattleRewards` matches events to units by `UnitId`. A Casual
     unit that fell on an earlier floor keeps that floor's id, which another
     member may have now. Give each member `BattleDef::slot_id(its place in
     the party)` before `deployed` is filled and `grant_exp` is called.
   - A visit that starts at a Way Out floor gives no bonus: the default.
4. **A won last battle.** In `finish_floor`, on the last floor of a delve
   with `last`, insert that id into `battles_won`.
5. **The content check.** In `build`, where `last` is checked for slots, also
   report each of these on the named battle:
   - `clear_gold` above 0;
   - `clear_items` not empty;
   - a trigger `UnitFell` with `recruit: true`.

   Each message names the battle and the field, as in `last: "x": clear_gold
   is never paid in a delve`. Add this to the format's description in
   `crates/content/src/delve.rs`'s module docs.
6. Update `delves.md`; check 1281's names against the code.

## Acceptance criteria

- [ ] A party of 1 at a Way Out floor becomes a party of 3 in one call, and
      an army of 2 can still go on.
- [ ] A member at 90 EXP that arrives with 3 unused rewinds levels up, and
      `DelveEvent::WayOut` holds its `ExpGained` and level-up events and the
      unit as it was before.
- [ ] A delve file whose `last` battle has clear gold, clear items or a
      recruit is refused, with one message for each.
- [ ] Winning an authored last battle adds its id to `battles_won`.
- [ ] 1281's names for these functions and fields match the code.
- [ ] No GDD change is needed (Part 6 already describes swaps and the
      bonus); check that it still reads right.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, `crates/core/src/delve/tests.rs`:
  - `a_party_two_short_is_refilled_at_a_stop`: 1 to 3 in Classic (the
    fixture's roster of 4 needs one more unit); a party of
    2 may swap one for one; refused above the maximum, without the lord,
    with a unit named twice, for a full party cut below the minimum, and
    away from a stop. It replaces the `swap_units` cases of
    `swaps_at_a_stop_keep_the_party_in_its_range_with_its_lord`.
  - `a_small_army_goes_on_short`.
  - `the_arrival_bonus_returns_its_level_ups`.
  - `the_arrival_rewards_tell_members_apart`: in Casual one unit falls on
    floor 1 and the others win floor 2; every `deployed` id differs and
    `exp_gained` is right for each.
  - `a_won_last_battle_is_recorded`.
  - The two existing tests that compare `DelveEvent::WayOut { floor, bonus }`
    read `rewards.bonus_exp` instead.
- Unit, `crates/content/src/delve/tests.rs`: one refused file per reward,
  and a `last` battle with none (`test_escape`) still passes. The test
  battle `test` has clear gold, so the existing case with `last: "test"`
  now expects that message too.
- Integration: `baseline_bot_plays_the_test_delve_down_to_its_way_out`
  (`crates/bots/tests/baseline.rs`) still passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
