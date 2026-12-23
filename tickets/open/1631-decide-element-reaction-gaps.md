---
id: "1631"
title: "Decide: EXP for bystanders felled by a reaction, an action broken by an Overwatch push, and guards beside a lit keg"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1631 — Decide: EXP for bystanders felled by a reaction, an action broken by an Overwatch push, and guards beside a lit keg

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The element
rules (`docs/design/magic.md`, *An element meeting a tile*, *Powder kegs*;
tickets 1091, 1439, 1443) can now hurt and move units outside the attack
itself. Three results of that are not settled by any design document.

**What the game does today:**

- **EXP.** A cast on a tile always pays 24, however many enemies its
  reaction fells (`cast_reaction` in `crates/core/src/battle.rs`). An enemy
  *beside* the target felled by an attack's reaction, and any enemy felled
  by a keg, pays nothing. `progression.md` (*EXP formulas*) says nothing
  about reactions. Two rules there point different ways: a Shove that
  fells pays the kill's award if it is higher (Nick: "shove can give kill
  award if it kills"), while an area art such as Arrow Rain counts each
  enemy struck as its own combat (`combat-arts.md`).
- **Overwatch.** The shot comes after the enemy's move and before its
  action, and strikes with the archer's own element. Its reaction can push
  that enemy, or push or fell the unit it was about to attack. The planned
  action then goes ahead unchanged: `BattleState::act` checks it before the
  walk and never again. A swordsman pushed out of reach still hits from two
  tiles away. `combat-arts.md` (*Overwatch*) covers only the case where the
  enemy falls.
- **Guards.** An enemy's move keeps out of a lit keg's cross if any tile it
  can reach is safe. But a `Guard` or `Hold` enemy with nobody to attack
  waits on its own tile without looking (`Planner::decide` in
  `crates/core/src/ai.rs`), so one already in the cross stays and takes
  the 10.

Reach today: question 1 can come up from Chapter 1 (oil, then fire), but
only as EXP nobody was promised. Overwatch needs bow rank B, which the
first archer class can't reach (its cap is C), and only the player's units
use it. No Act 1 battle has kegs yet (1444 may add some). So this doesn't
hold up the Act 1 playtest.

**Not asked:** the attack's own *target* felled by that attack's reaction is
a kill under the existing text. That is a bug, fixed by 1625, as are two
slips on the Overwatch path (a keg the shot sets off, a shop visit).

## Nick input

**Decision** (the `ask-nick` skill): these three questions in one message.
Check the numbers against `progression.md` first.

### 1. What does a reaction pay when it fells enemies beside the target?

Example, everyone the same level: Rue casts Fire on an oily tile, and the
blaze (5 damage each) fells three weak brigands standing on the oil. One
normal kill is 60 EXP; a hit that doesn't kill is 20; a tile cast is 24.

- **A. Nothing extra.** She gets 24. Like Fire Emblem, where EXP belongs to
  the fight between two units. Simple, but the best reactions pay less than
  one sword kill, so players learn not to bother. Cost: none.
- **B. The best single kill, once.** She gets 60 (100 if a boss was among
  them): the rule already given to Shove. Rewarded, and one action can't
  run away with the levels; the second and third kill add nothing. An attack
  whose reaction fells a neighbor pays the higher of its own award and that
  kill. Cost: about 40 lines.
- **C. Every kill pays.** She gets 60 three times, nearly two levels from
  one cast. Like Disgaea, where an area attack earns EXP for each enemy it
  defeats, and like our Arrow Rain. The most exciting, but casters are the
  units best placed to do it, and Nick already found Rue snowballing (0081).
  Cost: about 50 lines.
- **Or describe your own.**

**Recommendation:** B, the rule he already chose for Shove.

Only if he picks B or C, ask next: when a keg goes off, does the unit that
lit or kicked it get the kill, even if it blows on the enemy's turn? (Kegs
don't remember who lit them today; about 30 more lines.)

### 2. An Overwatch shot pushes an enemy out of reach. What happens to its attack?

Example: a swordsman walks up to Rue. An archer on Overwatch, whose element
is Wind, shoots him, and the wind pushes him one tile back. He is now two
tiles from Rue, with a sword.

- **A. The attack is lost** if he can no longer make it; if he still can, it
  goes ahead. Like Into the Breach, where pushing an enemy can make its
  attack miss. Makes Overwatch a real way to protect someone, and the strongest
  answer for a Wind archer. Cost: about 40 lines.
- **B. The push waits** until after his attack. Like Fire Emblem Fates'
  Lunge, which moves units only after the fight. Overwatch stays only
  damage, and the push does little to help Rue. Cost: about 100 lines.
- **C. He picks again** from where he now stands, without moving: he may hit
  someone else in reach. Like XCOM, where a soldier who survives an
  overwatch shot still chooses its action afterward. Fair to both sides,
  harder to predict. Cost: about 150 lines.
- **Or describe your own.**

**Recommendation:** A; what you see on the map is what counts. In every
option, an attack on a unit that the reaction already felled is lost, and
nothing lost costs durability or a spell use (*the agent's starting rule*;
say so in the message).

### 3. A keg is lit next to a guard who has nobody to attack. Does he step away?

Example: a guard holds a doorway. Hollis kicks a keg beside him. The fuse
is three enemy actions; the blast does 10.

- **A. He steps out** to the nearest safe tile and holds there. Like
  Bomberman's computer players, who run from a bomb. Enemies look sensible,
  and a keg becomes a way to clear a doorway. He may still be caught if
  three others act before him. Cost: about 25 lines.
- **B. He stands his ground** and takes the 10. Like Fire Emblem's bosses,
  who stay on their throne whatever happens. A lit keg is sure damage on a
  guard, but he looks foolish. Cost: none, only the text.
- **C. Guards step out, bodyguards stay.** `Guard` enemies move; `Hold`
  enemies, mostly bodyguards, don't. More character, but the player can't
  tell the two apart on the map. Cost: about 25 lines.
- **Or describe your own.**

**Recommendation:** A. An enemy set never to move (`Stationary`, a boss on
a fort) stays in every option.

## Scope

**In:**
- Asking the questions and recording the answers, Nick's words quoted:
  question 1 in `docs/design/progression.md` (*EXP formulas*, with its
  class points), 2 in `docs/design/combat-arts.md` (*Overwatch*), 3 in
  `docs/design/magic.md` (*Powder kegs*).
- The GDD parts whose text would now be wrong: Part 4 (EXP awards) and Part
  5 (*Powder kegs*, Overwatch), by the `content-change` skill.
- One build ticket for the answers (`write-ticket`), unless every answer
  keeps what the game does today.
- 1477 (thrown flasks): one line saying what a flask that fells pays. If
  1477 is already done, that goes in the build ticket.

**Out (do not do):**
- Any code.
- The target's own death by its attack's reaction (1625); enemies walking
  or stepping after an attack into a blast (1630); the bots' use of kegs
  (1638).

## Implementation steps

1. Read the design sections named above and the code in Context. If 1625 or
   1630 is done, check that the "today" lines still hold.
2. Ask the three questions in one message, then the keg follow-up if needed.
3. Record the answers and update the GDD parts and 1477.
4. File the build ticket, with a failing test first for each case. It names
   1625 in `blocked_by` if that isn't done: both change `overwatch`, `act`
   and the awards. New EXP and AI rules change how battles play, so it also
   gets `blocks: ["1444"]` (which balances Act 1) unless 1444 is done.
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `progression.md`, `combat-arts.md` and `magic.md` each hold Nick's
      answer in his words and the rule with a worked example, numbers marked
      *tunable*.
- [ ] A build ticket for the answers is in `tickets/open/`, with one test
      per case, or the Completion notes say why none is needed.
- [ ] 1477 or the build ticket says what a flask that fells pays.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says why their text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build ticket names its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
