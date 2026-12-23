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

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): the share alone can look healthy while the playtest gets no closer. Measured
that day:

- 6 of the last 20 merged PRs closed a ticket that blocks 1064 (30%).
- Of the 90 blockers open on 2026-12-14, only one (1334) has closed; 89
  blockers were open on 2026-12-22. The other blockers closed in between
  were filed after 2026-12-14.
- The chapter battles 0852, 0853 and 0854 are still open.

Nothing written says how much of the work should go to Act 1 before its
playtest. `work-ticket` §1 picks the oldest ready 1064 ticket only when a
session starts with no ticket named, and most sessions start with one.
How the time is split is Nick's call: it trades the playtest's date
against the process, CI-cost and engine work that keeps sessions cheap.
The agent never answers it.

## Nick input

**Decision** (`ask-nick`, asked before anything is written). One
question: until the Act 1 playtest (1064), what share of sessions goes to
tickets that block it, and how is that counted? Show two numbers with the
question, in plain words:

- the share: how many of the last 20 merged PRs closed a ticket that blocks
  1064;
- the queue: of the blockers that were open 20 merged PRs ago, how many are
  closed now.

Offer options such as these (the session may reword or add options, but never
picks one):

- **A. No set share:** as today; sessions take what is named, and the
  oldest ready Act 1 ticket only when nothing is named.
- **B. At least half:** at least half of merged PRs close a ticket that
  blocks 1064; the rest is free for process, CI and engine work.
- **C. Act 1 first:** only 1064 blockers, plus fixes for a red `main`,
  Nick's own requests and security; everything else waits for the
  playtest.
- **D. A share of the queue as it stands:** a share (he names it) counted
  only on blockers that were already in the queue. New polish filed along
  the way is free to do, but doesn't count.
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
  critical path* in `docs/ROADMAP.md`: the share, how it is counted, as
  Nick's answer says, and what does not count against it.
- If the amended 0182's interim has landed (every "what's next" answer
  gives the Act 1 share of the last 20 merged PRs), add to that line
  the second number (how many of the blockers open 20 merged PRs ago are
  closed now) and the target from ROADMAP. If it hasn't, add a line to 0182
  saying that it reports both numbers and compares them with this paragraph.

**Out (do not do):**
- Never choose or suggest a default for Nick; with no answer the ticket
  stays open.
- No change to `work-ticket` §1's choice rule beyond the sentence above
  (0182 owns the ranking), and no lint or xtask command that measures
  the share.
- No change to 1064's own ticket or its blockers.

## Implementation steps

1. Recount both numbers at the time of asking, so Nick sees current ones.
   For the queue, list the blockers at the commit before the 20th last
   merged PR (`git grep -l '^blocks:.*"1064"' <commit> -- tickets/open`)
   and count those that are in `tickets/done/` now.
2. Ask with the question pop-up or an artifact page, as `ask-nick` says.
3. Write the ROADMAP paragraph in his terms (AGENTS.md: write decisions as
   the rule, not "Nick said").
4. Apply the 0182 sentence (either case above).

## Acceptance criteria

- [ ] Nick's answer is recorded in `docs/ROADMAP.md`, *Act 1 critical
      path*, with how the share is counted.
- [ ] 0182 (open or done) refers to that paragraph and reports both numbers.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system. (It changes none.)
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- None (a decision and docs). `cargo xtask ticket-lint` passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
