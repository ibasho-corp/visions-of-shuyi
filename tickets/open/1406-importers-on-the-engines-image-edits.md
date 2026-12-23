---
id: "1406"
title: "The art importers on the engine's image edits: their own picture types and pixel loops go"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#2287"]
nick_input: none
completed:
---

# 1406 — The art importers on the engine's image edits

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
that the engine's `Image` has no edits, so the game's importers in
`crates/tools/src` each roll their own buffer and pixel loops. Six do,
about 300 production lines (count them again when starting):
- `portrait_import.rs`: its `Picture`, `crop` and `split_sheet`;
- `title_art.rs`: `type Picture = (u32, u32, Vec<u8>)`;
- `tileset_import.rs`: `Sheet::tile`, `mirrored`, `paired`, `tint`,
  `brightness`, `recolour`, `halved` and three hand blits;
- `battler_import.rs`: `key_out`, `to_hsv`/`to_rgb`, `recolour`;
- `map_sprite_import.rs`: its grid cells, mirror and re-layout;
- `ui_import.rs`: `clear`, `cut_rect`, `swap`, `symmetric`,
  `mirror_corner`, `cut_plate` and `pick_columns`, about 90 lines, and
  its own `recolour` over `battler_import`'s `to_hsv`/`to_rgb`.

Engine ticket 2287 adds crop, grid cell, blit, alpha over, flip, key
out, recolour, tint by brightness, HSV and halve on `Image`. Each item
it replaces is marked `// engine-friction: engine#2287, moves (game
1406 deletes it)`.

*2026-11-28 (0460):* `paired`'s alpha blend is now its own `draw_over`,
and the new `sprites::compose` (a burning wood's flames) blits strip
frames onto a tile with it; `Sheet::strip` reads a plain image of any
size. All three are marked: engine#2287's blit and alpha over cover them.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): `ui_import.rs` is the sixth
importer, written after the sweep. It has no engine-friction mark, so a
grep for the marks passed with all of its loops in place, and neither this
ticket nor engine#2287 named it. engine#2287's list (crop, blit, flips, key
out, color pairs, per-pixel map, HSV) looks like enough for it. A note
there that a sixth importer waits needs Nick's OK first.

## Nick input

None. The imported pictures must come out byte for byte the same.

## Scope

**In:**
- Move the pin past engine 2287 if it isn't (`engine-change` §7).
- The six importers on `Image` and its edits; the marked items go.
- In `ui_import.rs`: `clear`, `cut_rect` and `swap` go for the engine's key
  out, crop and color pairs (`swap` keeps a pixel's alpha: check that the
  engine's does, else use its per-pixel map). `symmetric`, `mirror_corner`,
  `cut_plate` and `pick_columns` become a few calls of crop, flip and blit,
  with their errors for a cut that doesn't fit.

**Out (do not do):**
- The importers' tables naming the game's art (`BATTLERS`, `SPRITES`,
  expressions, re-layout constants): they stay.
- The UI kit's own color rules in `ui_import.rs`: `warm` (the gold that is
  kept) and what its `recolour` does to the rest. They stay the game's,
  written over the engine's per-pixel map and HSV.
- `ui_import.rs`'s `hex`: it reads a color from text, it is no picture
  edit, and engine#2287 doesn't replace it.
- The corner sheets: 1405 is done, and its corner recipes stay as they
  are.

## Implementation steps

1. First commit: put `// engine-friction: engine#2287, moves (game 1406
   deletes it)` over the seven functions of `ui_import.rs` that go, so that
   the acceptance grep covers them. Count the marked production lines for
   the estimate: about 300 removed, 60 added.
2. Move the pin if needed.
3. With the bought packs checked out (`cargo shuyi private-assets
   --library`), run `map-sprite-import`, `battler-import`, `ui-import`,
   `title-art --bought` and then `tileset-import` (each `cargo xtask <name>`)
   on the old code, and keep the SHA-256 of every picture under
   `assets-private/game/`, `assets/ui/` and `assets/title/`. Only
   `tileset-import` has a `--check`, and the public title pictures a test;
   the hashes cover the rest. `portrait-import` takes one bust folder and
   one id: run it on a bust folder, a bust sheet and a face sheet, and keep
   those hashes too. Discard what these runs write; nothing goes to the
   private repository.
4. One importer at a time onto `Image`: run it again after each and compare
   the hashes.

## Acceptance criteria

- [ ] `grep -rn "engine#2287" crates/` finds nothing, and `ui_import.rs`
      has no `fn clear`, `fn cut_rect` or `fn swap`.
- [ ] Every picture the six importers write in step 3 has the same SHA-256
      before and after, `ui-import`'s private and public ones included (say
      so in the completion notes, with the number of pictures), and `cargo
      xtask tileset-import --check` passes.
- [ ] The importers' tests pass.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing importer tests, unchanged in what they check
  (`ui_import.rs`'s call `clear`, `swap`, `symmetric` and the rest
  directly: they check the same pixels through what replaces them).

## Completion notes

*(Filled in by the session that completes the ticket.)*
