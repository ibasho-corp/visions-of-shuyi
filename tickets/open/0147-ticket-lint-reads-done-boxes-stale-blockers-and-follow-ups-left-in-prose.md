---
id: "0147"
title: "Ticket lint reads done boxes, stale blockers and follow-ups left in prose"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 0147 — Ticket lint reads done boxes, stale blockers and follow-ups left in prose

## Context

Four things the game's ticket lint (`crates/xtask/src/tickets.rs`) doesn't
check, each found by a retro and still happening:

- **`status: blocked` after the blockers landed.** `ready` lists only
  `status: todo`, so sessions skip such a ticket. Retros and
  audits keep fixing these by hand; 0533 sat for a month.
- **Unticked boxes in a done ticket**, so the record a later session reads
  says the work wasn't done. The reverse too: a box ticked whose own line
  says it failed.
- **Follow-ups promised in prose** with no ticket (`AGENTS.md` rule 2).
- **`nick_input: none` on tickets that got Nick's input.**

The engine's lint at the pin has the first three, from engine 2023 and
2059 (both done): `check_blocked_with_done_blockers`,
`check_prose_follow_ups` (with `FOLLOW_UP_PHRASES`, `notes_units` and a
`No ticket: <why>` escape) in `crates/xtask/src/tickets.rs`, and
`check_done_boxes` in `crates/xtask/src/tickets/criteria.rs`. **Port them
with their tests**, turning `game#` ids into `engine#` ids; only the
Nick-quote warning is the game's own.

**Stale tickets today** (2026-12-22). The full audit corrected the stale
statuses it found by hand, and 1334 is done. 1004, 1005 and 1006 stay
`blocked` with an empty `blocked_by` and a written reason, because only
Nick unparks them: never set them to `todo`. An empty `blocked_by` passes
the check, as in the engine.

**Old unticked boxes.** 124 done tickets have one; reading 124 PRs isn't
worth it. The box check covers tickets `completed:` on or after
2026-12-04, and older ones are left alone.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): one cutoff date
for old boxes, the stale-blocker error first, and one current list in
place of the retros' dated ones.

## Nick input

None.

## Scope

**In:**
- **First:** an error for a ticket that is `status: blocked` when every
  `blocked_by` id is done; an engine id also has to be inside the pinned
  revision (`--check-engine`, which reads the engine). An empty
  `blocked_by` passes.
- An error for an unticked `- [ ]` box in the acceptance criteria of a
  `done/` ticket completed on or after 2026-12-04 (a named constant),
  unless the line holds a miss in the engine's form: `- [x] ~~…~~ (not
  met: why, see NNNN)`. A ticked box whose line says "✗", "not met" or
  "misses" outside that form is an error too, with the same cutoff.
- A warning for a phrase in a done ticket's completion notes that promises
  later work with no ticket id: the engine's `FOLLOW_UP_PHRASES`, plus any
  of "not done here", "must check", "will need", "no ticket", "for now",
  "follow-up", "worth a ticket" it lacks.
- A warning when a done ticket's completion notes quote Nick (`Nick, 20`)
  and its `nick_input` is `none`.
- Fix the 17 tickets completed since the cutoff that have an unticked box:
  1464, 1465, 1466, 1222, 1442, 1475, 1490, 1502, 1503, 1505, 0937, 1518,
  1530, 1441, 1539, 1334 and 1544. Tick a box where the PR shows it met;
  otherwise write the miss form.

**Out (do not do):**
- Done tickets completed before 2026-12-04.
- Changing the engine's lint, or making it a command any game can run (an
  engine step, only with Nick's OK).
- The `Parked:` marker and the size checks (0181).

**1423 first asks Nick** whether the engine ships its process tools to
games (its *Nick input*). Until he has answered, don't port anything: do the
ticket fixes (step 3), or take another ticket. If he says no, port as below.
If yes, 1423 brings the engine's checks; do only the fixes and the
Nick-quote warning here. **0188** may
move `tickets.rs` to a light crate: the port goes wherever the file is.

## Implementation steps

1. Port `check_blocked_with_done_blockers` beside `check_engine_ids`, with
   its tests. For `engine#` ids reuse what `--check-engine` reads, at
   the pin (`trpg_engine_watch::pin::Pin::git_ref`, 1766). Run it on `tickets/open`. For each ticket it names,
   read the text first: set `todo` if nothing else holds it; if only Nick
   does, empty `blocked_by` and write the reason.
2. Port `check_done_boxes` with its tests, and add the cutoff.
3. Fix the 17 tickets above, and any completed since this was written.
   Read each one's PR body (`gh pr list --state merged --search NNNN`)
   before ticking a box: never tick one to pass the lint. A criterion that
   was missed and still matters gets a ticket. So does an older one a
   retro named: 0531's, where Chapter 2's Hardcore rate moved 9.25 points
   against the 5 asked, unless a ticket already covers it.
4. Port `check_prose_follow_ups` and add the Nick-quote warning, both only
   on tickets the PR moves to `done/`.

Expected size: about 200 lines of Rust and 250 of tests, plus the ticket
fixes.

## Acceptance criteria

- [ ] A `blocked` ticket whose game blockers are all in `done/` fails, and
      so does one whose engine blocker is done and pinned (test). One with
      an empty `blocked_by` passes (test).
- [ ] A done ticket completed on 2026-12-04 with `- [ ]` and no miss form
      fails, naming the line; one completed on 2026-12-03 passes (test).
- [ ] A done ticket's "not done here" with no id warns (test).
- [ ] `cargo xtask ticket-lint` passes on `tickets/open`, and on
      `tickets/done` with the cutoff.
- [ ] 1004, 1005 and 1006 are still `blocked`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check over small ticket strings, both ways, and the cutoff
  day itself.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
