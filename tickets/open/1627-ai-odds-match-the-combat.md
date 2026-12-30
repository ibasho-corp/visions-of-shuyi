---
id: "1627"
title: "The enemy AI's attack odds count Deflect and Disarm as the combat does"
type: bug
milestone: M4 Enemy AI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1051", "1444"]
nick_input: none
completed:
---

# 1627 — The enemy AI's attack odds count Deflect and Disarm as the combat does

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

The AI scores an attack by its odds: `Odds::of` walks every hit-or-miss branch
of the combat (`Walk::strike`, end of `crates/core/src/ai.rs`). That walk is a
second copy of `combat::resolve` (`crates/core/src/combat.rs`) and has fallen
behind it in two ways:

1. **Deflect.** It never reads `reactions.deflects`. The combat turns the
   first hit on such a unit into a miss and a strike back.
2. **Disarm.** When the first hit disarms, the defender has no numbers left.
   `resolve` skips its strikes and goes on; the walk ends the whole combat
   there and loses the attacker's follow-ups.

Both need rank B arts, so they are latent until a unit has one. `if_all_hit`
(the forecast's strike list) is a third copy of the loop; it agrees with
`resolve` today. The property test `odds_are_what_resolve_does_on_average`
misses both cases, because `any_forecast` never generates them.

**Why now:** 1444's balance runs are played by this AI, and 1051 freezes
today's choices as its oracle. Both wait for this ticket.

## Nick input

`None.` The AI's documented rule (the module docs, *Attack choice*) is that
its odds play the combat out; this makes that true.

## Scope

**In:**
- One per-strike step that `resolve`, `if_all_hit` and the AI's walk share.
- The odds property test widened to Deflect, Disarm and a defender who strikes
  first.
- One function for an attack's numbers, shared by `plan_attack` and
  `fight_forecast` (step 5).

**Out (do not do):**
- New AI behavior or changed weights. Crits stay ignored in the odds.
- Any change to what a combat does, to its roll order or to `Strike` and
  `PlannedStrike` (saves and the UI read them).
- Kegs (1630 for the AI, 1638 for the bots).
- The rows of an art's extra strikes (1626). Either order works. The second one to land runs the bands
  with both in.

**Neighbor: 1092** (timed presses) also changes `resolve`. Either order
works. If 1092 is still open, update its step 4 to name the shared step in
this PR; if it is done, its press goes in the shared step.

## Implementation steps

Expected size: production lines stay about level (the shared step replaces
three copies; perhaps 40 to 70 fewer), tests about 250.

1. Write the two failing unit tests in `crates/core/src/ai/tests.rs`: a
   Deflect target, and a Disarm at hit 50 with a follow-up.
2. **The shared step.** In `combat.rs`, add a small `Copy` state (HP, strikes
   made, strikes landed, Deflects left, each `[attacker, defender]`) with
   methods to say who strikes next with which numbers (or that this side has
   none: skip), to turn a hit into a Deflect, and to land a strike (its damage
   taken off the HP). It takes the hit or miss as an answer and never rolls.
3. **The callers.** `resolve` rolls in today's exact order: the hit roll,
   then a crit roll only for a hit that wasn't deflected, then the strike
   back's own rolls. `if_all_hit` answers "hit" each time and still lists
   the strikes after a fall, with no HP change. `Walk::strike` branches on
   both answers, for the strike back too.
   Keep one difference in mind: a strike back doesn't count as landed for
   Cascade or the first-hit debuff numbers, but the battle puts an art's
   debuff on if **any** strike of the attacker hit (`tally.hits`), strike
   backs included. `Odds::debuffed` must follow the second rule.
4. **Exactness.** `CERTAIN` is 100^8, exact for 8 strikes. Two strike backs
   make up to 10 chance factors. Keep the constant: a branch rounds its hit
   chance down and gives the rest to its miss, so the total stays exact.
   Update the doc comments that promise more, and check that two equal
   attacks still tie.
5. **One set of numbers.** `plan_attack` and `fight_forecast` (`battle.rs`)
   repeat the same steps, and the second lacks three: an art's `no_counter`,
   an area art's single strike, and `sure_disarm`. `threat_forecast`, which
   the bots use, passes arts in, so a boss's Guard Break is counted with a
   counter that can't happen. Move the shared steps into one function;
   `plan_attack` calls it after its permission checks. An area art that
   can't aim from the tile gives no forecast.
6. Run `cargo xtask playtest` before and after, and give the bands of every
   battle that moved in the PR. A recorded win that no longer wins is
   recorded again (`cargo xtask bot-wins <battle>`, ADR-0130). A battle
   that leaves its band is reported there for 1444 and not tuned here.

## Acceptance criteria

- [ ] The two cases of the Context score as `resolve` plays them.
- [ ] `resolve`'s outcomes and roll order are unchanged: the existing unit
      tests of `combat/tests.rs` pass unedited (only the two properties named
      below are widened).
- [ ] `ai.rs` has no damage or Deflect logic of its own.
- [ ] For each art in the test table, `fight_forecast` and `preview_attack`
      give the same forecast from the same tile.
- [ ] The bands before and after are in the PR.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
      rule 11), or the ticket changes no game system (expected: none).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the two cases; Guard Break, Wide Swing by a doubling attacker and a
  sure Disarm through `fight_forecast`.
- Property: `any_forecast` also generates Deflects, `defender_first` and an
  `after_first_hit` with no defender; `odds_are_what_resolve_does_on_average`
  holds for them. A deflected hit takes its two hit rolls and no crit roll, so
  the scripted rolls must be built with the Deflects in mind.
- Property: `the_plan_matches_resolve_with_sure_hits` and
  `the_plan_matches_resolve_with_a_first_hit_debuff` (`combat/tests.rs`) with
  random Deflects. Both need care there: a plan with a Deflect has strike
  backs, which aren't in `strike_order`, and `attacker_all_hit` doesn't count
  Deflects, so compare those two only where they apply.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
