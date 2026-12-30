---
id: "1631"
title: "Decide: the EXP for enemies a powder keg fells, and guards beside a lit keg"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1631 — Decide: the EXP for enemies a powder keg fells, and guards beside a lit keg

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). A powder keg
(`docs/design/magic.md`, *Powder kegs*; ticket 1443) can hurt units outside
an attack. Two results of that are not settled by any design document.

**What the game does today:**

- **EXP.** An enemy felled by a keg pays nothing. `progression.md` (*EXP
  formulas*) says nothing about kegs. Two rules there point different ways: a
  Shove that fells pays the kill's award if it is higher (Nick: "shove can
  give kill award if it kills"), while an area art such as Arrow Rain counts
  each enemy struck as its own combat (`combat-arts.md`). Check in the code
  what casting a spell at a keg pays by itself.
- **Guards.** An enemy's move keeps out of a lit keg's cross if any tile it
  can reach is safe. But a `Guard` or `Hold` enemy with nobody to attack
  waits on its own tile without looking (`Planner::decide` in
  `crates/core/src/ai.rs`), so one already in the cross stays and takes
  the 10.

No Act 1 battle has kegs yet (1444 may add some). So this doesn't
hold up the Act 1 playtest.

## Nick input

**Decision** (the `ask-nick` skill): these two questions in one message.
Check the numbers against `progression.md` first.

### 1. What does a keg pay when it fells enemies?

Example, everyone the same level: Rue casts Fire at a keg. Three enemy actions
later it blows, 10 damage each, and fells three weak brigands. One
normal kill is 60 EXP; a hit that doesn't kill is 20.

- **A. Nothing.** Like Fire Emblem, where EXP belongs to the fight between two
  units. Simple, but a well-timed keg pays less than one sword kill, so
  players learn not to bother. Cost: none.
- **B. The best single kill, once.** She gets 60 (100 if a boss was among
  them): the rule already given to Shove. Rewarded, and one action can't
  run away with the levels; the second and third kill add nothing. Cost:
  about 40 lines, and about 30 more so that a keg remembers who lit it (it
  goes off on the enemy's turn).
- **C. Every kill pays.** She gets 60 three times. Like Disgaea, where an area
  attack earns EXP for each enemy it defeats, and like our Arrow Rain. The
  most exciting, but casters are the units who light kegs, and Nick already
  found Rue snowballing (0081). Cost: about 80 lines.
- **Or describe your own.**

**Recommendation:** B, the rule he already chose for Shove.

### 2. A keg is lit next to a guard who has nobody to attack. Does he step away?

Example: a guard holds a doorway. Rue casts Fire at the keg beside him. The
fuse is three enemy actions; the blast does 10.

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
  class points), 2 in `docs/design/magic.md` (*Powder kegs*).
- The GDD parts whose text would now be wrong: Part 4 (EXP awards) and Part
  5 (*Powder kegs*), by the `content-change` skill.
- One build ticket for the answers (`write-ticket`), unless every answer
  keeps what the game does today.

**Out (do not do):**
- Any code.
- Enemies walking or stepping after an attack into a blast (1630); the bots'
  use of kegs (1638).

## Implementation steps

1. Read the design sections named above and the code in Context. If 1630 is
   done, check that the "today" lines still hold.
2. Ask the two questions in one message.
3. Record the answers and update the GDD parts.
4. File the build ticket, with a failing test first for each case. New EXP
   and AI rules change how battles play, so it also gets
   `blocks: ["1444"]` (which balances Act 1) unless 1444 is done.
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `progression.md` and `magic.md` each hold Nick's
      answer in his words and the rule with a worked example, numbers marked
      *tunable*.
- [ ] A build ticket for the answers is in `tickets/open/`, with one test
      per case, or the Completion notes say why none is needed.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or the PR says why their text is still right.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build ticket names its own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
