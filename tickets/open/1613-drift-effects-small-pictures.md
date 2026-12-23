---
id: "1613"
title: "Drifting effects draw from their few real pixels, not 25 MB pictures"
type: infra
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1613 — Drifting effects draw from their few real pixels, not 25 MB pictures

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

The six bought effect sheets (`assets-private/game/effects/`: `ash`,
`fireflies`, `leaves_autumn`, `leaves_summer`, `petals_spring`,
`snow_light`) are 4096 × 1536 pixels each: 96 frames of 256 × 256. A file
is about 50 KB, but decoded it is 25.2 MB. The six take 151 of the 172 MB
that all the game's pictures decode to; no other picture is over 2 MB.
Only 0.16 to 0.25% of their pixels are drawn: 9,875 to 15,496 in a whole
loop, at most 169 in one frame.

The engine decodes and uploads a picture in the first frame that draws it
and never frees it (its `crates/app/src/image_textures.rs`, and
`draw_sprite` in `render.rs`). In a light other than noon it makes the
plain texture, then decodes the file again and keeps a second, shaded one.
So an effect costs 25 MB at noon or when it glows, and 50 MB on a dawn,
dusk or night map, which most battle maps are. The web's whole heap budget
is 256 MB. These sizes are computed from the code and the pictures, not
read from a GPU, and the hitch of the first draw was never timed.

ADR-0147 refused a sheet for the cloud shadows for this same reason and
paints their frame into one small engine `Painted` picture
(`crates/ui/src/map_view/sprite/drift/made.rs`), again only when the loop
steps. The bought sheets, drawn as sprites since ADR-0137, were not
revisited.

No battle names a bought effect yet; 1370 to 1377 will. Best done before
1370, but it blocks none of them: a battle file's `effects:` line is the
same before and after.

## Nick input

None. Nothing the player sees changes: tests prove every frame identical.

## Scope

**In:**
- Each drawn effect's frames kept as sparse pixels (x, y, color), and
  painted through the path `made.rs` already has.
- Several painted effects on one map at once (`ch01` will show cloud
  shadows and leaves).
- A warning when a private change adds a picture over 4 MB decoded.
- An ADR amending ADR-0137 and ADR-0147, and `assets/effects/README.md`.

**Out (do not do):**
- Any change to an effect's look, speed, density or tiling.
- `Clouds::shade`, bursts, critters, state pictures, the glyph look and
  the Playdate (they show no drifting effect).
- Naming effects in battles (1370 to 1377); freeing textures (engine).
- The label row under the painted picture: 1552 replaces it with the
  engine's tag. Either order works: keep whichever is there.

It follows ADR-0038: the pixels stay the artist's, only their storage
changes, and only the sprite skin draws them.

## Implementation steps

Expected size: about 500 lines with tests.

1. Choose where the sheet is unpacked, and record why in the ADR:
   - **When the content loads** (`effect::load`, before the title):
     decode each PNG once, keep the drawn pixels, drop the rest. No new
     file format, no private change. It costs a 25 MB peak, which the
     web's memory never gives back, six decodes at every start, and a PNG
     decoder in the game's own runtime code (today `trpg-content` has one
     only in `build.rs` and its tests).
   - **An offline importer** in `crates/tools/src/`, beside
     `map_sprite_import.rs`, writing a small private file per effect
     (about 30 to 50 KB). No peak, but a file format, a private pull
     request (`content-change`) and the credit's file list to update.
   - **At build time**, in `crates/content/build.rs`, which already
     converts pictures for the Playdate (ADR-0085): no peak and no private
     change. It reaches the builds that ship, since the bought art is
     always embedded by `build.rs`, never read from the pack (ADR-0120).
     The table must then hold the sparse file in place of the PNG, for the
     test files (`assets-test/`) and the demo's private table too. Measure
     what it adds to a build.
   Take the simplest that never holds a whole sheet in memory on the web;
   if you accept the peak, measure and state it.
2. `crates/content/src/effect.rs`: a drawn effect holds its sparse frames.
   Keep the checks on its size, frame count and speed. A build without the
   bought art still loads the file and draws nothing.
3. `made.rs`: `picture` takes either the clouds' shade or a sparse frame.
   Shade each pixel's color with the same `Light` the clouds use, unless
   the effect glows, and check that it equals what `Paint::Shaded` gave.
   The label (or tag) must tell apart effect, frame, light and seed.
4. `PaintedId` takes a `&'static str` and `made.rs` has one name
   (`PICTURE`, and `STAGED` for a game staged for a Guides picture). Give
   each place in a battle's effect list its own name, from a constant
   array of four for each of the two; the loader (`effect::load`) refuses
   a longer list. This replaces ADR-0147's "a map shows one effect the
   game makes": the loader's check for two made effects goes, and its test
   in `crates/content/src/effect/tests.rs` checks the new limit.
5. `drift.rs`: remove `Frame::Sheet` and what only it used. Layers, clip,
   seed and shift stay.
6. The warning: `cargo xtask assets-pin --add` (`add` in
   `crates/xtask/src/assets_pin.rs`) takes the PNGs under `game/` that the
   private branch adds or changes (`git diff origin/main...HEAD`, as it
   already does for the packed tileset), reads each one's width and height
   from its header, and names any whose width × height × 4 is over 4 MB. It
   never fails. Only changed files, or the six sheets would be named every
   time. `xtask` builds without the game, so read the header there.
7. Tests that read ` effects/test_drift.png ` or ` effects/test_shade.png `
   from the drawn frame (`crates/ui/tests/it/cloud_shade.rs`,
   `map_skin.rs`, their snapshots, `drift/tests.rs`) now find painted
   pictures: update what they look for, not what they check.

## Acceptance criteria

- [ ] For all six bought effects, every one of the 96 frames rebuilt from
      the sparse form equals the sheet's cell, pixel for pixel (a
      private-assets test, or, if the sheets leave `game/`, a check the
      importer makes as it writes); the same for `test_drift` and
      `test_shade` in the public tests.
- [ ] A painted frame in a dusk light equals the sheet's cell shaded as
      `Paint::Shaded` shades it; a glowing effect is never shaded.
- [ ] No sprite of the battle map names a 4096 × 1536 picture.
- [ ] The sparse data of the largest effect plus its painted picture is
      under 1 MB (a test on the sizes); the PR states the exact numbers.
- [ ] A battle naming a made effect and a drawn one shows both, in order.
- [ ] `cargo xtask assets-pin --add` warns about an added picture over 4 MB
      decoded and names the file, and says nothing of an unchanged one (a
      unit test).
- [ ] A `frame-png` picture of the test battle at dusk before and after is
      the same, pixel for pixel.
- [ ] No game system changes, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: unpack and rebuild; the label tells apart two effects, frames and
  lights; the picture is made again only when the loop steps.
- Integration: the private-assets comparison; the map-skin snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
