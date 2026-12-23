---
id: "1669"
title: "A refused command is reported and can't freeze the enemy's turn, and random key presses test the battle's controls"
type: infra
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1669 — A refused command is reported and can't freeze the enemy's turn, and random key presses test the battle's controls

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code. This is hardening: no battle is known to trigger it today.

**A refused command is swallowed.** `BattleScreen::apply`
(`crates/ui/src/screens/battle/mod.rs`) does `self.state.apply(cmd).ok()`:
the `CommandError` is dropped and nothing is logged.

- *Enemy's turn.* `drive_ai` asks `next_command` every frame. If the rules
  refuse the answer, the state is unchanged, so the next frame asks the same
  question and gets the same answer, forever. In that phase the player can't
  open the map menu, suspend or rewind; closing the game loses the battle.
  The `debug_assert!` in `next_command` (`crates/core/src/ai.rs`) isn't in a
  release build. The property test `every_ai_command_is_valid`
  (`ai/tests.rs`) guards this on small random battles only.
- *Tests.* `BattleScreen::send`, which the recorded wins and many UI tests
  use, ignores a refusal too, so such a test carries on.

**Few tests press unexpected keys.** `scene_units_are_visible`
(`battle/scene_tests.rs`) presses up to 40 random keys on the Quick Battle's
units with a fixed 0.1 s step. It never presses Info, Rewind, `ToggleMount`
or `EndTurn`, has no keg, rider or shop, and checks only what the scene
shows. The recorded wins go through `send`, past every menu.

## Nick input

None.

## Scope

**In:** the report, the fallback, the panicking `send`, and one new property
test.

**Out (do not do):**
- Any new text for the player.
- A random generator or shrinker of our own: `proptest` has both.
- Drawing the screen in every skin at each step.
- A generic random walk for any game (engine#3479), and widening core's
  random play (1645).
- Wrong rules the test finds: they get their own tickets (step 5).

Better after 1661 (the cursor after a canceled heal and a rewind), but
either order works. 1651 and 1655 change `apply_ai` too; either order.

## Implementation steps

Expected size: about 50 production lines and 250 of tests.

1. **Report.** `apply` keeps the `CommandError`. On a refusal it adds one
   line to a list on the screen: the battle's id, the turn, the command and
   the error.
   `apply` has no `Ctx`, so both callers that have one take the lines: the
   screen's `update` after `update_frame` returns (which has early returns, so
   not inside it), and `uncovered` (a shop visit is applied there). They call
   `ctx.log(LogLevel::Error, LogCategory::Game, line)` (`shuyi_ui::log`).
   Error lines are kept in release builds, and a crash report holds the log's
   last lines. The line isn't player text: mark it `// check-text: not player
   text`, as the others are.
2. **Fallback.** A pure function gives what to try after a refusal in the
   AI's phase:
   - a move after an attack is pending (`state.pending_move()`):
     `Command::MoveAfter { unit, to: None }`;
   - otherwise, the refused command was a unit's `Act`: that unit waits where
     it stands (`Command::act(unit, pos, UnitAction::Wait)`);
   - otherwise, or if that is refused too: `Command::EndPhase`. It can't come
     first: the rules refuse it while a move is pending.

   `drive_ai` goes through these in the same frame, so it never asks
   `next_command` the same question twice. For a test, a `#[cfg(test)]`
   field on the screen gives the AI's next answer in place of
   `next_command`'s.
3. **`send` panics** on a refusal, with the command and the error. Fix any
   test that relied on one: 13 files call it.
4. **`random_play_tests.rs`**, beside `scene_tests.rs`: a `proptest` over
   `testing::Stacked`, so the screens the battle opens (rewind, shop, options)
   are really open and their answers come back.
   - *Input:* up to 60 pairs of an action and a frame time. The cursor keys
     and Confirm often; Cancel, `Info`, `NextUnit`, `Rewind`, `ToggleMount`
     and `EndTurn` less often. Frame times of 0, 1/60, 0.1 and 1 s.
   - *Battles:* the Quick Battle, and small ones built as `mount_tests.rs`
     (`riders`), `keg_tests.rs` (`kegged`), `magic_tests.rs` (`field`) and
     `shop/tests.rs` (`battle_at`) build theirs. Move those helpers to
     `battle::testing` rather than copying them. They start with no rewind
     charges (`battle_with` gives 0), so at least the Quick Battle here
     starts with some (`battle_charged`).
   - *After each step:* `ctx.take_log().0` holds no error line, and the cursor
     is on the map.
   - *At the end:* the history replayed
     (`history().state_at(history().len())`) equals the state, rewinds
     included. Then, in the player's phase, with the battle on top, nothing
     playing and no move after an attack pending, press Cancel until the mode
     is `Idle`, at most 10 times: it gets there and the state is as it was.
   - Stop a case when the battle closes its screen or the outcome is decided.
   - Random keys seldom get as far as a purchase or a cast. So the function
     that steps and checks takes any list of keys, and a plain test runs it on
     one written list per battle: a rewind, a change of mount, a kicked keg,
     a cast and a purchase, each asserted to have happened.
   - Start at 48 cases and time the test. Keep it under about 5 s in a debug
     build by lowering the case count, never the checks. Put the time in the
     PR.
5. **What it finds.** A small fix in the battle screen is made here with a
   test of its own. Anything else gets a ticket (`write-ticket`), and the
   property leaves out that exact shape with a comment naming it.

## Acceptance criteria

- [ ] A refused purchase, applied as the shop closes, is logged too.
- [ ] `a_refused_ai_command_doesnt_stop_the_phase`: with an illegal command
      put in as the AI's answer, the phase still reaches the player's turn
      and exactly one error line is logged, holding the command. The same
      with a move after an attack pending.
- [ ] Without step 2's change that test never reaches the player's turn (say
      so in the notes).
- [ ] Unit tests cover the three branches of the fallback.
- [ ] `send` panics on a refused command (`#[should_panic]`).
- [ ] The random play test runs on all five battles, and the written lists
      pass the same checks while reaching a rewind, a change of mount, a
      kicked keg, a cast and a purchase.
- [ ] No existing assertion is loosened.
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the fallback, the log line, `send`.
- Property: the random play, with the written lists beside it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
