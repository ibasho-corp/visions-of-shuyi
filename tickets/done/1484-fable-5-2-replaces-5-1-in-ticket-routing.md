---
id: "1484"
title: Fable 5.2 replaces 5.1 in ticket routing, and ticket-lint refuses 5.1 in open tickets
type: infra
milestone: M0 Foundation
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1484 — Fable 5.2 replaces 5.1 in ticket routing, and ticket-lint refuses 5.1 in open tickets

## Context

The harness audit of 2026-12-13 (Anthropic's `prompt-audit` and
`harness-audit` playbooks) found that `ticket-lint` accepted only
`fable-5.1 / gpt-6-astra` for story work, though Fable 5.2 is the newest
Fable release. Six open tickets and the `story-writing` skill still
routed to 5.1. Nick: "if 5.2 is the newest release update the open
tickets with 5.2."

## Nick input

None.

## Scope

**In:**
- `tickets/README.md`'s routing table names `fable-5.2 / gpt-6-astra`.
- `ticket-lint` accepts `fable-5.2 / gpt-6-astra`; it still accepts
  `fable-5.1 / gpt-6-astra` in `done/` (the record of what a done ticket
  was routed to) and refuses it in `open/`.
- Every open ticket on `fable-5.1` moves to `fable-5.2`; the
  `story-writing` skill's recommended model too.

**Out (do not do):**
- Done tickets (history) and the accepted ADRs 0010 and 0011, which
  record the routing as it was decided.
- The other pairs (`haiku-4.5`, `sonnet-5`): not asked for.

## Acceptance criteria

- [x] `grep -rn "fable-5.1" tickets/open .claude/skills tickets/README.md`
  finds only the README's note on retired pairs.
- [x] `cargo xtask ticket-lint` passes.
- [x] A unit test accepts `fable-5.2 / gpt-6-astra` in an open ticket
  and refuses `fable-5.1 / gpt-6-astra` there.
- [x] The GDD part this changes is updated, or the ticket changes no
  game system: no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `routes_by_exact_provider_pairs_and_rejects_ambiguous_or_mismatched_models`
  covers 5.2 accepted and 5.1 refused in `open/`; a done ticket on 5.1
  is accepted.

## Completion notes

- `VALID_MODELS` names `fable-5.2 / gpt-6-astra`; a new
  `RETIRED_MODELS` list (`fable-5.1 / gpt-6-astra`) is valid only for
  tickets in `done/`.
- Six open tickets (0718, 0719, 0726, 1073, 1083, 1084), the README
  table and `story-writing`'s recommended model moved to 5.2. The skill's
  sentence on 0736's blind test still names Fable 5.1, since that test
  ran on 5.1.
- GDD: no system change.
- No deviations, no follow-up tickets.
