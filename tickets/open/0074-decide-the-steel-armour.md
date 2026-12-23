---
id: "0074"
title: "Decide: the Steel armour sold from Chapter 5"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["0073"]
blocks: ["1064"] # sold from Chapter 5, it moves the bands of Chapters 5 to 8; question 1 may take this off
nick_input: decision
completed:
---

# 0074 — Decide: the Steel armour

## Context

Ticket 0073 (2026-10-21) settled four armour weights (Cloth, Leather,
Chain, Plate) and a starter piece of each, all sold by the Preparations
shop from Chapter 2 (`docs/design/weapons-and-items.md`, *Armour* and
*The Preparations shop*). Nick found it odd that Iron Plate waited for
the Steel weapons, and chose: **Iron Plate from Chapter 2, a Steel Plate
later**, "maybe Steel versions of the other armour too", numbers set
later. The Steel weapons arrive at **Chapter 5** (Saltmere, 0044).

Starter pieces for comparison (all *tunable*): Linen Robe (Cloth, Res
+4, wt 0, 300), Leather Vest (Def +2 Res +2, wt 1, 400), Chain Mail (Def
+4 Res +1, wt 3, 800), Iron Plate (Def +8 Res −3, wt 6, 1500). The Steel
weapons are about +3 might and +2 weight over Iron
(`assets-private/content/data/items.ron`).

Armor can't be forged (1099, *Out*), so a Steel piece is a real upgrade
that forging won't replace. Armor sold from Chapter 5 changes how hard
Chapters 5 to 8 are, and 0852, 0853 and 0854 balance Chapters 6 to 8.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): a table of what
plate does today, a question before "how much better", and whether the
playtest waits for this at all. In the current
cast only the guard, Hollis, can wear plate, and he starts in Chain Mail.
Ticket 0333 gives every bow hit a minimum of 2 damage and every spear hit 3,
like the axe's 5 (decided in 0080). With those minimums in, damage per hit ×
strikes on him, Chain Mail → Iron Plate:

| Enemy (generic) | Ch 2, Lv 5 | Ch 3, Lv 6 | Ch 4, Lv 9 | Ch 5, Lv 13 |
| --- | --- | --- | --- | --- |
| Raider (Iron Axe) | 5×1 → **5×2** | 5×1 → **5×2** | 5×2 → 5×2 | 5×2 → 5×2 |
| Archer | 2×2 → 2×2 | 2×2 → 2×2 | 2×2 → 2×2 | 2×2 → **2×3** |
| Guard | 3×1 → 3×1 | 3×1 → 3×1 | 3×1 → **3×2** | 3×1 → **3×2** |
| Rider (also after a charge, +2 might) | 3×2 → 3×2 | 3×2 → 3×2 | 3×2 → 3×2 | 3×2 → **3×3** |

A swordsman does 0 in both. **Plate never lowers a generic enemy's damage,
and its 3 extra weight costs attack speed, so its wearer is often struck
once more.** Each spell also does 2 more. Before 0333, plate saves him at
most 3 damage a hit. Bosses are where Def still counts: Chapter 4's does 2×3
with a sword in chain and 0 in plate, and Chapter 5's about 13 a fight in
chain and 6 in plate; Chapter 2's, an axe user, does 5×1 in chain and 5×2 in
plate. So a dearer piece with only more Def would repeat the problem.

Computed from `combat.rs`'s formulas and the private content's data: his own
base stats, average growths, levels 4, 4, 5 and 6 (what the bots bring, a
guess for Chapter 5), Iron weapons for generics, and Steadfast's +2 Def in
the enemy's phase. If he is level 9 by Chapter 5, plate costs him
an extra strike only from a level 9 raider. Run it again before asking.

## Nick input

**Decision**, with the `ask-nick` skill, at most three questions per
message, with examples (Fire Emblem's Iron → Steel → Silver weapons,
Dark Souls / Elden Ring armour sets that trade weight for defense, FFT's
shop tiers of hats, armour and robes by chapter):

First message:

1. **Steel armor in the Act 1 playtest, or after it?**
   - A. **In it.** He plays Chapters 5 to 8 with the shop as it will be.
     Downside: the playtest waits for this ticket and its data ticket.
   - B. **After it.** The Chapter 5 shop sells Steel weapons and the
     starter armor. Downside: the bands of Chapters 5 to 8 are checked
     again when it lands.
   - *Recommended:* B, unless he misses better armor. Nothing in Act 1 is
     unclear without it.
2. **What does plate do that chain can't?** Show the table above. Whatever
   he picks holds for enemies in plate too (none in Act 1 so far).
   - A. **Fewer strikes taken.** Its wearer is never struck twice in a
     fight, and never strikes twice either, like Fire Emblem Fates' Wary
     Fighter skill (Hollis hardly ever does today). Softer: never struck
     more than twice, which mends only the 2 → 3 cases in the table. It can
     sit on the plate itself, or be a skill of the armored classes, which
     then helps them in chain too. Downside: a new rule to learn, and
     armored enemies get harder for his archer. *Build:* a new combat rule,
     the forecast and its text, in a build ticket of its own.
   - B. **Numbers only.** Plate as light as chain and cheaper, or chain with
     less Def. The cheapest: data only. Downside: against ordinary enemies
     plate and chain then feel the same; plate shows only against bosses.
   - C. **Leave it**, and let enemies after Act 1 hit hard enough for Def to
     count. Downside: until then the dearest armor in the shop is a trap.
   - D. Describe your own.
   - *Recommended:* A on the plate, never struck twice. It answers what the
     table shows and fits his words for plate, "nearly impenetrable def".
   - Not offered: plate that ignores the bow's and spear's minimums. It
     would change his own answer in 0080. If he brings it up, say so.

Second message, with question 2's answer in the numbers:

3. **Which weights get a Steel piece** at Chapter 5: only Plate, Plate and
   Chain (the metal ones), or all four (a better robe and leather too,
   under other names since they aren't steel)?
4. **How much better**, and what it costs: show each proposed piece's Def,
   Res, weight and price beside the starter, with the damage taken after
   0333's minimums, the wearer's attack speed, and how many of Chapter 5's
   enemies strike them twice and three times. Include a Steel Axe hit, a
   bow and a spear (at least 2 and 3 a hit, 0080), a Fire spell, a
   rider that charged and the chapter's boss.
5. The names (Steel Plate, Steel Mail, …) if they aren't obvious.

## Scope

**In:**
- The decision in `weapons-and-items.md` (*Armour* and the basic shop's
  Chapter 5 row), with Nick's words and numbers marked Nick's or
  *tunable*; the `docs/design/README.md` row.
- `write-ticket` for the data change (the pieces in `items.ron` and the
  basic shop's Chapter 5 row).
  - **In the playtest:** the data ticket has `blocks: ["1064"]` in its own
    file, with a one-line reason (never edit 1064), and this ticket keeps
    its own. The data ticket says: it lands before 0852, 0853 and 0854 are
    balanced, or whichever lands second runs the bots' bands again; the
    same with 0333.
  - **After it:** remove `blocks` from this ticket, and the data ticket has
    none.
- If he picks a new combat rule for plate, a build ticket of its own, with the bots'
  re-runs; he says whether 1064 waits for it.
- A line in 0333, if it is still open: compare Iron Plate with Chain Mail
  again once its minimums are in. If 0333 is done, make that comparison here
  from the game's own forecast (1698's matchup table, if it exists).

**Out (do not do):**
- Any code or data.
- Armour beyond Chapter 5's tier (Silver, rare pieces).

## Implementation steps

1. Read `weapons-and-items.md` (*Armour*, *Attack speed*, *Piercing*, *The
   Preparations shop*), ticket 0333, the module doc of
   `crates/core/src/combat.rs`, and the private content's `items.ron`,
   `classes.ron` and `characters.ron` (`cargo shuyi private-assets`).
2. Compute the table again with a scratch script, for every unit who can
   wear each proposed piece, the chapter bosses and charging riders
   included.
3. Ask with `ask-nick`, the proposed pieces in a table.
4. Record; write the follow-up data ticket (0321, the armor weights, and
   0443, the shop, are both done, so neither blocks it).

## Acceptance criteria

- [ ] `weapons-and-items.md` lists the Steel armour pieces with their numbers and Nick's words.
- [ ] It says what plate does that chain can't, or that Nick left it as it
      is, with his words.
- [ ] `docs/design/README.md` row added.
- [ ] A follow-up data ticket exists, with `blocks: ["1064"]` in its own file
      only if Nick wants Steel armor in the Act 1 playtest, and with the
      order against 0852 to 0854 and 0333; a new rule for plate has its own
      ticket.
- [ ] This ticket's own `blocks` matches question 1's answer.
- [ ] 0333 has the line on comparing plate with chain, or the comparison is
      in the completion notes.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11: part 4, *Armor*), or the ticket changes no game system.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (documentation).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
