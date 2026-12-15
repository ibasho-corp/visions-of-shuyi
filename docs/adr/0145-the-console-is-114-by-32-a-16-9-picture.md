# ADR-0145: The console is 114 × 32, a 16:9 picture

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 0267 (Nick's pick); 0937 (superseded by it); 1320
  and ADR-0138 (the fit to the window)
- **Supersedes:** ADR-0138 §3 ("The console stays 100 × 32")

## Context

The PC console was 100 × 32 cells of 8 × 16 pixels, an 800 × 512 picture
(`ConsoleSpec::PC`, `crates/ui/src/console.rs`), a 25 : 16 shape. ADR-0138
made it fill the window by a fraction and kept the cells as they were (its
§3), so a 16:9 window (1280 × 720, 1920 × 1080, itch.io's player, store
pictures) showed bars at its sides. Nick (0267): "we should target either
16:9 or 16:10 rn the current aspect ratio doesn't fit any popular aspect
ratio"; he picked 16:9.

With 8 × 16 cells two grids are near 16:9: **114 × 32** (912 × 512, 1.781)
and **128 × 36** (1024 × 576, exactly 1.778). Shown both at 1280 × 720 and
1920 × 1080, Nick picked 114 × 32: "I pref sharp pixels overall". With
`Fit`'s 90 % snap (engine ADR-0140), 912 × 512 is drawn at a whole × 2 on
1080p and × 4 on 4K; 1024 × 576 fills them at × 1.875 and × 3.75,
fractions at every common size.

## Decision

1. **`ConsoleSpec::PC` is `ConsoleSpec::text(114, 32)`**, a 912 × 512
   picture. `shuyi.ron`'s `desktop` and `web` targets say `frame: (912,
   512)` (`the_project_declares_the_targets_at_the_consoles_sizes` keeps
   them equal). The Playdate's 50 × 15 doesn't change.
2. **A screen is placed from the console's size, not from cell numbers
   for 100 × 32.** `console::PC_COLS` and `PC_ROWS` are the PC console's
   columns and rows as `const`s for layouts. The battle's regions
   (`screens/battle/layout.rs`) keep the side panel's 30 columns and the
   help bar's 2 rows; `MAP_VIEW` takes the rest (84 × 30). A screen with
   a full-width part (the dialogue's text box, unit info, the shop) spans
   the console; a screen drawn as a group of fixed boxes (menus, Options,
   Preparations, the title's menu) is centred on it.
3. **Pictures drawn for 800 pixels are placed from the console's pixel
   width.** The title's backdrop and a fight's are centred, with mirrored
   strips of their edges out to the console's sides
   (`screens::backdrop::mirrored`); the two fighters stand 300 pixels
   apart either side of the scene's middle. A cinematic's map shot keeps
   its file's zoom on the PC and shows more of the map beside it; the
   Playdate's zoom is still measured against the 800 pixels the shots were
   chosen for (`cinematic::console_zoom`), so the Playdate's shots don't
   change.
4. ADR-0138's other parts stand: `Fit` with the 90 % snap, drawn sharp.

| Window | ADR-0138 (800 × 512) | Now (912 × 512) |
| ------ | -------------------- | --------------- |
| 1280 × 720 | 1125 × 720, bars of 77 at the sides | 1280 × 718, fills it |
| 1366 × 768 | 1200 × 768 | 1366 × 766 |
| 1600 × 900 | 1406 × 900 | 1600 × 898 |
| Steam Deck 1280 × 800 | 1250 × 800 | 1280 × 718, bars of 41 top and bottom |
| 1920 × 1080 | × 2, 1600 × 1024 | × 2, 1824 × 1024 (bars 48 / 28) |
| 800 × 600 | × 1, 800 × 512 | 800 × 449 (narrower than the picture) |

`the_pc_console_fills_common_windows` holds these numbers.

## Consequences

- A 16:9 window or embed shows no bars; a 16:10 screen (the Steam Deck)
  shows thin ones at the top and bottom instead of the sides.
- Text and sprites keep their size at a given window height; the battle
  map shows 21 tiles across at 2× zoom instead of 17½.
- Every `frame-png`, snapshot and README shot is 912 pixels wide (1824 at
  × 2): snapshots of whole screens are re-recorded.
- A window narrower than 912 pixels draws the picture below × 1.

## Alternatives considered

- **128 × 36** — exactly 16:9 and fills 1080p with no bars, but drawn at
  a fraction (slightly soft) at every common size and 12.5 % smaller at a
  given window; Nick preferred sharp pixels.
- **16:10 (for example 100 × 31.25)** — no whole grid of 8 × 16 cells near
  it keeps the height; Nick picked 16:9 for the screens most players have.
- **A console that grows with the window** (ADR-0138's "more cells") —
  still parked in the engine; the grid stays fixed, only its shape
  changes.
