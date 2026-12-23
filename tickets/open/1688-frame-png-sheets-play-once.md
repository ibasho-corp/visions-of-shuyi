---
id: "1688"
title: "frame-png plays the game once for a sheet, not once per frame, and decodes the pictures once"
type: infra
milestone: M0 Foundation
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1688 — frame-png plays the game once for a sheet, and decodes the pictures once

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

`cargo shuyi frame-png --every --count` is how every motion, effect and
before/after picture is checked. It does the same work many times over:

- **It replays the game for each frame.** The engine's default
  `GameTools::frames` (`crates/cli/src/game.rs`) calls `frame` once per
  picture with a longer script, and says that a game whose `frame` is slow
  should give its own. `impl GameTools for Trpg`
  (`crates/tools/src/game_tools.rs`) has none.
- **It decodes every image for each picture.** `painted()` in the same
  file makes a new `Painter`, which decodes the font atlas and all of the
  game's images. `clip`, `compare` and the MCP `frame_png` pay this too.
  The `--playdate` path converts all its one-bit pictures again each time
  (`Pictures::of_the_bundle`).

Measured on `ch01` at scale 1:

| What | CPU time |
| --- | --- |
| One picture | 0.38 s |
| `--every 0.25 --count 16` | 8.5 s |
| `--every 0.5 --count 32` | 37.5 s (45.7 s of waiting) |
| `clip` of 40 frames, which plays once | 5.1 s, about 0.12 s a picture |

Playing once should bring the 32 frames to about 5 s (an estimate). How
much decoding once saves on top was not measured.

## Nick input

None.

## Scope

**In:**
- `Trpg::frames`: one start, one play, `count` pictures.
- One decoded painter for each sheet and for each session, on the color
  path and on the `--playdate` path.

**Out (do not do):**
- Any change to a picture, an option or an output format.
- The engine, and `frame-png --target playdate`: that needs
  `GameTools::frame_one_bit`, which this game doesn't give. Its own
  `--playdate` option goes through `frames` and is in.
- Faster PNG files, and a painter kept by the engine's own `BasicTools`:
  engine 4017 (open). This game makes its own painter, so either order
  works.

**Either order with 1687:** its `--art` option gives a session a bundle
of its own. A painter belongs to one start or session, so it never mixes
two bundles.

**Expected size:** about 90 production lines, 120 of tests.

## Implementation steps

1. Add a small `Painters` type in `game_tools.rs`, owned by one sheet or
   one session. It holds, each made at first use:
   - the color `Painter`, with the font, the image table and the black it
     was made from. `picture` makes a new one when any of these differs
     from the context's now (the theme can change in the middle of a
     script, and with it the black). `FontAtlasDef` and `ImageTable` are
     both `PartialEq`: compare them by value;
   - for `--playdate`, the one-bit pictures, the shades and the font's
     bits.

   The session's picture hook is a `Fn`, so use a `RefCell` inside.
2. `picture` and `painted` take a `&Painters`. `frame` makes one for its
   single picture; `session_reading` moves one into its closure, inside
   `bundle::reading` as today, so each side of `compare` has its own.
3. Implement `Trpg::frames(options, script, scale, capture)`: read
   `Start` once, start one `harness`, play `script`, take a picture; then
   `capture.count - 1` times play `capture.every` frames of no input
   (`shuyi_cli::frame_png::then_frames(&Script::default(),
   capture.every)`) and take a picture.
   Each `Shot` has the top screen at that moment and the bought-art
   warning: share the code with `frame`.
4. Time the 16- and 32-frame commands of the table, before and after.

## Acceptance criteria

- [ ] A sheet's pixels are the same as the replay for each frame gave.
- [ ] A 10-frame sheet starts the game once and decodes each image once.
- [ ] `--every 0.5 --count 32` on `ch01` takes at most a quarter of its
      CPU time before; the Completion notes have both commands' times.
- [ ] The existing `frame-png`, `clip` and `compare` tests pass unchanged.
- [ ] The ticket changes no game system (no GDD edit).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

In `crates/tools/src/game_tools/tests.rs`, on the test files:

- `frames` equals `frame` called with `then_frames(script, i * every)` for
  each `i`: image, `shows` and warning. Do it for a battle, a dialogue
  scene, the title and one `--playdate` start, 3 or 4 frames each, with
  `every` over 1.
- A script that changes the theme between two pictures of one session
  gives the pixels a new painter gives.
- A counting read function shows each image read once for ten pictures.
  Give the painter's constructor its read function as an argument for
  this.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
