---
id: "1696"
title: "Decide: the shop shows who can use an item and what it changes, offers to equip it, and repairs everything at once"
type: design-decision
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1696 — Decide: the shop shows who can use an item and what it changes, offers to equip it, and repairs everything at once

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Three shops share
one flow and one look (`ShopPicker` in `crates/ui/src/screens/shop.rs`,
`ShopScreenView` in `screens/battle/view/shop.rs`): Preparations' Shop tab,
the towns' shops and the shops on battle maps.

**Who can use it.** A line shows the item's icon, name, price and numbers.
0486 put the weapon rank and the armor's weight class on it, after Nick asked
for every number, so a player who knows the classes can work out who may use
it. The shop itself never says. A line is dimmed only when the party can't
pay. Nick has met this problem from the other side: "nobody can use the
houndmaster axe reward from ch2 in ch3" (0332), and the shop sells an Iron Axe
from Chapter 2.

**What it changes.** The Loadouts tab knows: it says "needs rank D" or "can't
use axes" (`reason_text`) and `AS 6 → 4 with Steel Sword` (`speed_line`, both
in `screens/preparations.rs`). To see it you must buy first, then leave the
shop. It matters: in the audit's model, at level 8 a Steel Spear drops
Tamsin's damage on a Hound raider from 22 to 13, because she stops striking
twice; a level or two later it is the better spear again. A purchase happens
at once, with no question, and sells back at half.

**In a town it is worse.** The world map's menu is Save, Camp and Options, so
gear bought there can't be compared or put on until the next battle's
Preparations.

**Repairs.** The Repair tab lists every worn weapon of the stock and the whole
army, one press each (`repairs` in `screens/preparations/shop.rs`). Only
weapons that used an art or an attack skill wear down, so the list is usually
short, nine or so at worst, but it comes back before every battle. Mending the
three worn-out weapons 0534 lists in the bots' army by Chapter 4 costs 630
gold, of about 7,200 earned before Chapter 5: upkeep, not a choice. Nothing warns you when a unit
goes into battle with a broken weapon in hand.

It would be welcome in the Act 1 playtest, which can run without it.

## Nick input

**Decision** (the `ask-nick` skill), three short questions in one message,
with one set of picture-look mockups of the same shop screen (private
pictures, never committed here). Each mockup highlights the same three items:
a sword several units can use, a Steel weapon that slows its user, and an axe
nobody can use.

### 1. How does the shop show who can use the highlighted item?

- **A. A row of faces.** Under the list, everyone in the army at 48×48 pixels
  (the size Nick picked in 0479). Each has a mark: better, worse or the same
  for someone who can use it, a cross for someone who can't. Many Final
  Fantasy shops mark who can equip a piece. Everyone at a glance. Downside: a
  mark says better or worse, not by how much. Cost: about 250 lines.
- **B. A side panel for one unit**, changed with the previous and next unit
  actions: Atk, Hit, AS, Def and Res, before and after. Final Fantasy
  Tactics' Fitting Room tries gear on in the shop. The full numbers.
  Downside: you page through nine units to find who benefits. Cost: about
  300 lines.
- **C. Text only:** "Used by" and the names. Smallest, and the easiest on the
  Playdate. Downside: it doesn't say whether the item is any better. Cost:
  about 80 lines.
- **Or describe your own.** "A, with B's numbers for one chosen face" is a
  fair mix.

**Recommendation:** A, plus one line of numbers for whoever holds that kind of
weapon now. In every option "can't use" must be readable without relying on a
dimmed face: a mark, and the reason in words ("can't use axes").

### 2. How do you put on what you just bought?

- **A. "Equip now?" after buying.** Who can use it, their gear before and
  after, or No. Dragon Quest shops ask this. It works in towns too. Downside:
  one more question on every purchase, so it must be easy to skip. Cost:
  about 120 lines.
- **B. Loadouts opened from the world map**, as in Preparations. Fire Emblem's
  world-map games let you manage items between battles. It fixes more than the
  shop. Downside: buying and equipping stay two screens apart. Cost: the
  biggest, perhaps 300 lines, since that screen is built around the battle
  about to start.
- **C. As now:** the next Preparations.
- **Or describe your own.** A and B can both be picked.

**Recommendation:** A now, and B as its own ticket if he wants it. On a battle
map neither applies: what a unit buys there already goes into its own free
slot.

### 3. How much of a chore is repairing?

- **A. A "Repair all" first line with the total cost**, as the vendors of
  Diablo II have. Dimmed when nothing is worn. Cost: about 100 lines.
- **B. As now**, one press for each weapon.
- **Or describe your own.**

**Recommendation:** A. Once he has answered the three, ask two small things in
a second message (the first only if he picks A):
- *When gold is short:* the line is dimmed and says what is missing
  (recommended: no surprises), or it mends the most worn first and says what
  is left.
- *A warning at Fight!*, yes or no: "Tamsin's spear is broken. Fight anyway?",
  only when a unit going into this battle has a broken weapon in hand.
  Recommended: yes. About 40 lines.

## Scope

**In:**
- The mockups, the questions, and the answers with Nick's words in
  `docs/design/weapons-and-items.md` (*The Preparations shop*, *Money and
  shops*), with a worked example each. Its sentence "Buying and repairing
  don't ask" is changed if he picks "Equip now?".
- The GDD part that describes shops and Preparations (Part 4 for the rule,
  Part 8 for the screen), through the `content-change` skill.
- Build tickets (`write-ticket`): the shop screen (1 and 2A), repairs (3), and
  Loadouts on the world map if he picks 2B.

**Out (do not do):**
- Any code.
- The "Sell how many?" box (1215), what the shops sell (1700), who can wield
  the Houndmaster's Axe (0332), forging (1275).
- Stats while choosing gear in Loadouts (1727). Either order: show him the
  same marks and numbers in both; if 1727 is answered first, use its layout.
- The Playdate's own shop paint (1067): say in the build ticket what its text
  version shows.

## Implementation steps

1. Read `screens/shop.rs`, its three users (`screens/preparations/shop.rs`,
   `screens/town.rs`, `screens/battle/shop.rs`), 0479's and 0486's Completion
   notes and `weapons-and-items.md`'s shop sections.
2. Take today's screen with `cargo shuyi frame-png`, make the mockups over it
   (the `ascii-art` skill, *Mockups for Nick*). Check that nine faces fit the
   box beside the longest item line, at 1280×720.
3. Check the game examples, then ask; record; update the GDD.
4. File the build tickets. They must say:
   - the logic goes in the shared flow once, so all three shops get it, and
     the view carries plain data the skins paint (ADR-0054);
   - who can use an item, and the numbers after, come from the same `core`
     functions Loadouts uses (`Unusable`, `BattleSetup::attack_speed`), made
     usable for the campaign's army in a town;
   - "Repair all" is one `core` function over `shop::repair`, tested for the
     exact total and for short gold. 0534's bots call it if that ticket is
     still open, but keep their own rule of mending only what is under half;
     on a battle map it ends the unit's action once;
   - no text names a key (the `keyboard-input` skill).
5. Move this ticket to `done/` in the same PR.

## Acceptance criteria

- [ ] `weapons-and-items.md` holds the three answers in Nick's words, each
      with its rule, the short-gold case and the Fight! warning included.
- [ ] A build ticket exists for each answer that changes the game, with the
      points of step 4 that apply.
- [ ] The picked look says how "can't use" reads without color or dimming.
- [ ] The GDD parts this changes are updated (`assets-private/gdd/`,
      AGENTS.md rule 11).
- [ ] No picture of the game is committed here.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name their own.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
