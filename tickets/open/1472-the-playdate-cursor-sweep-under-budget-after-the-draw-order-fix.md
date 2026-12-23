---
id: "1472"
title: "The Playdate cursor sweep under budget: the map's colors are looked up once a frame, not for every tile"
type: infra
milestone: M1 Engine
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1472 — The Playdate cursor sweep under budget: the map's colors are looked up once a frame, not for every tile

## Context

The bench's Playdate `battle-cursor-sweep` is over its budget: 2,054,630
instructions in its costliest frame (frame 91) against 2,000,000 (CI's
bench on `main`, runs 50688796552 and 50699918159, 2026-12-20 and 21). It
went over at the engine pin move of 2026-12-04 (PR #986), then at
2,011,667.
Nick chose to merge that pin with the sweep in CI's `KNOWN_OVER`
(`.github/workflows/ci.yml`, a warning, not a failure) and fix it after.
The game's pin is past the engine fix this ticket first waited for (engine
3292, the draw order), and the sweep is still over, by more than before.
CI's warning says `known: ticket 1248` for it, because
`scripts/bench-known-over.sh` prints 1248 for every key; the sweep is this
ticket's.

Amended 2026-12-22 (full audit): the steps now fix the measured cause.
Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), from the bench's
Callgrind dumps:

- **The cause.** The engine's glyph skin draws each tile with
  `draw_terrain` (engine `crates/ui/src/grid/glyph.rs`), which looks up the
  terrain's foreground and background color **by name**, for every tile,
  every frame (`looks.named`, a string search in the palette's map).
- **What it costs.** `battle-idle` on the Playdate: 638 lookups, 298,001
  of 1,812,132 instructions. 616 of them are the terrain's (308 tiles × 2);
  that map has 9 kinds of terrain, so 18 would do.
- **What the fix should give.** The sweep at about 1.77–1.79 million. This
  is an estimate, made by subtracting the lookups from the dumps, not a run.

Two smaller costs sit beside it, in the same engine code:

- The sprite skin's `tints()` (engine `crates/ui/src/grid/sprite/ground.rs`)
  looks up the terrain's color for every tile, though only a flashing tile
  uses it.
- `GlyphBuffer::dim` (engine `crates/ui/src/frame/glyph_buffer.rs`), which
  darkens the place behind a conversation, rounds six floats a cell: 1.8 of
  the 4.0 million instructions of the costliest conversation frame on
  desktop and web. That is well inside their budget of 20 million.

The gain is the Playdate's and its bench gate's. On PC and web the default
picture look gains only the `tints()` fix and, in conversations, `dim`'s.

## Nick input

None to decide. The engine step waits for his OK (step 1).

## Scope

**In:**
- One engine change, one engine ticket, one pin move. It needs an engine
  change (Nick's OK first, the `engine-change` skill): **the grid kit
  resolves a terrain's named colors once per paint instead of once per
  tile.** In it:
  - (a) the glyph skin keeps a table by `TerrainId` for the length of one
    paint, holding each terrain's glyphs and two resolved colors;
  - (b) `tints()` resolves the terrain's color only for a flashing tile;
  - (c) optional: `dim` scales channels through a 256-entry table built
    once per call, skipped for small rectangles;
  - (d) optional, a few lines: the glyph skin's tile loop skips a tile with
    no terrain, flash, range or `becomes`.
- In the game: the pin, `KNOWN_OVER`, and `docs/targets.md`.

**Out (do not do):**
- The other Playdate scenarios over budget (1248), and merging this ticket
  into 1248.
- A new form of `MapScene::set_terrain`, or any change of how the game
  builds its map scene.
- `Backdrop::fade`: it already goes through `GlyphBuffer::fade`.
- Raising the budget or keeping the sweep in `KNOWN_OVER`. If it is still
  over, write in the completion notes what is still slow and leave that to
  1248.

**Order with other tickets.** 1622 (the bench draws what players see) and
1761 (the bench's portraits get their real size) change what the bench
measures. 1622 is best done first, but either order works: take the numbers
before and after this fix with the same version of the bench. If 1622 has
already taken the sweep out of `KNOWN_OVER`, the engine change is still worth
making, because every map frame the device draws gets cheaper; skip only that
part of step 7. If 0185 is done, the list is `bench/known-over.txt`.

## Implementation steps

1. Get Nick's OK for the engine change above, then follow the
   `engine-change` skill.
2. (a) `GlyphStyle::draw_tiles_shown` (engine
   `crates/ui/src/grid/glyph/style.rs`) calls `draw_terrain` twice, for
   `tile.terrain` and `tile.becomes`. Make a small table for the call,
   indexed by `TerrainId`, and fill an entry the first time its terrain is
   met (a terrain the game lacks is kept as "none"). Both calls draw from
   the table. Keep the public `draw_terrain` working for other callers.
3. (b) In `tints()`, resolve the color only when `tile.flashes` isn't
   empty. The order of the tints stays: flashes, then ranges.
4. (c), if done: `table[c] = to_channel(f32::from(c) * factor)`, with not a
   number counted as 0 as `Rgb::scale` does. (d), if done: `continue` early
   in the tile loop.
5. The engine tests below; the engine PR. Nick merges it.
6. In the game: move the pin (`engine-change` §7) and read the `bench` job.
7. Take `playdate/frame-instructions/battle-cursor-sweep` and its comment
   out of `KNOWN_OVER`. In `docs/targets.md`, turn the *Over budget* entry
   for the sweep into a note of how it came back under, with the numbers
   before and after (and `dialogue-portrait`'s, if (c) was done).

**Expected size:** about 80 lines of engine code and 100 of tests; about 30
lines in the game.

## Acceptance criteria

- [ ] CI's `bench` job passes with no `battle-cursor-sweep` warning, and
      `KNOWN_OVER` no longer names it.
- [ ] `docs/targets.md` records the numbers before and after.
- [ ] No snapshot of the game changes: the picture is the same.
- [ ] The engine PR has the tests below.
- [ ] All gates in the `run-gates` skill pass. (No game system changes, so
      no GDD part.)

## Tests required

- Engine, property tests over `any_scene`: the painted buffer equals the one
  the old code paints, for the glyph skin and the sprite skin.
- Engine, unit: a paint makes at most two color lookups for each kind of
  terrain on the map.
- Engine, if (c) is done: for every channel value and factors of 0, 1,
  between, above 1, negative and not a number, `dim` equals `Rgb::scale`.
- Game: CI's `bench` job (Valgrind on Linux; it doesn't run on Windows).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
