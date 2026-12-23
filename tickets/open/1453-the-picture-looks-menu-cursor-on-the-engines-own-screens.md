---
id: "1453"
title: "The picture look's menu cursor on the engine's own screens, and on the game's tabs and answers"
type: feature
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1453 — The picture look's menu cursor on the engine's own screens, and on the game's tabs and answers

## Context

1382 put the picture look's menu cursor (Pixel Quest's dark red bar
behind the focused row, its text white, andreyin's hand pointing at it;
`docs/design/look-and-feel.md`, *Windows (the picture look)*, question
3) on the lists the game's skins paint: the menus the game paints
through the engine's menu widget (`frames::paint_menu_in`), the shop,
the guides, the rewind list, Preparations' lists and the save slots
(`frames::cursor::focus_row`).

The screens and widgets the **engine** paints itself still draw the
glyph look's focus bar of cells, in the picture look too: Options, key
bindings, the layout picker, the profile screen, the questions' answers
(`widgets/ask`), the name boxes (`widgets/name_entry`) and any menu the
engine paints through `menu::glyph::paint` rather than the game's
`paint_with` (engine `crates/ui/src/screens/*/glyph.rs`,
`widgets/*/glyph.rs`, at pin `81ff016`). The game can't reach their rows:
1380/1381 framed their boxes through the engine's `GameData::panel_look`
hook (engine 3280), which had no part for a focused row until engine 3288
(below).

Amended 2026-12-22 (full audit): **three of the game's own screens were
missed.** In the picture look they still fill the focused word with flat
yellow (`UiColor::PanelBorderFocus`):

- the tabs along the top of Preparations (`paint_tabs`,
  `crates/ui/src/screens/preparations/glyph.rs`);
- Buy / Sell / Repair in the shop (`paint_box`,
  `crates/ui/src/screens/battle/glyph/shop.rs`; Preparations' Shop tab uses
  it too);
- the answers of the save import screen
  (`crates/ui/src/screens/save_import/glyph.rs`).

In the shop the cursor is never on the tabs (Left and Right switch them from
the list), so the yellow only means "this tab is open", while the red bar two
rows lower has the cursor, so the screen seems to have two cursors.

**Two things the game's answer must handle** (same audit, read in the code,
not run):

- **Two focused rows in one frame.** `Shuyi::cursor_at`
  (`crates/ui/src/screen.rs`) holds one place and one time, and
  `since_focused` (`frames/cursor.rs`) restarts the clock whenever the place
  differs from the last call. The engine hands over every focused row it
  paints: a question's answer and the row of Options under it, or key
  bindings' slot and the box of choices over it. The two calls alternate,
  each restarts the clock, and both hands stand still. A test that only
  looks for the bar and the hand passes anyway.
- **A disabled row.** `FocusRow::enabled` is false for a row that can't be
  chosen, which the engine dims. `cursor::TEXT` (white) is for an enabled
  row only.

## Nick input

None (1379 decided the cursor everywhere a menu draws a focused row). How a
tab that is open but doesn't have the cursor looks is *Claude's starting
rule* (below), for Nick to veto: put a picture of it in the PR and list it
under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- ~~An engine hook for a focused row (an engine ticket by the
  `engine-change` skill, with Nick's OK before the engine PR)~~: done by
  engine 3288 (PR #821) and in the pin since the pin move of 2026-12-04:
  every engine skin that paints a focused row as a bar hands it to the
  game afterwards (`GameData::focus_row(ctx, buf, row)`, which returns nothing since
  engine 3901 (PR #858, the pin move of 2026-12-11), a
  `FocusRow` with its `PanelKind`, cells, background and whether it is
  enabled), and the game answers with 1382's bar, hand and text colour
  (`frames::cursor`). The engine's `menu::glyph::paint_with` and its
  palette-only painters hand nothing over.
- The game's answer and a picture-look test per screen reading the
  bar's and the hand's sprite items.
- **The hand's clock with two focused rows:** either only the topmost row
  nudges, or the clock is kept per place. The covered row's hand stands
  still or isn't drawn, and never shows over the box on top.
- **A row with `enabled: false`** keeps a dimmed text color on the bar.
- The three game screens above, in the picture look, with two states:
  - **the tab or answer with the cursor:** the red bar, white text and the
    hand (`frames::cursor::focus_row` on the word's cells): Preparations'
    tabs while `on_tabs`, and the import answer in focus;
  - **a tab that is only open** (the cursor is in the list under it):
    highlighted text (`TextHighlight`) with a thin underline or on the title
    plate (`frames::title_at`), never a filled bar. This is always the
    shop's state, and Preparations' when the cursor is in a list (there it
    is highlighted text today, with no mark).
- 1549 (tabs for Options) uses the same two states: add a line there that
  says so.

**Out (do not do):**
- The game's other lists: 1382 did the menus, the shop's items, the guides,
  the rewind list, Preparations' lists and the save slots.
- The glyph look, which keeps its yellow bar.
- The hand at half a console pixel at window scales other than 2 (1454).

## Implementation steps

1. Estimate the lines (ADR-0092). ~~Write the engine ticket and get
   Nick's OK for the engine PR.~~ (engine 3288, done)
2. ~~The engine change, then the pin move~~ (done by the pin move of
   2026-12-04), and the game's answer: implement `focus_row` in the
   game's `GameData` with `frames::cursor`.
3. The three game screens. `frames::cursor::focus_row` returns false in the
   glyph look; then the skin paints the word as it does today. Its colors
   take the background the word stands on: black for Preparations' tabs,
   the panel's for the import answers. The hand stands left of the
   word, about two cells wide: check that it covers no neighboring tab, and
   widen the gap between tabs in the picture look if it does.
4. `frame-png` Options, key bindings and a question in both looks. In key
   bindings, look at each slot column: the hand starts 15 pixels left of the
   bar, and the slots sit in the middle of a row, so check that it covers no
   text. Then the
   three game screens in the picture look: Preparations with the cursor on
   the tabs and in the list, the shop, and the import question.

Expected size of step 3: about 60 production lines.

## Acceptance criteria

- [ ] In the picture look, the focused row of Options, key bindings, the
      layout picker, the profile screen, a question and a name box shows
      the bar and the hand (a test reads their sprite items).
- [ ] With a question open over Options, and with key bindings' choices
      open, the top row's hand is at another step of its nudge 0.35 s after
      the focus came to it than at rest (a test drives the clock and paints
      the frames between).
- [ ] A focused row that is disabled has dimmed text on the bar (a test).
- [ ] In the picture look, Preparations' tabs, the shop's Buy / Sell /
      Repair and the save import answers never fill a word with
      `PanelBorderFocus` (a test per screen reads the cells' background).
- [ ] Preparations' tab with the cursor and the import answer in focus have
      the bar and the hand; the shop's open tab has the open-tab mark and no
      bar; no screen shows two bars at once.
- [ ] 1549 names the same two states for its tabs.
- [ ] Glyph-look snapshots unchanged.
- [ ] The ticket changes no game system, so the GDD needs no edit.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot / integration: a picture-look test per engine screen above,
  and one per game screen; Preparations with the cursor on the tabs and off
  them.

## Completion notes

*(Filled in by the session that completes the ticket.)*
