---
id: "1724"
title: "Decide: when the forecast shows, and whether it says why the numbers are what they are"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1724 — Decide: when the forecast shows, and whether it says why the numbers are what they are

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The attack forecast
(0480) and the side panel are the most-read parts of a battle. Three things a
player wants from them take work today:

- **Why.** The forecast replaces the side panel, so the target's terrain
  disappears just when it matters. Nothing on it says that a forest, a support
  partner or an ally's aura moved Hit or damage (`supports.md` leaves the
  look open). Nor does it show attack speed, which decides who strikes twice:
  a lead of 4, or 25% of the slower side's if that is more. In Chapter 1, 21
  of the 36 pairings of a player unit and an enemy type have a double strike
  (`stats-and-combat.md`), and no lesson or tip explains it.
- **When.** With a unit selected and the cursor on an enemy in reach, the
  panel shows the enemy's stats, not the fight. To see the fight the player
  confirms, waits for the walk, reads, then cancels back twice
  (`turn-structure.md`, *Pointing at an enemy*).
- **While moving.** With the cursor on an empty tile, the panel shows only
  that tile's terrain. The moving unit's own stats are gone, and the tile's
  movement cost is never shown. The threat arrows say who could hit the unit
  there, but not how hard.

## Nick input

**Decision** (the `ask-nick` skill), one message, three questions. Show
picture-look mockups of **one Chapter 1 fight** (a target in a forest, one
side striking twice), an image per option. First check each option's rows
against the tallest forecast (an area art with reaction lines), and the
numbers against the data.

### 1. Does the forecast say why?

- **A. Reasons under the numbers.** One dim row for each thing that changed
  this fight (`Forest: Hit −20, dmg −1`, `Aura: Hit +10`), and always a row
  with both attack speeds and a mark on the side that strikes twice
  (`AS 9 / 5  ×2`). Like Civilization VI, whose combat preview lists each
  bonus and penalty. Downside: a busy fight has more to read. About 250 lines.
- **B. On a key.** The forecast stays as it is; Unit info pressed there opens
  the full sum. Like XCOM 2's breakdown of the hit chance. Downside: a new
  player won't know to look. About 250 lines.
- **C. Attack speed and terrain only.** Two fixed rows, nothing about supports
  or auras. Downside: those stay invisible. About 100 lines.
- **D. As now.**

**Recommendation:** A, showing only what differs from a plain fight.

With any of them: **a one-time tip**, the first time a forecast has a double
strike, saying that the faster side strikes again, that it takes a lead of 4
or more, and that a heavy weapon slows a unit? It would work like the weapon
kinds tip (0489). Recommended: yes, at Full. About 40 lines.

### 2. Does the forecast show before the unit walks?

- **A. The full forecast as soon as the cursor points at an enemy in reach.**
  Confirm still walks there and asks as today. Like Fire Emblem Heroes, which
  shows the forecast while you drag a unit onto a foe. Downside: the enemy's
  full stats then need Unit info, and left / right can't swap the weapon yet,
  because those keys move the cursor. About 150 lines.
- **B. A short version:** the enemy's stats stay, with two rows on top (`You
  11 dmg, 84` / `Back 6 dmg, 67`). Downside: a second layout to learn. About
  120 lines.
- **C. As A, and Confirm attacks at once.** Fastest. Downside: one press from
  a mistake, and it undoes his 0430 answer (the forecast opens after the walk).
- **D. As now.**

**Recommendation:** A: the same picture in the same place, and the second
Confirm still protects him.

### 3. What does the panel show while a unit is being moved?

- **A. The moving unit's own block**, with Defense and Avoid as they would be
  on that tile. About 80 lines.
- **B. A, and a row for each enemy whose arrow points there** (`Archer 5 dmg,
  73`). It lists who *could* hit the unit, as the arrows do; no order and no
  claim that they will. Like Into the Breach, which keeps the numbers a choice
  needs on the board. Downside: up to a dozen rows on a crowded tile. About
  200 lines.
- **C. B, with a total** (`if all hit: HP 21 → 4`). Say plainly: this comes
  near seeing the enemy's turn ahead, which he rejected.
- **D. As now.**

In A, B and C the terrain block also gives the tile's movement cost for this
unit (`Forest  Mov 2`); it can be had alone with D.

**Recommendation:** B, with the movement cost.

**Or describe your own**, for each.

## Scope

**In:**
- The mockups, the three questions and his answers.
- Recording them: question 1 and 3 in `docs/design/look-and-feel.md` (*Attack
  forecast*, *Side panel*), question 2 in `turn-structure.md` (*Pointing at an
  enemy*), the tip in `tutorial.md`; the table in `docs/design/README.md`;
  GDD part 8 (*Pointing at an enemy or an ally*, *The side panel*, *The attack
  forecast*) and part 3 (*Pointing at an enemy*, *The forecast and the side
  panel*), and part 6 (*The tutorial*) for the tip.
- Filing the build tickets with `write-ticket`, at most one per question. The
  tip goes with question 1.

**Out (do not do):**
- Building anything.
- The tile's element state, a unit's mark and the gauge (1723); reaction
  damage in the forecast's HP (1682); how arrows and ranges are drawn (1716);
  where a player looks up a stat's meaning (1728).

## Implementation steps

1. Read the design sections above and 0428, 0430 and 0480 in `tickets/done/`
   for what he already saw and turned down.
2. Make the mockups from a real `cargo shuyi frame-png` picture (`ascii-art`
   skill, *Mockups for Nick*); keep them out of this repository (ADR-0146).
3. Ask. If he picks reasons, ask nothing more about which: every modifier that
   applies gets a row.
4. Record and file. What the build tickets must say:
   - Reasons: `core`'s `AttackPreview` reports the parts it already adds up
     (terrain, support, aura, skill, broken weapon, each side's attack speed);
     the UI never recomputes them.
   - Pointing: build the existing preview from the destination and
     `aimed_options` (`battle/attack.rs`), kept per target and tile, with the frame time measured.
   - Enemy rows: which of an enemy's weapons and spells the row uses is a
     starting rule, to be named; previews are kept per tile.
   - The Playdate's window is small: say what it leaves out.

## Acceptance criteria

- [ ] Nick's words and the rules from them are in the design files named.
- [ ] A build ticket exists for each thing he picked, with its real size, and
      none for what he left as it is.
- [ ] The GDD's parts are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] `cargo xtask ticket-lint` and the gates in the `run-gates` skill pass.

## Tests required

- None: no code. The build tickets name theirs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
