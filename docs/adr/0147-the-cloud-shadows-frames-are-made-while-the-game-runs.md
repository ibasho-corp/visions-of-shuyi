# ADR-0147: The cloud shadows' frames are made while the game runs

- **Status:** Accepted
- **Date:** 2026-12-20
- **Related tickets:** 1550 (this), 1521 (the look), 1316 (drifting
  effects)
- **Amends:** ADR-0038 ("a picture is a sprite item from an asset file"):
  one effect's picture is made by the game's code

## Context

The cloud shadows are the one effect the game's own code makes
(`docs/design/look-and-feel.md`, *Cloud shadows*: Nick's exception to
*Motion is drawn by an artist*). Ticket 1521 left a script,
`tools/effects/cloud_shadows.py`, that draws the look he picked as a
sheet: 256 frames of 256 × 256 pixels, 16 across, a 4096 × 4096 picture
for `assets-private/game/effects/`.

Working ticket 1550, the sheet turned out to cost more than it looks:

- **Memory.** The file is 277 KB, but the engine decodes an image to RGBA
  (64 MB) and makes a texture of it (64 MB more) the first frame it is
  drawn, and never frees either. The web target's whole budget is 256 MB
  (`docs/targets.md`).
- **Credits.** Every file under `assets-private/game/` must be covered by
  a credit entry with a `THIRD_PARTY_ASSETS.md` row
  (`every_bought_file_has_a_credit`, `private-assets --pin`), and this
  file is nobody's but ours.
- **A build without the private repository** would show no cloud shadows,
  though nothing in them is bought.

Nick, 2026-12-20, on seeing the sheet's size: "this is just for clouds?
tbh I feel like its low CPU and more efficient to just generate on the
fly right?", then asked for the GPU to be weighed, for the cost to be
under a millisecond, and whether most of it could be cached.

Measured on his machine (a standalone build of the same loop, `-O`; all
256 frames compared with the script's sheet):

| How a frame is worked out | A frame | Pixels differing from the sheet |
| ---- | ---- | ---- |
| The script (numpy) | 265 ms | — |
| Every puff over the whole frame, one `exp` a pixel a line | 10.2 ms | 0 of 16,777,216 |
| Each puff only within 4 of its radii | 3.5 ms | 0 |
| The same, each value from its neighbour's | 0.34 ms | 0 |

The engine has pictures a skin paints at run time (its ADR-0078:
`Painted`, kept in the frame's buffer by name, uploaded when its revision
moves) and no way for a game to run a shader of its own.

## Decision

1. **An effect file may hold `clouds` in place of `image`**
   (`assets/effects/README.md`): the shade's colour and darkness, the
   threshold, and every puff as eight numbers. Exactly one of the two.
   `assets/effects/cloud_shadows.ron` is written whole by
   `tools/effects/cloud_shadows.py`, whose numbers and seed are still the
   look Nick picked; nobody edits the puffs by hand. There is no sheet and
   no private file.
2. **`trpg_content::effect::clouds` works a frame out**:
   `Clouds::shade(frame, frames, size)` answers which pixels are in
   shade, a pure function with no clock or I/O (ADR-0004), in `f64` and
   `f32` through `libm`, so every target makes the same frames. A puff's
   field `e^(-d²/r²)` is the product of a line of values across and one
   down; each line is worked out only within 4 radii of the puff, each
   value from its neighbour's by one multiplication (three `exp` calls a
   line). A test pins frames of the game's file to counts and pixels read
   from the script's sheet.
3. **The sprite skin paints the frame into one engine `Painted` picture**
   (`crates/ui/src/map_view/sprite/drift/made.rs`), in the map's light,
   and tiles it over the map exactly as it tiles a sheet's cell, on the
   layer the drift asks for. It makes the picture again only when the
   loop steps to another frame (8 times a second for the cloud shadows),
   the light changes or the map does. The picture's last row, never
   drawn, is a label saying what it holds, because the table keeps a
   picture between frames but nothing about it.
4. **A map shows one effect the game makes**: the frame keeps one such
   picture. The loader refuses a battle that names two. A game staged for
   a Guides picture names its picture apart (`ctx.game.staging`), since
   its frame is copied into the player's.
5. **This is the only exception to ADR-0038's rule.** A new picture the
   game makes needs its own decision by Nick (the design's *Motion is
   drawn by an artist*), not only this ADR.

## Consequences

- The cloud shadows cost about 0.3 ms eight times a second (under 0.3 %
  of one core) and about 260 KB, against 128 MB for the sheet. A dev
  build, which doesn't optimize the game's own crates, takes about 5 ms a
  frame.
- Every build shows them, with or without the private repository, and
  there is nothing to credit or pin.
- Changing the look is a number in the script and one run of it; the
  effect file's diff shows the change.
- The game now has code that draws pixels, in one place. `Clouds` and
  `made.rs` are the whole of it.
- The label row is a workaround: the engine's picture table can't say
  what a picture holds. The PR's `Engine friction:` line names it.
- The frames are no longer checked by eye against a file: the pinned
  counts are what says the look hasn't moved.

## Alternatives considered

- **The sheet, as 1521 planned** — 128 MB for one effect, a file that is
  ours in a folder where every file must be credited to a seller, and no
  cloud shadows in a public build.
- **A fragment shader on the GPU** — the right tool for work done at
  every screen pixel every frame. Here the work is one 256 × 256 picture
  eight times a second, and the GPU already does the per-frame part
  (drawing the tiled picture over the map). A shader would need an engine
  feature that doesn't exist (a game's own shader, on desktop and WebGL),
  and the headless painters (`frame-png`, the tests, the one-bit
  renderer) would still need this CPU code. It would save about 3 ms of
  CPU a second. Worth an engine ticket when an effect needs per-pixel
  work every frame (water, heat haze, light); not for this.
- **Keep every frame once made** (256 one-bit masks, 2 MB) — after the
  neighbour-by-neighbour change it would save the same 3 ms a second, for
  2 MB and state that outlives the frame. Not worth it.
- **Fewer radii** (3 instead of 4) — 20 % faster and 82 pixels of the 16.7
  million differ from the look Nick picked. Kept exact.
- **Work the frame out in the screen's logic and carry it in the view** —
  the view would carry 65,536 pixels a frame for something only one skin
  draws, at one tier.
