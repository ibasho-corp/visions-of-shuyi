---
id: "1535"
title: "The element states' pictures on the battle map: joined puddles, ice, steam, charged water, oil"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
blocks: ["1064"] # the elements start in Chapter 1 and Nick plays the picture look
nick_input: none
completed: 2026-12-17
---

# 1535 — The element states' pictures on the battle map

## Context

1440 (2026-12-17) decided with Nick, over seven rounds of moving
mockups, how each tile state looks in the picture look
(`docs/design/look-and-feel.md`, *Element states, marks and reactions on
the map*, *The states on a tile*): touching states join into one patch;
wet ground a deeper puddle whose ripples of light cross the whole patch,
echo, bounce off the shore and lap it; frozen ground a pale ice sheet
with mist drifting along each row; steam billowing white, in front of a
unit, thinner over one with its outline on top; charged ground the big
static field with crackling rings, kept to the water but rising a little
above it; oil one black slick drawn as rims, one flat inside and a sheen.
1440 built the scene's data (each tile's state in the map scene) and the
glyph and Playdate looks; this ticket draws the picture look. Nick, on
the engine: "we can always make engine changes as needed....".

The mockup scripts that show each rule exactly (layer order, offsets,
timings) were kept in 1440's session, `target/mock1440/states3.py` to
`states7.py` of its worktree; their numbers are in the design section.
Rebuild from the section if they're gone.

## Nick input

None: decided by 1440. Verified by tests and `cargo shuyi frame-png`
pictures in the PR, cropped to the panel (ADR-0118); what is left to
judge by playing goes under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- ~~**The engine features first** (`engine-change` skill: ask Nick before
  the engine ticket and its PR, as it says): a sprite drawn only where an
  earlier group of sprites drew (the water, the ice: a mask), a sprite
  that brightens what is under it instead of covering it (light), and
  drawing only on that mask's edge (the shore). Name none of the game's
  concepts in the engine: "a mask layer", "an adding paint".~~ (done:
  engine 4127, PR #1033, in the pin since the pin move of 2026-12-17)
  What the game uses: `Sprite::masked(Masking::Marks(id))` makes mask
  `id` (`MaskId::new(0..4)`, four a buffer, even at opacity 0); a later
  sprite `masked(Masking::Inside(id))` draws only inside it,
  `masked(Masking::Edge(id, width))` only on its edge `width` console
  pixels out (the shore); `Sprite::blended(Blend::Add)` adds light (the
  ripples, the charged rings). The one-bit renderer skips `Add`,
  `Inside` and `Edge` sprites, and a driver that refuses the GL
  materials logs it and draws them plain: the `Reduced` and `Minimal`
  tiers keep the first-frame look without them.
- Each state's picture in the sprite skin (`crates/ui/src/map_view/sprite*`),
  as sprite items cut from the bought sheets (ADR-0038): the patch
  laying (each tile and between touching tiles), the ripple (its ring
  sequence, echo, bounce, lap), the ice sheet and its row-wise mist, the
  steam in front of units with its thinner cut and the outline on top
  (HP bar and marks above it), the charged field and rings, the oil's
  three layers.
- The sheets in the private art (`assets-private/game/effects/states/`,
  the `content-change` skill), recoloured where the design says
  (ripples, ice sheet, white steam, black oil), with their data in a
  public `.ron` beside `assets/data/bursts.ron`'s kind.
- Credits: ByteWright's *Pixel VFX & SFX Mega Pack* row gains the new
  files (`assets/data/credits.ron`'s `private` list,
  `THIRD_PARTY_ASSETS.md`); `every_bought_file_has_a_credit` passes.
- The `Full` graphics tier moves; `Reduced` (the Playdate) and
  `Minimal` hold the first frame (ADR-0131).

**Out (do not do):**
- The scene's data, the glyph and Playdate looks (1440).
- Marks over units and reaction bursts (1536).
- A unit's own element on the map (1537).
- Rain on the map (not a map effect yet).

## Implementation steps

Expected size (ADR-0092): about **900 production lines**: ~~the engine
features ~250 in the engine's PR~~ (done, engine PR #1033), the patch
laying ~150, the five states ~400, the data and its loader ~100: the
game's share stays about 650 production lines. Comparable: 1316's
drifting effects and 1333's bursts. PR about 1,800 with tests and data.
~~Split the engine PR from the game PR (one each); the game PR's first
step moves the pin (`engine-change` §7).~~ (done by the pin move of
2026-12-17)

1. ~~Engine: the three features with tests, by `engine-change`.~~
   (done: engine PR #1033)
2. The sheets and their `.ron`, loaded like the bursts.
3. The patch: from the scene's state layer, every tile of a state and
   every touching pair, as anchor points.
4. Each state's painter in the sprite skin, by the design's rules.
5. Look tests with the skin (`crates/ui/src/map_view/sprite*`), and
   `frame-png` pictures of each state on a staged patch.

## Acceptance criteria

- [x] The engine's PR has merged and the pin is past it (ibasho-corp/shuyi-engine#1033,
      the pin move of 2026-12-17).
- [x] Look tests: each state's sprites on a patch of tiles (the joined
      laying, steam over a unit thinner with its outline, the oil's
      layers in order).
- [x] `cargo shuyi frame-png` pictures of each state in the PR.
- [x] `every_bought_file_has_a_credit` passes.
- [x] The GDD part this changes is updated, or none changes (a look).
- [x] All gates in the `run-gates` skill pass (on the engine's branch
      through `cargo xtask engine`; again on the pin in the pin's session).

## Tests required

- ~~Engine: the mask, the adding paint and the edge, unit and
  snapshot.~~ (in engine PR #1033: `raster/mask_tests.rs` and the render
  card's rows 12 and 13)
- Look tests with the sprite skin.

## Completion notes

- **Engine** (engine#4127, ibasho-corp/shuyi-engine#1033, Nick's OK of
  2026-12-16 to file and work it in one PR): `Blend::Add`, and a buffer's
  four masks (`Masking::Marks`, `Inside`, `Edge`), in the raster,
  `shuyi-app`'s materials and the one-bit renderers. The ticket's three
  features are these: "a mask layer" is `Marks`/`Inside`, "an adding
  paint" is `Blend::Add` (a blend, as engine 2337 had planned, not a
  `Paint`), "the mask's edge" is `Edge`.
- **The sheets**: `tools/effects/states.py` cuts and recolours them from
  the pack into `assets-private/game/effects/states/` (private PR
  ibasho-corp/visions-of-shuyi-assets, pin file
  `assets-private.d/t1535-element-state-pictures.rev`); their table is
  `assets/data/states.ron`, loaded by `trpg_content::effect::states`
  into `Content::effects.states`; *Element states* in
  `assets/effects/README.md`. Credits: the Mega Pack's row gains
  `effects/states/`.
- **The painter**: `crates/ui/src/map_view/sprite/states.rs`, called by
  the sprite skin's own unit painter (`SpriteUnits`, which now carries
  the scene's `Grounds`): the ground's states under the trees and units,
  the steam between the unit pictures and their HP bars and marks.
- **Deviation**: the unit's outline over steam couldn't be its four solid
  copies drawn again (they hide the whole unit): each unit in steam marks
  a fourth mask with its shape, unseen, and its outline is drawn on that
  mask's edge. `units.rs`'s `paint_pictures` gained that pass
  (`paint_outlines`); 1411's Context has its dated line.
- **Deviation**: charged ground's field may rise above the water through
  a third mask, the water laid again unseen 5 px higher, rather than a
  box per tile.
- Estimate: about 650 production lines for the game (the ticket's 900
  less the engine's 250); measured 649 added (`cargo xtask code-lines`):
  1.0×. PR size about 1,550.
- Pictures: the private repository's `pictures/pr/1535/` (all the states
  at once, moving; the reduced tier; the ripple every 0.4 s), staged on
  `test_small` by a throwaway battle not committed.

GDD: no system change (a look).

### For the Act 1 playtest (1064)

- *The agent's starting rule*: wet and charged ground next to each other
  are one water (one patch, one ripple); the field shows on the charged
  tiles only.
- *The agent's starting rule*: a ripple's ring bounces off the shore
  found along its row and column, the shore taken 1 px in from a water
  tile's side and 2 px from its top and bottom (`SHORE_INSET`), not
  from the puddle's own pixels.
- *Tunable*, worth a look while playing: how strong a ripple's light is
  (`RIPPLE_LIGHT`), the lap's colour and strength (`LAP`), the steam
  over a unit (60%), the mist (a quarter), the charged field's rise
  (5 px) and how busy the static field reads on a big charged patch.
