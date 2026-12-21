---
id: "0947"
title: "The launch runbook: dates counted back from launch day, and launch week"
type: research
milestone: M8 Release
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["0939"]
nick_input: none
completed:
---

# 0947 — The launch runbook

## Context

The research of 2026-12-20
([`docs/research/2026-12-20-ai-disclosed-steam-launches.md`](../../docs/research/2026-12-20-ai-disclosed-steam-launches.md),
*Recommendation*) found several launch-week lessons that are easy to
miss:

- **Valve's build review takes time:** Slotbound lost its launch date to
  a 13-day review plus a rejection. Submit the release build about 6
  weeks before launch.
- **Announce the date 2–4 weeks ahead:** 7 games announced only 10–20
  days before, which worked because the wishlists were already there.
- **Stability decides the score:** HUNGER fell from 77% to 69% over
  performance, and Lost Bitcoin's top negative review is about maxed-out
  GPUs. Test on a mid-range GPU and the Steam Deck before launch.
- **Patch at least weekly in the first month** (about 14 of 17; many
  daily), with patch notes as Steam news. Streamer Life Simulator 2 went
  quiet after launch and its reviews turned to "dead game".
- **Launch in the format the page promised** (Galaxy Unwritten
  promised Early Access, shipped 1.0, and drew resentment).
- **Streaming guidelines** published before launch (Librarian, One More
  Lawn).

These belong in one dated checklist counted back from the launch day
0939 sets, so the session that ships the game, and Nick, see each step
in time.

## Nick input

None. (The dates come from 0939; the runbook names which steps are
Nick's, such as pressing release.)

## Scope

**In:**
- `docs/release/launch-runbook.md`: a checklist from launch minus 6
  months to launch plus 30 days, each step with who does it (Nick or
  an agent), the ticket that holds it (0903, 0941–0946, 0901), and the
  source in the report or in Steamworks' documentation.
- A launch-week plan: crash reports watched (`docs/design/crash-reports.md`),
  a patch each day as needed, patch notes drafted for Nick to post.
- A test matrix for the release build: a mid-range GPU, an integrated
  GPU, the Steam Deck, the web build in two browsers, with the frame
  budgets of `docs/targets.md`.
- A link from `docs/ROADMAP.md`'s M8 Release row.

**Out (do not do):**
- Doing any of the steps; tickets do them.
- Posting or sending anything.

## Implementation steps

1. Read `docs/design/launch.md`, the report, `docs/targets.md`,
   `docs/design/crash-reports.md` and the M8 tickets.
2. Check Steamworks' documentation for review times and release rules
   today; note what changed since the report.
3. Write the runbook; file a ticket for any step no ticket holds
   (`write-ticket`).

## Acceptance criteria

- [ ] `docs/release/launch-runbook.md` exists, with every step dated relative to launch, its owner and its ticket.
- [ ] Each step that no ticket held has a new ticket.
- [ ] `docs/ROADMAP.md` links it.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
