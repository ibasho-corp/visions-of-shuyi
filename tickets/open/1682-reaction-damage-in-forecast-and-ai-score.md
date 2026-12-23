---
id: "1682"
title: "A tile reaction's damage counts in the forecast's HP and in the enemy AI's score, its own side included"
type: bug
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1627"]
blocks: ["1051", "1444"]
nick_input: none
completed:
---

# 1682 — A tile reaction's damage counts in the forecast's HP and in the enemy AI's score, its own side included

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; nothing was run.

After a combat, `react_to_hits` (`crates/core/src/battle/elements.rs`) plays
each side's element: first the pair reaction with the mark on the unit hit
(`mark_hit` in `marks.rs`), then the reaction with the tile under it
(`react`). Both can hurt units, of either side: a blaze burns everyone on
the connected oil, the target included; a shock hurts everyone else on the
connected water; an overload hurts everyone around the target, a melee
attacker included. Two readers miss that damage:

1. **The forecast.** The HP each fighter would have left is the combat's
   own (`AttackPreview::plan`, read by `view` in
   `crates/ui/src/screens/battle/forecast.rs`). *Steps:* oily ground, and a
   Fire attack whose strikes would leave the target at 5 HP. *Expected:* 0 HP
   and the kill mark. *Actual:* the panel shows `5` and no kill mark, with a
   line below that says `the oil blazes, 5 each`. Then the target dies. A
   counter's reaction misleads the same way about the player's own unit.
2. **The enemy AI.** `best_attack` (`crates/core/src/ai.rs`) scores the
   strikes only (`Odds`, and an art's extra strikes). *Steps:* an enemy with
   a Lightning spell can hit a player unit in water while two of its friends
   stand in the same water, or an equal target on dry ground. *Expected:* it
   prefers the dry one. *Actual:* the shock to its friends scores as free.
   It also sees no gain when player units would be shocked.

**Why now:** 1444 gives more enemies an element and balances the battles by
this AI, and 1051 takes the AI's choices as its oracle.

## Nick input

`None.` "The forecast always shows it" is decided (`magic.md`), and enemies
should be predictable but not stupid (GDD part 3). The kill mark's place
(step 3) is the agent's starting rule: list it for 1064.

## Scope

**In:**
- One function in `core` for the damage each side's reaction would do.
- The forecast's HP-after and kill mark, for both fighters, in every skin
  that draws the panel (the shared panel and the Playdate's).
- The AI's score, for the combat and for a boss's art strikes.

**Out (do not do):**
- EXP for a kill by a reaction: 1625 (the target), 1631 (bystanders).
- The boosts of the hit itself in the AI's odds: 1627, done first.
- Never ending a move on a charged tile that would fell the mover: 1630.
- The rows of an art's extra strikes in the panel: 1626. Either order works;
  if 1626 is open, correct its *Out* line that says the kill mark leaves
  reaction damage out.
- Banning an attack that hurts its own side: it is a weight only, so a
  player can still lure an enemy into a costly cast. A unit that can attack
  always does.
- Enemies casting on tiles on purpose or using the ground: 1692.
- Weights for a root or brittle, unless they turn out to be nearly free.
- New lines or numbers in the panel for bystanders.

## Implementation steps

Expected size: about 150 production lines in `core`, 30 in `ui`, 350 of
tests. Write the two failing tests of the Context first.

1. **One source of truth.** Don't write a second copy of the reaction rules.
   Add a function that plays one side's reaction on a **copy** of the state
   and reads what each unit lost:
   - put the attacker on its `dest`, and set both fighters' HP to the values
     the caller gives;
   - call the same `mark_hit` and `react` with that side's `Hit` (its
     element, tile and first hit's damage, boosts included), before
     `remove_fallen`;
   - return `Vec<(UnitId, StatValue)>`, the HP lost per unit.
   This gets the awkward cases right by itself: a pair reaction that sets the
   tile on fire (the blaze counts once), a push into a wall, an overload's
   push before a shock.
   Return an empty list, without a copy, when the element is `None` or
   neither a pair nor a tile row matches (`pair_with`, `reacts_on`). That
   is every non-elemental attack.
2. **The forecast.** In `preview_attack_after` start from
   `plan.attacker_hp` and `plan.defender_hp`, apply the attacker's reaction,
   then the defender's, as `react_to_hits` does. A side reacts only if one of
   its strikes in the plan landed before a fall and wasn't deflected. An area
   art's one strike at the target reacts the same way, so it counts. The
   reactions of an art's **other** strikes are not followed (1626's rule: no
   chaining). Store
   the two results in `AttackPreview` (for example
   `hp_after: [StatValue; 2]`) and leave `plan` as the strikes' own numbers:
   other code reads it.
3. **The panel.** `forecast::view` reads the new field. If a fighter falls
   to a reaction and to no strike, the kill mark goes on the last strike of
   the side that set the reaction off, and no strike is dimmed. The bar and
   the number then agree with the mark. Both skins read the same view.
4. **The AI, the two fighters.** Give the odds walk (1627's shared step) the
   HP each side's reaction takes from each fighter. At the end of a branch
   where that side landed a hit, take it off, never below 0, before the
   branch adds to `dealt`, `taken` and `kill`.
5. **The AI, everyone else.** Add to `Odds` the chance that each side landed
   at least one hit (`debuffed` doesn't count kills, so it can't serve). For
   each other unit in a side's list, add
   `chance × (damage × HP lost + kill if it falls)`: plus for a unit hostile
   to the attacker, minus for one on its own side. Reuse the weights `damage`
   and `kill`.
   Each strike in `AttackOutlook::others` gets its list the same way.
6. **Cost.** The AI scores many tiles. Give the time of an enemy phase with
   three elemental casters before and after in the PR. If it grew by more
   than a tenth, copy only what a reaction reads (units, map, burning
   tiles), or keep the list for the same (target, attacker's side of it,
   element, power). The Playdate took about 1.2 s for
   14 enemies in October (1051).
7. Update the module docs of `ai.rs` (the score) and of `AttackPreview`,
   both `ai.ron` headers, and one line each in `magic.md` (*The forecast
   always shows it*) and GDD part 3 (*Choosing an attack*; the
   `content-change` skill).
8. Run `cargo xtask playtest` before and after. Record again only a win that
   no longer wins (`cargo xtask bot-wins <battle>`). A battle that leaves
   its band is reported for 1444, not tuned here.

## Acceptance criteria

- [ ] In the blaze example the panel shows 0 HP and the kill mark, and with
      sure hits and no crit the played result is the same.
- [ ] A counter that would blaze or shock the attacker shows in the
      attacker's HP-after.
- [ ] A caster with two friends in the target's water picks an equal target
      on dry ground; with two player units in the water it picks that one.
- [ ] With only the costly attack in reach, it still attacks.
- [ ] An attack where neither side has an element, or no reaction matches,
      scores the same as before (a test with the old score's numbers).
- [ ] The phase times and the bands before and after are in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`battle/tests/elements.rs`, `marks.rs`): the list for a blaze over
  connected oil, a shock, an overload next to its own attacker, steam, a
  push into a wall, and an ignite on oily ground (one blaze).
- Unit (`ai/tests.rs`): the criteria above; a target felled only by the
  reaction counts as a kill; a friend that would fall costs `kill`.
- Property: with hit 100 and crit 0, `hp_after` equals both fighters' HP
  after the attack is applied, on random maps with marks and tile states.
  Leave out what the panel doesn't follow: an art's extra strikes, a drain
  active, kegs, an Overwatch shot, and ending the move on a charged tile.
- Property: `odds_are_what_resolve_does_on_average`, widened to the two
  fighters' HP after their reactions.
- Unit (`ui`): the view's HP and kill mark for a fall by reaction. Snapshot:
  that panel in both skins.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
