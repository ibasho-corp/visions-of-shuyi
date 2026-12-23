---
id: "1661"
title: "The battle's cursor and camera come back right after a canceled heal, a deciding enemy blow and a rewind"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1661 — The battle's cursor and camera come back right after a canceled heal, a deciding enemy blow and a rewind

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; not played. The battle screen (`crates/ui/src/screens/battle/`)
moves the cursor and camera for the player in several places. Three of
them leave it in the wrong place.

1. **Confirm seems dead after a canceled heal.** Select a healer, point at
   a hurt ally two tiles away, Confirm (it walks and the heal list opens),
   Cancel, Cancel.
   - Actual: the path is being steered again, but the cursor is still on
     the ally while the path ends beside it, and the aim is cleared.
     Confirm does nothing until the cursor is moved off and back.
   - Expected: the cursor is on the path's end, and Confirm walks there and
     opens the action menu. Canceling an attack's target already does
     this (`step_target` in `mode.rs` returns `Effect::Cursor(dest)`).
   - Cause: the `Cancelled` arms of `step_list` and `step_action_menu`
     return `Effect::None`. `open_aimed`'s fall back to the action menu
     has the same gap, and so has the menu that reopens after `Talk`
     (`apply_stay` in `mod.rs`; no shipped battle uses `Talk` yet).
2. **The camera jumps just before the deciding blow.** On a map larger than
   the view, end the turn with the camera far from an enemy whose attack
   ends the battle (it fells the lead, or falls to the counter).
   - Actual: the picture cuts to where the player ended the turn, then pans
     to that enemy; and its fight drops from the player's
     `Enemy phase speed` to normal speed.
   - Expected: the camera pans on from the enemy before, and the fight
     plays at the enemy phase's speed.
   - Cause: `ai_phase()` is false once the battle has an outcome, though
     the phase is still the enemy's. `apply` takes that as the player's
     phase coming back and restores `player_view`, and `animate` picks the
     fight's speed from it.
3. **After a rewind into the enemy's turn, the view stays with the enemy.**
   In your phase of turn 3, rewind to an enemy action of turn 2.
   - Actual: when turn 3 starts again, the cursor and camera stay on the
     last enemy that acted.
   - Expected: they return to where they were when Rewind was pressed.
   - Cause: `rewound` never sets `player_view`, and `apply` took it when
     the phase began.

`rewound` also keeps the undone action's leftovers: open a chest, press
Rewind at once, go back, and the chest's message is still up for the rest
of its 1.5 seconds. That is a small tidy-up in the same function.

## Nick input

None. Verified by tests; nothing about the rules changes.

## Scope

**In:**
- The three fixes and the tidy-up, in `mode.rs`, `mod.rs` and `effects.rs`.

**Out (do not do):**
- What `ai_phase()` means for its other callers: the AI must still stop
  once the battle is decided.
- Where the cursor starts after `Continue` (`death-and-difficulty.md`: on
  the lead).
- Moving the cursor, camera and walks onto the engine's helpers (1217,
  waiting on the engine). Any order works; the tests here stay.
- Holding an action's effects until its walk ends (1651). If it is done
  first, clear what it holds back in step 4 too.

## Implementation steps

Write each failing test first. About 50 production lines in all.

1. **Cancel, in `mode.rs`.** Return `Effect::Cursor(sel.dest())` when a
   list is canceled to the action menu, when the action menu is canceled
   to `Mode::Selected`, and when `open_aimed` falls back to the action
   menu. While the heal list is open the cursor stays on the ally. Two unit
   tests in `mode.rs` expect `Effect::None` today and change with this:
   `cancel_in_the_menu_goes_back_to_the_same_path` and
   `an_aim_no_weapon_reaches_from_the_path_end_falls_back_to_the_action_menu`.
2. **The two places with no effect to return, in `mod.rs`.**
   - `Mode::tick` drops the effect of `walk_ended`. In `animate`, when the
     mode was `Moving` before the tick and is `ActionMenu` after it, jump
     the cursor to the path's end and `follow` it, as the lines below do
     for `Mode::Targeting`.
   - In `apply_stay`, do the same when the menu reopens.
3. **The deciding blow, in `mod.rs`.** In `apply`, restore `player_view`
   only when `self.state.phase() == Phase::Player`. In `animate`, take the
   speed from `self.state.phase() != Phase::Player`, not from `ai_phase()`
   (`finish` in core sets the outcome and leaves the phase as it is).
4. **Rewind, in `rewound`'s `Rewind` arm.**
   - The rewound battle is in the player's phase: if `player_view` is set
     (a rewind after a defeat in the enemy's turn now leaves it set), take
     it and go there. Otherwise the cursor and camera stay.
   - It is in another phase and `player_view` is `None`: set it to the
     cursor and camera as they are. If it is set, keep it.
   - Set `toast` to `None` and call a new `Effects::clear_moment()`, which
     empties `popups`, `flashes`, `steps`, `blows`, `reactions`, `heals`
     and `cues` and sets `walked` to `None`. It keeps the critters, `pace`
     and `ai_speed`.

## Acceptance criteria

- [ ] After each Cancel out of a pointed heal's list the cursor is on the
      path's end. After the second, Confirm walks there and opens the action
      menu.
- [ ] The same after a `Talk` and a Cancel.
- [ ] On a map larger than the view, the deciding enemy action's pan starts
      at the camera's place in the frame before, for a defeat and for a win
      by counter.
- [ ] With `Enemy phase speed` at Fast, the deciding fight takes as many
      frames as the same fight that decides nothing.
- [ ] After a rewind into the enemy's turn, the next player phase starts
      with the cursor and camera where they were when Rewind was pressed.
- [ ] A rewind after a defeat in the enemy's turn, to a point in the
      player's phase, shows the player's own view.
- [ ] No message, number or sound of the undone action comes after a
      rewind.
- [ ] This changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass; a snapshot that changes does
      so only by the cursor's or camera's place.

## Tests required

- Harness, in `heal_aim_tests.rs`, a new test that starts as
  `harness_up_and_down_step_to_the_other_hurt_ally_and_cancel_backs_out`
  does but cancels straight from the heal list: the cursor's tile after each
  Cancel, then Confirm. (That test opens the heal's preview first, whose
  Cancel already moves the cursor back, so extending it would not fail
  today.)
- In `trigger_tests.rs`: the cursor after a `Talk`, then Cancel, Confirm.
- In `ai_phase_tests.rs`, on `testing::big_map()` (larger than the view, so
  the camera scrolls; the small test maps can't show this): an enemy at the
  far end fells the lead; an enemy falls to the counter and the battle is
  won; the fight's length at Fast. The existing
  `the_cursor_and_camera_come_back_for_the_player_phase` still passes.
- In `rewind_tests.rs`, on the same map: rewind from turn 2's player phase
  to an enemy action of turn 1 and play on; rewind after a defeat; open a
  chest and rewind at once.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
