---
id: "1257"
title: The friction log's empty numbers are filled, and the boundary map says when it is refreshed
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1257 — The friction log's empty numbers are filled, and the boundary map says when it is refreshed

## Context

Game ADR-0092's friction review is how the game finds engine-shaped
code. The retro of 2026-11-08 found it worked once a follow-up ticket
existed: the game adopted engine pieces within 1–2 days (#518 deleted
673 lines, and #521, #529, #549, #565 and #574 adopted theirs). Before
that, it missed things:

- **#520** extended the private RON scanner to two more file kinds,
  despite the 0509 friction row's own trigger rule. Only the boundary
  audit (#536) caught it (since fixed: 1220, on engine 2244).
- **Copies with a pending engine replacement kept growing.**
  - #534 and #556 grew `playdate_images.rs` after 1221 and engine 2245
    were filed.
  - #537 grew `report.rs` while engine 3090 was in flight.
  - #520, #535, #538 and #544 kept editing what 1180 replaces.
- **Rows slipped.** The 0760 row has no estimate, and the 0510 row has no
  estimate and no measured number.
- **The boundary map went stale.** `docs/engine/boundary.md` had no rule for
  when it is refreshed. 1233 (done) brought it up to date on 2026-11-28, and
  it still has none.

The two checks this ticket began with are 0181's: the row checker over
`docs/engine/friction.md`, and the warning on a diff into code an
`engine#`-blocked ticket replaces, both in its `cargo xtask check-pr`
(friction sweep of 2026-11-17,
[report](../../docs/research/friction-2026-11-17.md)).

Amended 2026-12-22 (full audit): 1233 is done, so its rhythm goes in the
map's own header; an adoption's removed lines are already recorded, by the
table's *Net* column (1174)
([report](../../docs/research/2026-12-22-full-audit.md)).
**Proposal for Nick:** fold what is left here into 0181 and close this
ticket.

## Nick input

None.

## Scope

**In:**
- `docs/engine/friction.md`: the empty Estimate and Measured cells of the
  0760 and 0510 rows are filled from their tickets and PRs. A number nobody
  wrote down says `not estimated`; never make one up afterwards. A `(sweep)`
  or `(area review)` row measures no change, so its `—` stays.
- `docs/engine/boundary.md`'s header says when the map is refreshed: after
  every boundary audit, and at least once per Act.

**Out (do not do):**
- The row checker and the diff warning (0181).
- A boundary audit, or a refresh of the map's rows.
- The engine-or-game verdict per part (0148's skill text).

## Implementation steps

1. For each of the two rows, read the ticket in `tickets/done/` and its PR
   (`git log --grep`), and measure what is missing with `cargo xtask
   code-lines` on the squash commit. 1220 wrote the 0510 row.
2. If 0181 is done, run its `check-pr` and fill any other row it names. Its
   checker must accept `not estimated` and the `—` of sweep and area review
   rows; if it doesn't, say so in the notes.
3. Add the sentence to `boundary.md`'s header.

## Acceptance criteria

- [ ] Every row of `docs/engine/friction.md`'s log, sweep and area review
      rows aside, has an estimate (or `not estimated`) and a measured number.
- [ ] `docs/engine/boundary.md`'s header says when the map is refreshed.
- [ ] `cargo xtask friction-check` passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates: docs only (the checker's tests are 0181's).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
