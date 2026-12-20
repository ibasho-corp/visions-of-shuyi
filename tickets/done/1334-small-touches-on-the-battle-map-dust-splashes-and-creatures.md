---
id: "1334"
title: "Small touches on the battle map: dust, splashes, heals, level ups and hits"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1323", "1314", "1333"]
blocks: ["1064"]
nick_input: answer-first
completed: 2026-12-19
---

# 1334 — Small touches on the battle map: dust, splashes, heals, level ups and hits

## Context

**Split 2026-12-19, before coding:** the creatures (below, and the
Scope's creature lines) moved to 1547, blocked by this ticket: together
they planned at about 2,000 changed lines (ADR-0101). This ticket is the
touches: the heal, the level up, under units' feet, and the map's hit
star.

1323 decided (2026-11-27) what lives on the battle map:
`docs/design/look-and-feel.md`, *Particles and small touches* (each
effect's file in the pack is named there):

- **A heal and a level up**, on the unit's tile: green crosses rise out
  of a ring as a heal's `+6` shows; rays of light shoot up out of a ring
  as the EXP bar fills past 100, before the level-up page.
- **Under units' feet**, one touch per tile stepped onto, at the game's
  walking speed: a small dust puff on plain and road; the puff and a few
  falling leaves in forest (thicket too, Claude's starting rule); a small
  splash and a ripple when a foot unit wades into water; nothing on other
  terrain.
- **Hits with combat animations off:** one drawn frame of a small white
  star on the struck unit's tile for a tenth of a second, at each blow
  that lands, one after the other; nothing on a miss.
- **Creatures:** ByteWright's *Ambient Critters* on open plain (0096),
  wandering; one on a tile next to where a unit steps startles, runs a
  couple of tiles away over open plain and settles again. The pack's
  birds hop; only butterflies, bees and dragonflies fly.
- **The Playdate:** none of it.

The art is ByteWright's *Pixel VFX & SFX Mega Pack* and *Ambient
Critters* (bought 2026-11-24, `assets-private/library/bytewright/`):
sheets drawn by the artist with their frame times and anchors in a
`.json`, played as flipbooks by time; not particle emitters, so this
ticket does not need 1316's engine particles (2026-11-27, 1323). It
reuses 1333's effect table and loader (hence blocked by 1333).

Anything shown on the battle map goes in the map scene and is painted
by the map skins, never drawn straight into the buffer (AGENTS.md rule
8, ADR-0038): `crates/ui/src/map_view/scene.rs` and the skins in
`crates/ui/src/map_view/` (the sprite skin's `sprite/units.rs` already
reads time for idle motion). A unit's walk is shown at the player's speed
from the time alone (`shuyi-animate`); the touches key off that walk.
Creatures are decoration: `core`, the bots and play records never see
them, and they never stand on a tile the cursor or a unit needs to show.
1314 (done, ADR-0131) gives the tier (`ctx.platform.graphics`); each
touch carries a `Motion` with `lowest: Full`.

## Nick input

None: 1323 answered it. Nothing to check after merge: verified by tests
and `frame-png` strips; what's left to judge in play (1323's starting
rules) goes on 1064's checklist.

## Scope

**In:**
- The sheets 1323 picked, copied from the library into
  `assets-private/game/` with ByteWright's credit (as in 1333), and their
  rows in 1333's effect table: a step touch per terrain (a terrain table,
  so a new terrain is a row), the heal, the level up, the map hit star.
- Scene items in `map_view/scene.rs` for each, at the scene's time; both
  map skins paint them (the glyph look with 1323's starting rule: the
  font's marks, like the title's embers).
- The map hit with combat animations off: one frame, 0.1 s, per landed
  blow, on the struck unit's tile.
- ~~Creatures~~: moved to 1547.
- All of it holds still or vanishes with `ctx.idle_motion` off (and
  0093's switch, if built); none below `Full`.

**Out (do not do):** the fight's bursts (1333); drifting effects
(1316); moving tiles (1315); the creatures (1547); choosing each map's
creatures (1370–1377).

## Implementation steps

1. Write the expected size (about 350 production lines: scene items, a
   terrain table, the heal, level-up and hit items, a creature rule, two
   skins) and measure (ADR-0092).
2. Scene items in `map_view/scene.rs`; tests that read the scene.
3. Skins; tier; idle motion.
4. `frame-png` strips of a walk through plain and forest, a wade into
   water, a heal, a level up and a fight with animations off (crop, ADR-0118;
   the rabbit's strip is 1547's).

## Acceptance criteria

- [x] A test: a unit stepping onto a water tile puts a splash in the
      scene at that tile and time.
- [x] A test: with combat animations off, each landed blow puts one star
      on the struck unit's tile for 0.1 s, and a miss puts none.
- ~~A test: a critter next to a unit's new tile is startled, then
  stands on open plain away from it.~~ Moved to 1547.
- ~~A test: no creature is ever on the cursor's or a unit's tile.~~
  Moved to 1547.
- [x] A test: the `Reduced` tier's scene has none of it.
- [x] A test: play records replay identically with the touches on.
- [x] `frame-png` strips in the PR; `cargo shuyi bench` within budget (CI's bench job).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the terrain table; ~~the creature rule at fixed times~~ (1547).
- Scene: the items at fixed times (behaviour tests read the scene).
- Look: one snapshot per skin.

## Lesser targets

The Playdate (`Reduced`): none (1323); GBA: no target.

## Completion notes

Done as planned, without the creatures: they moved to **1547** before
coding (with them the ticket planned at about 2,000 changed lines;
ADR-0101), and 1370–1377 and 1344 now wait on it too.

- **The table.** Six sheets of ByteWright's *Pixel VFX & SFX Mega Pack*
  (`dust_small`, `leaves`, `splash`, `ripple`, `levelup`, `hit_star`) are
  in `assets-private/game/effects/bursts/`, under 1333's credit for that
  folder; the heal is 1333's `heal` sheet, the same file.
  `assets/data/bursts.ron` gains them and a `map` section
  (`trpg_content::effect::touches::MapTouches`): a step's touches per
  terrain id (a new terrain is a row; `then: true` plays one after the
  one before it), the heal's, the level up's and the hit star's frame and
  time. The loader refuses a sheet or frame the table hasn't; a test
  checks every terrain it names is one.
- **The view.** The battle's view lists `touches`
  (`map_view::scene::TouchView`: its kind, sheet, tile, spot, time) beside
  its scene, as 1316's drift is carried (the kit's `MapScene` has no slot
  of the game's own: the same `engine-friction: 1316` marker). They come
  from `screens/battle/touches.rs`: the steps a walk enters (the player's
  and the AI's walks now say which tiles they enter, `Mode::entered`,
  kept 3 s in `Effects::steps`), the heals (`Effects::heals`, kept past
  the 0.6 s number so the crosses play out), the EXP bar passing 100
  (`Progress::leveled_ms`), and with combat animations off each blow
  that lands (`Effects::blows`, from `Playback::landed`). None at a tier
  a sheet doesn't play at, none with idle motion off, none on a tile a
  dark floor hides.
- **The skins.** The sprite skin paints each touch's frame at the map's
  pixel size over the units, so a wading unit's splash shows at its feet
  (`map_view/sprite/touches.rs`, sharing 1536's reaction painter, now
  `reactions::add_frame`); the glyph look paints the sheets' marks
  (`map_view/glyph/touches.rs`). `MapSkin::paint_drifting` became
  `paint_battle`, taking a `MapOver` (the drift and the touches).
- 1417 has a dated line: `AiAction::entered` is marked code engine 3256
  copies, and its count of tiles entered covers it.

Deviations:

- The ticket asked for scene items "in `map_view/scene.rs`"; the type is
  there, but the items ride in the battle's view beside the scene (as
  the drift does), since the kit's scene can't hold them.
- **The hit stars don't follow the fight's playback.** With combat
  animations off the screen skips the playback to its end at once
  (`BattleScreen::apply`), so nothing timed by it ever shows; the screen
  keeps the landed blows instead and pops them one after the other. The
  same skip hides 1536's reaction bursts on the map in play (its tests
  turn the setting off after sending the command): filed as **1546**.
- The `frame-png` strips are in the private repository's
  `pictures/pr/1334/`: the walk (Chapter 1, the lead up the road into
  the forest), the wade, a fight with animations off, the level up and a
  heal, staged in a throwaway battle on Chapter 1's map (never
  committed).

GDD: no system change (a look).

### For the Act 1 playtest (1064)

*Claude's starting rules*, judged by playing:

- **The map's hit stars** (animations off) pop a fifth of a second
  apart: a tenth of a second of star, a tenth of none, then the next
  blow's (Tamsin's hit, Harl's counter, Tamsin's second hit).
- **Footsteps and fliers:** a flying unit (a pegasus) leaves no dust, no
  leaves and no splash anywhere; every unit on the ground does.
- **Footsteps on every tile:** each tile a unit walks onto gets its own
  puff (a five-tile walk across a field leaves five), and tiles side by
  side play the pack's three different puffs in turn.
- **The forest's leaves** fall at the middle of the tile the unit
  stepped into, one loop of the pack's leaves (1.6 s); the dust at the
  tile's bottom, under the unit.
- **The water:** the ripple starts as the splash ends (0.54 s later), at
  the unit's feet; both over the wading unit's picture, as every touch
  is.
- **A level up:** the rays start the moment the EXP bar passes 100 and
  play over the unit while the bar is up; the level-up page cuts them
  off if it opens first.
- **With idle motion off** (0093's switch, when it comes) none of the
  touches show, the hit star included.
- **On a dark floor** no touch shows on a tile the party can't see, so an
  enemy's footsteps never give it away.
- **The glyph look:** a step's marks (`°` dust, `♣` leaves, `°•` splash)
  on the tile, the heal's `+`, the level up's `*+` and the hit's `*` on
  the row above the unit (and a step's too, on the tile a unit stands
  on), so a label stays readable; each darkens as its sheet plays.
