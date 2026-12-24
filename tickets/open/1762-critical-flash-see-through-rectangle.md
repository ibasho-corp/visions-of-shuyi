---
id: "1762"
title: "A critical's white flash is a see-through rectangle, not a second texture of the backdrop"
type: infra
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1762 — A critical's white flash is a see-through rectangle

## Context

Found by the engine pin review of engine PR #1095 (engine ticket 2337).

On the combat stage a critical turns the whole scene white for a moment
(`StageView::veil`, `VEIL_S` 0.07 s). A rectangle of the frame used to be
solid only, so the picture skin (`paint` in
`crates/ui/src/screens/battle/stage/glyph.rs`) draws the white as a second
copy of the backdrop, `Paint::Solid(white)` at `VEIL_OPACITY` (150 of 255).

The engine draws a `Paint::Solid` sprite from an all-white copy of the
picture, which it makes on the CPU and uploads the first time it is needed,
and keeps.
So the first critical on each backdrop decodes and recolors a 336 × 248
picture in the very frame of the hit, and keeps about 330 KB of texture
for a plain white rectangle.

Since engine 2337 a rectangle has an opacity (`Overlay::with_opacity`).
Every backdrop, public and bought, is fully opaque and fills the scene, so
a white rectangle over the scene at the same opacity gives the same pixels
with no copy.

## Nick input

None. Nothing the player sees changes: the color, the opacity, the time
and the area are the same, and the tests below hold them.

## Scope

**In:**
- The PC stage's white flash as one `Overlay` over `scene_px()`, in
  `Layer::Under`, at `VEIL_OPACITY`, added where the sprite is added now
  (after the fighters and the bursts).

**Out (do not do):**
- When the flash shows, how long, how strong, or whether it stays: 1715
  asks Nick about the critical, and 0093 about a switch that stops it.
  Either order works: whichever comes second changes the one line that is
  there.
- The flash with no backdrop: there is none today, and that stays.
- The Playdate's flash (`screens/battle/playdate/stage.rs`), already a
  solid rectangle.
- The white shape of a fighter that is hit: it needs the picture's outline.

The other places that draw with the stage's painter get the same pixels:
the opening cinematic's combat shots (`crates/ui/src/cinematic.rs`, through
`stage::SKINS`) and the debug tools. The title and the Playdate skins don't
use it.

It follows ADR-0038 and ADR-0054: `StageView` doesn't change, only how the
skin paints it.

## Implementation steps

Expected size: about 5 production lines changed, none added on balance, and
about 25 lines of tests.

1. In `paint` (`stage/glyph.rs`), keep the condition (a backdrop and
   `view.veil`) and replace the sprite by
   `Overlay::new(scene_px(), white, Layer::Under).with_opacity(VEIL_OPACITY)`
   with `buf.add_overlay`.
2. Update the tests in `stage/glyph/tests.rs` that look for a fourth sprite
   (*Tests required*).

## Acceptance criteria

- [ ] `a_critical_veils_the_stage_in_white_over_the_pictures` finds three
      sprites, then one rectangle after them in the buffer's items: the
      scene's area, white, `Layer::Under`, opacity `VEIL_OPACITY`.
- [ ] In `stage/glyph.rs`, `Paint::Solid` is used for the fighters only.
- [ ] A test checks that every backdrop the content loads
      (`BACKDROPS_DIR`, `battlebacks/`) is fully opaque
      (public files, and the bought ones in the private-assets tests), so
      the rectangle can't cover more than the picture did.
- [ ] No snapshot changes.
- [ ] The ticket changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `crates/ui/src/screens/battle/stage/glyph/tests.rs`:
  - `a_critical_veils_the_stage_in_white_over_the_pictures`, as above;
  - `a_backdrop_still_to_be_shaded_is_shaded_and_the_fighters_are_not`: the
    rectangle is white whatever the light;
  - the test that draws a stage with no backdrop and `veil` on also checks
    that there is no such rectangle;
  - the burst test that counts six sprites with the flash on counts five,
    and finds the rectangle after them.
- Unit or content: the backdrops' opacity (criterion 3), beside the checks
  of `crates/content/src/battler.rs` and in
  `crates/content/tests/it/private_assets.rs`.
- Property: none.
- Snapshot / integration: the existing ones, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
