---
id: "1522"
title: "The battle map zooms 4× and 2×"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["0267"]
blocks: ["1064"]
nick_input: none
completed:
---

# 1522 — The battle map zooms 4× and 2×

## Context

Ticket 0267 made the PC console 160 × 45 cells, a 1280 × 720 picture
(ADR-0145), so the game is drawn at × 1 on 1280 × 720, × 1.5 on 1080p,
× 2 on 1440p and × 3 on 4K. Nick (2026-12-15): "I want 720 and 1080 and
4K to be pixel sharp ... I want the sprites to look best". A picture
drawn at an even zoom inside the console lands on whole screen pixels at
all of those (× 1.5 of 2 is 3); one drawn at 1× doesn't at 1080p.

Shown the options side by side (the artifact *Sharp sprites: three
options*), he picked the map at **4×** (about 16 × 10 tiles on screen,
close to a GBA Fire Emblem; 64 px tiles at 720p, 96 at 1080p, 192 at
4K), the zoom key switching to **2×** to see more. Today the zooms are
1× and 2× (`settings::MapZoom`, `look-and-feel.md` *Zoom*, ticket 0439),
and 1× is soft at 1080p. What shows around a map smaller than the view
when zoomed out is ticket 1523's decision.

## Nick input

None: the zooms were his pick (0267). Verified by tests and `frame-png`
pictures at 1280 × 720 and 1920 × 1080; what is left to judge by
playing goes on the Act 1 playtest's checklist (1064).

## Scope

**In:**
- `MapZoom` becomes `X2` and `X4`, a new player starting at `X4`; a
  saved `X1` loads as `X2`, a saved `X2` as `X4` (the same "step" the
  player picked), with a settings test.
- Every map skin's picture parts at 4×: tiles, units, HP bars, effect
  arrows, the cursor's marks, the path, the ranges, the edge arrows,
  drifting effects and critters (they grow together, as today's 2×).
- The fight scene's pictures at 4× (`screens/battle/stage/glyph.rs`
  `ZOOM`) if 0267 didn't already, so a fight fills the taller scene.
- The cinematic's map shots: each shot's zoom on the 1280-pixel console
  (`cinematic::console_zoom` and the shots' files) so they show as much
  of the map as on the old console, at an even zoom.
- Guides' picture regions (private `content/data/guide_pictures.ron`)
  re-found at the new zoom, as 0267 did (stage each region's moment,
  match the old crop).
- `look-and-feel.md` (*Zoom*), `options.md` (*Map zoom*), the GDD's
  part that names the zooms.
- Snapshots re-recorded, each looked at.

**Out (do not do):**
- The glyph map look (its tile is two font cells: the key does nothing).
- The Playdate (its own skin and zoom).
- What fills the view around a small map (1523).

## Implementation steps

1. `settings.rs`: the two zooms and their migration; `map_skin` and
   the skins' `at_zoom`.
2. The sprite skin's sizes from the zoom (`map_view/sprite*.rs`), then
   effects, the cursor, the path, ranges.
3. The fight scene and the cinematic's shot zooms.
4. Guides' regions, docs, GDD, snapshots, pictures.

## Acceptance criteria

- [ ] A new player's battle opens at 4×; the zoom key switches 4× ↔ 2×;
  an old save's zoom loads as the step it was.
- [ ] At 1920 × 1080 every map sprite pixel is 6 (4×) or 3 (2×) screen
  pixels (a test on the scene's sprite rects: whole multiples of the zoom).
- [ ] `frames::guard_tests` pass; the PR shows the battle, ranges, a
  menu over the map and a fight at 1280 × 720 and 1920 × 1080.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md rule 11), or the ticket changes no game system.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the zoom migration; sprite rects at each zoom.
- Snapshot / integration: `map_zoom` tests, the storyboard's sprite
  snapshots, re-recorded battle snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
