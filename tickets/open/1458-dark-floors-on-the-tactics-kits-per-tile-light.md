---
id: "1458"
title: "Dark floors on the tactics kit's per-tile light"
type: infra
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["engine#3286"]
nick_input: none
completed:
---

# 1458 — Dark floors on the tactics kit's per-tile light

## Context

1278 painted a delve's dark floor in every map skin, as layers of the
battle map's scene the game's own skins paint (`map_view::scene::dark`,
`map_view::darkness`). The engine-friction review of 1278 (ADR-0092,
`docs/engine/friction.md`) found two workarounds for the tactics kit's
assumptions, both marked `// engine-friction: engine#3286`:

- **The kit paints every range layer.** A dark floor's layers aren't
  ranges (no outline, no spread from a unit, no relief), so
  `MapSkin::paint_battle` clones the scene and takes them off it
  before the kit's skin paints the rest, then wraps the skin's painter
  of units (`InTheDark`) to paint them.
- **The kit has no light per tile.** A map's light (`MapLook::light`,
  ADR-0058) shades every ground picture alike. To shade only the tiles
  the party doesn't see, the picture look draws the ground's pictures
  a second time over them in the `dark` light, clipped to each tile
  (`InTheDark::paint_pictures`): about twice the ground's sprites on a
  dark floor.

The element states on tiles (1440) ride the first workaround too:
`map_view::scene::states`'s layers (`~wet`, `=frozen`, `%steam`,
`#charged`, `&oily`, `^burning`) are taken off the scene in
`MapSkin::paint_battle` beside the dark floor's. The glyph and one-bit
looks paint them in a second wrapper of the units' painter
(`map_view::states::OnTheGround`). The picture look's are painted by
`map_view/sprite/states.rs` (1535): `paint_ground` under the units,
`paint_steam` over them. That file **stays**: engine#3286's tile marks
replace only how it learns which tiles hold which state.

Amended 2026-12-22 (full audit,
[report](../../docs/research/2026-12-22-full-audit.md)):
two faults of the picture look on a dark floor. No battle a player can
open is dark yet (the delve screens are 1281), so nobody has seen them.

- **Steam shines in the dark.** The dark shades only what lies on the
  ground (`InTheDark::paint_under`). `paint_steam` runs later, in
  `SpriteUnits::paint`, so steam on an unlit tile is a bright white
  cloud. The glyph look paints its states before the dark, so there it
  is shaded.
- **The red glow paints shapes that should be invisible.** The glow's
  loop in `InTheDark::paint_pictures` copies every picture on a glowing
  tile in solid red and *replaces* its opacity. That includes the
  sprites of opacity 0 which only mark where a charged field may show
  (`Frame::faded(0)` in `paint_ground`), one set of them 5 pixels higher
  (`CHARGE_RISE`), so red puddle shapes appear. Faint pictures (the mist,
  the ripple's light) come out as strong as solid ones.

The generic shape (the leak test passes: no class, unit or faction): a
**light per tile** in the kit's scene (`TileView`, say a named light,
`None` = the map's), which its glyph skin dims a tile's cells by and its
sprite skin shades a tile's pictures by. The kit makes no soft edge: the
game picks an edge tile's light itself (`dark_edge`), as now. Another grid-tactics game with fog of war, a night
map with torches, or 1445's burning tiles and braziers would want it
unchanged.

## Nick input

None. Nick said yes to the engine ticket on 2026-12-03: engine#3286
(ibasho-corp/shuyi-engine#811), a light per tile in the grid scene
and tile marks the kit's skins leave to the game.

## Scope

**In:**
- Once the pin has engine#3286 (the `engine-change` skill, step 7):
  the game's dark floors on it, the unlit tiles as the scene's per-tile
  light and the eyes and the glow as its tile marks, the two
  workarounds deleted.
- The element states as tile marks too. What goes: `states::take`,
  `Grounds::take`, the scene clone in `paint_battle` and the
  `OnTheGround` wrapper.
- The two faults above: steam on an unlit tile is shaded as the ground
  is, and the glow follows each picture's own opacity.

**Either order with 1281** (delves on screen): if 1281 is ready while
engine#3286 is still open, players would see the two faults first. Then
fix them there, or in a small ticket of their own, and strike them here.

**Out (do not do):**
- The hints (eyes, red glow): they stay this game's marks, painted by
  its own skins.
- Light from the elements (1445), unless it lands first: then both use
  the per-tile light.
- Whether a tile's state should show at all outside the party's sight.
  `delves.md` doesn't say; 1457's third question asks Nick. Until he
  answers, states stay shown, shaded.

## Implementation steps

1. Move the pin past engine#3286 if it isn't (`engine-change` §7).
2. Set the unlit tiles' light (`dark`, `dark_edge`) in
   `BattleScreen::scene` (`screens/battle/dark.rs`) and lay the eyes and
   the glow as tile marks; delete `InTheDark::paint_pictures`'s copies of
   the ground, its cell shading and the dark-layer split in
   `MapSkin::paint_battle`. The glow (under the units) and the eyes
   (over them) stay this game's to paint. `Night::depth` (which of the two
   lights a tile gets) moves to where the scene is laid.
   The Playdate keeps its own fill (`map_unlit`'s dither, `map_glow`'s
   lines), painted from the marks in `OneBitUnits::paint_under`: a shaded
   color isn't one of its inks. The kit's one-bit style shades the cell's
   ink too, so don't give a tile a light in that look, or set the ink again.
3. Lay the states as marks where they are layers today, and read them
   from `scene.marks`:
   - the picture look in `sprite/states.rs`, in `paint_ground` and in
     `paint_steam`, which runs from `SpriteUnits::paint`;
   - the glyph look in `GlyphUnits::paint_under` and the Playdate's in
     `OneBitUnits::paint_under`, with `OnTheGround::paint_cells`'s code,
     first in the function. `SpriteUnits::paint_under` needs it too where
     the tileset has no terrain pictures (glyph ground).
4. The kit shades only what the kit draws. The old copies also darkened
   what this game's painters add to the ground: the states, the trees
   (`TreePainter`), the kegs and the low drifting shade. Give each of them
   its tile's light, by one helper that reads the scene's light at a
   position (`Paint::Shaded` for a picture, `Light::apply` for a cell).
   `paint_steam` uses the same helper.
5. In the glow, skip a sprite of opacity 0 and multiply the glow's
   strength by the sprite's own opacity. Weigh first one rectangle a tile,
   in the glow's color at its strength (`Overlay::with_opacity`, engine
   2337, in the pin since 2026-12-24), in place of a solid copy of every
   picture there: then neither fault can happen, and no recolored copy is
   made. Check two things: the copies add up today where pictures overlap,
   so compare the look; and the trees read the ground's washes as
   `Paint::Solid` sprites (`ground_tints` in `map_view/sprite/trees.rs`),
   so they must take the rectangle too.

## Acceptance criteria

- [ ] No `engine-friction: engine#3286` marker is left.
- [ ] The look tests of `map_view/darkness/tests.rs` still pass, read
      through the kit's per-tile light. Those that test the old way
      (`the_layers_come_off_the_scene_and_a_lit_scene_has_none`,
      `the_picture_look_draws_the_ground_again_in_the_dark_light`,
      `the_picture_look_draws_a_ranges_lines_again_over_the_dark`) are
      rewritten for the result: the ground is in the dark's light, drawn
      once, and a range's lines still show over it.
- [ ] `every_state_painted_over_time`'s snapshot
      (`map_view/sprite/states/tests.rs`) is unchanged.
- [ ] In the picture look, steam on an unlit tile is in that tile's light;
      on a lit tile it is drawn as today.
- [ ] A charged tile under the red glow gets no red sprite from a sprite
      of opacity 0, and a faint sprite's glow is fainter by its opacity.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a dark tile's colors in each skin, with a state, a tree and a
  keg on it.
- Unit: a steam tile out of sight; a charged tile under the glow (write
  both first and see them fail).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
