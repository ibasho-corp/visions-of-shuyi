---
id: "1550"
title: "Cloud shadows over the battle map: the code-made loop, two effects on one map, and an Options switch"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1521"]
blocks: ["1064"] # Chapter 1's map gets cloud shadows (1521, question 5), through 1370
nick_input: answer-first
completed: 2026-12-20
---

# 1550 — Cloud shadows over the battle map: the code-made loop, two effects on one map, and an Options switch

## Context

Ticket 1521 decided cloud shadows (`docs/design/look-and-feel.md`,
*Cloud shadows*, 2026-12-19):

- They join the drifting effects a chapter or a map can name, as
  `cloud_shadows`.
- **The game's own code makes them** (Nick's one exception to *Motion is
  drawn by an artist*). The sheet comes from
  `tools/effects/cloud_shadows.py`, committed by 1521. Its numbers and seed
  are the look Nick picked (round 3's style 1, "cumulus"). It writes
  `game/effects/cloud_shadows.png` in the private repository: 256 frames
  of 256 × 256, 16 across (a 4096 × 4096 sheet, the engine's largest
  picture), 8 a second, a seamless 32 s loop that tiles both ways.
  1521's mockups played exactly that sheet through 1316's effect system,
  as an effect file with `frame_px: (256, 256)`, `columns: 16`,
  `frames: 256`, `fps: 8`.
- **Over the units**, as 1316 draws every effect today (over the terrain
  and the units, under the cursor and panels). Nick: "maybe we can
  toggle it in options menu (no keybind)". So Options gets a switch to
  keep the shade **off the units** (on the ground only). It is on by
  default (over the units), and no key is bound to it. In 1521's mockups
  "ground only" was the effect painted at the end of the sprite skin's
  `paint_under` (`crates/ui/src/map_view/sprite.rs`, `SpriteUnits`)
  instead of in `paint_over`. There the move and attack tints still lie
  over it, and the units stay bright.
- **Two effects on one map:** a map may have cloud shadows *and* another
  drifting effect (Nick: "4 A"), the shade under the falling leaves.
  Today a battle file names one effect (`effect: "leaves_summer"`,
  1316, `crates/content/src/battle.rs`; `Content::effects.battles` maps
  a battle to one id; the view carries one `Drift`).
- **Chapter 1 gets them** under its autumn leaves ("5 A"). `ch01`'s data
  is 1370's job, which waits on this ticket.

Memory: each effect sheet is loaded with the content. A 4096 × 4096
RGBA sheet is 64 MB. 1521's renders ran out of memory with about ten
such test sheets loaded on a busy machine. One more sheet should be
fine, but measure it (`cargo shuyi perf`, the `heap` tags) and check the
web build's budget (`docs/targets.md`).

## Nick input

**Answer first:** 1521 (done with this ticket's filing). Nothing to
check after merge: verified by tests and `frame-png` strips. What's left
to judge in play (does the shade on the units hurt reading the map over
a whole battle?) goes on 1064's checklist.

## Scope

**In:**
- Run `tools/effects/cloud_shadows.py` to make the sheet, and commit it
  in the private repository's `game/effects/` (`content-change`). It is
  the game's own art, not bought: no `THIRD_PARTY_ASSETS.md` row. Give
  it a line in `assets/data/credits.ron` only if the credits list the
  game's own art (they don't today: then nothing).
- `assets/effects/cloud_shadows.ron` and its row in
  `assets/effects/README.md` (*The effects*), saying it is made by the
  script and not cut from a pack.
- **Several effects in a battle file.** For example
  `effects: ["cloud_shadows", "leaves_autumn"]`, painted in that order
  (bottom first). Keep `effect: "..."` loading if that is cheap, or
  move every battle file to the new field (only `ch01` will name one,
  1370). Update `assets/battles/README.md`, `Content::effects.battles`,
  the battle view's `Drift` (now a list) and the sprite skin. Each
  effect keeps its own seed offset (`Effect::placed`), so two loops
  don't line up.
- **The Options switch:** a row, for example *Cloud shade on units:
  On/Off*. On by default. When it is off, the sprite skin paints an
  effect marked `ground: true` in its effect file (only `cloud_shadows`)
  in `paint_under`, under the units and the tints. Other effects stay
  where they are. Saved with the other settings
  (`docs/design/options.md`, *Where options are kept*). No key is bound
  to it (`keyboard-input`). Its rule goes in `docs/design/options.md`.
  If 1549 (Options in tabs) has decided its tab, put it there. If not,
  add it to the list as today, and 1549's build ticket moves it.
- The GDD's drifting-effects line already says cloud shadows (1521).
  Change it only if the switch changes what it says.

Shared painters: this changes the sprite map skin's effect painting
(`crates/ui/src/map_view/sprite.rs`, `sprite/drift.rs`). The other
places that draw with it: the battle screen (`screens/battle/`), any
other screen that paints a battle map with a `Drift`
(`grep -rn "Drift" crates/ui/src`), the title's cinematic shots
(`crates/ui/src/cinematic.rs`: **Out** unless it names an effect, which
it doesn't today), the title (**Out**: no map), the Playdate skins
(**Out**: they show no effect, 0096/1314), and the debug tools (**Out**:
they paint no drift).

**Out (do not do):**
- `ch01`'s data (1370 names `cloud_shadows` and `leaves_autumn`).
- Other chapters' maps (1363–1369 choose).
- Changing the look: the generator's numbers are 1521's decision. A
  change to them is a tuning ticket with Nick's say.
- The Options tabs themselves (1549).
- The glyph look and the Playdate (no effects there).

## Implementation steps

1. Run `python tools/effects/cloud_shadows.py` (after `cargo shuyi
   private-assets`). Commit the sheet in the private repository through
   `content-change`, and add the pin file.
2. `assets/effects/cloud_shadows.ron` (`image: "effects/cloud_shadows.png"`,
   `frame_px: (256, 256)`, `columns: 16`, `frames: 256`, `fps: 8`,
   `ground: true`, `motion` as the others).
3. `crates/content/src/battle.rs` and `effect.rs`: a battle names a
   list of effects. `trpg_content::effect` gains `ground`.
4. `crates/ui/src/map_view/sprite/drift.rs` and `sprite.rs`: paint each
   effect of the list. A `ground` effect is painted in `paint_under` when
   the setting is off.
5. The setting in `crates/ui/src/settings.rs` and the row in the Options
   screen. The doc in `docs/design/options.md`.
6. Tests, `frame-png` strips (a throwaway battle naming both effects,
   never committed), gates.

Expected size: about 150 production lines. Compare 1316's drift
painting and one Options row.

## Acceptance criteria

- [x] `cloud_shadows` loads as an effect, and a content test checks its
      sheet's size matches `frame_px`, `columns` and `frames`. *(No sheet
      any more, see the Completion notes: content tests check its frames
      instead, `the_cloud_shadows_are_made_by_the_game_and_ground_shade`
      and `effect/clouds/tests.rs`.)*
- [x] A battle file can name two effects; a content test loads one that
      does, and the scene/view of that battle holds both, in order.
- [x] With the switch on, the shade is painted after the units; with it
      off, before them (a sprite-skin test reading the items' order or
      layers, not pixels).
- [x] The switch is saved and restored, has no key bound, and is
      described in `docs/design/options.md`.
- [x] `assets/effects/README.md` and `assets/battles/README.md` describe
      the new effect and the list.
- [x] Memory and frame time measured with the sheet loaded and within
      `docs/targets.md`'s budgets (numbers in the PR). *(Measured with
      the made frames, which replace the sheet; the numbers are below.)*
- [x] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or nothing in it changed (1521 already added
      cloud shadows).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the effect list's parsing (one, two, none; an unknown id is an
  error naming the battle).
- Snapshot / integration: a Harness test of a battle with both effects,
  reading the view and the sprite items' order. The setting's
  round-trip.

## Completion notes

Built, with one big change of plan: **the cloud shadows have no picture
file.** Nick asked during the work whether the game could make them as
it runs instead of loading the 4096 × 4096 sheet 1521's script drew, and
then for the cost to be under 1 ms. It can, so it does (ADR-0147).

- **The clouds are data.** `assets/effects/cloud_shadows.ron` holds
  1521's numbers (the ink, the threshold, the 162 puffs), written by
  `tools/effects/cloud_shadows.py` with the same seed.
  `trpg_content::effect::Clouds::shade` works out one 256 × 256 frame of
  the 256 from them: the same pixels as the sheet (compared over all 256
  frames, 16,777,216 pixels, none differs). The look is 1521's,
  unchanged.
- **The sprite skin** keeps one painted picture of the frame on screen
  (`map_view/sprite/drift/made.rs`, the engine's `Painted`) and remakes
  it only when the frame changes, 8 times a second, then tiles it as a
  sheet's frame is tiled. The light of the battle (dusk, a cave) tints
  the ink as it does a sheet's pixels.
- **A battle's `effects` is a list** (`effects: ["cloud_shadows",
  "leaves_autumn"]`), painted bottom first. It replaces `effect`: no
  battle file named one yet, so nothing moved. Each effect has its own
  seed (the battle's id and the effect's, hashed), so two loops don't
  line up. An id no effect file has is an error naming the battle, and
  so is a battle with two game-made effects (one painted picture).
- **`ground: true`** in an effect file marks shade on the ground, and
  **Options' *Cloud shade on units*** (On by default, saved with the
  settings, no key) decides whether it is painted over the units or
  under them. The row is under *Characters' elements* until 1549's tabs.
- **Tests:** the frames' shape (`effect/clouds/tests.rs`), the effect
  file and the battle's list (`effect/tests.rs`), the picture and when
  it is remade (`drift/made/tests.rs`), the order and the layers
  (`drift/tests.rs`), and a Harness test of the debug Quick Battle,
  which now names two effects (`tests/it/cloud_shade.rs`). The test
  files have a small made effect (`test_clouds`) and a sheet of ground
  shade (`test_shade`).

**Deviations from the plan:**

- No sheet in the private repository, so no `content-change` for art and
  no credit: there is no file to credit. The private pull request holds
  the GDD's lines and the PR's pictures only.
- Step 2's `image` and `columns` are gone from the effect file; it has
  `clouds` instead. A content test of the sheet's size has nothing to
  read, so the tests check the frames.
- `Shuyi::staging` (new): Guides' pictures stage a small game whose frame
  is copied into the player's, and a painted picture is copied by its
  name. A staged game's clouds take a name of their own, so they can't
  replace the battle's under the Guides screen.
- The measurement is of the made frames, not of a sheet.

**Measured** (2026-12-20, this machine; the picture look, a side
battle's map naming `cloud_shadows` and `leaves_autumn`, 600 frames,
`cargo shuyi run --perf`, a debug build):

| | Typical frame | Slowest frame | Peak heap |
| --- | ---: | ---: | ---: |
| Leaves only | 0.71 ms | 0.93 ms | 6.2 MB |
| Clouds and leaves | 0.76 ms | 7.1 ms | 6.5 MB |

The slow frames are the 8 a second that remake the picture, in an
unoptimized build (workspace crates at `opt-level` 0). Optimized, one
frame of clouds takes 0.34 ms (the same code built alone with `-O`; it
was 3.5 ms before the speed-up, and 265 ms in the script). The sheet
would have cost about 64 MB decoded and 64 MB more as a texture; the
picture is about 0.26 MB, and 0.8 MB with the frame's copies. Budgets
(`docs/targets.md`): 512 MB of heap on the desktop and 256 MB on the
web, far above this; and 20,000,000 instructions a frame, which only
CI's bench counts (Callgrind, on Linux). That bench plays without the
bought art, where the map is glyphs and no effect is painted, so it
doesn't gate the clouds: the times above are what there is.

**Weighed and not done** (ADR-0147): keeping all 256 frames (2 MB as
one bit a pixel) would save about 3 ms of work a second for 2 MB and
more code; a shader on the graphics card would need an engine hook
games don't have yet, and the headless painters (tests, `frame-png`,
the bench) would still need this code.

**Engine friction:** estimate 400 production lines (150 in the ticket,
restated at 400 when the frames moved into the game), measured 327
(net +270) and 76 lines of the Python script: 0.8×. One signal: a
painted picture can't say what it holds, so the game keeps a 16-byte
label in an extra row of its pixels to know when to remake it. A row
in `docs/engine/friction.md`; the engine request (a tag on a painted
picture, and a shader hook for games) waits for Nick's OK and is
offered with the PR, not filed.

**PR size:** planned at about 1,300; about 2,400 measured. It could
have split in two (the list and the switch; then the made clouds), but
the made clouds came into the ticket mid-work and without them the
first half has no `cloud_shadows` to show.

**Tickets touched:** 1370 (a dated line: the field is `effects`, the
clouds need no import), 1213 and 1450 (dated lines: this ticket's edits
beside code that moves to the engine; both engine tickets still cover
their part). 1549's build ticket moves the row into its tab.

GDD: Part 8, *The Options screen* (the row) and Part 7, *Motion,
drifting effects and creatures* (the shadows are made as the game runs;
the switch's name) updated, in the private pull request named in the
PR.

### For the Act 1 playtest (1064)

- Does the shade on the units make the map harder to read over a whole
  battle? If so, is *Cloud shade on units: Off* enough, or should Off be
  the default?
- *The agent's starting rule:* the row is called **Cloud shade on
  units**, sits under *Characters' elements*, and shows only on the PC
  with the picture look (the glyph look and the Playdate have no cloud
  shadows).
- *The agent's starting rule:* with the switch Off, the shade still
  lies over the trees and over the blue and red move and attack tiles;
  only the units, their marks and the path line are clear of it. Leaves
  and other effects stay over the units either way.
- *The agent's starting rule:* a map shows at most one game-made effect
  (cloud shadows today); any number of drawn ones.
