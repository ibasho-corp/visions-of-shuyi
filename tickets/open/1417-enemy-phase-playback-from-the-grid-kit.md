---
id: "1417"
title: "The enemy and Other phases' move playback on the grid kit's"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["1217", "1228", "engine#3256"]
nick_input: none
completed:
---

# 1417 — Enemy-phase playback from the grid kit

## Context

The third engine-friction sweep (1397) measured
`crates/ui/src/screens/battle/ai_phase.rs` at 182 code lines against
about 40. When an AI unit moves, its `AiAction` pans the camera, marks
the unit, walks it along its path with step sounds, and hurries while
Confirm is held. This is a sequence every grid-tactics game plays.
Engine ticket 3256 adds it to the grid kit as `MovePlayback`, with the
pacing as data. The game keeps its `PACING` numbers, its unit list and
what follows the move (the combat's playback).

2026-11-28, 1228: `AiAction::camera` now mixes the origin with
`shuyi_core::ease::Lerp` (halves round up) in place of its `f32` lerp;
engine 3256 already ports the camera on `Lerp`, so it covers this.

2026-11-30, 1358: the pan always lasts its time, even when the camera
doesn't move (how far it moves is the map skin's, and a skin must not
move a sound), and the cursor marks the unit from the start when the
camera stays. Engine 3256 now covers it (a Scope line and an acceptance
criterion, added by ibasho-corp/shuyi-engine#741).

2026-12-04, the pin move to `0839c3e5` (engine 3556): `advanced` builds
its two hurry clocks as `HurryClock::new().with_delay(0.0)
.with_factor(…)`, the engine's new constructor, with the same numbers;
engine 3256 covers it unchanged.

2026-12-19, 1334: `AiAction::entered` lists the tiles the next tick
enters (the path's slice past the steps taken), so each leaves its touch
on the map; `tiles_entered` is now its length. Engine 3256's count of
tiles entered, with the step the walk is on, gives the same slice of the
game's own path, so it covers this unchanged.

## Nick input

None.

## Scope

**In:**
- Move the pin past engine 3256 (`engine-change` skill, §7) if it isn't
  there yet.
- `AiAction` holds a `MovePlayback` plus `unit`, `before` and `then`.
  Its clock, times, steps, gait and camera methods forward to the
  engine's or go.
- `Pacing` becomes the engine's `MovePacing`, with the game's numbers
  (0.25 s pan, 0.2 s highlight, the map skin's walk speeds, ×4 held).

1217 and 1228 come first: they put `ai_phase.rs`'s walk helpers (1217)
and its camera lerp (1228) on the engine. This ticket then replaces what
is left in one pass, instead of fighting them over the same functions.

**Out (do not do):**
- Any change to the timings or to what the player sees.
- Choosing the AI's moves.

## Implementation steps

1. Write the engine-friction estimate first: about 140 lines removed and
   30 added.
2. Move the pin and rebuild `AiAction` on `MovePlayback`. The battle
   screen's calls (`tick`, `tiles_entered`, `gait`, `camera`,
   `shows_cursor`, `units`, `repan`) keep their names.
3. Delete the marked code (`// engine-friction: engine#3256`).
4. Keep `ai_phase.rs`'s tests and the battle's AI-phase snapshots
   passing unchanged.

## Acceptance criteria

- [ ] `grep -rn "engine#3256" crates` finds nothing.
- [ ] The `ai_phase` unit tests and the battle's AI-phase tests pass
      unchanged.
- [ ] A seeded replay of a test battle's enemy phase gives the same
      state hashes and the same step-sound count as before.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit/integration: the existing ones.

## Completion notes

*(Filled in by the session that completes the ticket.)*
