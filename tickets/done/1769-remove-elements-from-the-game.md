---
id: "1769"
title: "Elements are taken out of the game: rules, data, screens, art, saves and tests"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 1769 — Elements are taken out of the game: rules, data, screens, art, saves and tests

## Context

Nick removed the element system on 2026-12-30, with the older fire and frost
magic (1768 has his words). This ticket takes it out of the game. It removes
and doesn't hide: no setting, no unused code, no leftover data.

## Nick input

None: 1768 has both answers.

## Scope

**In:**
- **Rules (`core`):** elements, affinities and innate elements; the lead's
  pick; tile states, marks and reactions; spells and arts that change a tile;
  terrain that burns or freezes in a battle; the effects only reactions
  caused.
- **Kegs:** lit by an attack spell cast at the keg's tile. The fuse, the cross
  blast and the chain stay; the kick, the fire and the oil go. Their numbers
  get a home of their own.
- **Data:** the element and tile-state tables; the spells Tide, Thunder, Gust
  and Slick; the Fire and Frost Elemental classes; the `ice` terrain; the same
  in the private content. Each spell that stays names its look, which only the
  screens and the sounds read.
- **Screens:** the element question, the Preparations line, the forecast's
  reaction rows, the marks and tile states in every map skin, the setting and
  the key that showed characters' elements, and the tips, lessons, guides and
  battle notes about them.
- **Art:** the pictures and credits only elements used.
- **Saves:** the save format without the element fields.
- **Tests:** those of the removed rules go; the others are changed only where
  a number or a name changed. Recorded wins that no longer hold are recorded
  again.

**Out:**
- New rules in place of the old ones, and the balance of Act 1's battles
  (1693, 1444, 0876).
- The documents and tickets (1768).

## Acceptance criteria

- [x] No spell, art, weapon or unit has an element, and no cast changes a tile.
- [x] Fire and Frost do plain magic damage and keep their look and sound.
- [x] An attack spell cast at a keg lights its fuse and never sets it off at
      once; no unit can kick a keg.
- [x] The element question, its Preparations line, its setting and its key are
      gone.
- [x] The GDD and the private content match (`content-change`).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit and property: the kegs' rules without a kick or fire; spells as plain
  magic damage.
- Snapshot: the screens that lost a line.
- Integration: the winning playthroughs.

## Completion notes

- **Kegs** have a module of their own (`crates/core/src/keg.rs`); their
  numbers are `terrain.ron`'s `kegs`. Any attack spell lights one. As the
  agent's starting rule, lighting one gives no EXP.
- **A spell's look** is `spells.ron`'s `look` (Fire, Frost, else Arcane),
  held by the content crate; `core` doesn't know it.
- **Saves:** `SAVE_VERSION` is 3. Older saves don't load, and the game says
  they are from an incompatible version.
- **Ten of the eleven recorded wins** were recorded again, with nobody lost.
  Chapter 2 took 8 turns (4 before) and Chapter 4 took 15 (7 before). The
  bots' win rates weren't measured: 1693 and 0876 do that.
- **The packed tileset** still names the `ice` terrain until the landing job
  packs it again after the merge (ADR-0141), so a build with the bought art
  doesn't load between the two.
- **Quick Battle** has one enemy fewer, with nothing in its place.
- **Breaking fences** was never built: 0337 does it with the barricades.
- GDD: updated by 1768 (Part 5 and the parts that leaned on elements).

### For the Act 1 playtest (1064)

- Fire and Frost only do damage: no forest burns and no water freezes.
- No element question before a battle, and no elements in the forecast.
- Chapters 2 and 4 may be harder than before.
- Old saves don't load: start a new game.
