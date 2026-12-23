---
id: "1722"
title: "Lamps and fires keep their own light on dusk, dawn and night maps"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1722 — Lamps and fires keep their own light

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

A map's light (0438, ADR-0058, `assets/data/lighting.ron`) grays and tints
every ground picture, flames included. With Chapter 1's map forced to night,
the brightest pixel of its lamps goes from `(255, 255, 153)` to
`(100, 110, 112)`: a dull gray, and a lit lamp can't be told from its post.
The same happens to a burning wood's flames, one of the game's main tile
states, on every dusk, dawn and night map. Many of Act 1's maps are lit that
way and most have woods that can burn. The study's candle and the yard's
fire, shown behind conversations, are darkened too. The only lamps placed
today are on a map at noon.

A drifting effect can already say it makes its own light: `glows: true`
(`assets/effects/README.md`, fireflies; `light_of` in
`map_view/sprite/drift.rs`). Tiles can't.

**Where the light is applied:** the engine's ground painter
(`grid/sprite/ground.rs`) paints every tile, layer and prop with
`Paint::Shaded(light)`. The engine also owns the format of layers and props
and refuses unknown fields. But the game's tileset file has lists of its own
by cell, such as `frames` (1315, `crates/content/src/tileset/frames.rs`),
and the game's skin already redraws ground pictures over themselves
(`map_view/darkness.rs`, `map_view/sprite/trees.rs`). So this can be done in
the game.

## Nick input

None: it follows his answer for fireflies. Whether a flame also lights the
ground around it is his question, asked with 1458's light per tile, not here.

## Scope

**In:**
- A tileset list of glowing cells, and the picture skin drawing them unshaded.
- The burning wood's flames, the lamp, the fire pit and the candle marked,
  in every tileset look that has them.

**Out (do not do):**
- A pool of light on the ground, or flicker: 1458 first, then Nick. For
  places behind conversations, 1719 asks it.
- Any light the rules read, and dark dungeon floors (1445): a tile the party
  doesn't see stays as dark as today.
- The glyph look (no light there), the Playdate, and element states, which
  are drawn unshaded already.
- Which way a tree's crown covers a flame (1636).

## Implementation steps

Expected size: about 100 production lines, judged by `trees.rs`'s repainting,
and a private pull request with the tileset built again.

1. **Format** (`crates/content/src/tileset/`, a list beside `frames`):

   ```ron
   glows: [
       (at: (10, 9)),                  // the flames: the whole picture is light
       (at: (14, 23), lit: (6, 33)),   // the lamp: only what the cell `lit` shows
   ],
   ```

   `at` is a cell the tileset draws. `lit` is a picture of the same size with
   the flame alone, for a picture that mixes a post and a flame. A cell that
   loops through `frames` glows in all its frames, so `lit` may loop too,
   with the same times. Refuse an `at` nothing draws, as `frames` does.
   Document it in `assets/tilesets/README.md`.
2. **Importer** (`crates/tools/src/tileset_import.rs`,
   `assets-src/tilesets/tiny_tales.ron`): mark which pictures glow. For the
   lamp, fire pit and candle, list the sheet's flame colors, and have the
   importer write the `lit` cells holding only those pixels, for every frame.
   The burning wood's flames are a layer of their own: no `lit`. Run it, and
   land the tileset through the `content-change` skill.
3. **Skin** (`map_view/sprite.rs`, `SpriteUnits::paint_under`, before the
   element states and the trees): go through the ground's items from
   `ground_from`. For each `Paint::Shaded` sprite whose source is a glowing
   cell, add a copy with the same place and clip, its `lit` source if any,
   and `Paint::Image`. Then lay the ranges' washes and outlines on it again,
   as `trees.rs` does with `ground_tints`: share that code. At noon nothing is
   added. Go through the items once, and only when the light isn't plain.
4. Check a dark dungeon floor: `darkness.rs` copies every ground sprite over
   unseen tiles in the dark light, the new copies too, so flames there stay
   dark. If 1458 is done, the engine shades those tiles itself and nothing
   covers the copies: then add none on an unseen tile. Add a test.
5. If the copy can't work (a flame that isn't fully opaque shows its shaded
   self through), the clean way is a flag on a tile picture that skips the
   scene's light: it needs an engine change (Nick's OK first, the
   `engine-change` skill). Don't wait for it.

It is a skin's matter only (ADR-0038): the scene and `core` don't change.
Other places that draw with the map skin get it too and are checked by
picture: conversation places, the opening cinematic's map shots, the debug
tools.

## Acceptance criteria

- [ ] `a_glowing_cell_has_the_same_pixels_at_noon_and_at_night`, for a layer,
      a prop with a `lit` part and an animated cell; the same prop's other
      pixels are shaded.
- [ ] A move range over a glowing cell still tints it.
- [ ] An unseen tile of a dark floor looks as it does today.
- [ ] At noon the skin adds no sprite.
- [ ] The bought tileset marks the burning flames, lamp, fire pit and candle
      in each look (`crates/content/tests/it/private_assets.rs`).
- [ ] `cargo shuyi frame-png --battle ch01 --light night` shows lit lamps;
      pictures of it and of a burning wood at dusk are shown with the private
      pull request, never committed here.
- [ ] `cargo shuyi bench` stays within its budgets in CI.
- [ ] *Lighting is set per map* in `docs/design/look-and-feel.md` says that
      flames keep their own colors, marked as the agent's starting rule, and
      part 7 of the GDD if its text on light is now wrong.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the format and its refusals, frames of a glowing cell, the importer's
  `lit` cells.
- Integration: painted pixels at noon and night on the public test tileset
  (`assets-test/tilesets/`), which gets a glowing layer and prop.
- Snapshot: none in the glyph look changes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
