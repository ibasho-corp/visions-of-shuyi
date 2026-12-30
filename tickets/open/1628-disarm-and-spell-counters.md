---
id: "1628"
title: "Disarm takes away weapon counters and never a spell counter"
type: bug
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1628 — Disarm takes away weapon counters and never a spell counter

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Disarm
([`combat-arts.md`](../../docs/design/combat-arts.md), 0328) on a unit that
counters with a spell depends on one point of hit. `sure_disarm`
(`crates/core/src/battle/arts.rs`) drops the counter at hit 100
whatever the defender fights with; at 99, a landed Disarm leaves the
spell counter, since `fighters` takes away only a weapon.

## Nick input

None. The document disagrees with itself (its table row says "Spells still
work", its *Exact rules* say "can't counter any combat"), and this ticket
picks the table's reading as *the agent's starting rule*.

## Scope

**In:**
- Disarm takes away weapon attacks and weapon counters. A spell
  counter stays, at any hit.
- The texts that say otherwise, the GDD's Disarm line included.

**Out (do not do):**
- The forecast's struck rows (1626) and the AI's odds (1627). Either order
  works.
- How a disarmed unit looks on the map (1643).

## Implementation steps

About 15 production lines in `crates/core`, 60 of tests. Write the failing
test first.

1. `sure_disarm`: drop the counter only if the defender counters with a
   weapon (its `CombatantInput`'s weapon has a `kind`; the caller has it).
2. Texts: `ArtStatus::Disarmed`'s docs. In
   `combat-arts.md`, *Exact rules*, Disarm: "can't counter any combat"
   becomes "can't attack or counter with a weapon", as its table row says.
   The GDD's Disarm line (`assets-private/gdd/parts/05-…`, *The trickier
   ones*) says the same wrong thing: change it with the `content-change`
   skill (a private pull request and its pin file).

## Acceptance criteria

- [ ] Disarm on a unit with a spell equipped: the counter is in the
      forecast and comes at hit 100 and at hit 99. On a unit with a weapon
      equipped nothing changes.
- [ ] `combat-arts.md`, the code's docs and the GDD's Disarm
      line agree; the private pull request is linked.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the criterion above, in `battle/tests/rule_arts.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
