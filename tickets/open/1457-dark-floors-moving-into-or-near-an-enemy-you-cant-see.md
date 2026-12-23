---
id: "1457"
title: "Dark floors: moving into or near an enemy you can't see"
type: design-decision
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1278"]
nick_input: decision
completed:
---

# 1457 — Dark floors: moving into or near an enemy you can't see

## Context

1278 made delve floors dark (`docs/design/delves.md`, *The dark*): each
unit sees 2 tiles, units in the dark are hidden, and a side can't attack
what it can't see. Two moments of a move aren't settled by 0088, and
1278 left both as they fell out of the rules (*Claude's starting
rules*, listed in its Completion notes):

1. **A move through a hidden enemy.** The move range is worked out
   with every unit in place, as on a lit map, so a hidden enemy's tile
   is a hole in it: no unit is shown, but a tile the unit can't reach
   is a hint of where one stands.
2. **Peeking.** A move isn't made until its action is picked: while the
   action menu is open the unit stands at the end of its path and sees
   from there, so enemies near that tile show, and Cancel takes the
   move back. A player can look round a corner for free.

How other games do it:

- **Fire Emblem** (fog of war maps): the range is drawn as if the dark
  were empty; a unit whose path runs into a hidden enemy stops on the
  tile before it and its turn ends. A move that shows enemies can't be
  undone.
- **Advance Wars** (fog of war): the same stop, shown as "Trap!"; the
  unit loses its action.
- **XCOM**: moving is committed at once; a move that reveals enemies
  stops nothing, but the enemies get a free move ("scamper").

Two decided rules change what "no taking it back" costs here:

- Cancel before an action is **free and unlimited in every other battle**
  (`death-and-difficulty.md`, *Rewind*; `turn-structure.md`, *A unit's
  action*).
- A rewind goes back to any earlier action for 1 charge, and a delve gives
  **3 rewinds for each stretch of three floors** (`delves.md`, *Rewinds*).
  The player keeps what they saw. So with no Cancel, looking round a corner
  and coming back costs a rewind.

1278 is done, so this can be asked now. It is best asked before 1281 puts
delves on the world map, where players first meet dark floors.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the cost in rewinds, and an answer between free peeking and none.

## Nick input

**Decision** (ask with `ask-nick`, before building): three questions in one
message. Say in it that Cancel before an action is free in every other
battle, and that the party has 3 rewinds per three floors. If 1703's first
message (the hole, the cave-in) isn't sent yet, ask both in one sitting.

**1. What happens when a move runs into an enemy you can't see?**

- **A. The unit stops on the tile before it and its turn ends**, as in Fire
  Emblem and Advance Wars. The dark is dangerous. Downside: one unlucky
  step leaves a unit next to an enemy with its action gone.
- **B. It stops there, but may still act:** attack what it ran into, or
  wait. Kinder. Downside: walking blind costs little.
- **C. As now:** the tile is a hole in the move range. Nobody is ever
  surprised. Downside: the hole gives away where the enemy stands.
- **Or describe your own.**

**2. Can a move that shows you something be taken back?**

- **A. Always, as now.** The same rule as every other battle. Downside: a
  unit can look round every corner for free, so the dark hides little.
- **B. Cancel stays free unless the move showed a new enemy;** then the
  unit must act from where it stands, or wait. Fire Emblem's fog works this
  way. Going back costs a rewind. Downside: one exception to learn.
- **C. Never: on a dark floor every move is final** once made, as in
  XCOM. Downside: a mistyped move costs a rewind too.
- **Or describe your own.**

**3. Do fire, ice and the other element states show on tiles nobody in the
party can see?** Example: an enemy in the dark sets the grass around it on
fire.

- **A. Yes, shaded, as now.** The ground is always shown; only units hide.
  Downside: a new fire or a frozen tile tells where a hidden enemy is.
- **B. No:** a state shows once a unit of the party sees the tile. The dark
  hides more. Downside: a unit can walk toward a fire the player wasn't
  shown.
- **Or describe your own.**

*Recommendation:* 1A, 2B and 3A. *Cost:* 1A or 1B with 2B is one ticket's
work, the one described below; 1C with 2A is only the text. 3A is only the
text; 3B is a small change to what the battle screen shows, on top.

## Scope

**In:**
- The rule Nick picks, in `core` (the move command and its events), the
  battle screen's range and walk, the AI and the bots (they already see
  only what their side sees: 1278).
- If the answer differs from the free Cancel, the lines that say so in
  `death-and-difficulty.md` and `turn-structure.md`, and the GDD's Part 6
  (delves) and Part 3 where their text would now be wrong
  (`content-change` skill).

**Out (do not do):**
- Light sources (1445).

## Implementation steps

1. Ask Nick (`ask-nick`), recording the answer in `delves.md`, *The dark*.
2. Build it: the rule in `core` (`crates/core/src/battle/sight.rs`,
   the move's validation), the range the screen draws, the walk and a
   banner if the answer has one.

## Acceptance criteria

- [ ] The three answers are in `docs/design/delves.md`; with 3B, a test shows
      an unseen tile's state hidden until a unit sees it.
- [ ] If dark floors differ from the free Cancel, `death-and-difficulty.md`
      (*Rewind*) and `turn-structure.md` say so and link to `delves.md`.
- [ ] Tests show the picked behavior for a path through a hidden enemy
      and for a move that shows one.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the move through a hidden enemy; a move that shows one.
- Property: random play on dark floors stays valid.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
