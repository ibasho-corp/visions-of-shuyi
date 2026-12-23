---
id: "1462"
title: "Guide pictures frame the same tiles in the glyph look"
type: bug
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1462 — Guide pictures frame the same tiles in the glyph look

## Context

1459 made each Guides topic's picture name a region of its staged
screen, in cells (`show`, `Show`: `trpg_content::guide_picture::Rect`),
which Vix's box and Guides frame whole. The rows in the private
repository's `content/data/guide_pictures.ron` were written by watching
each loop in the **picture look** (Options' *Map look: Pictures*, the
default), where the map is at its 2× zoom, a tile 4 × 2 cells, and
scrolls with the camera: Chapter 1's lead at cells (17, 22).

In the **glyph look** (*Map look: Glyphs*, and every build without the
bought art) a tile is 2 × 1 cells and the map is centred in the map
view: the same lead is at (20, 19), the brigand the sergeant attacks at
(31, 17) instead of (41, 18). Windows over the map that keep their
place (the side panel's forecast and tile lines, Options, the end-turn
question, a unit's details) frame the same in both looks; what is on
the map (the cursor, a unit, its path and its menu beside it) is framed
by cells that, in the glyph look, hold another part of the map. 1459's
dumps of both looks (its completion notes) found the attacking lesson's
sergeant just outside Vix's box in the glyph look.

2026-12-16 (ticket 1522): the player's map zoom is now 4× by default,
but a picture's map is staged at 2× whatever it is (`PICTURE_ZOOM`,
`crates/ui/src/screens/battle/guides/picture.rs`), so "the map at its 2×
zoom, a tile 4 × 2 cells" still holds for the pictures.

**This goes first.** 1461 (a bigger picture in Guides) and 1427 (the
topics turn 1 can't stage) write rows of the same private file, so both
should use this ticket's region format.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the order is settled. *Proposal for Nick:* merge this ticket into 1461 (the
same loader, private rows and test), for one private pull request instead
of two.

## Nick input

None. Verified by `frame-png` pictures in both looks on the public Quick
Battle.

## Scope

**In:**
- A region on the map names **tiles**, not cells: `show` and `Show`
  take either a cell rectangle (a window: the forecast, Options) or a
  tile rectangle (`Tiles((x: .., y: .., w: .., h: ..))`, the map's
  tiles), which `Picture` turns into cells through the staged battle's
  map skin (`MapSkin::tile_cells` over its `MapScene`) each frame, so
  it follows the look, the zoom and the camera.
- A unit's menu beside it: a tile region that holds the unit and a few
  tiles beside it, or a cell region read from the menu's own place if
  the battle's view exposes it (decide by reading
  `screens/battle`'s unit menu placement).
- Rewrite the rows' map regions as tiles (`content-change` skill); the
  loader checks a tile region against the battle's map size.
- 1459's integration test runs in both looks.

**Out (do not do):**
- Bigger regions and a bigger picture in Guides: 1461, which waits for
  this ticket. Here each region keeps the part of the map it frames today,
  and still fits Vix's box (22 × 12 cells).
- New topics' rows: 1427.
- The Playdate: no pictures there.

## Implementation steps

1. `trpg_content::guide_picture`: a region is `Cells(Rect)` or
   `Tiles(Rect)`; the loader's checks (cells on the screen; tiles on
   the battle's map).
2. `Picture::region` turns a tile region into cells through the staged
   game's battle screen and map skin; `frame_at` is unchanged.
3. The rows: map regions as tiles; the windows' stay cells.
4. Tests in both looks; `frame-png` pictures in both.

## Acceptance criteria

- [ ] In both map looks, every topic's frame holds its whole region at
      each step (1459's integration test, in both looks).
- [ ] The attacking lesson's sergeant and brigand show in Vix's box in
      the glyph look (a `frame-png` picture in the PR).
- [ ] A tile region off the battle's map is a loader error.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a tile region's cells in each look (the map skin's
  `tile_cells`), the loader's checks.
- Integration (private assets): 1459's test in both looks.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
