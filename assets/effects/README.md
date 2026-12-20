# Effects over the battle map (`.ron`)

What drifts over the battle map (ticket 1316, `docs/design/look-and-feel.md`,
*Moving tiles and effects*): petals, leaves, snow, ash, fireflies, cloud
shadows. Each but the last is a **drawn loop**: a sheet of frames an
artist drew, every frame a seamless picture that tiles in every
direction, played at the art's own speed and laid over the whole map. The
game draws none of its pixels (ADR-0038). The cloud shadows are the one
effect the game makes itself (*Made by the game*, below).
Loaded and checked by `trpg_content::effect` into `Content::effects`, by
id (the file's name). Look data only: no rule reads it.

A battle file names its effects in a list, bottom first: `effects:
["cloud_shadows", "leaves_autumn"]` (`assets/battles/README.md`, ticket
1550). Talk scenes, camp and the world map show none (0096: the battle
map only).

The pictures are bought art (ByteWright's *Weather Overlays*,
`THIRD_PARTY_ASSETS.md`): they are in the private assets,
`assets-private/game/effects/<id>.png` (ADR-0040), while these files are
public. A build without the pictures loads the files and draws none of
those effects. The cloud shadows have no picture, so every build draws
them.

## Format

`assets/effects/<id>.ron`:

```ron
(
    image: "effects/leaves_summer.png", // the frame sheet, by its path in the bundle
    frame_px: (256, 256),               // one frame, across × down
    columns: 16,                        // frames across the sheet: left to right, then the next row
    frames: 96,                         // frames in the loop
    fps: 12,                            // frames a second: the art's own speed
    glows: false,                       // optional: true for a light of its own (fireflies), never shaded by the map's light
    ground: false,                      // optional: true for shade on the ground, which Options can keep off the units
    motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
)
```

- `frame_px`, `columns`, `frames` and `fps` are the pack's own `.json`'s
  (`width`, `height`, `columns`, `frames`, `fps`); the sheet must hold
  every frame. Use the pack's **16 px** files: the map's tiles are 16 px,
  and a frame is 16 × 16 of them.
- `motion` is ADR-0131's: what each graphics tier below the one it moves
  at shows. An effect shows `Nothing` there (the Playdate is `Reduced`);
  a `todo: "..."` marks a lighter version still to make.
- A pack's `"blend": "add"` (fireflies, embers) is drawn like the others,
  over what is under it, with `glows: true`: the engine's sprites have no
  adding blend.
- `ground: true` marks shade on the ground (the cloud shadows). With
  Options' *Cloud shade on units* off, such an effect is painted under
  the units instead of over them (`docs/design/options.md`).

### Made by the game

The cloud shadows (tickets 1521 and 1550, ADR-0147) have no sheet. Their
file holds `clouds` in place of `image` and `columns`, and the game works
each frame out while it runs (`trpg_content::effect::clouds`):

```ron
(
    frame_px: (256, 256),
    frames: 256,
    fps: 8,
    ground: true,
    motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
    clouds: (
        ink: (20, 24, 38),   // the shade's colour: red, green, blue
        alpha: 62,           // its darkness, of 255
        threshold: 0.55,     // where the puffs' field counts as shade
        puffs: [             // every puff of every cloud
            // (x, y, radius, swells a loop, the swell's phase,
            //  how far it wanders, wanders a loop, the wander's phase)
            (112.1, 15.2, 14.0, 2, 0.0087, 5.81, 2, 1.47),
        ],
    ),
)
```

- Each cloud is a cluster of soft round puffs. A pixel is in shade where
  the puffs' fields (`e^(-d²/r²)` each, `d` the distance to the puff's
  middle, `r` its radius) add up to `threshold` or more. The whole sky
  drifts right one frame's width a loop; each puff's radius swells and
  shrinks by 22 % and its middle wanders, on cycles that divide the loop,
  so the loop is seamless. Distances wrap at the frame's sides, so a
  frame tiles.
- An effect has `image` or `clouds`, never both. A battle names at most
  one effect the game makes.
- `cloud_shadows.ron` is written whole by `python
  tools/effects/cloud_shadows.py` (needs numpy): change the look's
  numbers there and run it, never the puffs by hand. `--sheet <png>`
  also draws the 256 frames as a sheet to compare by eye; never commit
  that picture (ADR-0146).
- The sprite skin paints the frame into one picture
  (`crates/ui/src/map_view/sprite/drift/made.rs`), made again only when
  the loop steps to its next frame: about 0.3 ms, 8 times a second.

## How it is drawn

On the **picture look** at the `Full` tier only (`ctx.platform.graphics`),
over the terrain and the units and under the cursor, the threat arrows,
the menus and the panels; a battle's effects in its list's order, bottom
first. A `ground` effect the player keeps off the units is painted
before them instead: over the terrain, the move and attack tiles and the
trees, under the path line and the units. The loop is laid from the
map's top-left corner, so it moves with the map as the view scrolls. Each
battle starts each of its effects at its own point of the loop and shifts
the tiling by its own amount, from a seed made of the battle's id and the
effect's (`drift::seed_of`; `Effect::placed` is a pure function of the
seed and the time), so two effects on one map don't line up. With idle
motion off it holds its frame at time 0. In the map's light unless it
glows. The glyph look shows none.

## The effects

| Id | What | From the pack |
| -- | ---- | ------------- |
| `petals_spring` | Spring petals | `overlays/seasons/petals_spring_16px` |
| `leaves_summer` | Green summer leaves | `overlays/seasons/leaves_summer_16px` |
| `leaves_autumn` | Autumn leaves | `overlays/seasons/leaves_autumn_16px` |
| `snow_light` | Light snow | `overlays/snow_and_cold/snow_light_16px` |
| `ash` | Falling ash | `overlays/snow_and_cold/ash_16px` |
| `fireflies` | Fireflies (glow) | `overlays/ambient/fireflies_16px` |
| `cloud_shadows` | Cloud shadows (ground shade) | none: made by the game |

Which map gets which, and how dense, is each chapter's (1362 and the
tickets after it). The test effects are in `assets-test/effects/`:
`test_drift`, `test_shade` (ground shade from a sheet) and `test_clouds`
(made by the game).

## Bursts

What each strike throws on the combat stage (ticket 1333,
`docs/design/look-and-feel.md`, *Hits in the fight*): sparks, an arrow, a
star, dust, a small explosion, a heal. Each is a **flipbook**, a sheet of
frames an artist drew, played once from the blow's impact; the game draws
none of its pixels. One table, `assets/data/bursts.ron`, loaded by
`trpg_content::effect::bursts` into `Content::effects.bursts`. The sheets
are bought art (ByteWright's *Pixel VFX & SFX Mega Pack*), in
`assets-private/game/effects/bursts/<id>.png`; a build without them shows
the glyph look's marks instead.

```ron
(
    sheets: {
        "spark": (
            // The pack's .json beside the sheet: frame_w × frame_h, ms,
            // anchor, each row's frames, loop (optional: `loops: true`).
            frames: (image: "effects/bursts/spark.png", frame_px: (64, 64), ms: 50,
                     anchor: (32, 32), rows: [12, 12, 12]),
            // The glyph look: the marks it scatters, in turn, and their
            // colour by its palette name.
            glyph: (marks: "*+", color: "text_highlight"),
            motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
        ),
    },
    weapons: {Sword: [(sheet: "spark", at: Edge)]},   // a hit with each weapon kind
    spells: {Fire: [(sheet: "fire", at: Edge)]},      // each element; one not here plays None's
    flights: {Bow: (sheet: "arrow", rows: (0, 4), ms: 200)}, // flies to the target first
    crit: [(sheet: "crit", at: Edge)],                // under the kind's own
    miss: [(sheet: "landdust", at: Feet)],
    absorb: [(sheet: "heal", at: Feet)],              // over the kind's own
)
```

- `at`: `Edge`, the target's near side where the blow lands, or `Feet`.
- A sheet's rows are the artist's takes: the fight's blows take them in
  turn. A flight's `rows` are the one that flies right and the one that
  flies left (the pack's `e` and `w`), and `ms` how long it flies, landing
  as the blow does.
- A new kind of strike is a row; a new sheet, its `frames` from the
  pack's `.json` and its credit in `assets/data/credits.ron`.
- Drawn on the stage at its 2×, the anchor on the point, at the `Full`
  tier only: the Playdate (`Reduced`) shows none. In the glyph look (or
  without the sheet) the marks, snapped to the text grid, spread as the
  sheet plays and darken, like the title's embers.

| Id | From the pack (`effects/`) |
| -- | -------------------------- |
| `spark` | `1_combat/spark/dense/spark_dense_spark_64px` |
| `arrow` | `1_combat/arrow/standard/arrow_standard_stone_32px` |
| `star` | `1_combat/impact/light/impact_light_holy_32px` |
| `crit` | `1_combat/crit/standard/crit_standard_spark_64px` |
| `poof` | `2_explosions_and_fire/poof/standard/poof_standard_dust_48px` |
| `fire`, `ice`, `arcane` | `2_explosions_and_fire/explosion/standard/explosion_standard_<colourway>_48px` |
| `dust` | `4_elements/dust/small/dust_small_dust_32px` |
| `landdust` | `6_status_and_movement/landdust/standard/landdust_standard_dust_48px` |
| `heal` | `5_heals_buffs_and_loot/heal/small/heal_small_heal_48px` |

### A pair reaction's burst and the element marks

Two more tables in `bursts.ron` (ticket 1536, `docs/design/look-and-feel.md`,
*A mark on a unit* and *When a reaction fires*):

```ron
    reactions: {"melt": [(sheet: "melt", at: Feet)]},   // by the reaction's id in elements.ron
    marks: {
        Fire: (
            frames: (image: "effects/marks/fire.png", frame_px: (16, 16), ms: 80,
                     anchor: (8, 8), rows: [8], loops: true),
            motion: (stills: {Reduced: (show: FirstFrame), Minimal: (show: FirstFrame)}),
        ),
    },
```

- A reaction's bursts play on the struck unit at the strike that set it
  off, over the strike's own: on the combat stage with combat animations
  on, on the map with them off (the sprite skin,
  `crates/ui/src/map_view/sprite/reactions.rs`, at the map's pixel size,
  `Feet` under the unit and `Edge` over it at its middle; its first take).
- A mark loops at half the map's pixel size in its unit's tile's top-left
  corner (`crates/ui/src/map_view/sprite/units.rs`), dimmed once the unit
  has acted; the lesser tiers hold its first frame. The glyph looks and the
  Playdate draw their own (1440).
- `tools/effects/reactions.py` copies both packs' files into
  `assets-private/game/effects/bursts/` and `.../marks/` (run it after
  `cargo shuyi private-assets --library`).

| Id | From the pack |
| -- | ------------- |
| `melt` | `4_elements/thawcrack/standard/thawcrack_standard_ice_24px` |
| `vaporize` | `4_elements/steam/single/steam_single_white_24px` |
| overload | the `fire` sheet above |
| `ignite` | `2_explosions_and_fire/emberburst/standard/emberburst_standard_fire_32px` |
| `frozen` | `6_status_and_movement/freeze/small/freeze_small_ice_24px` |
| `charged` | `3_magic/arc/standard/arc_standard_ice_32px` |
| `brittle` | `4_elements/shatter/small/shatter_small_ice_16px` |
| `washed_off` | `4_elements/splash/small/splash_small_water_24px` |
| `swirl` | `4_elements/gust/standard/gust_standard_white_24px` |
| marks | *Spell Circles & Runes*, `05_spells/status_marks16/`: Fire `infernal`, Ice `frost`, Lightning `storm`, Water `ether`, Wind `verdant`, Oil `earth` |

### The map's small touches

The battle map's touches (ticket 1334, `docs/design/look-and-feel.md`,
*Particles and small touches*) are the table's `map` section, last, and
play sheets of its `sheets`:

```ron
map: (
    steps: {                                     // what a step onto each terrain leaves, by its id
        "water": [(sheet: "splash", at: Feet), (sheet: "ripple", at: Feet, then: true)],
    },
    heal: [(sheet: "heal", at: Feet)],           // on the unit healed, as its number shows
    level_up: [(sheet: "levelup", at: Feet)],    // on the unit, as its EXP bar fills past 100
    hit: Some((sheet: "hit_star", frame: 2, ms: 100)), // one frame held, on a unit a blow lands on
),
```

- A new terrain is a row of `steps`; a terrain not there leaves nothing,
  and a unit that makes no step's sound (a flier) leaves none anywhere.
  `then: true` starts a touch once the one before it in its list has
  played (the ripple after the splash); the others start together.
- `Feet` plays at the tile's bottom middle, `Edge` at its middle, over
  the units' pictures, so a wading unit's splash shows at its feet
  (`crates/ui/src/map_view/sprite/touches.rs`); each tile plays the
  sheet's takes in turn across and down.
- `hit` shows only with combat animations off, for each blow that lands,
  one after the other, a fifth of a second apart (the screen keeps the
  blows: the fight itself isn't played then).
- The battle screen lists them in its view (`touches`,
  `crates/ui/src/screens/battle/touches.rs`) at the `Full` tier only, and
  none with idle motion off or on a tile a dark floor hides. The glyph
  look shows the sheets' `glyph` marks
  (`crates/ui/src/map_view/glyph/touches.rs`): a step's on its tile, the
  others (and a step's on a tile a unit stands on) on the row over it.

| Id | From the pack (`effects/`) |
| -- | -------------------------- |
| `dust_small` | `4_elements/dust/small/dust_small_dust_24px` |
| `leaves` | `4_elements/leaves/light/leaves_light_nature_32px` (played once) |
| `splash` | `4_elements/splash/small/splash_small_water_24px` |
| `ripple` | `4_elements/ripple/small/ripple_small_water_24px` |
| `levelup` | `5_heals_buffs_and_loot/levelup/standard/levelup_standard_holy_48px` |
| `hit_star` | `1_combat/impact/light/impact_light_holy_16px` |
| the heal | the `heal` sheet above |

## Critters

The creatures on the battle map (ticket 1547, `docs/design/look-and-feel.md`,
*Moving tiles and effects* and *Creatures on the map*): ByteWright's
*Ambient Critters*, one table, `assets/data/critters.ron`, loaded by
`trpg_content::effect::critters` into `Content::effects.critters`. A new
critter is a row. The sheets are bought art, in
`assets-private/game/effects/critters/` (credit `bytewright_ambient_critters`);
a build without them shows the glyph look's mark only in the glyph look,
and nothing in the picture look.

```ron
"rabbit": (
    image: "effects/critters/rabbit.png",          // the pack's sprites/<palette>/<habitat>/<critter>.png
    idle: [220, 200, 120, 200, 240, 200, 110, 220], // each row's frame times, in ms: the pack's
    walk: [90, 70, 80, 80, 70, 90, 120, 140],      //   behaviour/<critter>.json, `frames.side`
    run: [60, 60, 70, 70, 60, 80],
    startle: [70, 70, 110, 80, 90, 160],           // played once
    idle_ms: (1500, 4000),                         // how long it stands between walks: its `idle_time`
    speed: 18, run_speed: 56,                      // art pixels a second: its `speed`, `run_speed`
    flees: 3,                                      // tiles it runs: its `flee_distance` / 16, rounded up, 2 or 3
    flies: false,                                  // optional: drawn over the units (butterflies, bees, dragonflies)
    by_water: false,                               // optional: starts only on plain beside water (the duck)
    glyph: (marks: "\"", color: "white"),          // the glyph look's mark, its first character
    motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
),
```

- The sheet is the pack's: 16 × 16 frames, the feet on the frame's row
  14, ten rows (idle, walk, run, eat, curious, startle, sleep, hurt,
  death, react) facing the side (right; flipped for left), then the
  front's ten, then the back's. The game plays idle, walk, run and
  startle; the loader checks the sheet holds the longest row.
- A battle names its critters: `critters: {"rabbit": 2, "duck": 1}`
  (`assets/battles/README.md`). They start on open plain (a `by_water`
  one on plain beside water or sea), one to a tile, never on or next to
  a unit's starting tile, from the battle's `seed`: the same places every
  time.
- Settled, a critter stands for `idle_ms`, then walks to a spot of its
  own tile (at most 4 px from its middle) and stands again. A unit
  stepping onto a tile next to it (across a corner too) startles it: it
  turns its back to the unit, plays `startle`, then runs `flees` tiles
  over open plain with no unit on it, to the tile farthest from the unit,
  and settles there.
- The battle screen keeps them (`crates/ui/src/screens/battle/critters.rs`)
  and lists them in its view (`critters`) at the `Full` tier only, none
  with idle motion off, none on the cursor's tile or a unit's, none a
  dark floor hides. The picture look paints the frames
  (`crates/ui/src/map_view/sprite/critters.rs`): those on the ground
  under the units, fliers over them. The glyph look shows the mark on the
  cell of the tile its feet are over
  (`crates/ui/src/map_view/glyph/critters.rs`).

| Id | From the pack (`sprites/forest_autumn/`) |
| -- | ---------------------------------------- |
| `rabbit` | `meadow/rabbit` |
| `songbird` | `meadow/songbird` |
| `duck` | `pond/duck` |
| `butterfly` | `meadow/butterfly` |

## Element states

The element states' pictures on the battle map (ticket 1535,
`docs/design/look-and-feel.md`, *The states on a tile*): one table,
`assets/data/states.ron`, loaded by `trpg_content::effect::states` into
`Content::effects.states`, its sheets in the bursts' `frames` format with
their `motion` and no glyph (the glyph looks draw a state as a glyph,
1440). The sprite skin (`crates/ui/src/map_view/sprite/states.rs`) lays
them by the design's rules: the patch, the ripple, the mist, the steam over
units, the oil's three layers. They move at the `Full` tier; the lesser
tiers hold the first frame.

The sheets are bought art, cut from ByteWright's *Pixel VFX & SFX Mega
Pack* and recoloured by `tools/effects/states.py` into
`assets-private/game/effects/states/` (run it after `cargo shuyi
private-assets --library`); a build without them draws no state in the
picture look.

| Id | What | From the pack (`effects/`) |
| -- | ---- | -------------------------- |
| `puddle` | Wet ground: the thaw puddle's first frame | `4_elements/thawcrack/standard/thawcrack_standard_ice_32px` |
| `ice` | Frozen ground: the same, pale (frame 0), and its crack (1) | the same |
| `ripple` | The rings, no drop or splash, soft blue, each centred in 64 px | `4_elements/ripple/small/ripple_small_water_{16,24,32,48}px`, `standard/ripple_standard_water_64px` |
| `mist` | Frozen ground's cold mist | `4_elements/coldmist/standard/coldmist_standard_ice_24px` |
| `steam` | The smoke cloud, white | `2_explosions_and_fire/smoke/standard/smoke_standard_smoke_32px` |
| `static` | Charged ground's big static field | `3_magic/staticfield/standard/staticfield_standard_storm_24px` |
| `crackle` | Its crackling ring | `3_magic/electric/sparse/electric_sparse_ice_24px` |
| `oil` | The calm pool black: its rim (row 0), a flat inside (1), its sheen (2) | `4_elements/lava/calm/lava_calm_void_32px` |
