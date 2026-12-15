---
id: "1519"
title: "The debug hint and the debug tools take their key caps from the engine"
type: feature
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["engine#3299"]
nick_input: none
completed:
---

# 1519 — The debug hint and the debug tools take their key caps from the engine

## Context

Ticket 0266 drew the debug hint's key (`F2 debug`) as a key cap. The
engine's `shuyi_ui::debug::hint` returned a plain `String` and its
`debug::glyph::paint_hint` printed plain cells, so the game built the
styled hint and painted it itself, in `crates/ui/src/screens/mod.rs`
(`debug_hint` and `paint_debug_hint`), each marked
`// engine-friction: engine#3299, moves (game 1519 deletes it)`.

Engine#3299 (Nick's OK, 2026-12-15) makes `debug::hint` return
`Option<StyledText>` with the key in a key span, makes `paint_hint`
take `&StyledText` and print it with `print_styled`, and draws the
engine's debug menu, "Debug view" and scene camera help lines (and the
debug view's status) with their keys in key spans. It is a breaking
change: `hint`'s and `paint_hint`'s signatures and four views' fields
(`DebugMenuView::help`, `DebugViewView::help` and `status`,
`SceneCameraView::help`) change from `String` to `StyledText`.

Engine PR: ibasho-corp/shuyi-engine#982 (engine#3299), opened 2026-12-15.

## Nick input

None.

## Scope

**In:**
- Move the pin to the engine's `main` at or past engine#3299's merge
  (`engine-change` step 6, with the `engine-pin` skill's review and
  ledger for every engine PR the move passes), unless an `engine-pin`
  PR has already moved it there (`work-ticket` §1).
- `crates/ui/src/screens/mod.rs`: `debug_hint` becomes
  `shuyi_ui::debug::hint(ctx)` again (now `Option<StyledText>`) and
  `paint_debug_hint` the engine's `paint_hint` re-exported; both markers
  go. The views keep `debug_hint: Option<StyledText>`.
- Fix every game call site the engine's break reaches (anything reading
  the four views' fields as `String`).

**Out (do not do):**
- Rewording any hint.
- The game's own debug screens (0266 put them on `help_line_styled`).
- Help bars outside the debug tools (1412).

## Implementation steps

1. Check engine#3299 is in the engine's `tickets/done/` and move the pin
   (`cargo xtask engine-pin <commit>`; `docs/engine/pins.md` section).
2. Replace the two marked items in `crates/ui/src/screens/mod.rs` with
   the engine's, as above; keep `test_debug_hint` and the
   `debug_hint_tests` (they test the engine's now).
3. `cargo check --workspace --all-targets --all-features`; fix what the
   engine's break reaches.
4. Re-bless snapshots only if a cell changes (none should: the engine
   paints what the game painted).

## Acceptance criteria

- [ ] `git grep "game 1519 deletes it"` finds nothing.
- [ ] `crates/ui/src/screens/mod.rs`'s `debug_hint_tests` pass on the
      engine's hint and painter.
- [ ] The pin is at or past engine#3299's merge, with its
      `docs/engine/pins.md` section.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the existing `debug_hint_tests` on the engine's functions.
- Snapshot / integration: unchanged (`key_caps`, `title_cinematic`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
