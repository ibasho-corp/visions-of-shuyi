---
id: "1623"
title: A tap during a slow frame moves the cursor once, and a quick controller tap is never lost
type: bug
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1623 — A tap during a slow frame moves the cursor once, and a quick controller tap is never lost

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
engine's input code at the pin; neither fault was reproduced in play. Both
show only when a frame runs long.

**1. One tap, several moves.** `InputState::update` in the engine's
`crates/ui/src/input/state.rs` adds the whole frame's time to a key repeat
that began in that same frame, so time from before the press counts as time
held. The game's repeat is 300 ms, then every 55 ms
(`assets/data/keymap.ron`).

- Steps: on a battle map, one frame takes 432 ms; an arrow key goes down
  during it and is still down when the frame reads it.
- Expected: the cursor moves 1 tile.
- Actual: 1 press and 3 repeats (at 300, 355 and 410 ms), so 4 tiles.

Frames of 250 to 477 ms have been recorded on the Playdate; on a PC a hitch
such as a battle opening can do it too. The same file already guards button
chords against this (`windows_passed`, the `counting` flag); the repeat has
no such guard. Ticket 0421 raised the first delay from 170 to 300 ms because
one tap often moved twice. This may have been part of the reason; it isn't
known.

**2. A lost controller tap.** `Source::read` in the engine's
`crates/app/src/pads/native.rs` empties gilrs's event queue and then asks
only which buttons are down now.

- Steps: press and let go of a controller button within one frame.
- Expected: the button's action happens once, as for a key (the engine's
  test `repeat_of_one_frame_press_and_release`).
- Actual: nothing happens.

Both matter more once the engine's ticket 3345 makes a resting game run
fewer, longer frames.

## Nick input

None on the design. The fix needs an engine change (Nick's OK first, the
`engine-change` skill): *a held input's repeat doesn't count the time of the
frame its press arrived in, and the native controller reader keeps a press
that begins and ends between two reads*. Both are generic. Without his OK,
stop: the game has no sensible workaround.

## Scope

**In:**
- The two engine fixes, each with a failing test first.
- The game's pin move, and its own repeat tests and `docs/design/controls.md`.

**Out (do not do):**
- Changing the 300 ms delay or the 55 ms interval (0421, Nick's request).
- The web's controllers: the browser gives only the current state, so a tap
  between two frames can't be seen there.
- Flicks of a stick between two reads.
- Slow frames themselves (1613, 1614, 1620).

## Implementation steps

Expected size: about 60 lines of engine code and 120 of tests; in the game,
the pin and a few test numbers.

1. Get Nick's OK, then follow `engine-change`.
2. **The repeat** (engine). Test first: 300 ms and 55 ms, `key_down`, then
   `update(432 ms)` gives exactly one action; the same through `pad_down`.
   Then give `Repeat` a `counting` flag, as `Waiting` has: the first update
   after the repeat starts sets it and adds no time. A repeat handed back to
   an older key on release follows the same rule.
3. Update the engine tests that pass a press and its held time in one
   update, in `crates/ui/src/input/tests.rs`: `repeat_exact_timing`,
   `release_stops_repeat`, `new_direction_takes_over_repeat`, the two
   `releasing_the_*` tests,
   `non_repeatable_press_does_not_stop_cursor_repeat` and any other that
   fails for this reason. Let one update pass after the press, then assert
   the same timings.
4. **The tap** (engine). While emptying the queue, collect each pad's
   pressed and released buttons. A button pressed in this read but not down
   at its end is a tap: hand it over as down, then up, in the same frame.
   One way is two calls of `Pads::update`, the first with the taps added.
   Keep the choosing in a pure function that takes a list of events, so that
   it is tested without a controller. Taps while the window has no focus, or
   on the frame focus returns, give nothing (`pad_events`' rule, in
   `crates/app/src/pads.rs`): both calls keep it. The web's reader hands over
   no taps.
5. **The game.** Move the pin (`engine-change` §7). The first repeat now
   comes one frame later (about 17 ms at 60 frames a second), so correct
   those tests that count repeats exactly and now fail. Look first at
   `harness_hold_repeats_with_the_keymap_timing_and_scrolls`
   (`crates/ui/src/screens/battle/tests.rs`) and those in
   `crates/ui/tests/it/` (`credits.rs`, `sound_cues.rs`, `title.rs`). Change
   the expected counts, never the keymap's timing. If a bench scenario or a
   play record holds a key, check that it still plays what it says.
6. Add a game test: on a battle map, an arrow pressed in a 432 ms frame and
   let go in the next moves the cursor one tile.
7. In `docs/design/controls.md`, under *Cursor speed*, add that the
   time of the frame a press arrives in doesn't count as time held.

## Acceptance criteria

- [ ] An arrow tapped during a 432 ms frame moves the cursor one tile (game
      test).
- [ ] A key held at a steady 60 frames a second still repeats after 300 ms
      and then every 55 ms, at most one frame later than before.
- [ ] A controller button pressed and released between two reads gives one
      press and one release (engine test).
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass, here and in the engine.

## Tests required

- Engine unit: a press in a long update for a key and a button; the updated
  repeat tests; taps from a list of events (a tap, a button still held, two
  pads, no focus).
- Game: step 6's test and the corrected counts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*

### For the Act 1 playtest (1064)

- Whether 300 ms before a held key repeats still feels right, now that a
  slow frame can't cause a double move.
