---
id: "1550"
title: "Cloud shadows over the battle map: the code-made loop, two effects on one map, and an Options switch"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1521"]
blocks: ["1064"] # Chapter 1's map gets cloud shadows (1521, question 5), through 1370
nick_input: answer-first
completed:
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

- [ ] `cloud_shadows` loads as an effect, and a content test checks its
      sheet's size matches `frame_px`, `columns` and `frames`.
- [ ] A battle file can name two effects; a content test loads one that
      does, and the scene/view of that battle holds both, in order.
- [ ] With the switch on, the shade is painted after the units; with it
      off, before them (a sprite-skin test reading the items' order or
      layers, not pixels).
- [ ] The switch is saved and restored, has no key bound, and is
      described in `docs/design/options.md`.
- [ ] `assets/effects/README.md` and `assets/battles/README.md` describe
      the new effect and the list.
- [ ] Memory and frame time measured with the sheet loaded and within
      `docs/targets.md`'s budgets (numbers in the PR).
- [ ] The GDD part this changes is updated (`assets-private/gdd/`,
      AGENTS.md rule 11), or nothing in it changed (1521 already added
      cloud shadows).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the effect list's parsing (one, two, none; an unknown id is an
  error naming the battle).
- Snapshot / integration: a Harness test of a battle with both effects,
  reading the view and the sprite items' order. The setting's
  round-trip.

## Completion notes

*(Filled in by the session that completes the ticket.)*
