---
id: "1646"
title: "Move the event, error and command types and the shop out of core's 4,346-line battle.rs"
type: infra
milestone: M2 Core rules
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1627"]
nick_input: none
completed:
---

# 1646 — Move the event, error and command types and the shop out of core's 4,346-line `battle.rs`

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`crates/core/src/battle.rs` is 4,346 lines. 1510 moved its rules prose to
the code it describes and left splitting the code out; 1399 (the battle
screen's files) excludes this file by name. About ten open tickets edit it (1092,
1094, 1096, 1098, 1477, 1625, 1628, 1642 and more), and each session reads
thousands of lines to change a few. The parts that move without touching any logic:

| Part | Lines, about |
| ---- | ------------ |
| `Event` | 560 |
| `CommandError`, its `From<MoveError>`, `Display`, `Error` | 390 |
| `UnitAction`, `CastTarget`, `ShopTxn`, `SellFrom`, `Destination`, `Command` and its `impl`, `PendingMove`, with the rules in their docs | 370 |
| The shop: `Till`, `plan_shop`, `visit_shop` | 190 |
| The bots' planning functions: `threat_forecast`, `threat_techniques`, `THREAT_FORECAST_REACH`, `reseed_luck`, `drop_pending_reinforcements`, `impl Determinize` | 110 |

Together about 1,600 lines, which leaves `battle.rs` near 2,750, under the
3,000 past which `cargo xtask code-lines` warns when a change grows a file.
`cargo xtask pr-size` counts a moved block **once**, so this fits one PR.

It waits for 1627, which rewrites how `battle.rs` builds an attack's
numbers.

## Nick input

`None.`

## Scope

**In:** the moves in the table, each type with its docs, and `pub use` so
that every path stays what it is (`crate::battle::Event`,
`trpg_core::Event`).

**Out (do not do):**
- Any change of behavior, of a name, of an event's or variant's order, or of
  a public path. Saves and records are written from these types, so their
  serde attributes move untouched.
- Splitting the checks (`validate`, the `check_*` and `plan_*` functions)
  and the turn flow (`end_phase`, `judge`, `finish`). If `battle.rs` is
  still over 3,000 lines at the end, file that as its own ticket.
- Editing tests, except a `use` line that a test module needs because
  `use super::*` no longer brings a name in. No snapshot changes.
- The UI's battle files (1399).

**Neighbors.** Either order works with every ticket that edits this file:
the open ones name functions, not places. It is cheapest before 1092, 1094
and 1096 start. Begin when no open pull request changes `battle.rs`
(`gh pr list --json number,files`), since each move conflicts with any edit
of the lines moved.

## Implementation steps

One commit per move, each building on its own (`cargo check -p trpg-core
--all-targets`):

1. `battle/event.rs`: `Event`.
2. `battle/error.rs`: `CommandError` with its impls and
   `fmt_skill_error`.
3. `battle/command.rs`: the command types.
4. `battle/till.rs`: `Till`, and an `impl BattleState` with `plan_shop` and
   `visit_shop`. Not `battle/shop.rs`: `battle.rs` already imports
   `crate::shop` under that name. `Step` holds a `Box<Till>` and
   `battle.rs` calls both functions, so those become `pub(super)`.
5. `battle/planning.rs`: the bots' functions, with a head saying they are
   for the playtest bots only (ADR-0033).
6. In `battle.rs`: the `mod` and `pub use` lines beside the present ones at
   the end of the file, the imports that are now unused removed, and the
   head's *Where each rule is* list naming the new files. Doc links that
   used a name in scope may need a path; `cargo doc -p trpg-core --no-deps`
   shows them.
7. Check that nothing but places changed: `git diff --color-moved=blocks
   --color-moved-ws=allow-indentation-change origin/main...` shows only
   `mod`, `use`, visibility and head lines as new.

## Acceptance criteria

- [ ] `battle.rs` holds none of the parts in the table and is under 3,000
      lines (`wc -l`).
- [ ] `crates/core/src/lib.rs`'s `pub use battle::{…}` is unchanged, and no
      other crate changes.
- [ ] No test or snapshot changes besides `use` lines; the recorded wins
      still replay (`cargo test -p trpg-bots`).
- [ ] `cargo xtask pr-size` is under 3,000.
- [ ] The ticket changes no game system, so no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- No new ones: the core, bots and content tests pass as they are.
- If CI's `mutants (diff)` job names a survivor in a moved line, it was
  there before: add the missing test if it is small, or file it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
