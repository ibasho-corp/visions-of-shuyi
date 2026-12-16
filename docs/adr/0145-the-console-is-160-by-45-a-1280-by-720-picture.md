# ADR-0145: The console is 160 × 45, a 1280 × 720 picture

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 0267 (Nick's pick); 1522 (the map at 4× and 2×),
  1523 (what fills the view around a small map); 0937 (superseded by
  0267); 1320 and ADR-0138 (the fit to the window)
- **Supersedes:** ADR-0138 §3 ("The console stays 100 × 32")

## Context

The PC console was 100 × 32 cells of 8 × 16 pixels, an 800 × 512 picture
(`ConsoleSpec::PC`, `crates/ui/src/console.rs`), a 25 : 16 shape that
fits no common screen. Nick (0267): "we should target either 16:9 or
16:10 rn the current aspect ratio doesn't fit any popular aspect ratio";
he picked 16:9.

A first pick, 114 × 32 (912 × 512), kept the text's size but drew the
picture × 1.40 on a 1280 × 720 window. Nick, on seeing that: "I want 720
and 1080 and 4K to be pixel sharp no in between scaling", then "text
cells are irrelevant ... I am specifically talking about spritesheet
tileset stuff ... I want the sprites to look best".

A sprite is sharp when each of its pixels covers a whole number of
screen pixels. The engine's `Fit` (engine ADR-0140) draws the picture at
the whole scale above the fraction and filters it down linearly; a
picture pixel that is `z` console pixels wide, at a window scale `s`,
is `z × s` screen pixels, and its edges fall between screen pixels
whenever `z × s` is whole. 16-pixel rows rule out any picture that fills
1080p at a whole scale (1080 isn't a multiple of 16). A 1280 × 720
picture (160 × 45 cells) is drawn at × 1 on 720p, × 1.5 on 1080p, × 2 on
1440p and × 3 on 4K, with no bars, so art drawn at an even zoom (2×, 4×)
is whole screen pixels on every one of them. Shown three options side by
side (the artifact *Sharp sprites: three options*), Nick picked 160 × 45
with the battle map at 4× (1522), and asked that what shows around a
small map zoomed out be more than black (1523).

## Decision

1. **`ConsoleSpec::PC` is `ConsoleSpec::text(160, 45)`**, a 1280 × 720
   picture. `shuyi.ron`'s `desktop` and `web` targets say `frame: (1280,
   720)` (`the_project_declares_the_targets_at_the_consoles_sizes` keeps
   them equal). The window first opens at 1× (1320 × 760 with its
   margin). The Playdate's 50 × 15 doesn't change.
2. **`Fit` stays as ADR-0138 made it.** On 1080p it draws × 1.5: art at
   an even zoom is sharp there; the cell font (8 × 16, one console pixel
   per font pixel) and frames drawn at the font's pixel are slightly
   soft, which Nick accepted ("I am fine with the glyph look looking
   like shit on whatever scaling we choose").
3. **Pictures are drawn at even zooms.** The title's backdrop is at 4×
   (it covers the console, its edges cut); the battle map goes to 4× and
   2× (1522), the fight's pictures to 4× (1522; until then the fight is
   its old 30 rows, centred in the map view).
4. **A screen is placed from the console's size, never from cell
   numbers of its own.** `console::PC_COLS`, `PC_ROWS` and `PC_SCREEN`
   are the console as `const`s; `centred_down(rows)` moves a block of
   rows to the middle, `rows_between(top, bottom)` sizes a list's box
   to the bottom. The battle keeps the side panel's 30 columns and the
   help bar's 2 rows; `MAP_VIEW` takes the rest (130 × 43). Full-width
   parts span the console, lists grow to its height, fixed groups are
   centred.
5. **A backdrop narrower than its area mirrors its edges out to the
   area's sides** (`screens::backdrop::mirrored`), as behind a fight
   (ADR-0056).
6. ADR-0138's other parts stand.

| Window | ADR-0138 (800 × 512) | Now (1280 × 720) |
| ------ | -------------------- | ---------------- |
| 1280 × 720 | × 1.41, 1125 × 720 | × 1, fills it |
| 1366 × 768 | × 1.5, 1200 × 768 | × 1.07, 1366 × 768 (soft) |
| 1600 × 900 | × 1.76, 1406 × 900 | × 1.25, fills it |
| Steam Deck 1280 × 800 | × 1.5625, 1250 × 800 | × 1, bars of 40 top and bottom |
| 1920 × 1080 | × 2, 1600 × 1024 | × 1.5, fills it |
| 2560 × 1440 | × 2.81, 2250 × 1440 | × 2, fills it |
| 3840 × 2160 | × 4, 3200 × 2048 | × 3, fills it |
| 800 × 600 | × 1, 800 × 512 | 800 × 450 (narrower than the picture) |

`the_pc_console_fills_common_windows` holds these numbers.

## Consequences

- Every 16:9 screen is filled with no bars, and sprites at an even zoom
  are pixel-exact on 720p, 1080p, 1440p and 4K. A 16:10 screen (the
  Steam Deck) shows thin bars at the top and bottom, still sharp.
- Text and the window frames are smaller than before at a given window
  (a cell is 12 × 24 screen pixels at 1080p, was 16 × 32) and slightly
  soft at × 1.5.
- Every screen has more room: lists show more rows, the map more tiles.
  Zoomed out, a small map leaves part of the view empty (1523).
- Every `frame-png` is 1280 × 720 (2560 × 1440 at scale 2); snapshots
  of whole screens and the Guides' picture regions are redone.
- The cinematic's map shots keep their files' zooms on the PC and show
  more of the map (1522 revisits them); the Playdate's shot zoom is
  still measured against the 800 pixels they were chosen for.

## Alternatives considered

- **114 × 32 (912 × 512)** — the text kept its size, but 720p and the
  itch.io player drew it × 1.40: sprites in between pixels. Built first,
  then rejected (Nick: "no in between scaling").
- **114 × 32, whole scales only** — sharp, but 720p shows the picture at
  × 1 with wide black borders.
- **128 × 36 (1024 × 576)** — exactly 16:9, but × 1.25 on 720p and × 1.875
  on 1080p: sprites soft on both.
- **80 × 22 (640 × 352)** — sharp at × 2 / × 3 / × 6 with thin bars, but
  everything half again bigger and too little room for the screens.
- **A console that grows with the window** (ADR-0138's "more cells") —
  still parked in the engine.
