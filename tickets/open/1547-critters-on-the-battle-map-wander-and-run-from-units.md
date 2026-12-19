---
id: "1547"
title: "Critters on the battle map wander and run from units"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["1334"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1547 — Critters on the battle map wander and run from units

## Context

Split from 1334 (2026-12-19) before coding: 1334's touches and its
creatures together planned at about 2,000 changed lines, the split point
of ADR-0101. 1334 built the touches (the dust, leaves, splash and ripple
under units' feet, the heal, the level up and the map's hit star); this
ticket is its creatures, on what 1334 left: its scene items beside the
map scene (`map_view/scene.rs`'s touches, carried in the battle's view
as 1316's drift is) and the skins' painting of them.

What the creatures do is decided (`docs/design/look-and-feel.md`):

- *Moving tiles and effects* (0096): ByteWright's *Ambient Critters*
  idling and wandering on **open plain only**, never on a hill, wood,
  water or a unit's tile.
- *Particles and small touches*, *Creatures on the map* (1323): **a
  critter on a tile next to where a unit steps startles** (the pack's
  `startle` row), **runs a couple of tiles away** over open plain and
  settles again. The pack's birds (robin, duck, heron, gull) hop and
  walk; none takes off. Only butterflies, bees and dragonflies fly.
  Never on a tile the rules use for a unit, never under the cursor or a
  unit.
- *Chapter 1's map* (1362): rabbits, a songbird, a duck and a butterfly
  in the pack's `forest_autumn` colours; *Claude's starting rule*: about
  five on the map, two of them rabbits; the duck keeps to plain beside
  the river. Naming them on Chapter 1's map is 1370's.
- The Playdate (`Reduced`, 1314): none.

The pack (`assets-private/library/bytewright/creatures/ambient-critters/`,
`cargo shuyi private-assets --library`): one 16 × 16 sheet per critter
and palette, `sprites/<palette>/<habitat>/<critter>.png`, thirty rows
(idle, walk, run, eat, curious, startle, sleep, hurt, death, react, each
facing side, front and back; side faces right, flipped for left; feet on
the frame's row 14). Frame counts and times are in the critter's `.json`
beside it and in `behaviour/<critter>.json` (its speeds, how far it
wanders and flees, whether it flies).

Creatures are decoration (ADR-0038): `core`, the bots and play records
never see them. They go in the map scene's items 1334 added and are
painted by both map skins.

## Nick input

None: 0096, 1323 and 1362 answered it. Verified by tests and
`frame-png` strips; what's left to judge in play (the starting rules
below) goes on 1064's checklist.

## Scope

**In:**
- The sheets of the critters a battle may name: at least the test
  battle's one and Chapter 1's four (rabbit, songbird, duck, butterfly)
  in `forest_autumn`, copied from the library into `assets-private/game/`
  with ByteWright's credit (`content-change`; 1334's credit row), and a
  critter table in data: each critter's sheet, its rows' frame counts and
  times, whether it flies, its walking and running speeds (from the
  pack's `.json`, copied as 1333 copied the bursts'), so a new critter is
  a row.
- A battle file names its critters (how many of which; a test battle
  names one): its README says how. Chapter 1's own names are 1370's.
- Where each critter starts, from the battle's seed: only open plain,
  not on or next to a unit's starting tile.
- Each critter's place, row and frame at the scene's time: idling and
  wandering inside its tile; startled by a unit stepping onto a tile next
  to it (a walking unit's tile as the walk shows it), then running two or
  three tiles over open plain away from that unit and settling. Kept by
  the battle screen beside its touches (no state in `core`).
- Never on the cursor's tile or a unit's tile.
- Scene items for them; the picture skin paints their frames, the glyph
  skin the font's mark (1323's starting rule: the font's marks, like the
  title's embers); flying ones over the units, the rest under.
- Gone at a tier below `Full` (`Motion` with `lowest: Full`) and with
  `ctx.idle_motion` off.

**Out (do not do):** naming each chapter's critters (1370–1377); the
touches (1334); drifting effects (1316); moving tiles (1315); critter
sounds (1335 and the ambience tickets).

## Implementation steps

1. Write the expected size (about 350 production lines: the critter table
   and its loader, a battle's critters, the place rule, the screen's
   keeping of them, two skins) and measure (ADR-0092).
2. Copy the sheets and write the table (`content-change`); the battle
   file's field and its README.
3. The rule, pure: starting places from the seed; a critter's frame at a
   time; where a startled one runs. Unit tests at fixed times.
4. The battle screen keeps the critters (beside 1334's touches in
   `screens/battle/effects.rs`), startling them as units step; scene
   items in its view; both skins paint them.
5. `frame-png` strips of a rabbit idling and running from a unit (crop,
   ADR-0118).

## Acceptance criteria

- [ ] A test: a critter next to a unit's new tile is startled, then
      stands on open plain away from it.
- [ ] A test: no creature is ever on the cursor's or a unit's tile, nor
      on any terrain but plain.
- [ ] A test: the `Reduced` tier's scene and one with idle motion off
      have no creatures.
- [ ] A test: a battle's creatures start in the same places every time.
- [ ] A test: play records replay identically with the creatures on.
- [ ] `frame-png` strips in the PR; `cargo shuyi bench` within budget.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the critter table; the place rule at fixed times.
- Scene: the items at fixed times (behaviour tests read the scene).
- Look: one snapshot per skin.

## Lesser targets

The Playdate (`Reduced`): none (1323); GBA: no target.

## Completion notes
