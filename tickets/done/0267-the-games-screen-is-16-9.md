---
id: "0267"
title: "The game's screen is 16:9"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed: 2026-12-15
---

# 0267 — The game's screen is 16:9

## Context

Nick, 2026-12-15, asked about ticket 0937 (which sized the itch.io pages'
embed to the frame's 1.5625 shape so the windowed web game has no black
bars): "we should target either 16:9 or 16:10 rn the current aspect
ratio doesn't fit any popular aspect ratio. so yes it's a bigger change
but it's the right one". Asked which, he picked **16:9**: most desktop
monitors (1920 × 1080, 2560 × 1440), TVs, itch.io's usual embed
(1280 × 720), store trailers and screenshots. A 16:10 screen (the Steam
Deck's 1280 × 800, many laptops) then shows thin bars at the top and
bottom, where today it shows them at the sides. 0937 closed as
superseded by this ticket: with a 16:9 screen, the pages' 1280 × 720
embed is already the right shape.

Today the console is 100 × 32 cells of 8 × 16 pixels, an 800 × 512
picture (`ConsoleSpec::PC`, `crates/ui/src/console.rs`; ADR-0012,
ADR-0018). ADR-0138 (ticket 1320) made the picture fill the window by a
fraction (`ScaleMode::Fit`) and kept the console at 100 × 32 on purpose:
"more cells" was its rejected option (§3: "No screen changes"). This
ticket takes that option, for the shape, and supersedes ADR-0138 §3.

With 8 × 16 cells, two grids are near 16:9:

| Grid | Picture | Shape | 1280 × 720 | 1920 × 1080 | Steam Deck 1280 × 800 |
| ---- | ------- | ----- | ---------- | ----------- | --------------------- |
| **114 × 32** (14 more columns, same rows) | 912 × 512 | 1.781 | × 1.40, fills (1 px bars) | × 2 snapped (95 %): 1824 × 1024, bars 48 / 28 | × 1.40: 1280 × 718, 41 px top and bottom |
| **128 × 36** (exact 16:9) | 1024 × 576 | 1.778 | × 1.25, fills | × 1.875, fills | × 1.25: 1280 × 720, 40 px top and bottom |

114 × 32 keeps every screen's height and text size, so nothing loses
room; screens get wider. 128 × 36 is exactly 16:9 and fills a 1080p
screen with no bars, but everything is drawn 12.5 % smaller at a given
window size, and screens gain both rows and columns. This is a look
choice (text size against an exact fill), so it is Nick's.

Places that name the size, found by `git grep -nE
'ConsoleSpec::PC|100 ?(×|x) ?32|800 ?(×|x) ?512'`: `ConsoleSpec::PC`
(the only production constant; `crates/app/src/main.rs` and
`crates/story-preview/src/main.rs` open their window from it),
`shuyi.ron`'s `targets.desktop` and `targets.web` frames, `MAP_VIEW`
(70 × 30, `crates/ui/src/screens/battle/layout.rs`),
`guide_picture::SCREEN` (`crates/content/src/guide_picture.rs`, ADR-0140),
the cinematic (`crates/ui/src/cinematic.rs:99` scales by the PC width),
the debug tools (`crates/ui/src/debug.rs`, `debug/cinematic.rs`,
`debug/scene_camera.rs`, `debug/sprite_test.rs`), the harness
(`crates/ui/src/harness.rs`), the frames' guard tests
(`crates/ui/src/frames/guard_tests.rs`) and about 40 test files, plus
`docs/design/options.md` (*Rules*: the picture's size table) and
`docs/design/look-and-feel.md` ("The screen is the same 100 × 32 cells").

## Nick input

**Decision** (asked before building, with the `ask-nick` skill and the
question pop-up): 114 × 32 or 128 × 36 (the table above), shown as
`cargo shuyi frame-png` pictures of the battle map, a battle with the
side panel and the text box, and the title, each at 1280 × 720 and
1920 × 1080, in the picture look. To make those pictures, change
`ConsoleSpec::PC` on a scratch copy only; layouts not yet fixed show as
they fall. Nick judges no gameplay after merge: the changed screens are
checked by the guard tests and `frame-png` pictures in the PR; anything
left to judge by playing goes under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- `ConsoleSpec::PC` becomes the chosen grid; `shuyi.ron`'s desktop and
  web `frame`s match (`the_project_declares_the_targets_at_the_consoles_sizes`
  keeps them equal).
- Every screen lays out on the new grid with nothing cut off, overlapping
  or stranded in a corner: the battle (map view, side panel, status line,
  bottom bar; `MAP_VIEW` grows to use the new room), menus, Options,
  Preparations, the shop, the Guides list and its pictures
  (`guide_picture::SCREEN`), dialogue and its text box and portraits,
  the world map, the title, results and game over. Where a screen is
  placed by fixed cell numbers, place it from the console's size.
- Shared painters, checked wherever they draw: the map skin, panels and
  frames, portraits, hints and key caps, the text box; the title's
  cinematic shots (`crates/ui/src/cinematic.rs`: the storyboard's sprite
  snapshots and a `frame-png` of each shot that changed in the PR); the
  title; the debug tools.
- An ADR that supersedes ADR-0138 §3 (the console's size and why), and
  the lines of ADR-0138's table that change.
- `docs/design/options.md` (*Rules* and the size table: the new picture,
  scales and bars) and `docs/design/look-and-feel.md` (the screen's
  cells).
- `docs/releasing.md`: one sentence beside the itch.io embed's
  1280 × 720 (both pages) that it is the game's 16:9 shape, so the
  windowed web game has no bars (what 0937 asked for); and
  `tickets/open/0901-itch-io-publishing.md`'s embed size (1600 × 1024
  today) becomes 1280 × 720 or a 16:9 size, if 0901 is still open.
- Snapshots re-recorded where the new grid moves things, each change
  looked at.

**Out (do not do):**
- The Playdate's 50 × 15 console (`ConsoleSpec::PLAYDATE`) and its
  skins: its screen is 400 × 240 and doesn't change.
- A console that grows with the window (ADR-0138's other half of "more
  cells"): the grid is fixed, only its shape changes.
- Fullscreen's whole-scale snap (engine ADR-0140's 90 % rule): unchanged.
- The Guides screen cut off on the Steam Deck (1431): either order works;
  if 1431 is done first, keep its fix; if this lands first, 1431 checks
  its repro on the new grid.
- Changing the itch.io pages' settings: they are 1280 × 720 already.
- The engine: the console's size is the game's constant. If a screen the
  engine places (Options' panel, engine ticket 3813) can't use the room,
  that is an engine ticket by the `engine-change` skill, with Nick's OK.

## Implementation steps

1. Ask the decision (Nick input) with the pictures.
2. Survey before changing layouts: switch `ConsoleSpec::PC`, run `cargo
   test --no-fail-fast -p trpg-ui` and the frames' guard tests, and list
   the screens that break or look stranded. Estimate the PR (ADR-0101).
   **Past about 2,000 changed lines, split before coding** with
   `write-ticket`: this ticket keeps the constant, the battle screen and
   the docs; a second ticket (blocked by this one) takes the remaining
   screens, and nothing ships in between with a screen cut off (if a
   screen would, the first piece places it centred on the old 100 × 32
   area until the second fixes it).
3. Change the constant and `shuyi.ron`, then each screen's layout, the
   map view's size first.
4. ADR, design docs, `docs/releasing.md`.
5. `frame-png` pictures for the PR: battle, side panel, text box, title,
   Options, Preparations, at 1280 × 720.

## Acceptance criteria

- [x] `ConsoleSpec::PC.px()` is the chosen grid's picture, and
  `shuyi.ron`'s desktop and web frames say the same.
- [x] At a 1280 × 720 window the picture fills it (bars of at most 1 px).
- [x] `crates/ui/src/frames/guard_tests.rs` passes for every framed
  screen; no screen is cut off or overlaps (the guard tests and the
  PR's pictures).
- [x] `git grep -nE '100 ?(×|x) ?32|800 ?(×|x) ?512' -- docs/design
  docs/releasing.md crates` finds only history (ADRs) and the Playdate.
- [x] The new ADR supersedes ADR-0138 §3; the ADR index says so.
- [x] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
  rule 11), or the ticket changes no game system (the screen's shape is
  the look, not a system: check the GDD's text for "800 × 512" or "100 ×
  32" and update it if it names them).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `console.rs`'s fit rows (`the_pc_console_fills_common_windows`)
  at 1280 × 720, 1920 × 1080, 1280 × 800 and 800 × 600 for the new grid.
- Snapshot / integration: the frames' guard tests on every screen; the
  cinematic's sprite snapshots; re-recorded screen snapshots.

## Completion notes

- **The pick**: Nick chose **114 × 32** (912 × 512) from the comparison
  page (battle, ranges, fight, dialogue and title at 1280 × 720 and
  1920 × 1080 on both grids): "I pref sharp pixels overall". 1080p and 4K
  stay whole-scale (× 2, × 4) with thin bars; 1280 × 720 fills (a pixel
  short in height). Recorded in `docs/design/options.md` (*A big screen*),
  `look-and-feel.md` and ADR-0145, which supersedes ADR-0138 §3.
- **The console**: `ConsoleSpec::PC` is `text(114, 32)`; `shuyi.ron`'s
  desktop and web frames are 912 × 512. `console::PC_COLS`, `PC_ROWS` and
  `PC_SCREEN` are the `const`s screens lay out from.
  `the_pc_console_fills_common_windows` holds 1280 × 720, 1366 × 768,
  1600 × 900, the Steam Deck's 1280 × 800, 1080p, 1440p, 4K, 800 × 600
  (under × 1 now: 800 × 449) and 912 × 512.
- **Placed from the console's size** (no screen keeps a 100 × 32 cell
  number): the battle (`MAP_VIEW` 84 × 30, the side panel's 30 columns
  and the help bar after it, the boxes over the map), unit info, the
  level-up and class pages (centred over the map view), the world map
  (the battle's regions), dialogue (frames and text box from the edges),
  Preparations (tabs as far from the right edge as before, the stock box
  and the shop to the edge, the Pack tab centred), class change (the
  four columns centred), save and load, save import, credits (and the
  width the list wraps to), camp's panel, lead select and results
  (centred). Screens that already centred on the console (title menu,
  Options, game over, mode select, questions, tips) needed nothing.
- **Pictures drawn for 800 pixels**: the title's backdrop and a fight's
  are centred with mirrored strips out to the edges, one helper
  (`screens::backdrop::mirrored`); the fighters stand 300 pixels apart
  either side of the scene's middle (they were at 250 and 550). A
  cinematic's map shot keeps its zoom on the PC and shows more map; the
  Playdate's shot zoom is still measured against 800 pixels
  (`cinematic::console_zoom`), so the Playdate's cinematic doesn't change.
- **Guides' pictures** (private `content/data/guide_pictures.ron`): all
  29 regions re-found by staging each region's moment on both grids and
  matching the old crop in the new frame (28 exact): map regions a
  column left, side-panel regions 14 right, the fight's 7 right, the
  combat-arts menu (it now opens beside its unit) 13 right and 3 up. The
  zoom lesson gets a second region while zoomed out (the 1× map is
  centred in the wider view, 8 columns right) and its first back after.
- **Tests**: about 100 tests that pinned a 100 × 32 position now derive
  it from the layout `const`s (a helper agent did most, each judged
  stale or real); `the_battle_map_area_shows_35_by_30_tiles` is now
  `…_42_by_30_tiles`. The map-edge arrows test needed a map wider than
  the 2× view (14 tiles now): new test battle `test_wide` (24 × 6,
  `assets-test/`). The test cinematic's map (224 px at 4×) is narrower
  than the screen, so its pan holds it centred on the PC; the pan itself
  is tested on a narrower screen. About 190 snapshots re-recorded (public
  and private), each checked for content left in the old 100 columns.
- **Debug tools** (portrait viewer, glyph sampler, scene camera, sprite
  test) keep their left-aligned layouts: tools, nothing cut.
- **The README's shots** were stale already (their steps drift past the
  screens they name, and the gates never build them): kept as they were;
  follow-up **1521** fixes the steps and re-shoots them at 16:9.
- `docs/releasing.md` says 1280 × 720 is the game's own shape (both
  itch.io pages); 0901's embed size is 1280 × 720.
- 1431 (the Guides screen cut off on the Steam Deck) is still open: it
  checks its repro on the new grid (a line added to its Context).
- Engine friction: estimate about 250 production lines (at the survey:
  each fixed layout `const` from the console's size, one backdrop
  helper), measured 101 added (`cargo xtask code-lines`): under 2×, no
  signal. PR size: estimate about 1,200, measured 1,760.
- GDD: Part 7 (*Frames stay on screen*) and Part 8 (*Windows and big
  screens*) updated, in the private pull request with this PR's pin file.

### For the Act 1 playtest (1064)

- The world map's picture is 70 columns wide (560 pixels), made for the
  old map area: on the 84-column area it is centred with 7 dark columns
  each side. A wider picture would fill it.
- On a 16:10 screen (the Steam Deck) the game shows thin bars at the top
  and bottom (41 pixels each) where it used to show them at the sides.
