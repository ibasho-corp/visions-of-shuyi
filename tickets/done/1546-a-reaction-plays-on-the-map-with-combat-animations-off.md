---
id: "1546"
title: "A reaction plays on the map with combat animations off"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
blocks: ["1064"]
nick_input: none
completed: 2026-12-19
---

# 1546 — A reaction plays on the map with combat animations off

## Context

Found by 1334 (2026-12-19). 1536 made a pair reaction play on the map
when combat animations are off (`look-and-feel.md`, *When a reaction
fires*): its burst on the struck unit (`map_view/sprite/reactions.rs`)
and its name rising over it (`screens/battle/glyph.rs`,
`paint_reaction_names`), read from `Playback::reaction_on` while the
mode is `Mode::Combat`.

But with combat animations off, `BattleScreen::apply` (`screens/battle/
mod.rs`, the `if !self.show_fights` branch) calls `p.skip()` on the new
playback: its clock jumps to the end, and the next frame leaves
`Mode::Combat`. So `reaction_on` never sees a reaction playing, and in
play **no reaction shows on the map at all**. A check in 1334's session
(the Quick Battle's mage casting Fire on the brigand marked with Ice,
`show_fights` false before the command, as in play) saw it on 0 of 120
frames.

1536's tests pass because they turn combat animations off *after*
sending the command (`reaction_tests.rs`, `melt`): the playback was made
with animations on, so it isn't skipped, and the map plays it at real
time, which the game never does.

1334 met the same thing with its map hit star and fixed it its own way:
with animations off, the screen keeps each landed blow
(`Effects::blows`, filled by `Effects::blows_landed` before the skip)
and ages it by the frame clock, so the stars play after the skipped
fight. A reaction can follow that pattern.

## Nick input

None. Verified by tests on the real path (animations off before the
command); what's left to judge by playing goes on 1064's checklist.

## Scope

**In:**
- With combat animations off, each pair reaction a command sets off
  plays on the map from the moment the command resolves (the fight
  itself isn't played): its burst and its rising name for
  `REACTION_MS`, at its strike's turn among the blows (1334's
  `BLOW_STEP_S` apart, so it plays with that blow's star).
- The mark a reaction uses up (`Playback::mark_until_hit`) shows until
  then, as 1536 meant.
- `reaction_tests.rs`: the map's tests send the command with animations
  already off (set `show_fights` before `send`, as 1334's
  `touches/tests.rs` does), and fail on `main` before the fix.

**Out (do not do):** the stage's reactions (animations on, unchanged);
the map's touches (1334); new art.

## Implementation steps

1. Write the failing test first: `melt(false)` with `show_fights` false
   before the cast; the scene's brigand has `reaction` set on some frame
   after it, and the name shows (`REACTION_RISE_PX`).
2. Keep the reactions with the blows: when animations are off, before
   `p.skip()`, keep each `Playback::reactions()` entry with its blow's
   place in `p.landed()` order in `Effects` (beside `blows`), aged by
   `Effects::tick`.
3. `add_all_units` reads a unit's `ReactionView` from those (its `ms`
   from the kept time), not from the playback.
4. Expected size: about 40 production lines.

## Acceptance criteria

- [x] A test: with combat animations off before the command, a melt's
      burst and name show on the map for `REACTION_MS`, then stop.
- [x] A test: with them on, the map shows none (the stage does).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Scripted: the battle screen with animations off from the start
  (ADR-0007), reading the scene, never cells.

## Completion notes

- With combat animations off, `BattleScreen::apply` now keeps each pair
  reaction with its blow before skipping the playback
  (`Effects::reactions_landed`, beside 1334's `blows_landed`), from
  `Playback::reactions_landed` (each reaction with its strike's place
  among `Playback::landed`'s blows). `Effects::tick` ages them;
  `add_all_units` reads a unit's `ReactionView` and the mark the reaction
  uses up from them (`react_on_map`) in every mode, not only while the
  playback is up, and no longer reads `Playback::reaction_on` (kept for
  the playback's own tests and the stage).
- `Reacted::view` builds the `ReactionView` for both paths.
- Tests: `reaction_tests.rs` sends the cast with `show_fights` already
  off (both map tests failed on `main`) and watches three seconds of
  frames: the melt plays from the first frame for `REACTION_MS`, then
  stops; with animations on the map shows none (the stage test). The
  mark showing until a later blow is a unit test
  (`effects::reaction_tests`), since the melt is the fight's first blow.
- Deviation: the test's brigand gets 20 more HP. The melt and the
  follow-up kill it, and a felled unit leaves the map at once with
  animations off, so there is no unit to carry the reaction: filed as
  **1548**.
- Engine friction: estimate 40, measured 80 added (2×), under 3×.

GDD: no system change.

### For the Act 1 playtest (1064)

- With combat animations off, a reaction's burst and name play on the
  map right after the command, with its blow's hit star (a fifth of a
  second per blow before it). A reaction that kills its unit shows
  nothing yet (1548).
