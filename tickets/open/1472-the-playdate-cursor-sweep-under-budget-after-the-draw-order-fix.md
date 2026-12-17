---
id: "1472"
title: "The Playdate cursor sweep under budget after the engine's draw-order fix"
type: infra
milestone: M1 Engine
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1472 — The Playdate cursor sweep under budget after the engine's draw-order fix

## Context

The engine pin move of 2026-12-04 (PR #986, `81ff016f` → `0839c3e5`)
passed engine #822 (ticket 3282): the frame keeps its items in draw
order, and each item added walks back over the other layer's items
(`shuyi_ui`'s `glyph_buffer::sort::draw_position`). The bench's
Playdate `battle-cursor-sweep` went from 1,987,119 to 2,011,667
instructions in its costliest frame (frame 91), over its 2,000,000
budget; `battle-attack`'s went from 2,638,457 to 2,736,166 (already
known over, 1248). Nick chose to merge the pin with the sweep in CI's
`KNOWN_OVER` (`.github/workflows/ci.yml`, a warning, not a failure) and
fix it after (2026-12-04), as 1285 did for engine 3219.

Engine ticket 3292 (filed in ibasho-corp/shuyi-engine#836, done in
#1009) adds an item without the walk when it ranks no lower than its
layer's last, and keyed `Over` items after gizmos no longer compare each
gizmo (its callgrind: -7 to -8 % on interleaved frames, -57.6 % with
gizmos).

## Nick input

None (his choice is recorded above).

## Scope

**In:**
- ~~Move the pin past engine 3292 (`engine-change` §7, with the
  `engine-pin` skill's review and ledger section), unless an
  `engine-pin` PR already did.~~ Done by the pin move of 2026-12-17
  (`4122957e` → `c53056cb`), which passed engine #1009, 3292's fix (the
  2026-12-11 move passed only #836, its ticket): its PR's `bench` job
  has the first Playdate sweep number after engine 3292.
- If the bench's Playdate cursor sweep is under 2,000,000 with no
  warning, take `playdate/frame-instructions/battle-cursor-sweep` and
  its comment out of `KNOWN_OVER`, and turn `docs/targets.md`'s *Over
  budget* entry for it into a note of how it came back under.

**Out (do not do):**
- The other Playdate scenarios over budget (1248).
- Raising the budget or keeping the sweep in `KNOWN_OVER` if it is
  still over: write what is slow in the completion notes and a ticket
  for it instead.

## Implementation steps

1. ~~The pin move (or check the pin is past engine 3292).~~ (done by the pin move of 2026-12-17; the one of 2026-12-11 passed only the ticket)
2. Read the PR's `bench` job: the Playdate sweep's costliest frame.
3. The `ci.yml` and `docs/targets.md` changes; run the gates.

## Acceptance criteria

- [ ] CI's `bench` job passes with no `battle-cursor-sweep` warning, and
      `KNOWN_OVER` no longer names it.
- [ ] `docs/targets.md` records the numbers before and after.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- CI's `bench` job (Valgrind on Linux; it doesn't run on Windows).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
