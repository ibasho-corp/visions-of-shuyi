# ADR-0138: The frame fills the window by a fraction, drawn sharp

- **Status:** Accepted; §3 (the console stays 100 × 32) superseded by ADR-0145 (160 × 45, a 1280 × 720 picture)
- **Date:** 2026-12-02
- **Related tickets:** 1320 (Nick's report); engine 2333 (the engine's
  half, engine ADR-0140), engine 3240 (a player's own pick), 3242 (the
  check of `shuyi.ron` against the game's default)
- **Amends:** ADR-0016 §5 and ADR-0018's *Console, cells and tiles*
  (integer-scaled and letterboxed) on the desktop and the web

## Context

The console is a fixed 100 × 32 cells of 8 × 16 pixels, an 800 × 512
frame (`ConsoleSpec::PC`, `crates/ui/src/console.rs`). It was placed at
the largest whole scale that fits and letterboxed (ADR-0016 §5). On a
1280 × 720 window that is 1×: an 800 × 512 picture in wide bars, 71 % of
the height. Nick (2026-11-22): the battle "is not expanded to its full
potential" when not full screen. A 1366 × 768 laptop shows 67 %, a
1600 × 900 window 57 %.

Three ways to use the rest of the window were weighed (ticket 1320):

- **A fractional scale of the whole frame.** Nearest-pixel stretching to
  1.41× makes an 8-pixel glyph 11 pixels wide here and 12 there. "Sharp
  bilinear" (draw at a whole scale, then stretch with linear filtering)
  keeps each pixel's inside flat and blends only its edge, over one window
  pixel at most.
- **More cells:** the console grows by whole cells (1280 × 720 at 1× is
  160 × 45), and the battle map shows more tiles. Every screen of the game
  (title, dialogue, menus, cinematics, the drawn art) is laid out for
  800 pixels, and the engine's console of any size (engine 2323, 2376) is
  parked: several PRs past the size limit (ADR-0101). Text stays at 1× on
  1280 × 720.
- **A mix** (whole scale, then more cells) costs the same as more cells.

The engine built the first as engine 2333 (engine ADR-0140, at the pin
since 2026-11-23): `ScaleMode { Integer, Fit }`, one `place` function the
window and `check --target` share, `GameSettings::DEFAULT_SCALE`, and the
sharp-bilinear draw in `shuyi-app` (the web build runs the same code).
`Fit` keeps the whole scale when that already fills 90 % (`SNAP`) of the
fraction, which Nick approved, so 1080p (2×) and 4K (4×) stay
pixel-perfect.

## Decision

1. **The game's `DEFAULT_SCALE` is `ScaleMode::Fit`**
   (`impl GameSettings for ShuyiSettings`, `crates/ui/src/settings.rs`).
   The frame fills the window by the largest fraction that fits, drawn
   sharp, unless the whole scale fills 90 % of that.
2. **`shuyi.ron`'s `desktop` and `web` targets say `scale: fit`**, so
   `check --target` checks the text at the scale the window draws. The
   Playdate's stays `integer` (it shows its 400 × 240 display 1:1 and
   ignores the scale). Until engine 3242 compares them,
   `the_project_declares_the_targets_at_the_consoles_sizes`
   (`crates/tools`) keeps the two targets equal to `DEFAULT_SCALE`.
3. **The console stays 100 × 32.** No screen changes: they keep laying
   out on 100 × 32 cells, and `MAP_VIEW` stays 70 × 30.
4. **The soft edge is accepted.** A glyph at 1.41× has edges blended over
   one window pixel; it is never nearest-pixel stretched (no uneven
   columns), and where the whole scale is close (1080p, 4K, 800 × 600) it
   is drawn pixel for pixel.

| Window | Before (whole) | After (`Fit`) |
| ------ | -------------- | ------------- |
| 1280 × 720 | 1×, 800 × 512 (71 % of the height) | 1125 × 720 (100 %) |
| 1366 × 768 | 1×, 800 × 512 (67 %) | 1200 × 768 (100 %) |
| 1600 × 900 | 1×, 800 × 512 (57 %) | 1406 × 900 (100 %) |
| 1920 × 1080 | 2×, 1600 × 1024 (95 %) | the same, snapped |
| 800 × 600 | 1×, 800 × 512 (100 % of the width) | the same, snapped |

`the_pc_console_fills_common_windows` (`crates/ui/src/console.rs`) holds
these numbers.

## Consequences

- Windowed play and the web canvas fill the window; the bars that are
  left are on one side only (the frame is 25 : 16, a 16 : 9 window is
  wider).
- Text and tiles at a fraction are slightly soft at their edges; the
  check and the window agree on the scale, so the text size `check
  --target` passes is what shows.
- The fractional path costs one render target of the frame at the
  scale rounded up (1600 × 1024 at 1.41×, 6.5 MB of video memory) and one
  draw a frame, only while a fraction shows.
- `frame-png` and the raster stay at whole scales; a picture of the
  filled window comes from the running game (engine 3241 will capture
  it).
- A player who prefers whole pixels can't pick them yet: that is a
  setting of its own (engine 3240), a design question for Nick when it
  comes.
- More cells stays open for later: both can live together (engine
  ADR-0140).

## Alternatives considered

- **More cells** — sharp at every size and shows more of the map, but
  every screen must lay out against any console size, and the engine's
  half is parked; several PRs for what the fraction gives at once.
- **A mix** — the same cost as more cells.
- **Nearest-pixel stretch** — uneven glyph widths that wobble as text
  scrolls.
- **`Fit` with no snap** — 1080p and 4K would lose their pixel-perfect
  picture for about 5 % of the height.
