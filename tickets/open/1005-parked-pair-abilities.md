---
id: "1005"
title: "Parked: support pair abilities (dual attack / dual guard)"
type: research
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: blocked
blocked_by: [] # only Nick unparks it
nick_input: decision
completed:
---

# 1005 — Parked: pair abilities

## Context

In 0010 ([`docs/design/supports.md`](../../docs/design/supports.md)) Nick
chose a small flat Hit/Avoid bonus for supports "for now", adding that "pair
abilities might be added far in the future" (e.g. FE Awakening's dual strike
and dual guard). This ticket keeps the idea on record. **Do not start it**
until Nick asks for it.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)): one more
option for that day, the partner's element; the finished blocker removed,
and who unparks it written down.

- **What it is.** Every named character has one innate element (`magic.md`,
  *Who carries one*; built by 1441), but the support bonus is the same
  whoever the partner is. Fire Emblem's Game Boy Advance games and Path of
  Radiance give each character an affinity that shapes the support bonus.
- **How near it came.** Nick saw Path of Radiance's affinities as an example
  in `magic.md`'s Round 3, and chose that an element carries a unit's arts
  and defends it. He was not asked about supports.
- **What speaks against it.** Three of Act 1's characters share Fire, so
  those partners would feel alike; the lead picks an element per battle, so
  the lead's bonus would change with it; and it ends `supports.md`'s "No
  other stat is affected".
- **When.** Only after support bonuses are shown to the player (1709) and
  Act 1 has been played with real pairs (1073).

**Parked: only Nick unblocks this ticket, by asking for it.** The ticket it
waited for (1002) is done, so nothing else holds it; it stays
`status: blocked`, with an empty `blocked_by`, so no session picks it up
(0147 lists it among the tickets to set to `todo`: don't).

## Nick input

**Decision:** when Nick wants it, run a `00xx` decision ticket (`ask-nick`
skill) with options such as Awakening's dual strike/guard, Engage's chain
attacks and Unicorn Overlord-style assists, and how they interact with
unlimited A-ranks and the existing bonus. One option is smaller than a pair
ability: the partner's innate element adds a small effect to the support
bonus, or, simpler, at rank A a unit near its partner also resists the
partner's element, which reuses a rule players know. Offer it beside "keep
the bonus flat". Then replace this ticket with
implementation tickets.

## Scope

**In:** writing that `00xx` decision ticket when Nick revives the idea.

**Out (do not do):** any pair-ability rules or UI before Nick's decision.

## Implementation steps

1. Wait for Nick to ask for pair abilities.
2. Write the `00xx` decision ticket (`write-ticket` skill) and close this one
   as superseded.

## Acceptance criteria

- [ ] Nick asked for it, and a `00xx` decision ticket exists.

## Tests required

- None.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
