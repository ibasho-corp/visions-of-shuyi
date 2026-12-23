---
id: "1742"
title: "The ask-nick skill and Nick's queue offer the questions the Act 1 playtest waits on first"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1742 — The ask-nick skill and Nick's queue offer the questions the Act 1 playtest waits on first

## Context

Many tickets on the way to the Act 1 playtest (1064) wait on an answer from
Nick, and nothing tells a session which question to bring him first:

- `.claude/skills/ask-nick/SKILL.md` says how to word a question and record
  the answer, not how to pick one.
- *Nick's queue* in `docs/ROADMAP.md` is headed "answer these first", but on
  2026-12-22 it named 32 open tickets and 71 done ones. Its first four rows
  hold no open question, and it still shows 0081, decided and built, as
  open. It never names 0091, 0094 or 1398, which do bear on the playtest.

So 0079, 0082 and 0084, filed on 2026-11-08, are still unasked, and each
holds up a ticket the playtest waits on (0332, 0867, 0868). Five earlier
reports said so (0184 names them), and so did the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The fix sat
inside 0184, which itself waits on Nick; this part needs no answer
from him, so it is split out.

One recorded number is also stale: `docs/design/terrain.md` (*Getting off
and back on a horse*) gives "Tamsin 5 → 7" for Spd +2 on foot. Her base Spd
is 6 (`sergeant` in `assets-private/content/data/characters.ron`).

## Nick input

None. The order below is a starting order from what each question holds up.
0184 shows it to Nick, and he can change it (0184 was amended to leave this
part here).

## Scope

**In:**
- Four rules in the `ask-nick` skill.
- *Nick's queue* in `docs/ROADMAP.md`, rewritten to open questions only, and
  the one reference elsewhere in that file to its "row 10".
- Tamsin's example in `terrain.md`.

**Out (do not do):**
- Asking Nick any of these questions, or recording an answer.
- The build cost of each option in the decision tickets, the facts for the
  three scope questions, and the table from answers to ticket edits (0184).
- Ranking the tickets that need no answer, and a command for it (0182).
- The rest of the ROADMAP (1752). Either order: this ticket owns the
  *Nick's queue* section; if 1752 is done, edit the section where it is now.
- The same stale Tamsin number in the GDD (1753).

## Implementation steps

1. **Skill.** Add these rules to `ask-nick`, in a section before *Format for
   each question*:
   - **Pick what to ask.** Unless Nick names the topic, offer the first
     questions of *Nick's queue* in `docs/ROADMAP.md` that are still in
     `tickets/open/`. A question the playtest (1064) doesn't wait on comes
     after them, unless Nick raises it. Point to the queue; don't copy its
     ids into the skill, where they would go stale.
   - **What each option takes.** One line under each option: *What it takes:
     small, medium or large; the playtest waits longer: yes or no.* Small is
     data only. Medium is a new rule or menu line in one ticket. Large is a
     new screen, engine work or a new ticket the playtest waits on. Say it
     in design words, never lines of code or engine tickets.
   - **Cross-check before recording.** Search `tickets/open`, `docs/design`
     and the tickets merged in the last two days for the same unit, stat or
     rule. Correct numbers a newer answer made stale. Ask Nick again only if
     the newer answer changes what he picked.
   - **One weekly queue.** Decisions and the setup steps that are ready go
     to Nick in one message, each setup step with a time estimate. An action
     of his that holds up open tickets is never left out.

   Add to *Recording the answer*: take the answered question out of *Nick's
   queue* in the same PR. Then run
   `pwsh -File scripts/sync-agent-skills.ps1`.
2. **Check the ids on the day.** For every id in step 3, look for its file
   in `tickets/open/` and drop the decided ones. Then find questions filed
   since: open tickets whose `nick_input` is `decision` or `answer-first`
   and that 1064 waits on, directly or through others (`blocked_by`, and
   `blocks` read the other way). An `answer-first` ticket that only waits
   for another ticket's decision is not a question. A throwaway script does
   it (not committed); if 0182 is done, start from its command.
3. **Queue.** Replace the section's numbered rows with these. Give each id a
   few plain words from its title, and no struck-out or done entries: the
   answers are in `docs/design/`.
   1. **What the playtest includes** (three questions, first because each
      can take tickets off the playtest): the writer hire, a date or a
      playtest without it (0766, with 0773's two questions) · whether the
      Playdate is part of the playtest or a later pass (1064) · which
      chapters' ambience and drifting effects it waits for (1398). Say that
      1325–1331 and 1363–1369 are asked before the playtest only if 1398's
      answer keeps them there.
   2. **Decisions it waits on, in this order:** 0084 · 0082 · 0079 · 0098 ·
      0095 with 0091 (both are about telling units apart on the map) ·
      0094 · 0074 · 1726 (four decisions wait on it) · 1692 (before 1444
      balances the battles) · 1725. A decision filed since goes after these.
      Then the ones the playtest doesn't wait for but that are worth an
      answer before it: 1702 (best with 1692) · 1716 · 1709 · 1711.
   3. **Questions inside build tickets it waits on,** asked when that ticket
      is worked or together: 0606, 0741, 0742, 0847, 0852, 0853,
      0854, 0860, 0870, 0876, 0878, 0881, 1062, 1074, 1075, 1081, 1082,
      1178, 1385; and, once the tickets named are done, 1083 (0766), 1444
      (1692 and its build blockers), 1474 (0337 and 0338), 1478
      (1444, 1477 and 1725).
   4. **After the playtest, or when Nick raises it:** every other open
      question, grouped by subject, ids with a few words each. Start from
      the open ids of the old rows 5 to 10 (0028 among them: no Act 1 map
      has a shop tile yet) and add the open `decision` tickets the section
      never named: about 115 on 2026-12-22, so group hard.

   Rename the heading to "Nick's queue (in this order)", drop "Design
   answers unblock most of the rules work", and add one line: an answered
   question leaves the list in the PR that records it. Keep the paragraph on
   no sign-offs after merge; in its setup list keep only open tickets.
4. **The other reference.** In *After Chapter 1*, the storefront hook says
   "Nick's queue, row 10: 0085–0088, then 0772 with the writer". 0085, 0087
   and 0088 are decided: name what is still open (0086, 0772) and no row
   number.
5. **Tamsin.** In `terrain.md`, change the example for Spd +2 on foot from
   5 → 7 to 6 → 8. Leave her Mov (7 → 5) and the *Asked with Tamsin's
   numbers* sentence, which records what Nick was shown.

Expected size: about 150–220 changed lines.

## Acceptance criteria

- [ ] `ask-nick` has the four rules, and
      `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.
- [ ] Every ticket id in *Nick's queue* is in `tickets/open/` (a short
      script over the section; paste its output in the PR).
- [ ] Every open question 1064 waits on (step 2) is in rows 1 to 3, and rows
      1 and 2 keep step 3's order.
- [ ] `grep -n "row 10" docs/ROADMAP.md` finds nothing.
- [ ] `grep -n "5 → 7" docs/design/terrain.md` finds nothing.
- [ ] No decision ticket is answered or closed by this PR.
- [ ] The ticket changes no game system (no GDD part to update).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

None (process and docs): `cargo xtask ticket-lint`, the skill loader check
and `xtask`'s own tests, which read `docs/ROADMAP.md`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
