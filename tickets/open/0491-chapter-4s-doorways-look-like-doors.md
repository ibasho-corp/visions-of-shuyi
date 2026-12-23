---
id: "0491"
title: "Doorways read as ways in: no wall drawn across an open side on any map, and door pictures on Chapter 4"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: none
completed:
---

# 0491 — Doorways read as ways in, and Chapter 4's look like doors

## Context

Nick's playtest of the Act 1 build (2026-11-08):

> "We should make the door tiles on ch4 more apparent -- do we need [to] buy
> more tilesets? I can do that."

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
two things are wrong, and the first is on more maps than Chapter 4; and the
two doors face different ways, so they need two pictures.

**1. The floor's rim bricks up the doorways.** In the picture look, a map
that names no look is drawn with the `"outdoor"` one of
`assets-src/tilesets/tiny_tales.ron`. Its `"floor"` layer is a `Corners`
layer (the Fortress sheet's `Floor2`): a floor's edge is half a tile of
brick rim, painted on **every** neighbor that isn't floor. Beside a wall
that is right. Beside a road, grass or a gate it draws a wall across an open
side that units walk through. Counted on the battle maps, floor tiles side
by side with a walkable tile that isn't floor:

| Map | Edges | Where |
| --- | --- | --- |
| `ch04` | 4 | front door (13, 5) to (13, 6); laundry door (21, 10) to (22, 10); the stable's whole open side, (7, 8) and (7, 9) |
| `side_company_ledger` | 3 | the wide doors, (10, 4) to (12, 4) |
| `ch05` | 3 | the street door's gate (13, 8), the two stairs (1, 8) and (26, 8) |
| `ch03` | 36 | doors, the gate passage, towers and the garden's edge |
| `side_letters_home` | up to 20 | floor beside grass, a bridge and water |

A door picture alone would still have the rim across its outer side, so
this is fixed first. Chapter 1's map has its own look and isn't touched.

`ch05` also shows patches of grass in the stone, in two places. The gate
at (13, 8) stands on the grass tile. And where the road meets the wide
pier (y 11, between x 13 and 14), the `"grass"` layer counts a road as
grass and paints over it, while the `"road"` layer has `full: false`, so
it has no picture for the point where all four tiles are road or bridge
(found by reading; check it).

**2. Chapter 4's doors have no picture.** Its battle map
(`assets-private/content/maps/ch04.map`, comments ~:2–14) has two
doors that matter, and neither is a door tile: each is a plain floor tile
(`_`, `floor`: Mov 1 for everyone, Def 0, Avoid 0, `terrain.ron` ~:33) in
a gap of the wall (`#`):

- the hall's **front door** at (13, 5), with an enemy just outside it
  (`assets-private/content/battles/ch04.ron` ~:40);
- the **laundry door** at (21, 10), in the long east wall: the second way
  in, which a battle note (`ch04.ron` ~:126) sends the player to.

The two are in walls that run different ways: (13, 5) is a gap in a wall
running east-west, (21, 10) one in the long wall running north-south. A door
seen from the front fits only the first. The tile above the front door,
(13, 4), is the hall's floor, not wall.

The map's other openings, (20, 5) where the servants' passage meets the
kitchen and the stair at (16, 3), are not doors in the story.

The terrains that look like doors today are both **impassable** and kept
for scene maps: `door` (`▐▌`, picture `dungeons-1/Set_A_Fortress1` tile 27,
`assets-src/tilesets/tiny_tales.ron` ~:128) and `house_door` (Small
Village tile 216 with a lintel on the tile above, ~:161–200). The gate at
(13, 12) is `gate` (Def +3, Avoid +20, the Fortress archway, tile 26).

**What the bought bundle has.** The Tiny Tales library
(`assets-private/library/tiny-tales/`, `cargo shuyi private-assets
--library`) has door sheets with an opening animation, closed to open:
`tilesets/dungeons-1/animated-objects/!$Dungeon_Doors1.png` and
`!$Dungeons_DoubleDoors1.png`, the same in `dungeons-2/`, `overworld/`
(`!$Overworld_Doors1_A.png`…) and `tower/`. In `!$Dungeon_Doors1.png` a
frame is 16 × 32: three kinds of door across, and down each column closed,
open (dark inside), then open with light behind. The door itself is about 20
pixels tall: the lower tile, and a few pixels of arch on the tile above. The
importer reads plain `.png` sheets by their path under
`assets-private/library/` (`tiny_tales.ron` header, 1318), so the doors need
no importer work.

**Every door in those sheets is seen from the front** (all 18 were looked at,
2026-12-22). So the bundle has the front door, and none for the side wall.

**Who else touches these tiles.** `doorway` is a look with the floor's
rules. 1474 later replaces it at (21, 10) with the door kind Nick picks, and
the content test for that tile moves with it; if 1474 is done first, leave
(21, 10) alone. 0338 builds the real doors, which every skin draws facing
both ways: name the layers so that it can reuse them.

## Nick input

None. The front door is in the bundle. Verified by `cargo shuyi frame-png`
pictures of the two doors in the glyph look and the picture look; the pick
goes under `### For the Act 1 playtest (1064)`. **If no picture in the bundle
reads as an opening in the side wall**, leave (21, 10) as the open gap the rim
fix makes, and write a ticket for a side door's art like 0471 (Nick buys art;
he offered). This ticket doesn't wait for it.

## Scope

**In:**
- **No rim on an open tile, on every map** (first, in its own commit). In
  `tiny_tales.ron` the `"floor"` layer names the terrains its rim never
  lands on: every one a unit on foot can enter that isn't in the layer's
  `of` (plain, road, forest, bridge, gate, fort, house, water and the like;
  read them from `assets/data/terrain.ron`). Walls, doors and other closed
  terrains keep the rim. The packed tileset's corner layers can do this
  already (`skip`, which the cliff faces use: `LayerText::Corners`'
  `place`); only the importer's recipe can't say it, so give
  `LayerMap::Corners` a `skip` list (`crates/tools/src/tileset_import.rs`)
  with a test. Do the same for `"indoor_floor"`. The maps don't change.
- **The grass in the stone on `ch05`:** a gate beside a road or a floor
  stands on paving (a `Tiles` layer with `near`, before `"gate"`), and the
  road covers the grass at the wide pier (try `full: true` on `"road"`).
- A **passable door terrain**, e.g. `doorway` ("Doorway"), with the floor's
  rules exactly (Mov 1 for every movement type, Def 0, Avoid 0): a look,
  not a new rule (*the agent's starting rule*; `docs/design/terrain.md`
  gets a line saying so). Not `decoration`.
- Its **glyph look**: two glyphs that read as a way through a wall and
  differ from `door`'s `▐▌`, the wall and the floor (`ascii-art` skill;
  glyphs in the font, `assets/fonts/README.md`; colours from the palette).
- Its **picture look**, in `tiny_tales.ron`, drawn open (*the agent's starting
  rule*: a door that reads as a way in):
  - a **front door** for a wall running east-west, at (13, 5): the open
    door's lower tile;
  - a **side opening** for a wall running north-south, at (21, 10): the floor
    running through the wall, its two ends finished with pieces of the
    bundle's walls or door frames if some fit.

  One terrain does both. A `Tiles` layer picks its picture by the sides
  (`beside` and `sides`, as `"bridge"` does): with `beside: ["wall"]`,
  `".#.#"` is the front door and `"#.#."` the side opening. The front door's
  arch goes on the tile above with a second `Tiles` layer, as `"lintel"`
  does: `of: ["floor"]`, `beside: ["doorway"]`, `sides: {"..#.": …}`. Name the
  layers for what they are (`door_front`, `door_side`, or one `doorway` with
  a comment on each side mix), so that 0338 can reuse them.
  `doorway` joins the `of` lists of `"floor"` and `"indoor_floor"`, or the rim
  would be drawn across it.
- The private side (the `content-change` skill): the edits to `ch04.map`,
  `ch04.ron` and any comment in `ch04.dlg`, all under
  `assets-private/content/`, go in a private branch and pull request, with
  its pin file in this PR (`cargo xtask assets-pin --add`; never edit
  `assets-private.rev`). Run `cargo xtask tileset-import` only to look, and
  leave the packed `tiny_tales.png` and `.ron` uncommitted: the land packs
  them (ADR-0141).
- The Playdate's one-bit look shows it (it uses the glyph skin's glyphs:
  check they read in one bit).
- `ch04.map`: `(13, 5)` and `(21, 10)` become the doorway (a legend letter),
  and the comments name them.

**Out (do not do):**
- Door pictures on other maps: the rim fix covers every map, the new
  doorway tile only Chapter 4. Nor turning scene maps' `door` passable.
- Another tileset for the chapters after the first (1726, either order: if
  it moves these maps first, fix the rim for the maps still drawn with this
  look, and keep the test for all of them).
- An engine change. If `skip` turns out not to be enough, stop and say
  what is missing: it needs an engine change (Nick's OK first, the
  `engine-change` skill): a generic corner-layer option that draws no edge
  toward named terrains.
- Buying art (only through a ticket like 0471, above).
- Doors that open or lock as a rule (0338), and the rule of the door at
  (21, 10) (1474).
- The throne and the gate's art (0471 chose them, 0460 imports; the seize mark is 0488).

## Implementation steps

Expected size: about 60–100 production lines (the recipe's `skip` and its
tileset lines, about 30; a terrain entry, a legend letter, the door's
tileset lines; no importer work for the doors), about 100 of tests, plus the
private repository's map.

1. Read ADR-0038, ADR-0052 (terrain pictures in layers) and the
   `ascii-art` skill; look at the door sheets
   (`private-assets --library`); never commit the art or a crop of it.
2. The rim. Write the painted-sprites test first and see it fail on today's
   file. Then `skip` in the recipe and the importer, the two `ch05` fixes,
   and `cargo xtask tileset-import`. Look at `ch03`, `ch04`, `ch05`, both
   side quests and the scene places with floors (`greywater_boathouse`,
   `greywater_kitchen`) with `frame-png`.
3. Add the terrain and its glyphs; the map letters.
4. The two door pictures; `tileset-import` to look; the private pull request
   and its pin file.
5. Tests and pictures.

## Acceptance criteria

- [ ] On every battle map, no picture of a floor layer's rim is painted on
      a walkable tile that isn't in that layer: a test over the painted
      sprites, with `--features private-assets` (it needs the bought
      tileset, so no gate runs it: run it by hand and say so in the PR).
- [ ] A test with no bought art, so that every gate run has it: in the
      recipe `tiny_tales.ron`, each terrain a unit on foot can enter is in
      the floor layer's `of` or in its `skip`.
- [ ] `frame-png` pictures show the stable, both doors of `ch04` and the
      wide doors of `side_company_ledger` open, and no grass in `ch05`'s
      stone.
- [ ] `doorway`'s rules equal `floor`'s (content test).
- [ ] The door at (21, 10) reads as an opening in a side wall, and the one at
      (13, 5) as a door seen from the front, its arch hiding no unit on
      (13, 4) (`frame-png`).
- [ ] Chapter 4's map has the doorway at (13, 5) and (21, 10)
      (content test on the loaded map).
- [ ] Chapter 4 is still won by its recorded commands
      (`crates/ui/tests/it/ch04_winnable.rs`), and the bots' Chapter 4
      numbers don't move (no rule changed); goldens updated only for the
      terrain's id.
- [ ] `doorway` has its own tile in `tiny_tales.ron`'s `terrain` table and
      its door layer; the picture-look map of Chapter 4 draws both doors
      (a look test reading the sprite items, or the sprite skin's
      snapshot).
- [ ] `frame-png` pictures of both doors in the glyph look, the picture
      look (`--features private-assets`) and the Playdate skin were looked
      at. Every picture goes in the private repository's `pictures/`, none
      in this repository or its PR (ADR-0146).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit / content: the importer's `skip` on a corner layer; the recipe's
  open terrains; the terrain's rules and the map's tiles.
- Private assets: no rim on an open tile, over every battle map.
- Integration: Chapter 4's winnable test.
- Snapshot: the Chapter 4 map snapshots that show the doors.

## Completion notes

*(Filled in by the session that completes the ticket.)*
