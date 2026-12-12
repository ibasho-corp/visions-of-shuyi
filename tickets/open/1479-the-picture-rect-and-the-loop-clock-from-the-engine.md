---
id: "1479"
title: "The picture rect and the loop clock from the engine's one type each"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1479 — The picture rect and the loop clock from the engine's one type each

## Context

Engine PR #847 (engine ticket 2173, engine ADR-0198), in the pin since
the pin move of 2026-12-11 (issue #987), chose one type for each of two
concepts. A picture's rectangle converts to a frame rectangle with
`From<ImageRect> for Rect` in `shuyi_ui::frame`, each side saturating at
`i32::MAX`. A clip's clock is `Ctx::clock_ms()`: `clock_s` rounded to
whole milliseconds. This is the clock the engine's clips (`frame_at`)
read, and its tile motion will read it later (engine#2359, game 1357).

The game has its own copy of each:

- `crates/ui/src/frames.rs`'s `src(picture)` builds the same
  saturating `PxRect`.
- `crates/ui/src/screen.rs`'s `loop_clock_ms` truncates
  `loop_clock_s * 1000` where the engine rounds, so the map scene's
  clock can sit 1 ms behind the engine's on a frame like 1/60 s.

## Nick input

None.

## Scope

**In:**
- Delete `frames::src` and write `PxRect::from(picture.rect)` (or
  `.into()`) at its callers: `frames/cursor.rs`, `frames/gauge.rs`,
  `frames/icons.rs` and `frames/guard_tests.rs`.
- `loop_clock_ms` becomes `ctx.clock_ms()` with idle motion on and `0`
  with it off, so with idle motion off every loop still shows its start
  (1290). `loop_clock_s` stays for its float users.

**Out (do not do):**
- `crate::cinematic::millis`, an `f32` elapsed time and not the
  context's clock.
- The tileset's frames and trees (1357, 1356).

## Implementation steps

1. The two changes. Expected: about 10 lines removed and 4 added.
2. Run the scene clock tests (`screens/battle/scene_tests.rs`,
   `rewind_tests.rs`, `dialogue/tests.rs`). Re-bless any value that moves
   by 1 ms from truncating to rounding, and name it in the completion
   notes.

## Acceptance criteria

- [ ] No `fn src(picture` is left in `crates/ui`.
- [ ] `loop_clock_ms` reads `ctx.clock_ms()`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing scene clock and frame tests; no new test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
