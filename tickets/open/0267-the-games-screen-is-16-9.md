---
id: "0267"
title: "The game's screen is 16:9"
type: feature
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1064"]
nick_input: decision
completed:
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

- [ ] `ConsoleSpec::PC.px()` is the chosen grid's picture, and
  `shuyi.ron`'s desktop and web frames say the same.
- [ ] At a 1280 × 720 window the picture fills it (bars of at most 1 px).
- [ ] `crates/ui/src/frames/guard_tests.rs` passes for every framed
  screen; no screen is cut off or overlaps (the guard tests and the
  PR's pictures).
- [ ] `git grep -nE '100 ?(×|x) ?32|800 ?(×|x) ?512' -- docs/design
  docs/releasing.md crates` finds only history (ADRs) and the Playdate.
- [ ] The new ADR supersedes ADR-0138 §3; the ADR index says so.
- [ ] The GDD part this changes is updated (`assets-private/gdd/`, AGENTS.md
  rule 11), or the ticket changes no game system (the screen's shape is
  the look, not a system: check the GDD's text for "800 × 512" or "100 ×
  32" and update it if it names them).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `console.rs`'s fit rows (`the_pc_console_fills_common_windows`)
  at 1280 × 720, 1920 × 1080, 1280 × 800 and 800 × 600 for the new grid.
- Snapshot / integration: the frames' guard tests on every screen; the
  cinematic's sprite snapshots; re-recorded screen snapshots.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
