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

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the runbook is private, since it
holds unannounced dates and this repository is public; it gains the art
licenses' duties, the full game's upload and a launch-day ticket.

Three steps no ticket holds today, which the runbook must have:

- **The launch itself.** 0903 (Steam readiness) closes about 6 weeks
  before the game is on sale, so post-launch work such as 0053
  (multiplayer) would look ready in the middle of the launch.
- **The full game's upload to Steam.** 0903 documents the upload flow and
  0945 uploads the demo; nothing uploads the full game, which must be on
  Steam before Valve's build review.
- **The art licenses' duties at release.** Krishna Palacio's license
  (*Minifantasy: Raided Village*, `THIRD_PARTY_ASSETS.md`) asks for a link
  to the finished game. Only 0901 (itch.io) says so, and Steam may ship
  first.

## Nick input

None. (The dates come from 0939; the runbook names which steps are
Nick's, such as pressing release.)

## Scope

**In:**
- `assets-private/launch/launch-runbook.md`, in the private repository
  through the `content-change` skill (a private pull request and its pin
  file): a checklist from launch minus 6 months to launch plus 30 days,
  each step with who does it (Nick or an agent), the ticket that holds it
  (0903, 0941–0946, 0901), and the source in the report or in Steamworks'
  documentation. No price, date or launch plan of Nick's goes in a public
  file, a ticket or a pull request's text.
- **The launch-day ticket**, filed with `write-ticket`: Nick presses
  release, and it closes when the game is on sale. Put its number in
  0053's `blocked_by` in place of 0903.
- **A step "The full game is on Steam", before the build goes to Valve's
  review**, and a ticket for it: run 0945's upload job with the full game's
  app and depots (Windows and Linux, and macOS if Nick wants it on Steam),
  to a branch that isn't the default one. It needs 0903 (the flow and the
  `steam` feature), 0943 (the App ID), 0945 (the job) and 0936 (the
  release's macOS package). It is accepted when the run's log shows a
  build ID and Nick has installed that build from Steam. Engine#3321 plans
  a Steam publish in the engine: the ticket uses it if it is there, and
  asks for engine work only with Nick's OK.
- **A step "Asset license duties" on release day:** whichever store ships
  first, Nick sends Krishna Palacio the game's link
  (<https://krishna-palacio.itch.io/>; the agent sends nothing), once; and
  `THIRD_PARTY_ASSETS.md` is re-read for any other duty that needs an
  action at release.
- A launch-week plan: crash reports watched (`docs/design/crash-reports.md`),
  a patch each day as needed, patch notes drafted for Nick to post.
- A test matrix for the release build: a mid-range GPU, an integrated
  GPU, the Steam Deck, the web build in two browsers, with the frame
  budgets of `docs/targets.md`.
- `docs/ROADMAP.md`'s M8 Release row names the runbook's private path,
  and no date.

**Out (do not do):**
- Doing any of the steps; tickets do them.
- Posting or sending anything.

## Implementation steps

1. Read `assets-private/launch/plan.md` (0939's answers), the report, `docs/targets.md`,
   `docs/design/crash-reports.md` and the M8 tickets.
2. Check Steamworks' documentation for review times and release rules
   today; note what changed since the report.
3. Write the runbook, and open its private pull request (`content-change`).
4. File the launch-day ticket, the full game's upload ticket and a ticket
   for any other step no ticket holds (`write-ticket`); write their numbers
   in the runbook, and change 0053's `blocked_by`.

## Acceptance criteria

- [ ] `assets-private/launch/launch-runbook.md` exists, delivered with its pin file, with every step dated relative to launch, its owner and its ticket.
- [ ] Each step that no ticket held has a new ticket.
- [ ] The launch-day ticket exists (it closes when the game is on sale) and is in 0053's `blocked_by` in place of 0903.
- [ ] The runbook has the full game's upload before Valve's review, with its ticket, and the asset license duties on release day.
- [ ] `docs/ROADMAP.md` names the private path; no public file of the PR holds a price or a date from the plan.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes
