---
id: "1487"
title: tickets/README.md follows the dialogue pause and keeps only rules, not history
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 1487 — tickets/README.md follows the dialogue pause and keeps only rules, not history

## Context

`work-ticket` §0 has every ticket session read `tickets/README.md`. The
harness audit of 2026-12-13 (findings R4, M4, M5 and M6 of its merged
report) found one line there that contradicts a hard rule and three
passages that are history, not rules:

- **R4**, `tickets/README.md:176-177`: "Story: the agent writes every
  script; only story decisions (a beat, a new named character) go to
  him." `AGENTS.md` rule 3 paused dialogue writing on 2026-11-08 until a
  human writer is hired (ticket 0766, open): no agent writes or rewords
  script lines. The README is the only loaded text that still grants it.
- **M4**, `:31`, the `11xx` row: a changelog of engine tickets ("1101
  (the study), 1102–1118 and 1154 (the carve), 1131 (the code moves),
  …") read on every ticket.
- **M5**, `:60-61`: "In particular, game ticket 1008 recommends
  `opus-5.5 / gpt-6.1-sol`, effort `high`." 1008 is in `tickets/done/`.
- **M6**, `:63-66`: "The mapping applies to open, parked and done
  tickets. Scope, blockers, status, effort and completion dates stay
  unchanged. …": a note from ADR-0103's migration; its last sentence
  repeats `AGENTS.md`'s *Shared instructions and skills*.

## Nick input

None. R4 carries out Nick's own pause; the rest removes history.

## Scope

**In:**
- R4, proposed text (audit hunk R4a): "Story: until a human writer is
  hired (0766), no agent writes or rewords script lines (AGENTS.md rule
  3); story decisions (a beat, a new named character) go to him."
- M4, the `11xx` row, proposed text: "The game's side of Shuyi Engine,
  the open-source engine split from the game ([ADR-0063](../docs/adr/0063-an-engine-and-a-game-one-boundary-now-two-repositories-later.md),
  [`docs/engine/`](../docs/engine/README.md)): engine friction, the pin,
  the skill pack, the MCP server on the game. Engine work itself is
  ticketed in the [engine's repository](https://github.com/ibasho-corp/shuyi-engine/tree/main/tickets);
  some 11xx numbers moved there and are not reused here." Keep the fact
  the old row ends on if it still holds (check whether 1177 is still
  open; if it is, keep "Not on the Act 1 critical path, except 1177").
- M5: delete the 1008 sentence; the sentence before it stays.
- M6: delete the paragraph.

**Out (do not do):**
- The model table and its pairs, including any Fable name: ticket 1484
  (branch `t1484-fable-5-2-routing`) changes that row and adds a
  paragraph under the table. **Either order:** if 1484 has merged, keep
  its row and paragraph and delete only the 1008 sentence and the
  migration paragraph around them; if not, leave the table alone and
  1484 rebases onto this.
- `AGENTS.md` and the skills (1485, 1486, 1489, 1490, 1491, 1492).
- Moving the history anywhere: it is in the tickets themselves and
  `docs/engine/`.

## Implementation steps

1. `git fetch origin` and check whether 1484 is on `main`.
2. Make the four edits.
3. `cargo xtask gates --fast`.

## Acceptance criteria

- [x] `grep -n "writes every script\|ticket 1008\|The mapping applies"
      tickets/README.md` finds nothing.
- [x] The `11xx` row names no ticket ranges except one still-open
      ticket the reader needs (1177, if open).
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None beyond the gates (docs only).

## Completion notes

- Made the four edits to `tickets/README.md`: the story line now follows
  the dialogue pause (AGENTS.md rule 3, 0766); the `11xx` row says what
  the block is for instead of listing tickets; the ticket-1008 sentence
  and ADR-0103's migration paragraph are gone.
- 1484 had already merged, so its table row and paragraph stay.
- Deviation: 1177 is done (and so are 0449 and 0740, which it blocked),
  so the `11xx` row keeps no exception and names no ticket at all.
- GDD: no system change.

### For the Act 1 playtest (1064)

Nothing for the playtest: docs only.
