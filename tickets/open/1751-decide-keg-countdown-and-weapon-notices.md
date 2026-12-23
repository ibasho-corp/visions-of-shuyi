---
id: "1751"
title: "Decide: how the battle shows a lit keg's countdown, and that a weapon broke"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1751 — Decide: how the battle shows a lit keg's countdown, and that a weapon broke

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code. The rules report two things that the battle screen never tells the
player:

1. **A lit keg's countdown.** A lit powder keg blows up after 3 enemy actions
   (`docs/design/magic.md`, *Powder kegs*; `assets/data/elements.ron`,
   `keg`), for 10 damage to each unit in its cross. The core sends
   `KegLit`, `KegFuse` and `KegKicked`; nothing in `crates/ui` reads them.
   The scene only knows lit or unlit (`map_view::scene::keg`). So the blast's
   tiles are tinted, but **how many actions are left is shown nowhere**, the
   picture look draws the same barrel lit or not, a kicked keg jumps to its
   new tile, and no text says what a keg does. Planning around the count is
   the point of the mechanic.
2. **A weapon breaking** (`Event::ItemBroke`). At 0 durability a weapon has
   half might and −20 hit and can't use Combat Arts until it is repaired
   (`docs/design/weapons-and-items.md`, *Durability*). The player finds out
   from the word `broken` in the next forecast or a list.

The third silent event the audit found, a **new weapon rank**
(`WeaponRankUp`), isn't asked here: 1683 builds it, as a line in the class
page after the fight.

No Act 1 battle has a keg yet. 1444 may place some, and that part alone
waits for the keg build ticket this one files. Nothing here holds up the Act 1 playtest.

## Nick input

**Decision** (`ask-nick`), one message, three questions, each on picture-look
mockups made from real `frame-png` pictures: the test battle `test_kegs` with
a keg lit, and a Chapter 1 fight. Check each game example before sending.

### 1. How do you see how long a lit keg has left?

Example: Hollis kicks a keg toward two brigands. It goes off after 3 enemy
actions, so who moves next matters.

- **A. A number on the keg**, 3, 2, 1, changing as each enemy finishes. Like
  the Doom counter over a character's head in several Final Fantasy games.
  Exact at a glance. Downside: one more small number on the map, near the HP
  bars. About 80 lines.
- **B. No number on the map:** the keg flashes faster as it runs out, and the
  side panel says the count when the cursor is on it. Like Bomberman's bombs,
  which pulse and never show a number. Cleaner. Downside: you have to stop on
  the keg to plan, and "faster" is hard to read on a turn-based map. About 80
  lines.
- **C. Both:** the number, and the blast's tiles get stronger on the last
  count. Downside: the busiest. About 110 lines.
- **Or describe your own.**

**Recommendation:** A. The count is what you plan with.

### 2. How does a lit keg look different from an unlit one?

- **A. A small flame or spark on the barrel**, from an animated sheet we
  already own. Downside: it can be taken for a burning tile. About 40 lines,
  no new art if a sheet fits.
- **B. Only the number and the tinted tiles.** Nothing to build. Downside: the
  barrel itself never looks dangerous.
- **C. A different barrel** from the bought tiles for a lit one. Downside: a
  swapped barrel says "different", not "burning". Data only, if one fits.
- **Or describe your own.**

**Recommendation:** A, if the mockup reads at the game's size; else B.

### 3. How are you told that your weapon broke?

Example: the lead's art spends his Iron Sword's last durability.

- **A. A short page after the fight**, in the same row of pages as EXP and
  level-ups: `Iron Sword broke`. The GBA Fire Emblems stop on a small box
  when a weapon breaks. Can't be missed. Downside: one more Confirm. About 60
  lines.
- **B. A line on the map** at the unit, which fades by itself. Doesn't stop
  play. Downside: easy to miss when much is happening. About 60 lines.
- **C. As now.** Downside: the next fight is the first to tell you.
- **Or describe your own.**

**Recommendation:** A. It happens rarely, and it changes what the unit can do.

**Tell him with it** (the agent's starting rules, his to veto): an enemy's
broken weapon gets no notice, only `(broken)` in the forecast as today; a
kicked keg slides tile by tile at walking speed; kegs that set each other off
go one after another; the side panel names a keg, its damage and its count.

## Scope

**In:**
- The mockups (scratch only, never committed: ADR-0146) and the questions.
- His answers, in his words and with the numbers marked *tunable*:
  - 1 and 2 in `docs/design/magic.md` (*Powder kegs*) and
    `docs/design/look-and-feel.md`;
  - 3 in `docs/design/weapons-and-items.md` (*Durability*).
- The `docs/design/README.md` row, and the GDD (`content-change` skill):
  part 5, *Powder kegs*, and part 4, *Durability and repair*.
- The build tickets (`write-ticket`):
  - **Kegs:** the count, the lit look, the slide, the order of chained blasts
    and the side panel's line. In the map scene, painted by the glyph, picture
    and Playdate skins (ADR-0038).
  - **A broken weapon.** If he picks A, its page goes in the queue of
    `crates/ui/src/screens/battle/progress.rs`, in the events' order.
- **1444 and 1478** already say that no keg goes on an Act 1 map before "the
  keg build ticket that 1751 files": put its number there. The rest of 1444
  doesn't wait, so don't put either ticket in its `blocked_by`.

**Out (do not do):**
- Any game code, or any rule or number of kegs and durability.
- The blast's picture and the damage numbers (1653); who a cast or a kick
  would hurt, shown while aiming (1654); keg sounds (1666); a sound for a
  breaking weapon (1718).
- Weapon ranks and the arts they teach (1683).
- When an enemy's effects show during its action (1651): the count follows
  its rule, and the keg build ticket says so.

## Implementation steps

1. Check that the three gaps are still there: search `crates/ui/src` for
   `KegFuse`, `KegKicked` and `ItemBroke`. Read 1443's Completion notes, 1653,
   1654, 1683 and 1718. Drop a question that one of them has answered.
2. Stage the pictures: `cargo shuyi frame-png` on `test_kegs`, with a keg
   kicked so that its fuse burns, at two moments of the count. Look through
   the imported effect sheets for a flame that fits on a barrel.
3. Ask, in one message. Iterate on the mockups if he wants another look.
4. Record, then write the build tickets and edit 1444 and 1478.

## Acceptance criteria

- [ ] The three answers are in the design docs above, in Nick's words, with
      the README row.
- [ ] The GDD's parts 4 and 5 say what he decided, and the private pull
      request is linked.
- [ ] The keg build ticket covers the count, the lit look, the slide, chained
      blasts and the side panel's line; the broken weapon has its ticket,
      unless he picked "as now".
- [ ] 1444 and 1478 name the keg build ticket by its number.
- [ ] `cargo xtask ticket-lint` passes.

## Tests required

- None (a design decision). The build tickets name theirs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
