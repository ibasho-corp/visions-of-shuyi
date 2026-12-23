---
id: "1699"
title: "Decide: what a unit with no good attack can do: Brace, Inspire, shoving an ally, and a Heavy Blow that knocks back"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0333"]
nick_input: decision
completed:
---

# 1699 — Decide: what a unit with no good attack can do: Brace, Inspire, shoving an ally, and a Heavy Blow that knocks back

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). The skill list is
placeholder content to tune (`docs/design/progression.md`, *Skills*), so
these are open. Facts checked in `skills.ron`, `classes.ron`,
`characters.ron` and `ai.ron`:

- **Brace** (Guard, 3 uses): Def and Res +5 until his next phase. The
  Chapter 1 Guard has Def 10 + Chain Mail 4 = 14. A level 1 brigand or
  raider hits for 14 or 15, so he takes the axe's minimum of 5 with or
  without Brace. 0333 gives bows and spears minimums of 2 and 3, which Brace
  can't lower either. It helps against bosses, Steel and magic. It also
  protects nobody else: the AI scores 10 per HP it expects to deal
  (`ai.ron`), so a tougher Guard makes it pick someone softer.
- **Inspire** (the lead, 2 uses, the whole action): allies within 2 tiles get
  hit +10 and avoid +10. The audit's model of Chapters 2, 4 and 5 says the
  allies already hit 91 to 99% of the time, so five of them together gain
  under a tenth of an enemy's HP in damage. The lead's own attack is worth
  half an enemy or more. Nick counted Inspire as "something strong"
  (`combat-arts.md`), and the model says otherwise.
- **Pushes.** Only the Grappler (tier 2) shoves, and only enemies
  (`plan_push`, `crates/core/src/battle/skills.rs`); Wind pushes 1 tile. No
  unit can move an ally.
- **Heavy Blow** (Raider): might +5, one strike. No player unit has it
  before Chapter 5. Among enemies only bosses use actives, so players meet
  it first from Chapter 2's boss.

125 of the 349 unit actions in the recorded wins are Waits. That is no proof
of idle turns: bots and agents played them, and many Waits are units still
walking up.

It waits for 0333, whose minimum damage changes what Brace is worth. It does
not hold up the Act 1 playtest.

## Nick input

**Decision** (`ask-nick`), in two sittings. Show one Chapter 1 position with
numbers under each option, and a picture-look mockup where something shows on
the map. Recompute the numbers first (`cargo xtask matchups`, if 1698 is
done). Check each game claim before showing it.

**Sitting 1**

**1. What makes Brace worth using?**
- **A. Provoke** (recommended, alone): while he is braced, an enemy that can
  reach him this phase attacks him before anyone else. *Like Triangle
  Strategy's Erador.* Downside: 3 uses can hold a whole group on one wall. It
  also needs a sign on the map; the threat arrows could point at him. About
  60 lines in the AI's choice of target, plus the sign.
- **B. Hold the line:** an enemy that steps next to him must stop. *Like the
  zones of control in Battle for Wesnoth.* Downside: it takes the special
  spear's own art, Hold the Ford. Cheap: the rule exists.
- **C. Smaller scratches:** Brace also halves minimum damage, so an axe's 5
  becomes 2. Downside: still protects nobody. The smallest change.
- **D. Leave it** until after the playtest.

Say with it: **bosses who hold their tile brace too** (`combat-arts.md`,
*Enemies*). B and C would then work against the player. A changes only what
the AI attacks, so an enemy's Brace could draw green units but never the
player's. If he picks A, ask whether bosses ignore it.

**2. What makes Inspire worth the lead's turn?**
- **A. Str and Mag +2 as well** (recommended): same uses, same cost, data
  only. Its Str stays under the Commander's Rally (Str and Def +3, one use);
  if hit, avoid and Mag on top make it better than Rally, lower them.
  Downside: it overtakes the Vanguard's War Cry (Str +2, adjacent allies),
  which would need a raise later; no player unit can have it yet.
- **B. The lead can still attack after it.** Downside: an exception to the
  written rule that non-combat skills end the action, for Inspire only. Small
  to medium: the rule, the menu, the bots.
- **C. Leave it** until after the playtest.

**Sitting 2** (it can wait until after Act 1)

**3. May any unit on foot shove an adjacent ally 1 tile, as its action?**
- **A. Yes.** *Like Shove in Fire Emblem: Path of Radiance.* It pulls a
  healer out of danger or gives the slow Guard a tile. Say plainly: an ally
  who hasn't acted gains a tile of reach, and the shover gives up its attack.
  Starting limits to confirm: only onto a free, safe tile the ally can stand
  on, no uses, no EXP. About 150 lines, and every Act 1 battle is measured
  again.
- **B. No** (recommended until the playtest, since other tickets are moving
  the same bands): moving allies stays out.

**4. Does Heavy Blow push its target back 1 tile on a hit?**
- **A. Yes** (recommended). *Like the smash weapons of Fire Emblem Engage:
  one strike, and the foe is knocked back.* It fits "one strike only", and
  moves enemies into fire or off good ground. Say plainly: players first use it in
  Chapter 5 and first meet it from a boss, who would push their units. A
  blocked tile (a unit, a wall, water he can't enter) would do the usual 5
  collision damage to him and to a unit on it; nobody falls in. About 80 lines.
- **B. No:** pushing stays with Wind and the Grappler.

Or describe your own, for each.

## Scope

**In:**
- Record the answers with Nick's words: skills in `progression.md` and
  `combat-arts.md`, shoving an ally in `turn-structure.md`, the push rule
  beside *Push spells* in `magic.md`. Update the README table there and the
  GDD (parts 3, 4 and 5) through `content-change`.
- File the build tickets for what he picks, each with a bot run of Act 1's
  battles.
- **Who owns "a hit pushes the target":** this ticket decides Heavy Blow and
  what happens when the tile is taken. 1434 decides only whether a forged
  weapon can have the same push as a trait, and uses the same rule. If 1434
  was answered first, start from its rule. Add a line to 1434.

**Out (do not do):**
- Building any of it.
- Taking a blow for an ally (close to the parked 1005), carrying an ally, a
  second action for an ally, and a move of its own for each class.
- Collision damage that grows with HP, and pushes into water or kegs that do
  more.
- War Cry's numbers, and which enemies hold or come (1694).

## Implementation steps

1. Read the sections named above, 1005, 1434 and 1694, and the numbers after
   0333.
2. Make the position and the mockups; run sitting 1, then sitting 2 (or note
   that Nick put it off, and file sitting 2 as its own ticket).
3. Write the docs and the build tickets; check them against 1682 and 1694,
   which also change whom the AI attacks.

## Acceptance criteria

- [ ] The answers to questions 1 and 2 are in the design docs with Nick's
      words and an example each; 3 and 4 too, or in a ticket of their own.
- [ ] Every pick that changes the game has a build ticket.
- [ ] 1434 says who owns the push.
- [ ] The GDD parts match the answers.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
