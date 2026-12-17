---
id: "1458"
title: "Dark floors on the tactics kit's per-tile light"
type: infra
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1278", "engine#3286"]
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
  `MapSkin::paint_drifting` clones the scene and takes them off it
  before the kit's skin paints the rest, then wraps the skin's painter
  of units (`InTheDark`) to paint them.
- **The kit has no light per tile.** A map's light (`MapLook::light`,
  ADR-0058) shades every ground picture alike. To shade only the tiles
  the party doesn't see, the picture look draws the ground's pictures
  a second time over them in the `dark` light, clipped to each tile
  (`InTheDark::paint_pictures`): about twice the ground's sprites on a
  dark floor.

*2026-12-17 (1440):* the element states on tiles ride the first
workaround too: `map_view::scene::states`'s layers (`~wet`, `=frozen`,
`%steam`, `#charged`, `&oily`, `^burning`) are taken off the scene in
`MapSkin::paint_drifting` beside the dark floor's, and painted by a
second wrapper of the units' painter (`map_view::states::OnTheGround`).
engine#3286's tile marks cover them; moving to them deletes both.

The generic shape (the leak test passes: no class, unit or faction): a
**light per tile** in the kit's scene (`TileView`, say a named light,
`None` = the map's), which its glyph skin dims a tile's cells by and its
sprite skin shades a tile's pictures by, with a soft edge between tiles
of different lights. Another grid-tactics game with fog of war, a night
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

**Out (do not do):**
- The hints (eyes, red glow): they stay this game's marks, painted over
  the units.
- Light from the elements (1445), unless it lands first: then both use
  the per-tile light.

## Implementation steps

1. Move the pin past engine#3286 if it isn't (`engine-change` §7).
2. Set the unlit tiles' light (`dark`, `dark_edge`) in
   `BattleScreen::scene` (`screens/battle/dark.rs`) and lay the eyes and
   the glow as tile marks; delete `InTheDark::paint_pictures`'s copies,
   its cell shading and the dark-layer split in
   `MapSkin::paint_drifting`. The eyes and the glow stay this game's to
   paint (`InTheDark::paint_over`).

## Acceptance criteria

- [ ] No `engine-friction: engine#3286` marker is left.
- [ ] The look tests of `map_view/darkness/tests.rs` still pass, read
      through the kit's per-tile light.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a dark tile's colours in each skin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
