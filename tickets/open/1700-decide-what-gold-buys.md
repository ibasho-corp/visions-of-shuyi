---
id: "1700"
title: "Decide: what gold buys: one special per town, the Elixir, and the three accessories"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1700 — Decide: what gold buys: one special per town, the Elixir, and the three accessories

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Three places where
the shops give the player little to want. Checked in the private content
(`worldmaps/act1.ron`, `data/basic_shop.ron`, `data/items.ron`) and
`crates/core/src/shop.rs`:

**Towns.** `docs/design/weapons-and-items.md` says "Unique or rare items come
from town shops, chests and rewards", but the towns' stock (the agent's
starting values) doesn't do it. Lines on sale when each town opens, against
the Preparations shop at that point, at the same prices:

| Town | Opens | Lines | Not already in Preparations |
| --- | --- | --- | --- |
| Millhaven | Ch 4 | 8 | none |
| Saltmere | Ch 5 | 18 | Speed Ring, Power Ring |
| Cairnford | Ch 6 | 9 | none |
| Ossary | Ch 7 | 8 | Focus Charm |

Two things already planned will help: forging at town Blacksmiths (1275), and
the flasks, 200 gold each, sold in Preparations from Chapter 2 (1477).

**The Elixir** restores all HP and is priced 3000. A Potion restores 20 for
300. In Act 1 most units have about 20 to 31 HP, so an Elixir heals little
more than a Potion. Saltmere's Alchemist pays full price, so selling one
brings 3000 gold; clearing a Chapter 1 to 5 story battle pays 1000 to 2000.
Three are placed: a village reward (0082 decides whether it can be reached), a
chest and a skirmish reward. Part of this is Nick's own design: only a handful
in Act 1, with more use later when HP is higher (0044), and the Alchemist's
full price is his rule (PR #385), "a way to turn loot into gold at its full
value".

**Accessories** are three, each a bare +2:

| | Bonus | Price | In play |
| --- | --- | --- | --- |
| Power Ring | Str +2 | 2000 | nearly what Steel adds (+3 might, +2 on gauntlets), with no weight or lost hit, and on top of Steel |
| Speed Ring | Spd +2 | 2000 | can win a second strike |
| Focus Charm | Dex +2 | 1500 | hit +4, crit +1; also a Chapter 3 chest's reward |

So the Power Ring suits every physical unit, the Focus Charm does almost
nothing, and nothing raises a caster's magic. No ticket covers any of this. It
does not hold up the Act 1 playtest.

## Nick input

**Decision** (`ask-nick`), three questions in one message, with the tables
above. Recompute damage with and without a ring for Chapters 4 and 5 first
(`cargo xtask matchups`, if 1698 is done).

**1. What does each town sell that Preparations doesn't?** Start with
Millhaven and Saltmere; Cairnford and Ossary can follow with their chapters.
- **A. One special each** (recommended): an ordinary-strength item that fits
  the place. *Like the armor-breaking and horse-slaying weapons in Fire
  Emblem's shops.* Bring two or three candidates per town with their numbers.
  Downside: one bot run per chapter to check the balance.
- **B. Two each:** more to look at, but more to balance, and closer to the
  "looter" he doesn't want.
- **C. Leave it** to forging and side-quest stock. Downside: the first town
  has nothing new until 1275 is built.

Limits to say: the special weapons with their own art are never sold in a
shop (his rule), so these are plain items. Skip a spear that reaches 1–2
tiles; the Fordwarden's Spear is that.

**2. What is an Elixir for in Act 1?**
- **A. Worth less gold** (recommended): it sells for a small set price, such
  as 300, so the way to profit is to drink it. Downside: an exception to his
  full-price rule. One optional number in the item data.
- **B. Treasure on purpose:** leave it. *Like the gems in the GBA Fire
  Emblems, which are there to be sold.* No cost. Downside: hardly anyone
  drinks one in Act 1.
- **C. It does more than heal:** it also gives back the uses of one spell.
  *Like the Elixirs of Final Fantasy, which restore HP and MP.* Downside:
  strong on a mage. A new effect, its text and the bots' use of it.

Whatever he picks, ask in the same breath: should the "it can't be bought
back" question, which today covers special weapons, also come up for any item
no shop he has reached sells?

**3. The three accessories.**
- **A. Retune the two now** (recommended): the Power Ring gives Str +1, or costs
  more, and the Focus Charm gives more, such as Dex +5 (hit +10). Data only.
- **B. A, and later two or three accessories that do something**, such as one
  that stops critical hits (*Fire Emblem's Iron Rune*) or one that guards
  against effective weapons (*its Delphi Shield, for fliers*). They come after 1434 has
  settled the weapon traits, so the lists don't repeat each other. Quote his
  own caution: "we shouldnt go overboard with [traits] or else we turn from
  SRPG to looter". Downside: one more thing to compare on every unit.
- **C. Leave all three** until after the playtest.

Or describe your own, for each.

## Scope

**In:**
- Record the answers in `weapons-and-items.md` (*Money and shops*,
  *Consumables*, *Accessories*) with Nick's words, every number *tunable*,
  and update the GDD: part 4 (items and shops) and part 6 (the towns' table).
- File the build ticket: the item data and its public stand-ins, the towns'
  stock, the shop rule if question 2 needs one, and a bot run of each chapter
  touched. With 3B, also file "Decide: accessories with an effect",
  `blocked_by` 1434.

**Out (do not do):**
- Changing any data here.
- Cheaper towns, a shelf of changing bargains, an Elixir for the whole army.
- When Steel or the Steel armor goes on sale (Nick's Chapter 5; 0074).
- What the shop screen shows (1696), and forging's costs (1099).

## Implementation steps

1. Read the sections above, 0082, 1275, 1434 and 1477. If any is done,
   correct the tables here first.
2. Draft the towns' candidates and check each against the weapon rules and
   0333's minimum damage.
3. Run the questions; write the docs, the GDD change and the tickets.

## Acceptance criteria

- [ ] `weapons-and-items.md` names each answered town's special with its
      numbers, and the Elixir's and accessories' rules, with Nick's words.
- [ ] A build ticket covers every change he picked.
- [ ] GDD parts 4 and 6 match.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision).

## Completion notes

*(Filled in by the session that completes the ticket.)*
