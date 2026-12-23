---
id: "1752"
title: The ROADMAP holds only what is open, and its history moves to one file
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1752 — The ROADMAP holds only what is open, and its history moves to one file

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`docs/ROADMAP.md` is 841 lines, and most of it tells finished work as if it
were pending: playtest rounds 2 to 4, the title cinematic, the engine's
split, Chapter 1's path and the whole Playdate port. Counted by ticket ids
named in each section (ranges count their two ends):

| Section | Lines | Open | Done |
| ------- | ----: | ---: | ---: |
| *Milestones*, with the prose under its table | 296 | 58 | 232 |
| *Act 1 critical path* | 325 | 107 | 238 |
| *Nick's queue* | 27 | 32 | 71 |
| *Chapter 1 critical path* (calls itself history) | 52 | 1 | 34 |
| *After Chapter 1* | 121 | 65 | 68 |

Yet tickets the Act 1 playtest (1064) waits on are named nowhere in it: 0091,
0862, 0866, 0878, 0881 and 1385, for example. 30 commits touched the
file between 2026-11-22 and the audit, because `write-ticket` sends every
Act 1 filing there; `blocks: ["1064"]` already puts a ticket on the path.

What reads the file or points into it:

- `crates/xtask/src/friction_check.rs` (`closed_blocks`): the heading
  `## Milestones` and its `| Block |` table.
- 0182 (ranked ready work): its lint will read the paragraph from
  `**Off the path**` to the next `## ` heading, and warn on a done ticket in
  bold under *Act 1 critical path*.
- 1508 (the Act 1 share) writes its answer at the top of
  *Act 1 critical path*. `tickets/README.md`, `write-ticket`, `README.md`,
  `AGENTS.md` and the `story-writing` skill name that heading.
- 1742 rewrites *Nick's queue*, and the storefront hook's reference to its
  row 10.
- Lanes by letter: `work-ticket` §1 (Lane I), `story-writing` (Lane J),
  and tickets 0534, 0719, 0726, 0755, 0756, 0757 and 0773.
- Open tickets that edit a line of the file when they are worked: 0059,
  0473, 0938, 0947, 1010, 1093, 1398, 1432 and 1757.

## Nick input

`None.` It reorders no work and answers no question of his.

## Scope

**In:**
- `docs/ROADMAP.md` cut to about 150 lines, all of it open work.
- `docs/research/roadmap-history.md`: everything taken out, word for word.
- The rule that keeps it short, in the file and in `write-ticket`.
- The places that name a lane by letter.
- The open tickets that edit a ROADMAP line this ticket removes.

**Out (do not do):**
- Changing any order, priority, blocker or ticket scope. If the old text and
  a ticket's `blocked_by` disagree, the ticket is right.
- Ordering or rewriting Nick's questions (1742, then 0184 with his answers).
  Here only answered ones leave the list.
- The Milestones table: not one character of it changes.
- Generated lists, a lint or any code (0182 owns the ranking and the lint).
- Done tickets and older research reports that mention a lane: they are the
  record.

## Implementation steps

1. **History first.** Create `docs/research/roadmap-history.md`: a line that
   says it is the ROADMAP as of this ticket, a record that is never
   updated, then the whole old file under it. Correct only the relative
   links, which now start one folder deeper (`design/…` → `../design/…`,
   `../tickets/…` → `../../tickets/…`, `research/x.md` → `x.md`).
2. **The new file**, with these headings in this order:
   - *Goal*: the first paragraph, and the Act 1 note in about five lines
     (Chapters 1 to 8 on the web and the Playdate, then one playtest, 1064).
     Then the rule: **a done ticket's line is deleted, never struck; the
     history is in `research/roadmap-history.md`.**
   - `## Milestones`: the table, copied exactly, and nothing under it.
   - `## Act 1 critical path`: how to list the path
     (`grep -l '^blocks:.*"1064"' tickets/open/*.md`, or
     `cargo xtask next-tickets` if 0182 is done; `cargo xtask act1-coverage`
     for what each chapter lacks), then one short
     paragraph per area that has open tickets, then the order between areas,
     then the `**Off the path**` paragraph last.
   - `## Nick's queue`: if 1742 is done, its section and heading unchanged;
     if not, today's rows less the answered questions.
   - `## After Act 1`: the old *After Chapter 1*, open tickets only. If 1742
     isn't done, replace "Nick's queue, row 10: 0085–0088, then 0772 with
     the writer" with the open ones, 0086 and 0772, and no row number.
3. **Areas.** Build them from the tickets, not from the old lanes: every open
   ticket that 1064 waits on belongs to one area. Walk it with a throwaway
   script: from 1064, add each open ticket that a reached one names in
   `blocked_by`, and each that names a reached one in `blocks`, until nothing
   is new. On 2026-12-22 that gave about 133 tickets:
   - **Story and writer:** 0766, 0773, 1073, 1083, 1084.
   - **Chapters 6 to 8, the act's end:** 0852–0854, 1090, 1065.
   - **The cast's art:** 0735, 0862, 0866, 0878, 0881, 1750.
   - **Battle rules, AI and forecast:** 0336, 1620, 1625–1630, 1682, 1692.
   - **What the battle shows:** 1643, 1651, 1653–1655, 1661, 1662, 1684,
     1723.
   - **Balance and its decisions:** 0074, 0079, 0082, 0084, 0332, 0333, 0534,
     0538, 0867, 0868, 0870, 0876, 1681, 1693.
   - **Map looks:** 0091, 0094, 0095, 0337, 0338, 0491, 1313, 1474, 1726.
   - **Music, ambience and map touches:** 0741, 0742, 1325–1331, 1336–1342,
     1363–1377, 1385, 1398.
   - **Elements in the chapters:** 1444, 1477, 1478, 1749.
   - **Screens, camp and the first hour:** 0606, 0847, 0860, 1074, 1081, 1082,
     1650, 1683, 1685, 1725.
   - **The newcomer mode:** 0098, 0536, 0880.
   - **Playdate:** below, with 1260, 1300 and 1746.
   - **Proof:** the bots (1633, 1634, 1638, 1706, 1743, 1744, then 0512) and the
     playtest's checklist and scope (0183, 0184, 1317).

   Run the walk again on the day: this list is a start, the walk is right. Name a ticket only where its order
   matters; a run such as 1336–1342 is one range.
   **Playdate:** the old Lanes D and E still hold open tickets (among them
   1178, 1075, 1046, 1058, 1060, 1062, 1051, 1057, 1059, 1076, 1077, 1067,
   1068, 1069). Keep all that are open, with their order.
4. Keep the `**Off the path**` paragraph's wording less its done tickets, and
   put each game ticket id in bold, but not engine numbers or "after 1064":
   0182's lint reads the bold ones (its step 6 is then done). A ticket the
   walk of step 3 reached can't stay in this paragraph.
5. **Tickets that edit a line** (the last bullet of Context): search each for
   `ROADMAP`. Keep the line it edits if the line is about open work, and
   correct the ticket's words where the line moved or went. 1432 looks for
   *Then the next friction sweep*, 1093 and 1757 for the storefront hook's
   rows, 0059 for `**0059**`.
6. **`write-ticket`**: "Add it to *Act 1 critical path* in `docs/ROADMAP.md`
   too" becomes: edit the ROADMAP only for a new area or a changed order
   between areas. In `work-ticket` §5 (*Archive the ticket*), add: delete the
   ticket's line from the ROADMAP if it has one.
7. **Lanes by letter:** in the files listed in Context, name the area instead
   ("the human writer in *Act 1 critical path*", "the balance area"). In
   0773, the paragraph it may add goes in that area.
8. Run `pwsh -File scripts/sync-agent-skills.ps1`, then `-Check`.

**Expected size:** about 1,800 changed lines, nearly all the move (841 lines into
the history, about 750 out of the ROADMAP); no code.

## Acceptance criteria

- [ ] `docs/ROADMAP.md` is at most about 170 lines, and no game ticket id
      outside the Milestones table and *Nick's queue* as 1742 wrote it is in
      `tickets/done/` (check with a short script that skips engine numbers;
      its output is in the PR body).
- [ ] Every open ticket the old file named is in the new one, or in a named
      range or area of it, or is listed in the PR body with the reason.
- [ ] `git diff` shows the Milestones table unchanged, and
      `cargo xtask friction-check` gives the same answer as before.
- [ ] `docs/research/roadmap-history.md` differs from the old file only in
      its first lines and its relative links, and those links resolve.
- [ ] `grep -rnE "Lane [A-Z]\b" .claude/skills tickets/open docs/ROADMAP.md`
      finds nothing that points into the ROADMAP.
- [ ] No open ticket asks to edit a ROADMAP line that isn't there
      (`grep -rn ROADMAP tickets/open`).
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass, `sync-agent-skills.ps1 -Check`
      included.

## Tests required

None new: no code changes. `friction_check`'s test over the repository's own
files covers the table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
