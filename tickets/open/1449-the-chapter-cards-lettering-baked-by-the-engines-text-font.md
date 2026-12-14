---
id: "1449"
title: "The chapter card's lettering baked by the engine's `text-font` and read as a proportional font"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1449 — The chapter card's lettering baked by the engine's `text-font` and read as a proportional font

## Context

Found by the engine pin move of 2026-12-01 (`4a7b556f` → `81ff016f`,
issue #928), reading engine PRs #738 (engine ticket 2224) and #767
(3804).

ADR-0128 shipped the chapter card's Cinzel lettering as a marked
stand-in for engine 2224 and 2334 (friction log row of 2026-11-17,
ticket 0812). `cargo xtask lettering` (`crates/tools/src/lettering.rs`,
on `fontdue`) bakes `assets/title/chapter_name.{ron,png}` (Cinzel Bold,
40 px) and `chapter_line.{ron,png}` (Cinzel Medium, 20 px) from
`assets-src/fonts/` as a `FontAtlasDef` with `ink` (each glyph's inked
columns). `crates/content/src/lettering.rs` loads them, and the card
lays a line out by that ink (`layout` and `letter` in
`crates/ui/src/screens/chapter_card/glyph.rs`), drawing each glyph as a
sprite (ADR-0038).

Engine #738 adds the `ProportionalFont` kind (each glyph's `rect`,
`offset` and `advance`, a `baseline`, its `pages`), already in the
game's format registry (`crates/content/src/formats/tests.rs`). Engine
#767 adds `cargo shuyi text-font <font.ttf> <out-dir> --px <n> [--smooth]
[--glyphs <chars>]`, which writes `<stem>.ron` and its page
`<stem>_0.png` (white, the coverage as alpha with `--smooth`), the stem
being the font file's own (`crates/cli/src/text_font.rs` at the pin).
Engine 2334 (text runs placed in pixels) is in since the pin move of
2026-12-13 (engine #905): the card draws each line as a text run.

## Nick input

None. The card must look the same: `cargo shuyi frame-png` pictures of
it before and after, side by side in the PR.

## Scope

**In:**
- Both sizes baked by `text-font` and checked in under `assets/title/`.
- `crates/content/src/lettering.rs` reads a `ProportionalFont` through
  `formats::load` in place of `FontAtlasDef` and its `ink`.
- The card draws each line as a text run (`buf.add_text`), keeping its
  ink spacing (ADR-0128: the gap tuned by eye; step 5).
- The game's `lettering` command and its code deleted.
- ADR-0128's *Consequences* and the friction log's row updated.

**Out (do not do):**
- Changing the sizes, the font or the spacing.
- 1300's Playdate heap work: either order works. If 1300 lands first and
  leaves the sheets out of the Playdate's loads, keep that, naming the
  new files.

## Implementation steps

1. Estimate: about 300 lines removed (262 in
   `crates/tools/src/lettering.rs`, plus the command in
   `crates/tools/src/main.rs`) and about 40 added (verify before coding).
2. Bake: `text-font` names its files after the font's file stem, so copy
   each TTF to a scratch folder as `chapter_name.ttf` (from
   `Cinzel-Bold.ttf`) and `chapter_line.ttf` (from `Cinzel-Medium.ttf`),
   then `cargo shuyi text-font <copy> <scratch out> --px 40 --smooth
   --glyphs "<LETTERING_GLYPHS>"` (and `--px 20` for the line). Copy the
   `.ron` and `_0.png` files into `assets/title/` and delete the old
   `chapter_name.png` and `chapter_line.png`. Write in the README how
   they were made, as the command line.
3. The page is now `chapter_name_0.png` and `chapter_line_0.png`. Update
   every place that names the old files: `assets/title/title.ron` (its
   comment), `assets/title/README.md`, `crates/content/playdate-bundle.txt`,
   `shuyi.ron`'s four file lists, `THIRD_PARTY_ASSETS.md`'s Cinzel row
   (baked by `cargo shuyi text-font`), and the tests that name the PNGs
   (`crates/content/src/title.rs`, about line 287;
   `crates/content/src/lettering.rs`'s).
4. `crates/content/src/lettering.rs`: `Sheet` holds the
   `ProportionalFont` and its page's `ImageId`; `sheet` loads it with
   `formats::load` and checks every glyph of `LETTERING_GLYPHS`.
5. The game answers `GameData::fonts` with a `FontTable` holding both
   baked fonts (`FontTable::insert`; a font's pages are found beside its
   file, so `title/chapter_name_0.png` must be in the image table).
   `crates/ui/src/screens/chapter_card/glyph.rs` draws each line with
   `buf.add_text` in a `TextStyle` (`TextAlign` centre, the line's
   colour), and `layout` and `letter` go (about 60 lines). Keep the
   tuned ink spacing (ADR-0128's gap, `cell_h/14+1`, not the TTF's
   advance) by writing each glyph's `advance` in the baked RON as its
   inked width plus that gap, or take `text-font`'s advances if the
   before/after `frame-png` shows no visible change (the acceptance
   picture decides). The cell-font fallback stays: check that every char
   is in the font before the run (a run draws `?` for a missing glyph).
   The card's snapshot shows whether anything moved.
6. Delete `crates/tools/src/lettering.rs`, the `lettering` command and
   its test in `crates/tools/src/main.rs`, its name in
   `crates/xtask/src/lib.rs` and `crates/xtask/src/main.rs`'s help, and
   `fontdue` from `crates/tools/Cargo.toml` if nothing else in
   `trpg-tools` uses it. (`fontdue` stays in `Cargo.lock`: `macroquad`
   depends on it.)
7. ADR-0128's *Consequences* and the friction log's 2026-11-17 row
   (0812): both engine tickets (2224, 2334) are in and the stand-in is
   gone.
8. Ticket 1448 also edits `lettering.rs`'s RON writer: whichever of the
   two lands second drops its edit there.

## Acceptance criteria

- [ ] `cargo shuyi frame-png` of the chapter card before and after, side
      by side in the PR, look the same.
- [ ] The `chapter_card` snapshot
      (`crates/ui/src/screens/chapter_card/snapshots/`) unchanged, or
      its change explained in the PR.
- [ ] `grep -rn "xtask lettering\|\.ink\b" crates assets` finds
      nothing.
- [ ] `cargo tree -p trpg-tools -e normal --depth 1` doesn't list
      `fontdue` (if it was removable).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the lettering loads both fonts and has every glyph of
  `LETTERING_GLYPHS`; a line's width as a text run in the new font.
- Property: none.
- Snapshot / integration: the `chapter_card` snapshot; the frame-png
  pictures in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
