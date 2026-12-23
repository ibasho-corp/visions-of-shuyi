---
id: "0512"
title: "The bots play all of Act 1: the full run that certifies its battles, and the Playdate measurements"
type: feature
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0852", "0853", "0854", "1065", "1073", "1083", "1084", "1090", "0332", "0333", "0867", "0868", "0870", "0538", "1444", "1474", "1693", "1625", "1628", "1051", "1067", "1068", "1069"]
blocks: ["1064"]
nick_input: setup
completed:
---

# 0512 — The bots play all of Act 1

## Context

Nick no longer checks gameplay tickets one by one (2026-10-21); he plays
Act 1 once, in 1064. Before he does, the bots check the whole act the
way he would hit problems: every chapter played in order, as a
campaign, with the army carried from battle to battle, on the PC and on
the Playdate.

Each chapter ticket already balanced its own battle against a fresh
army (0509's `cargo shuyi autobalance`), and 1744 builds the campaign
runner: a persona plays from New Game on, by a fixed route, with the army,
losses and stock it really has, saving and loading at every place, and
reports softlocks with a seed and a record. 1744 runs it on the chapters
built by then. This ticket is the full run, once every battle is what Nick
will play:

- **Chapters 1-8 in a row** for the Casual, Normal and Hardcore bots
  (0506), judged against the bands in `docs/design/playtest-bots.md`.
- **The Playdate:** memory (1068's margin) and timing (the slowest enemy
  phase, frame times) over Act 1's biggest battles, on the device.

**Every open ticket that changes an Act 1 battle, map or enemy rule goes in
`blocked_by`.** A later one that does re-runs the affected chapter's report.
(1477, the elements' flasks, and the other element tickets come in through
1444.) So before starting, look through 1064's open blockers
(`grep -l '^blocks:.*"1064"' tickets/open/*.md`) for one this list misses.

**If 0184's question 4 is answered "web first"** (the Playdate after the Act
1 playtest): 1051, 1067, 1068 and 1069 leave `blocked_by`, the device run
goes to its own ticket (`write-ticket`), and `nick_input` becomes `none`.

1180 is done: use its engine-backed personas and `Targets`.

**Either order with 1207 and 1747** (the playtest on the engine's command):
the campaign is run by whatever command 1744 left, or 1207 moved it to.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the runner, its
report and the save check moved to 1744, and the tickets that still change
Act 1's battles were added to `blocked_by`.

## Nick input

**Setup** (a measurement, not a check): Nick sideloads the measuring
`.pdx` and pastes the Simulator console, as for 1036 and 1055.

## Scope

**In:**
- **The run:** 1744's command (`cargo xtask playtest --campaign`) from
  Chapter 1 to "Act 1 ends" (1065) for each persona, with as many campaigns
  as the time per campaign allows. Give the number, and don't call a band met
  or missed on fewer tries than the bands' own rule asks for.
- **The report**, per chapter and persona, judged against the bands, with the
  act's total time per persona. Name the game's and engine's revisions.
- **Softlocks and saves:** every finding of the runner's checks, with its seed
  and record. The world map's own proof that no node is cut off is 1499's
  test (every map's final story battle stays reachable); the run covers what
  that test can't, such as a battle nobody can win.
- **The Playdate run:** the slowest phases and frames of Act 1's
  battles in a device build (a debug entry or a bench, as 1026 and 1051
  did), plus the heap per chapter (1068's numbers).
- Fixing what the run finds is **not** in this ticket: each finding
  becomes a ticket (`write-ticket`), with `blocks: ["1064"]` when it
  would spoil the playtest.

**Out (do not do):**
- The runner, its route, its report code, the save check and the test act
  (1744). A fault in them gets a ticket, or a small fix here if the run can't
  go on without it.
- Tuning battles (the chapter tickets, or new tuning tickets).
- The newcomer bot's campaign, for the mode easier than Casual (0536).
- New bot personas, the trained bot (0507), calibrating against Nick's
  play (0508).

## Implementation steps

Expected size: a few hundred changed lines (the device bench's entry, the
docs, the tickets filed), well under 2,000. The run itself takes hours of
the PC, not of code.

1. Read `docs/playtesting.md` (1744's command, rules and report),
   `docs/design/playtest-bots.md` and 1068's measurements.
2. Run one campaign per persona first and look at the findings and the time.
   A softlock found here is filed before the long run.
3. The full run; compare each chapter with its band.
4. The Playdate run; sideload (Nick); record the numbers.
5. File tickets for the findings; put the report in the PR and
   `docs/playtesting.md`.

## Acceptance criteria

- [ ] All three personas reach "Act 1 ends", or each failure is a filed
      ticket with `blocks: ["1064"]`.
- [ ] No softlock left unfiled.
- [ ] The report names the tested revisions, covers all eight chapters, and
      was made after the last ticket in `blocked_by` landed; earlier results
      are not used as certification. If a combat, AI or battle change lands
      before the PR merges, the affected chapters are run again.
- [ ] Each chapter and persona outside its band has a filed ticket.
- [ ] Save and load at every place and chapter end gave the same game (1744's
      check reports nothing over the whole act).
- [ ] Device numbers for Act 1 (heap per chapter, slowest phase, frame
      times) are in the PR.
- [ ] The report's summary, with its date, is in `docs/playtesting.md`.
- [ ] The ticket changes no game system (no GDD part).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None for the run: it is a command, not a gate, and 1744 tests the runner.
- Unit or integration for any code the Playdate measurement adds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
