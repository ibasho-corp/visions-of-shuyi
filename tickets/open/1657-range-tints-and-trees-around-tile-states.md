---
id: "1657"
title: "Tile states on the map: trees near a puddle stop flashing blue, and ranges show over oil, ice and water"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1657 — Tile states on the map: trees near a puddle stop flashing blue, and ranges show over oil, ice and water

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), both seen in the
game's own frames. In the picture look the engine's map kit paints the
ground, then the range tints and outlines, then calls the game's
`SpriteUnits::paint_under` (`crates/ui/src/map_view/sprite.rs`). That lays
the tile states' pictures (1535, `sprite/states.rs`, `paint_ground`), then
the big trees (1356, `sprite/trees.rs`). Two things go wrong:

1. **Trees flash pale blue.** A tree copies the range tints of the tiles it
   covers onto itself. `ground_tints` finds them by reading every buffer item
   from `ground_from` to the end and taking each `Paint::Solid` sprite for a
   tint. The light a puddle's ripple leaves on the shore (`paint_ripple`,
   `LAP`) is such a sprite too, 4 × 4 tiles big, so trees within about two
   tiles turn light blue in hard strips, for most of every 3.6 s.

   To see it: in `ch01`, hit an enemy beside a wood with a Water art. Only
   with idle motion on, at the Full graphics tier.
2. **Ranges vanish under the states.** The pictures cover the tints. In
   `test_elements`, select the lord: the oily tiles (5..7, 4) are a plain
   black slab, and the puddle on (6, 3) hides the middle of its tile's tint,
   while the tiles around are blue and red. So the player can't tell whether
   an oily tile can be reached or attacked. Ice and charged water are drawn
   the same way (from the code, not seen in a frame).

## Nick input

None. The whole range is meant to be seen (`docs/design/look-and-feel.md`,
*Range tiles*); this keeps his colors and their strength.
Verified by tests and `cargo shuyi frame-png` pictures.

## Scope

**In:**
- Trees copy only what the kit's ground painted.
- The tints the kit painted (move, attack, danger zone, heal, exit, seize,
  keg blast) and their outlines, laid again over the state pictures.

**Out (do not do):**
- The states' pictures, motion and rules, and how strong a range is.
- Patterns that jump while the map scrolls.
- Trees that burn (1636) and what a cast would hurt (1654).
- Steam, which lies over the units.
- The engine's kit; the glyph and Playdate skins, which draw no such
  pictures; the title, its cinematic shots and the debug tools, whose maps
  have no states and must look as today.

**With other tickets**, either order: 1636 changes where trees stand, in the
same painter; 1655 gives the rewind map its tile states, which then get
this fix through the same skin.

## Implementation steps

Expected size: about 60 production lines.

1. **Pictures before**, with the private art (`cargo shuyi private-assets`):
   both cases above. Keep them under `target/`, in no commit (ADR-0146).
2. **Trees.** At the top of `paint_under`, before `states::paint_ground`,
   keep `buf.items().len()` as the ground's end. Read the washes and
   outlines once from `ground_from..ground_to` with `ground_tints`, and give
   them (or that range) to `TreePainter`.
3. **Ranges.** After all states are laid and before the trees, lay each wash
   again on the tiles that have a state and on their neighbors, which a
   patch spills onto:
   - copy the kit's wash sprite (its paint, opacity and clip, which is one
     tile), kept to the pixels the state pictures cover, so bare ground is
     never tinted twice;
   - the buffer has only 4 masks and all are used (`WATER`, `ICE`, `CHARGE`,
     `IN_STEAM`). A mask is read in the order things are drawn, so one can be
     reused once its first reader is done: after the mist, let the oil's
     pictures and an unseen copy of the water's (`faded(0)`, as the charged
     field does) mark `ICE` too, and draw the washes `Inside` it. One mask
     also means that two patches side by side don't tint twice;
   - then add again the outlines that cross those tiles, as
     `TreePainter::paint` does for its trees.

   Do nothing when no state is shown or no tint was painted, so such a frame
   stays the same item for item.
4. **Pictures after**, at 2x and 4x, with the move and attack ranges and
   with the danger zone on. A player must still tell oil, ice and water
   apart under the tint. If one can't be told, make the wash over the states
   weaker with one constant marked *tunable*, and say so in the PR.

## Acceptance criteria

- [ ] A tree beside a wet tile, with no range shown, has no tint at any
      moment of the ripple.
- [ ] In `test_elements`, with the lord selected, each oily, frozen and wet
      tile in reach shows the same range color as its neighbors.
- [ ] No tint reaches past the tile it belongs to.
- [ ] With no range, or with no state, the frame is unchanged (existing
      snapshots don't move).
- [ ] The ticket changes no game system: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- `sprite/trees.rs`: a forest tile beside a wet one, the clock at 500 ms, no
  range: no tree sprite is `Paint::Solid` (fails today). The same with a move
  range on the tree's tile: exactly one wash.
- `sprite/states/tests.rs`, for an oily, a frozen, a wet and a charged tile
  under a move range: after the state's last sprite comes one wash for that
  tile, with the kit's color and strength, clipped to the tile and masked;
  two states side by side give one wash per tile; its outline is laid again.
- `sprite/states/tests.rs`: states with no range, and a range with no
  states, give the same items as before.

These are tests of a look, so they may read the buffer's sprites (ADR-0038).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
