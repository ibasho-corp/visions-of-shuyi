---
id: "1508"
title: ROADMAP states the intended Act 1 share until 1064
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1508 — ROADMAP states the intended Act 1 share until 1064

## Context

Filed by the retro of PRs #958–#1026
([`docs/research/retro-2026-12-14-prs-958-1026.md`](../../docs/research/retro-2026-12-14-prs-958-1026.md),
§2 *Headline*, §3 and §6, *ROADMAP Act 1 split*), bucket *Act 1 focus*.
Its siblings there are the amended 0182 (what's next lists the oldest
ready `nick_input: none` 1064 tickets first) and 0184 (ask-nick offers
the queue's head first). The other buckets' tickets are 1502–1507 and
1509.

What the retro measured (from `git` and `gh`):

- Before #994 merged (12-05), 11 or 12 of 35 PRs moved Act 1 forward
  (31–34%). After it, 5 of 29 did (17%), and 2 of those 5 were
  decisions, not builds. The last 14 PRs (#1013–#1026) include no Act 1
  work.
- About 53–55% of the window's PRs were process or engine work the agent
  chose, not Act 1 work. (#1013, #1014 and #1018 applied Nick's own
  decisions and are not counted in that share.)
- The open tickets that block the Act 1 playtest (1064) went from 94 to
  90 over the window; it was 87 when #994 merged. 90 today:
  `grep -l '^blocks:.*"1064"' tickets/open/*.md | wc -l`.
- 18 of those blockers are ready and need nothing from Nick.

Nothing written says how much of the work should go to Act 1 before its
playtest. `work-ticket` §1 picks the oldest ready 1064 ticket only when a
session starts with no ticket named, and most sessions start with one.
How the time is split is Nick's call: it trades the playtest's date
against the process, CI-cost and engine work that keeps sessions cheap.
The agent never answers it.

## Nick input

**Decision** (`ask-nick`, asked before anything is written). One
question: until the Act 1 playtest (1064), what share of sessions goes to
tickets that block it? Show the numbers above in plain words, and offer
options such as these (the session may reword or add options, but never
picks one):

- **A. No set share:** as today; sessions take what is named, and the
  oldest ready Act 1 ticket only when nothing is named.
- **B. At least half:** at least half of merged PRs close a ticket that
  blocks 1064; the rest is free for process, CI and engine work.
- **C. Act 1 first:** only 1064 blockers, plus fixes for a red `main`,
  Nick's own requests and security; everything else waits for the
  playtest.
- **Or describe your own** (a different share, a share per week, or a
  share by kind of work).

The answer is a planning rule, not a game system: it goes in
`docs/ROADMAP.md`, not in `docs/design/` or the GDD.

## Scope

**In:**
- Ask Nick the one question above with the `ask-nick` skill's format
  (its examples from real games don't apply: use the measured numbers
  instead).
- Write his answer as one short paragraph near the top of *Act 1
  critical path* in `docs/ROADMAP.md`: the share, how it is counted
  (merged PRs that close a ticket with `blocks: ["1064"]`, out of all
  merged PRs, over the last 20), and what does not count against it.
- If the amended 0182's interim has landed (every "what's next" answer
  gives the Act 1 share of the last 20 merged PRs), add to that line
  the target from ROADMAP, in the same sentence. If it hasn't, add a
  line to 0182 saying its share is compared with this paragraph.

**Out (do not do):**
- Never choose or suggest a default for Nick; with no answer the ticket
  stays open.
- No change to `work-ticket` §1's choice rule beyond the sentence above
  (0182 owns the ranking), and no lint or xtask command that measures
  the share.
- No change to 1064's own ticket or its blockers.

## Implementation steps

1. Recount the numbers above at the time of asking (the share of the
   last 20 merged PRs and the 1064 blocker count) so Nick sees current
   ones.
2. Ask with the question pop-up or an artifact page, as `ask-nick` says.
3. Write the ROADMAP paragraph in his terms (AGENTS.md: write decisions as
   the rule, not "Nick said").
4. Apply the 0182 sentence (either case above).

## Acceptance criteria

- [ ] Nick's answer is recorded in `docs/ROADMAP.md`, *Act 1 critical
      path*, with how the share is counted.
- [ ] 0182 (open or done) refers to that paragraph.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision and docs). `cargo xtask ticket-lint` passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
