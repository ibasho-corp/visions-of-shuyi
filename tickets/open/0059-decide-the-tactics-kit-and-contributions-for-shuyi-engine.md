---
id: "0059"
title: "Decide: confirm that the grid-tactics kit is open in Shuyi Engine, and close the question"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: low
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 0059 — Decide: confirm that the grid-tactics kit is open, and close the question

## Context

This ticket asked two questions about the engine the game was split from
(`docs/engine/feasibility.md`, ADR-0063). Both have been overtaken, and what
is left is one confirmation.

- **Is the tactics kit open?** In practice, yes. The grid, paths, turns,
  history and threat code is in the public engine's `crates/core`, and the
  grid map scene and its skins are in its `crates/ui` (1114–1116, 1118 and
  1131, all done). The engine is public under MIT OR Apache-2.0, and code
  already published that way can't be called back. There is no recorded word
  of Nick's on it, only the plan's assumption.
- **Who may send code to the engine?** Outside pull requests stay closed at
  the first release (Nick, 2026-11-01, engine `docs/decisions.md`,
  D-2026-11-01.12; its `CONTRIBUTING.md` says so). Who may contribute later
  is not decided: engine ticket 1132, parked by Nick until the engine gets
  traction, asks it.

The engine's `docs/decisions.md` still lists both under *Still open*, "From
the game's ticket 0059", and `docs/ROADMAP.md` still lists 0059 as a
question.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): the two option lists are gone.
**Proposal for Nick:** close this ticket once he confirms.

## Nick input

**Decision**, one confirmation (the `ask-nick` skill). Say that it is a
licensing matter, not game design:

> The grid, movement and turn code has been public in Shuyi Engine since
> October. The game's own stats, classes, magic and enemy AI stay closed.
> Outside contributions wait for engine ticket 1132. OK to record that?

In the same question, ask his OK for the small engine pull request that
records it (step 2). If he says no to any part, record his words here, stop,
and say what it would take.

## Scope

**In:**
- Nick's confirmation, recorded in the engine's `docs/decisions.md`: his
  words, then the rule.
- That page's *Still open* list: the kit's bullet goes, and the
  contribution bullet points at engine 1132 instead of 0059.
- `docs/ROADMAP.md`: the two lines that list 0059 as an open question go.

**Out (do not do):**
- Any code, and this repository's `LICENSE`.
- Deciding who may contribute later: don't record it as closed for good.
- Moving the engine pin.

## Implementation steps

1. Ask the confirmation above.
2. With his OK, open the engine's docs-only pull request, with its engine
   ticket (needs an engine change, Nick's OK first, the `engine-change`
   skill: a decision recorded and two lines of the open-questions list).
   Engine 1132's Context names 0059 too: point it at the new record.
   Nick merges it.
3. Remove 0059 from `docs/ROADMAP.md` (search `**0059**`).

## Acceptance criteria

- [ ] Nick's confirmation is in the engine's `docs/decisions.md`, verbatim,
      with its rule.
- [ ] The engine's *Still open* list no longer names 0059, and the
      contribution question points at 1132.
- [ ] `docs/ROADMAP.md` no longer lists 0059 as open; `cargo xtask
      ticket-lint` passes.

## Tests required

None (docs only).

## Completion notes

*(Filled in by the session that completes the ticket.)*
