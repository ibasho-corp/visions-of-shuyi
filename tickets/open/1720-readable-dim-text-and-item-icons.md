---
id: "1720"
title: "The picture look's dim text is readable on every window, and item icons show in unit info, Loadouts and the Pack"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: decision
completed:
---

# 1720 — Readable dim text on every window, and the item icons still missing

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), in pictures of the
game. Three faults of the picture look:

1. **Dim text is too dark on the windows.** `text_dim` was picked for the
   glyph look's near-black panels. The bought windows (1380, 1381) have
   lighter fills (`assets/ui/frames.ron`). Its contrast there is 2.6 to
   3.0:1 in the default theme and 2.2 to 3.4:1 in the others; the usual
   minimum for small text is 4.5:1. The default theme's normal text has 6.8:1
   or more. `text_dim` is the
   color of the side panel's stat labels, a weapon's numbers, a skill's
   effect, and all **narration**, which opens the story.
2. **One color, two meanings.** The same `text_dim` marks a label to read
   ("Hit", "Crit") and a choice you can't make (`Attack` with nobody in
   reach, `Load Game` with no save).
3. **The title's help line lies on the picture.** `look-and-feel.md` (*Title
   screen*, *Layout*) says the backdrop doesn't cover it. Since 0267
   `backdrop_sprites` (`crates/ui/src/screens/title/glyph.rs`) fills the
   whole console, and the cells' black background is under the picture. On
   the daytime meadow the words have 2.3 to 2.7:1.

And one decided thing is missing: an icon before a weapon's or an item's
name "wherever it is listed" (1379, question 5). 1382 built it for the side
panel, the Item and Equip lists and the shop. Unit info, Loadouts and the
Pack still have none, so the Shop tab has icons and the tabs beside it don't.

## Nick input

**Decision** (`ask-nick`), before the colors are merged: one message with
before and after pictures of the side panel, unit info, a unit menu with a
disabled line, Loadouts and a narration box.

- **A. Two colors** (recommended): a brighter one for labels and narration,
  a grayer one for what you can't pick. Gray then always means "not now".
- **B. One brighter color for both.** Less to tell apart, but a disabled line
  looks almost like a live one.
- **C. A, and a disabled line also has a mark,** so that it doesn't rest on
  color alone. A little more on screen.
- **Or describe your own.**

The title's band and the icons are already decided: show them, don't ask.

## Scope

**In:** the two colors on every picture window, the title's band, the icons
on unit info (weapons, armor, accessory), Loadouts (slots, stock and
teammates' items) and both Pack lists.

**Out (do not do):**
- Text size (1714), and Parchment's other text colors (1686).
- The glyph look, the Playdate's skins, the theme files, and the help bars
  on black (4.6:1 in the default theme).
- Icons in the forecast (its columns are too narrow), and for spells and
  arts, which have none.
- The world map's `text_dim` dots and grounds, which aren't words.

## Implementation steps

Expected size: about 170 production lines (90 for the colors, 80 for the
icons) and 200 of tests. Split the icons off with `write-ticket` if it grows
well past that. Write each failing test first.

1. **The colors.** Add `label` and `disabled` to `assets/ui/frames.ron`,
   read in `crates/content/src/frames.rs`. They belong beside the fills,
   which are the same in every theme. Starting values: `#b0a489` (4.8 to
   5.4:1 on the four fills) and `#858188` (3.1 to 3.5:1).
2. **Labels.** 1686 plans one pass in `crates/ui/src/frames.rs`, called from
   `Skins::paint`: where a painted cell's background is a frame's fill, it
   replaces a theme's color. If 1686 is done, add to it: `text_dim` becomes
   `label`, in every theme. If not, write that pass for `text_dim` alone and
   add a line to 1686. Not every screen paints through `Skins::paint` (the
   world map, camp, Preparations and others don't): 1686's step on the pass
   lists them and how they get it, so do that here if 1686 isn't done.
   It reaches the engine's text box (narration) and
   Options with no change at the roughly 90 places that use `TextDim`. It
   must run before a window's cells are dimmed (`paint_menu_fading`), or a
   fading window's text no longer matches the theme's color.
   If the pass can't work, a text color per window look needs an engine
   change (Nick's OK first, the `engine-change` skill).
3. **Disabled lines** must be painted in `disabled` before that pass, or they
   turn into labels:
   - menus: the engine's painter uses its dim color for them, so
     `frames::paint_menu_in` recolors the disabled rows it has just
     painted, and gives the focused one `disabled` in place of `TextDim`;
   - the game's own lists: `row_colours` and `cursor_bar`
     (`screens/preparations/glyph.rs`), the shop (`battle/glyph/shop.rs`),
     and any other row found by `grep -rn "TextDim" crates/ui/src`.
   Look at a disabled line under the red cursor bar by eye.
4. **The title.** In `paint`, when the menu's help is shown with no cinematic
   behind it, fill the bottom row with `Black` (as under every other help
   bar) before the text; `fill_rect` also cuts the backdrop's sprite there.
   The text still fades with the menu. `paint_logo` stays as it is:
   the opening cinematic's logo shot uses it and has no help line.
5. **Icons.** The views get `icon: Option<IconKind>` (from
   `frames::icons::of_item`), as `ShopLineView` has: `InfoWeaponView` and
   `GearView` in `battle/view/info.rs`, `SlotRowView`, `ItemRowView` and
   `ConsumableRowView` in `preparations/view.rs`. The glyph skins draw them
   with `frames::icons::draw_kind`, after the cursor's bar, and after the
   face on a teammate's row. A list leaves the gap on every row if any row
   has an icon (`icons::any`), so that names line up. The slots column is
   the tight one: its 32-cell row (`{label:<9}  {name:<15} {wear}`) already
   fills the framed box, so the icon has to come out of the padding, never
   out of a name.
6. Shared painters, checked by picture: the title's cinematic shots, the
   title, tips and lessons, the debug tools. The Playdate skins don't change.

## Acceptance criteria

- [ ] `picture_window_labels_are_readable`: on every fill in `frames.ron`,
      `label` has at least 4.5:1, and `disabled` at least 3:1 and less than
      `label` (beside `map_view/range_contrast_tests.rs`).
- [ ] For every color theme, the painted cells of the side panel, unit info,
      a unit menu with a disabled line, Loadouts and a narration box hold no
      `text_dim` on a window's fill, and the disabled line is in `disabled`.
- [ ] The title's help row has a solid background over every backdrop of the
      pool, and the opening cinematic's logo shot is unchanged.
- [ ] Unit info, Loadouts and the Pack draw the right icon sprite for a
      sword, an armor and a potion; an empty slot has none.
- [ ] No glyph look or Playdate snapshot changes.
- [ ] Nick's answer is in `docs/design/look-and-feel.md` (*Windows (the
      picture look)*) and part 7 of the GDD.
- [ ] Before and after pictures were shown to him and none is committed here
      (ADR-0146).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the contrast check, the new fields' parsing, the title's row.
- Integration: painted cells per theme; one icon test per list, reading the
  sprites.
- Snapshot: only picture-look ones may change.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
