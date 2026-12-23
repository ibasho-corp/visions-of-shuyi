---
id: "1435"
title: "Decide: the grinder bot's margin for each bot"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1276"]
nick_input: decision
completed:
---

# 1435 — Decide: the grinder bot's margin for each bot

## Context

Ticket 0087 (2026-11-30) decided the grinder bot
(`docs/design/playtest-bots.md`, *The grinder bot*): an army that forged
everything the rules allow plays every story battle, and may do at most
so much better than the shop-only army the bands are set for. Nick gave
the starting numbers and asked for this ticket:

> "with the min bands fixed we can make forging matter more like 20%
> easier / 2 turns faster. But its very dependent on the bot style. Like
> a hardcore bot probably already clears super fast so there's less
> wiggle room vs a casual bot that farms might easily clear 3 turns
> faster bc there's just more wiggle room. maybe another design ticket
> here"

Until this is decided, one margin applies to all three bots: at most
**20 points** more successes and at most **2 turns** faster on average.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
this waits for 1276 (the grinder bot), so Nick is asked once, with its real
numbers. 1276 doesn't wait for this: it starts with the one margin above.

## Nick input

**Decision** (`ask-nick`): the margin for Casual, Normal and Hardcore, as
player situations with numbers. Show 1276's report on Act 1's story
battles: each bot's shop-only and grinder success rates and turns, and
which battles pass the margin of today. Options such as: a
margin per bot (Casual +25 points / 3 turns, Normal +20 / 2, Hardcore +10
/ 1); a margin relative to the shop-only number (at most a quarter more
wins); turns only for Hardcore; or describe your own. Also: whether a
miss stays report-only (as 0087's starting rule) or blocks.

## Scope

**In:**
- The margins in `playtest-bots.md`, *The grinder bot*, with Nick's
  words, every number *tunable*.
- A ticket to change the targets of 1276's check, if the answer differs
  from the one margin it was built with.

**Out (do not do):**
- Building or changing the bot (1276).
- Forging's own numbers (1099, 1434).

## Implementation steps

1. Read `playtest-bots.md` (*Targets*, *What a miss does*, *The grinder
   bot*) and 1276's Completion
   notes.
2. Take the numbers from a fresh run of 1276's report; run the question with `ask-nick`.
3. Write the docs and the follow-up change, and move this ticket to
   `done/` in the same PR.

## Acceptance criteria

- [ ] `playtest-bots.md` has a margin for each bot with Nick's words.
- [ ] The follow-up ticket for 1276's targets exists, or the notes say that
      none is needed.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
