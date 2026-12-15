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

- **The pick, in two rounds.** From the comparison page Nick first took
  114 × 32 (912 × 512): "I pref sharp pixels overall". Built and shown,
  it drew the picture × 1.40 on a 1280 × 720 window: "I want 720 and
  1080 and 4K to be pixel sharp no in between scaling", "I am
  specifically talking about spritesheet tileset stuff ... I want the
  sprites to look best". Sprites stay sharp wherever the window's scale
  times the zoom they are drawn at is whole, so the answer is a
  **1280 × 720 picture, 160 × 45 cells**: × 1, × 1.5, × 2 and × 3 on 720p,
  1080p, 1440p and 4K, no bars, art drawn at even zooms. Shown three
  options side by side (artifact *Sharp sprites: three options*), he
  picked it with the map at 4× (1522) and asked for something better than
  black around a small map zoomed out (1523). Recorded in
  `docs/design/options.md` (*A big screen*), `look-and-feel.md` (*Zoom*)
  and ADR-0145, which supersedes ADR-0138 §3.
- **Deviation**: the ticket's table had only 114 × 32 and 128 × 36; the
  grid is neither. The menu text and the window frames (drawn at the
  font's pixel) are slightly soft at 1080p, which Nick accepted.
- **The console**: `ConsoleSpec::PC` is `text(160, 45)`; `shuyi.ron`'s
  desktop and web frames are 1280 × 720; the window first opens at 1×
  (1320 × 760). `console::PC_COLS`, `PC_ROWS`, `PC_SCREEN`,
  `centred_down` and `rows_between` are what screens lay out from.
  `the_pc_console_fills_common_windows` holds 720p, 1366 × 768,
  1600 × 900, the Steam Deck, 1080p, 1440p, 4K and 800 × 600.
- **Placed from the console's size** (no screen keeps a 100 × 32 cell
  number): the battle (`MAP_VIEW` 130 × 43, the side panel's 30 columns,
  the help bar's 2 rows), unit info, the level-up and class pages
  (centred over the map view), the world map (the battle's regions),
  dialogue (frames and text box from the edges), Preparations (lists to
  the bottom, tabs from the right edge, the Pack tab centred), class
  change (columns centred, to the bottom), save and load, save import,
  credits (and the width and rows its list wraps to), camp, lead select,
  results, game over and mode select (their blocks centred). Screens
  that already centred on the console needed nothing.
- **Pictures**: the title's backdrop is at 4×, centred both ways (it
  covers the console); a backdrop narrower than its area mirrors its
  edges out (`screens::backdrop::mirrored`, also the fight's). The
  fight keeps its 30 rows, centred in the map view, the rows around it
  dark, until 1522 draws it at 4×. The Playdate's cinematic zoom is still
  measured against 800 pixels (`cinematic::console_zoom`).
- **Guides' pictures** (private `content/data/guide_pictures.ron`): every
  region re-found by staging its moment on the old and new grids and
  matching the old crop in the new frame.
- **Tests**: the tests that pinned a 100 × 32 position derive it from the
  layout `const`s (helper agents did most, each failure judged stale or
  real); new test battle `test_wide` (24 × 6) for the map-edge arrows;
  the test cinematic's pan holds its narrow map centred on the PC, the
  pan itself tested on a narrower screen. Snapshots re-recorded (public
  and private), each checked for content stranded in a corner.
- **Top-placed screens** that keep their old rows on the taller screen,
  nothing cut: Profile, the first launch's layout picker, "To be
  continued" (its heading under where the logo was), the title's menu
  (under the logo, as before).
- **The cinematic's map shots**: on the 1280-pixel console a shot's zoom
  grows to an even zoom, at most 4× (the engine draws a backdrop at 1×
  to 4×): the 3× shots are 4× and pan again over Chapter 1's map; 2× and
  4× stay. The Playdate's shot zooms don't change.
- **Debug tools** (portrait viewer, glyph sampler, scene camera, sprite
  test) keep their left-aligned layouts: tools, nothing cut.
- **The README's shots** were stale already (their steps drift past the
  screens they name, and the gates never build them): kept as they were;
  follow-up **1521** fixes the steps and re-shoots them.
- **Follow-ups**: 1521 (the README's shots), 1524 (the unit info screen, still laid out from the top left), 1522 (the map at 4× and 2×,
  the fight at 4×, the cinematic's map shots), 1523 (Nick's decision:
  what fills the view around a small map).
- `docs/releasing.md` says 1280 × 720 is the game's own shape (both
  itch.io pages); 0901's embed size is 1280 × 720. 1431 checks its repro
  on the new grid (a line added to its Context).
- Engine friction: estimate about 250 production lines (at the survey),
  measured 157 added (`cargo xtask code-lines`): under 2×; one engine
  limit met, a backdrop's zoom tops out at 4× (the cinematic's shots
  stay within it), no workaround. PR size: about 3,700 changed lines, past
  the 3,000 guideline: most is the tests and the ticket of a console size
  that can't ship half-changed; what could wait went to 1522–1524.
- GDD: Part 7 (*Frames stay on screen*) and Part 8 (*Windows and big
  screens*) updated, in the private pull request with this PR's pin file
  (the zooms are 1522's to change).

### For the Act 1 playtest (1064)

- Until 1522 the battle map is at today's 2× and 1×: small sprites, and
  Chapter 1's map fits inside the view with black around it.
- The world map's picture is 70 columns wide, made for the old map area:
  it sits in the middle of the 130-column area, dark around it.
- On a 16:10 screen (the Steam Deck) the game shows thin bars at the top
  and bottom (40 pixels each).
