---
id: "1547"
title: "Critters on the battle map wander and run from units"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1334"]
blocks: ["1064"]
nick_input: none
completed: 2026-12-19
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

- [x] A test: a critter next to a unit's new tile is startled, then
      stands on open plain away from it.
- [x] A test: no creature is ever on the cursor's or a unit's tile, nor
      on any terrain but plain.
- [x] A test: the `Reduced` tier's scene and one with idle motion off
      have no creatures.
- [x] A test: a battle's creatures start in the same places every time.
- [x] A test: play records replay identically with the creatures on.
- [x] `frame-png` strips in the PR; `cargo shuyi bench` within budget (CI's bench job).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the critter table; the place rule at fixed times.
- Scene: the items at fixed times (behaviour tests read the scene).
- Look: one snapshot per skin.

## Lesser targets

The Playdate (`Reduced`): none (1323); GBA: no target.

## Completion notes

Done as planned: the critters' table and loader, a battle's `critters`,
the rule, the screen's keeping of them and both skins.

- **The table.** `assets/data/critters.ron`
  (`trpg_content::effect::critters`, beside the bursts in
  `Content::effects`): the rabbit, songbird, duck and butterfly of
  ByteWright's *Ambient Critters* in `forest_autumn`, each its sheet, its
  idle, walk, run and startle rows' frame times (each frame its own, as
  the pack's `.json` has them, through the engine's `AnimationClip`), its
  idle times, speeds, how far it runs and whether it flies. The sheets
  are in the private `game/effects/critters/` under a new credit,
  `bytewright_ambient_critters`. Format: `assets/effects/README.md`,
  *Critters*.
- **A battle's critters.** `critters: {"rabbit": 2}` in a battle file
  (`assets/battles/README.md`), read with its `seed` beside the
  `BattleDef` (look data, like `effect`); the loader refuses a name the
  table hasn't. The debug Quick Battle names one rabbit.
- **The rule** (`screens/battle/critters.rs`, pure, tested at fixed
  times): starting tiles from the battle's seed (open plain, one to a
  tile, never on or next to a unit's starting tile; the duck's on plain
  beside water); standing, then walking to a spot of its own tile;
  startled by a unit stepping onto a tile next to it (`Mode::entered`,
  the walk as it shows), then running over open plain with no unit on it
  to the farthest tile it can reach in two or three steps.
- **The screen** keeps them in its `Effects` and ticks them in real time;
  its view lists `critters` (`map_view::scene::CritterView`) beside the
  touches, none at a tier below `Full`, none with idle motion off, none
  on the cursor's or a unit's tile, none a dark floor hides.
- **The skins.** The picture look paints each frame at its feet's spot,
  flipped facing left, the ground critters under the units' pictures and
  the fliers over them (`map_view/sprite/critters.rs`); the glyph look a
  mark per critter on the cell its feet are over
  (`map_view/glyph/critters.rs`).
- 1370 has a dated line: the four creatures are imported, and how
  `ch01.ron` names them.

Deviations:

- **The pack's wander radius isn't used**: the ticket keeps a settled
  critter on its own tile, so it strays at most 4 px from the tile's
  middle. The pack's `flee_distance` became `flees`, in tiles (rounded
  up, two or three, as 1323 decided "a couple of tiles").
- The items ride in the battle's view beside its scene, as 1334's
  touches do (the same `engine-friction: 1316` marker), not in the kit's
  scene.
- The critters are placed at the battle's first frame, from the units
  where they stand then.
- The `frame-png` strips (a rabbit idling, and one running from the
  lead) are in the private repository's `pictures/pr/1547/`, staged in a
  throwaway battle on the test map (never committed).

GDD: no system change (a look).

### For the Act 1 playtest (1064)

*Claude's starting rules*, judged by playing:

- **Their size:** the critters are drawn at the pack's own size, one
  16 px frame on a 16 px tile, so a rabbit stands nearly as tall as a
  unit (halving it would blur its pixels).
- **Where they start:** on grass only, never on or beside a unit's
  starting tile, never two on one tile; the duck on grass beside the
  river or the sea.
- **Settled:** a rabbit stands 1.5 to 4 s, then hops a few pixels to
  another spot of its own tile and stands again; it never leaves its
  tile until startled.
- **"Next to" counts corners:** Ellery stepping onto the tile across a
  corner from a rabbit startles it, as does any unit, an enemy in its
  phase or a flier too.
- **The run:** a startled critter turns its back to the unit, jumps
  (the pack's startle, about 0.6 s), then runs three tiles (rabbit,
  songbird, duck) or two (butterfly) over grass with no unit on it, to
  the tile farthest from the unit, and settles there. Hemmed in, it only
  jumps. Startled again while running, it runs on.
- **A skipped walk** (Confirm held) startles nothing it passed.
- **Never on the cursor or a unit:** a critter on the cursor's tile isn't
  drawn while the cursor is there, so the tile's info reads clearly; the
  same on a unit's tile (a reinforcement arriving on a rabbit's).
- **The glyph look:** a mark per critter, `"` a rabbit, `'` a songbird,
  `°` a duck, `*` a butterfly, on the half of the tile its feet are over.
