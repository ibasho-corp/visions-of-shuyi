---
id: "1645"
title: "Core's random play covers kegs, stances, saves and rewinds, and holds the forecast to its word"
type: infra
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1625", "1626", "1628"]
nick_input: none
completed:
---

# 1645 — Core's random play covers kegs, stances, saves and rewinds, and holds the forecast to its word

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
tests; no run was timed.

`arb_setup` (`crates/core/src/battle/tests.rs`) makes the random battles
that 11 property tests of `trpg-core` play: the big invariants test, four in
`battle/tests/bots.rs`, one each in `beast.rs`, `sight.rs`, `rule_arts.rs`
and `act1_rules.rs`, the rewind test (`history/tests.rs`) and the
suspend-and-resume test (`save/tests.rs`). It still makes only the battles
of October:

- No keg ever stands on the map.
- No level ups (`classes()` has no level cap), no support pairs, no stance
  or area art in `test_arts()`, and every AI is `Aggressive`.

So no random rewind or suspended battle has ever held a lit keg or a stance.
Kegs have a small random test of their own (the keg `random_play`) that checks
replays and a few facts, never a save or a rewind. The wrong results that
1625, 1626 and 1628 fix all sat in this gap; without those fixes the wider
tests fail, so they come first.

Two more gaps: no property compares `BattleState::preview_attack` with what
the attack then does. And `every_action` (`bots.rs`), the wide search behind
`legal_commands_are_every_accepted_command`, never tries `UseArt`.

One small bug belongs here, since the wider tests check it: `on_map_before`
(`battle/triggers.rs`) forgets the units of `Event::Fled`. With
`Leftovers::Flee`, a scene fired in the winning blow gets a `present` set
without the enemies who run only afterwards. No battle of today shows it.

## Nick input

`None.`

## Scope

**In:**
- The steps below. `every_tile` leaves `crates/core/src/legal.rs` only
  together with step 6's replacement check.

**Out (do not do):**
- Fixing any other rule. A bug the wider tests find gets its own ticket
  (`write-ticket`); leave its exact shape out of the property with a comment
  naming that ticket, and never loosen the check for everything else.
- Dropping `every_legal_command_is_accepted` or `every_ai_command_is_valid`
  (`ai/tests.rs`). They overlap others only in part.
- Getting on and off a horse: `legal_commands` leaves it out on purpose
  (0334), so random play never does it.
- Shared fixtures and one `GameTables` (1648). Either order works; the later
  one rebases.

**Expected size:** about 1,000 changed lines, nearly all tests; under 60 in
production code.

## Implementation steps

1. **Measure first:** the time of `cargo test -p trpg-core --lib` before any
   change, and again at the end, on the same machine. Put both in the PR.
2. **The driver.** Give `bots::random_play` a second callback that sees the
   state before, the command, its events and the state after. Move the
   hand-written loops over legal commands onto it: `battle/tests.rs`,
   `beast.rs`, `kegs.rs`, `history/tests.rs` and `save/tests.rs`, and
   `rule_arts.rs`, which plays the AI's choice half the time and so needs a
   way to pass its own pick. Don't clone the state for a caller that doesn't
   look at "before".
3. **`check_invariants(before, cmd, events, after)`**: move the checks of
   `random_legal_play_keeps_the_invariants` into it unchanged, then:
   - allow what the new rules do: an `Act` followed by `ActsAgain`; a strike
     turned back by a Deflect; counters missing after a disarming hit;
   - add the keg test's checks (no two kegs on a tile, none under a unit, none
     left at fuse 0);
   - add: a `Burned` house stands on a burnt tile, and each scene's
     `present` is who was on the map at that moment.
4. **The generator.** In `arb_setup` only (not in `terrain()`, which the
   example tests use), add, each at random: 0 to 3 kegs on free ground;
   `leveling(classes())`; the support pairs of `support.rs`'s `table()`; the
   arts of `reactions.rs`, `strikes.rs` and `rule_arts.rs` in one table, with
   the ranks they need; an `AiBehavior`; `Leftovers::Flee`. The fixtures
   private to those modules become `pub(super)`. Keep about half the cases
   plain, so today's coverage stays. `save/tests.rs` rebuilds its tables with
   default supports: pass the setup's own. Uniform picks rarely reach an
   Overwatch shot, so start some cases near one: a bow user with rank B and
   the stance already on.
5. **The forecast property** (new, in `battle/tests/`): for every legal
   `Attack`, and `Cast` at a unit, on a random field with sure strikes (hit
   100, crit 0 in the forecast; skip the others), take `preview_attack`,
   apply the command to a copy and compare:
   - both fighters' HP in the attack's `Event::CombatResolved` with `plan`.
     Compare there, not after the command: kegs hurt later in the same
     command;
   - each struck unit's row in `strikes` with its own `CombatResolved`. Rows
     are worked out from the board before the attack (1626), so stop at the
     first row that follows a push or a fall. Leave out battles with a hostile
     Overwatch stance: it acts before the attack.
6. **`legal.rs`.** Add `UseArt` to `every_action`, and an exhaustive `match`
   over `UnitAction` and `Command` beside it, so a new variant doesn't compile
   until it is listed or left out with a reason (`SetMount` and `Act`'s
   `mount` are, in `legal.rs`'s *Exclusions*). Then remove the `every_tile`
   parameter and field, `testing::legal_commands_every_tile` and the property
   that uses them. Its other user,
   `actions_at_agrees_with_apply_on_chapters_1_to_4`
   (`crates/bots/src/record/tests.rs`), must keep a check on the real maps: at
   each Player phase start, for every cast at a tile a unit could try (only a
   keg's tile is legal), `legal_commands` lists it exactly when
   `BattleState::check` accepts it. Keep one example test of the list's order.
   If that check costs too much time, keep `every_tile` and say so.
7. **`present`.** Write the failing test first: a `DefeatUnit` battle with
   `Leftovers::Flee`, a second named enemy, and a `UnitFell` trigger on the
   boss. Then make `on_map_before` add the units of `Event::Fled`, and
   `fire_triggers` take them off when that event goes by.
8. **Old seeds.** A `cc` line in `crates/core/proptest-regressions/` is a
   random seed, so it makes another battle once `arb_setup` changes. All
   8 lines under `proptest-regressions/battle/` are `arb_setup` battles:
   delete them. Keep the lines in `ai/` and `movement/`.
9. If the run time grows by more than a few seconds, lower the case counts
   of the wide tests (64 to 128 for the new ones), never the checks.

## Acceptance criteria

- [ ] The invariants, rewind and suspend tests run on battles with kegs,
      stances and level ups. A test counts, over a fixed set of seeds, that
      random play reaches at least one of each: a `KegBlew`, an
      `OverwatchShot`, a `LeveledUp`.
- [ ] A property test compares `preview_attack` with the applied command.
      Undoing 1626's fix locally makes it fail (say so in the notes).
- [ ] The `present` test fails before the fix and passes after.
- [ ] `every_action` holds `UseArt`, with an exhaustive match.
- [ ] `every_tile` is gone and the real-chapter test still checks casts at
      tiles, or the notes say why it stayed.
- [ ] CI's `mutants (diff)` job shows no new survivor in `legal.rs`,
      `triggers.rs` or the battle rules.
- [ ] The PR gives the test time before and after.
- [ ] All gates in the `run-gates` skill pass. (No game system changes, so
      no GDD part.)

## Tests required

- Property: the 11 tests on the wider generator; the forecast property.
- Unit: the `present` fix; the coverage count; `legal_commands`' order.
- Never run `cargo mutants` on Nick's machine: CI does it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
