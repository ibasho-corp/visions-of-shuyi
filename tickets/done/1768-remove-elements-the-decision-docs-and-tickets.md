---
id: "1768"
title: "Elements are removed from the game: the decision, the design documents and the tickets"
type: design-decision
milestone: Design decisions
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: decision
completed: 2026-12-30
---

# 1768 — Elements are removed from the game: the decision, the design documents and the tickets

## Context

The element system (six elements, tile states, marks and reactions, innate
elements, the lead's pick) was decided by 0085 and 1442 and built by 1091,
1439–1441 and 1535–1537. Nick, 2026-12-30:

> "elements were a mistake. Undo them. Cut them out, rm all of the work we
> did for it. u can keep a historical branch or fork with them but otherwise
> I want them gone. From our past work and future tracks. They are just not
> good."

This ticket is the decision and the paper: the design documents, the roadmap
and the tickets. 1769 is the game itself.

## Nick input

Two questions, asked and answered on 2026-12-30.

1. **The older fire and frost magic**, from before the element system: Fire
   burns a forest for a round, Frost freezes water into walkable ice, and the
   Fire and Frost Elemental enemies are weak to the opposite spell. Does it
   stay? **"Remove every trace"**: spells have no type at all. No terrain
   changes, no weaknesses, and the two Elemental enemies go too.
2. **Powder kegs** (1443) were built as part of the element work. Do they go
   too? **"no burning forests. no kicks. fuse, cross blast, breaking fences
   can stay"**

## What stays

- The spells Fire, Frost, Force, Heal, Mend, Cinder Oath and Vigil Light,
  with their plain numbers. Each keeps its look and sound.
- Weapons that are effective against a kind of unit, battle notes, Combat
  Arts, the Grappler's Shove and collision damage, debuffs, dark floors, and
  the controller's trigger layer (1538).
- Kegs, on some maps: an attack spell cast at the keg's tile lights a fuse of
  3 enemy actions; the blast is a cross of 2 tiles each way for 10 damage that
  stops at walls, sets off other kegs in it and breaks barricades (0337 builds
  those).

## Where the old work is

On the branch `archive/elements` of both repositories: the game's at
`c94f23bd1`, the private one's at `7e76108`.

## Scope

**In:** the design documents, the roadmap, the done tickets that existed only
for elements, and every open ticket that planned element work.

**Out:** code, data, art, saves and tests (1769).

## Acceptance criteria

- [x] Both answers are in `docs/design/magic.md` in Nick's words.
- [x] No open ticket asks a session to build an element, a tile state, a mark,
      a reaction, a flask, a keg's kick or a burning forest.
- [x] The old work is on `archive/elements` in both repositories.

## Tests required

- None (documents and tickets).

## Completion notes

- **Done tickets deleted:** 0085, 1091, 1439, 1440, 1441, 1442, 1535, 1536
  and 1537. They are on the archive branch. Their numbers aren't used again.
  1443 (kegs) and 1538 (the trigger layer) stay as history, without their
  `blocked_by` on a deleted ticket.
- **Open tickets deleted:** 1445 (light from elements), 1477 (flasks), 1636
  (burning woods), 1642 (one path for tile casts), 1657 (tile states' tints),
  1682 (reaction damage in the forecast), 1692 (gaps in the element rules) and
  1749 (each battle's element list).
- **Open tickets that kept their number and lost their element part:** 1444,
  1478, 1625–1628, 1630, 1631, 1638, 1643, 1645, 1650, 1653–1655, 1666, 1681,
  1693, 1717, 1723, 1725 and 1746 were rewritten or retitled; about 80 more
  lost a line or a paragraph.
- **Now undecided**, each written in its ticket:
  - what an echo is in battle (0852 asks, 1090 waits for the answer): it was
    the Fire Elemental;
  - what the frost wyrm's broken claw leaves, and whether a fallen part can
    lie across water (1707 asks, for 1098 and 1280);
  - the forged weapons' traits, now ten without Rime and Ember, and seven of
    those repeat an art (1434);
  - what the store page leads with, since a chain of element reactions was the
    first option (1757).
- **For Nick:** 0097 gave fire spells double damage against barricades. Spells
  have no type now, so 0337 keeps the double damage for axes only.

Nothing for the playtest: no code.
