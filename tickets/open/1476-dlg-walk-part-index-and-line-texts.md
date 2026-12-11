---
id: "1476"
title: "The .dlg walk tells a step's block part, and texts_mut tells a line from a caption"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: in-progress
blocked_by: ["engine#3817"]
nick_input: none
completed:
---

# 1476 — The `.dlg` walk tells a step's block part, and `texts_mut` tells a line from a caption

## Context

Ticket 1408 moved the game's `.dlg` checks onto the engine's
`ParsedScene::walk` and `Scene::texts_mut` (engine 2289). Its
engine-friction review (`docs/engine/friction.md`, the 1408 row) found two
workarounds, both engine ergonomics (outcome 2), each marked
`// engine-friction: 1476`:

- `dialogue/presence.rs` needs to know whether a step is in an `@if`
  block's first part or its `@else`. `StepAt` says how deep a step is
  and whether it is in an `@if`, not which part of its block it is in,
  so the game keeps a stack of open `@if` blocks and compares each
  step's line with the line of the `@else`'s first step (`IfBlock`).
- `dialogue/stand_in.rs` changes the text of every *line* (speech,
  narration, replies), in the order of `Scene::lines`, to keep its
  stand-ins by line id. The engine's `Scene::texts_mut` visits captions
  too, with no way to tell them apart, so the game tells a line by the
  address of its text (`texts_mut` in `stand_in.rs`).

Leak test: neither names a game concept. Blocks, parts, captions and line
ids are the format's own; any game that walks a scene's branches (a
farming game's `@if` on a flag) or keeps something per line id (a voice
plan) wants both unchanged.

Engine changes need Nick's OK before the engine ticket and PR
(`engine-change`). Once he agrees, file the engine ticket and add it to
`blocked_by` here.

## Nick input

None (the engine ticket itself is asked about in the session that files it).

## Scope

**In:**
- An engine ticket and PR (`engine-change`): `StepAt` gains the index of
  the part of its enclosing block the step is in (or the walk calls back
  on entering each part), and `Scene::texts_mut` (or a sibling) gives
  each text with whether it is a line (its `LineId`) or a caption.
- Here, after the pin moves past it: `presence.rs`' `IfBlock` line
  comparison and `stand_in.rs`' address test go onto them; the two
  `engine-friction: 1476` markers go.

**Out (do not do):**
- What presence or the stand-ins decide: it stays.

## Implementation steps

1. ~~Ask Nick for the engine change; file it with `engine-change`.~~
   Done: engine ticket 3817, engine PR #885.
2. ~~Engine PR; then move the pin~~ (done by the pin move of 2026-12-11).
3. Rewrite the two marked items; the dialogue tests pass unchanged.
   `presence.rs`: a step one level under the block whose
   `at.part == Some(1)` is in its `@else`, so `IfBlock` keeps no
   `otherwise_from` line. `stand_in.rs`: its `texts_mut` wrapper goes onto
   `Scene::texts_with_ids_mut(|id, text| …)`, where a `None` id is a
   caption.

## Acceptance criteria

- [ ] `grep -rn "engine-friction: 1476" crates/` finds nothing.
- [ ] `presence.rs` and `stand_in.rs` compare no lines or text addresses to
      find a block part or a caption.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing presence and stand-in tests, unchanged (including
  `a_caption_takes_no_stand_in_from_the_lines_around_it`).

## Completion notes

*(Filled in by the session that completes the ticket.)*
