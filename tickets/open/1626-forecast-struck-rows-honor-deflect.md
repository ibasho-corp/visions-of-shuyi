---
id: "1626"
title: "The forecast's rows for an art's extra strikes honor Deflect"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 1626 — The forecast's rows for an art's extra strikes honor Deflect

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

Line Pierce strikes the unit behind the target; Wide Swing, Comet Lance and
Arrow Rain strike each unit of an area **instead of** a combat, the picked
target included. `one_strike` (`crates/core/src/battle/arts.rs`) works out
such a strike's numbers, and `preview_attack_after` takes its plain damage off
the row's HP. When the attack is played, `clash` (`battle.rs`) honors a
Deflect stance: the first hit on such a unit becomes a miss and a strike back.
So the row promises damage that never lands.

## Nick input

`None.` The rule of Deflect is decided; the forecast follows it.

## Scope

**In:**
- The right HP in every struck row when the unit struck is on Deflect.

**Out (do not do):**
- **Chaining.** Rows are worked out from the board as it stands before the
  attack. Say so in the docs of `AttackPreview`.
- The AI's odds (1627). `attack_forecast` hands the AI these same forecasts.
  Either order works; the second one to land runs `cargo xtask playtest` with
  both in.
- The title, its cinematic shots and the debug tools don't draw this panel.

## Implementation steps

Expected size: about 25 production lines in `core`, 100 of tests.

1. Write the failing test: Arrow Rain over a unit on Deflect.
2. In `preview_attack_after`, take a row's HP from
   `if_all_hit(&s.forecast, …)` rather than `before - damage`: it already
   knows a deflected strike (no HP change).
3. **Once per unit.** Only Chain Strike strikes a unit twice, and the first
   hit uses up a Deflect. If the main combat or an earlier row already struck
   a unit (it is in `left`), clear the row's deflects before step 2.

## Acceptance criteria

- [ ] A row for a unit on Deflect shows no HP lost, and agrees with what is
      played.
- [ ] No replay, bot win or combat result changes from this ticket alone.
- [ ] The ticket changes no game system: no GDD part.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`core`, `battle/tests/strikes.rs`): Arrow Rain and Line Pierce at a
  deflecting unit; Chain Strike on one, whose second hit lands.
- Property (`core`): with hit 100 and crit 0, each row's HP after equals the
  strike's `target_hp_after` when the attack is applied.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
