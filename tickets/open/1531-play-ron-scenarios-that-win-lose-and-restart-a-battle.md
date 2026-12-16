---
id: "1531"
title: "play.ron scenarios that win, lose and restart a battle"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1527"]
nick_input: none
completed:
---

# 1531 — `play.ron` scenarios that win, lose and restart a battle

## Context

Ticket 1527 wrote `play.ron`'s ship bar. Three of its parts need a
scenario that plays a battle to its end, and `play.ron` has none (its
three scenarios open the title, reach the first battle and pick a unit):

```
FAIL  win [SH2206]
      no scenario of play.ron ends won: add one that plays to it
FAIL  lose [SH2207]
      no scenario of play.ron ends lost: add one that plays to it
FAIL  restart [SH2208]
      no scenario of play.ron ends won or lost, to start again after: add one
```

`play.ron`'s `win` and `lose` are written (`/scene/data/outcome` is
`Victory` or `Defeat`). The bar's restart part (the engine's
`crates/cli/src/contract/verify/ship.rs`, `fn restart`) plays the first
scenario that ends lost (else won), then `ship.restart` (by default
`[act("Confirm")]`), and wants a new run: neither `win` nor `lose`
holding, and not the title on top.

## Nick input

None.

## Scope

**In:**
- A scenario that wins a battle and one that loses one, each started
  straight on a battle (`start: [(flag: "--battle", value: ...)]`), with
  the shortest steps that reach the end. The debug Quick Battle
  (`assets-test/battles/quick.ron`, one brigand in reach on turn 1) or a
  small battle of `assets-test/battles/` is the place to look first; a
  battle there made for this is fine (test files never ship, ADR-0057).
- `ship.restart` written for what the game does after a defeat (the
  `game_over` screen's rows, by actions), if Confirm alone isn't it.
- Each scenario's steps by actions only (AGENTS.md rule 7).

**Out (do not do):**
- Changing a battle's rules, balance or the story's battles to make a
  scenario shorter.
- The bar's other failing parts (1529, 1530, 1532, 1533).

## Implementation steps

1. Read `cargo shuyi verify --guide` and play the chosen battle with
   `cargo shuyi run --battle <id>` (or the MCP session) until it wins and
   until it loses; keep the steps.
2. Add the two scenarios, expecting `win` and `lose`'s values.
3. Write `restart` if needed; run `cargo shuyi verify --complete`.

About 40 lines of `play.ron`, perhaps a small test battle.

## Acceptance criteria

- [ ] `cargo shuyi verify --complete` reports `pass` for `win`, `lose`
  and `restart`.
- [ ] `cargo shuyi verify` passes with the new scenarios.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the two scenarios themselves, in `cargo shuyi verify`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
