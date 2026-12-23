---
id: "1636"
title: "Fire on Chapter 1's woods: the burning preview shows over the trees, and the other trees stay put"
type: bug
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1636 — Fire on Chapter 1's woods: the burning preview shows over the trees, and the other trees stay put

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), seen in the
game's own frames. In the picture look, a map look may have trees bigger
than a tile (ticket 1356, `docs/design/look-and-feel.md`, *Woods: trees by
footprint*): a big tree on 3×3 forest tiles, half-size ones (one tile wide,
two tall) on the rest. Only `ch01` uses such a look today. Fire turns
`forest` into `burning`, then `burnt` (`docs/design/magic.md`). Two things
go wrong:

1. **The preview is hidden.** `magic.md` (*On a tile*) says every tile the
   spell can change is drawn as the terrain it would become while the
   target is picked. The battle screen sets `tile.becomes` on the scene
   (`crates/ui/src/screens/battle/mod.rs`, `Mode::CastTarget`), but
   `TreePainter::placed` (`crates/ui/src/map_view/sprite/trees.rs`) reads
   only the live terrain, and the trees are painted after the ground. The
   whole tree covers the flames; a few orange pixels show by its trunk.
2. **Trees move when a tile burns.** `place()`
   (`crates/content/src/tileset/trees.rs`) fills the *current* forest from
   nothing every frame, so one tile less places the wood again. On
   `ch01.map` (52 forest tiles, 29 trees), burning any one of 24 tiles
   makes a tree appear in a new place, and 5 tiles, such as (8, 2) and
   (15, 10), also remove a tree that didn't stand on them. After a cast on
   (2, 10) the tree there reappears one tile higher.

A third is likely from the draw order but **was not seen in a frame**: the
crown of a tree whose trunk is on the tile below may cover the flames of a
burning tile, which nobody can enter.

## Nick input

None. The rules of what burns and how woods look are decided; this makes
the picture follow them. Verified by tests and `cargo shuyi frame-png`.

## Scope

**In:**
- Trees placed once from the battle's starting terrain; a change of terrain
  only takes away trees that stood on the changed tile.
- While a cast target is picked, the flames show on each tile that would
  burn.
- A crown never hides a burning tile, if a frame shows that it does today.
- The battle screen and the rewind screen, which both paint through
  `crates/ui/src/map_view/skin.rs`.

**Out (do not do):**
- The fire rules, the terrain data, the bought art and the tileset file.
- Trees near a puddle, and range tints over tile states (1657).
- Who the cast would hurt (1654).
- The title, its cinematic shots and the debug tools: they paint maps that
  never burn, through the same skin with no starting terrain given, and
  must look as today. The Playdate and glyph skins draw no such trees.
- The backdrop of a scene marked `@place battle` (`BattleScreen::place`): it
  keeps placing trees on the live terrain. No shipped scene was found that
  shows it.

**With other tickets:** 1370 re-cuts the same trees in autumn colors and
1655 builds the rewind map and the battle map from one scene function.
Either order works: this ticket changes where trees stand, never their
frames; if 1655 is done, pass the starting terrain in its one function.

## Implementation steps

Expected size: about 110 production lines.

1. **Look first.** With the private art (`cargo shuyi private-assets`),
   take `frame-png` pictures of `ch01` with a mage aiming Fire at a forest
   tile, after the cast, and after a cast on the **upper** tile of a wood
   two tiles tall (does the lower tree's crown hide the flames?). Keep them
   under `target/`; they go in no commit (ADR-0146).
2. **Write the failing tests** (below).
3. **Placement** (`crates/content/src/tileset/trees.rs`): a pure function
   beside `place()` taking the starting forest and the forest now. It
   places the trees of the starting forest, then:
   - a half-size tree stays while its **trunk** tile is forest. The tile
     its crown covered gets no tree of its own: the darker forest floor
     already marks it;
   - a big tree goes when any of its nine tiles is no longer forest, and
     half-size trees fill the forest left **among those nine tiles**, by
     the same bottom-up pass; no other tree changes;
   - with both forests equal the result is `place()`'s.

   A tree's kind and phase come from its trunk's place, so a tree that
   stays keeps both. The result depends only on the two grids, so a rewind
   or a loaded save shows the same trees.
4. **The starting terrain reaches the painter.** `BattleHistory::state_at(0)`
   is the battle's start, also after a suspended battle is resumed
   (`BattleScreen::resume`) and in `RewindScreen::new`. Keep its tile grid
   once in each screen (don't replay it every frame) and put it in the two
   views beside `map`. `resume` builds the screen from the battle as it is
   now and then swaps the history in: take the grid again there. `MapOver`
   in the map skin can carry it to `SpriteUnits` and `TreePainter`; the
   rewind skin (`glyph/rewind.rs`) calls `paint_on`, which passes no
   `MapOver`, so it changes to `paint_battle`. With none given, the starting
   terrain is the live one.
5. **The preview.** In `TreePainter`, a scene tile whose `becomes` is a
   terrain outside `Trees::of` counts as no longer forest. That shows the
   wood as the cast would leave it. If a big tree breaking into small ones
   while aiming reads badly in a frame, leave the big tree out whole for
   the preview instead, and say which in the Completion notes.
6. **Crowns over flames**, only if step 1's picture shows it: keep the
   flames visible on a tile that is, or would become, burning (paint its
   flames again over the crown, or clip the crown there). Pick by the
   frame. The painter already repaints range outlines over crowns
   (`ground_tints`); follow that.
7. Repeat step 1's pictures and compare.

## Acceptance criteria

- [ ] On `ch01`, while Fire's target is picked, every forest tile that would
      burn shows its flames: no trunk stands on it and no crown hides them.
- [ ] After the cast and after the burn-out, every tree that didn't stand
      on the burnt tile has the same trunk, kind and phase as before.
- [ ] Canceling the cast brings back exactly the trees from before.
- [ ] The rewind screen shows the trees as the battle showed them then.
- [ ] `ch01`'s first frame is unchanged (no snapshot of it moves).
- [ ] The ticket changes no game system: no GDD edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property (`trpg-content`): for a random forest and any one tile burnt,
  every tree whose footprint doesn't hold that tile is unchanged and no
  tree is added outside a removed big tree's nine tiles; with nothing
  burnt the result equals `place()`.
- Unit (`trpg-content`): a 3×3 wood with one corner burnt; a 1×2 wood with
  its lower tile burnt (no tree left), then its upper (the tree stays).
- Sprite skin (`sprite/trees.rs`, on its `tree_sprites` helper): a scene
  with `becomes: burning` on a trunk tile has no tree sprite there; the
  same after the terrain changed; a map painted with no starting terrain is
  as today.
- Screen (`crates/ui`): the battle and rewind views carry the starting
  terrain after a cast and after a resume.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
