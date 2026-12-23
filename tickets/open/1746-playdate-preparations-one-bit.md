---
id: "1746"
title: "Playdate: Preparations in one bit, every tab with its shop and the lead's element"
type: feature
milestone: Post–Chapter 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["1046"]
blocks: ["1064", "0512"] # every built Act 1 battle after the first opens on this screen, and the Playdate cuts off its tabs and stock
nick_input: none
completed:
---

# 1746 — Playdate: Preparations in one bit

## Context

Every built Act 1 battle after the first opens on the Preparations
screen; Chapter 1's says `preparations: false`, so 1046 (Chapter 1's
other screens) doesn't paint it. On the Playdate it is still drawn by
the PC's skin, made for 160 × 45 cells: at 50 × 15 the tabs (from column
90) and the stock (from column 52) are off the screen, and the slots are
cut. To see it:

```bash
cargo shuyi frame-png prep.png --playdate --scale 2 --pad "DpadDown East" --wait 0.5
```

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Its shop tab
was planned with 1067 (camp, supports, promotion), which waits for
writing; it needs nothing from there, so it is here. 1046 comes first
only so that the two don't edit the same shared code at once.

What exists:

- `crates/ui/src/screens/preparations/view.rs`: `PreparationsView`, all
  a skin needs. `body` is a `PrepBody`: `Loadouts`, `Pack`, `Shop` (the
  on-map shop's `ShopScreenView`), `Options` (empty: Confirm opens the
  Options screen), `Fight`. `element` is the lead's element line on the
  `Fight!` tab (1441).
- `preparations/glyph.rs`: the PC's skin. `draw` in `preparations.rs`
  calls it directly.
- `crates/ui/src/screens/playdate.rs`: the shared one-bit parts
  (`window`, `footer`, `bar`, `item`, `first_shown`, `more_marks`,
  `ask_view`, `cut`), and `Skins<V>` in `screens/mod.rs` (ADR-0083,
  ADR-0091). `lead_select.rs` with `lead_select/playdate.rs` is a small
  model to copy.
- `crates/ui/src/screens/battle/playdate/shop.rs`: the one-bit shop
  (1066), which takes the whole screen.

## Nick input

None. The layout is the agent's starting rule, in the window style of
`docs/design/playdate.md`. It is checked by tests and pictures; what is
left to judge goes under `### For the Act 1 playtest (1064)` in the
Completion notes.

## Scope

**In:**
- `preparations/playdate.rs`, a skin of `PreparationsView` at 50 × 15,
  chosen by `Skins` as the other screens do.
- All five tabs, the message, the leave question and the help line.
- **Item detail:** `GearView::item_detail` (the numbers of the item under
  the cursor) goes under the slots, above the speed line, cut to the
  Playdate's width.
- **Holder:** a swap row (what another unit holds) shows its holder by
  the row's own `from {unit}` text (it ends the row's `detail`); no face,
  no map letters.
- **Shop tab:** the line and gold layout of the one-bit shop, its sale
  question and its special-weapon question.
- **Element line:** as the view gives it, a bar while focused.

**Out (do not do):**
- Camp, supports, promotion and reclass (1067); results, saving, game
  over and credits (1046); the Options screen, already painted.
- Any change to what the screen does, to the view's meaning, or to the
  PC's look. No PC snapshot changes.
- The town's and village's one-bit shop must look as it does now.
- New text. Where a line doesn't fit, cut it with `cut`.

## Implementation steps

Expected size: about 300 production lines (the PC's skin is 382, the
one-bit shop 167, the lead select's one-bit skin 143), and about 1,000
changed lines with tests.

1. Add `pub const SKINS: Skins<PreparationsView>` in `preparations.rs`
   and make `draw` `SKINS.paint(ctx, &self.view(ctx), buf);`.
2. The frame, a starting layout: a window over rows 0–13 with the heading
   in its top border; the tabs on row 1, the shown one the bar while
   `on_tabs`, and marked without color while the cursor is in a list; a
   rule; the body; the message in the bottom border (`footer`); the help
   on row 14, cut to 50 cells. The English tabs with a cell either side
   take 39 of the 48 inner cells. `leave_question` uses `ask_view`.
3. Loadouts: units on the left (names up to 12 cells), the chosen unit's
   gear on the right. With five slots, the detail, the speed and the "not
   in this battle" note, the body's ten rows are enough. While the stock
   has the cursor it takes the body's whole width, units and slots both:
   a row is a name (up to 18 cells) and a detail of up to about 29, and in
   half the width the holder's name at its end would be cut. Keep the
   chosen unit's name in sight (on the rule, with the list's title), since
   the previous and next unit actions still change it there, and the
   focused item's `item_detail` and the speed line under the list. Units
   left out of the battle and items the unit can't use are gray dots.
4. Work out each list's first row in the skin with `first_shown`. The
   view's `first` is counted for the PC's taller lists.
5. Pack: the two lists side by side, and the focused item's effect on a
   line of its own under them.
6. Shop: split `battle/playdate/shop.rs`'s `paint` so that its tabs,
   lines and detail can be drawn at a row and with a number of lines
   given, and its two questions over the screen. Its Buy, Sell and Repair
   tabs take row 2, in place of the screen's rule, so the list has 7 lines
   (rows 4 to 10), not 8; the gold stays in the top border at the right.
   The view gives an empty shop name, and its help is unused: the help
   line is `PreparationsView::help`. Before the shop is entered
   (`on_tabs`), no line is the bar.
7. Fight and Options: the `Fight` line and the element line centered;
   Options shows only the frame and the help.
8. If `crates/ui/src/screens/looks.rs` exists (1294 is done), set the
   Preparations row to `Own`. If 1294 is still open, do nothing: it reads
   which tickets are done when it is worked.
9. Take `frame-png --playdate` pictures of each tab, the stock, a swap
   row, the message, the sale question and the leave question. They are
   shown in the PR or put in the private `pictures/`, never committed
   here (ADR-0146).

## Acceptance criteria

- [ ] With the Playdate's skins and its buttons, `ch02`'s Preparations is played through: change a weapon, move an item to the pack, buy one in the shop, change the lead's element (`ch02` names none, so all six are offered), then `Fight!`; the battle starts with all of it.
- [ ] Every tab paints inside 50 × 15 with nothing past the screen's edge, a swap row shows its holder's whole name, and every list scrolls to its last row with the cursor's row in sight.
- [ ] The focused row, the chosen row, the shown tab and a disabled row can be told apart in black and white.
- [ ] The town's and village's one-bit shop tests and every PC snapshot are unchanged.
- [ ] Starting rules and what is left to judge by playing are in the Completion notes.
- [ ] No game system changes, so no GDD part changes.
- [ ] All gates in the `run-gates` skill pass, and the CI `playdate` job.

## Tests required

- Unit (look, `preparations/playdate/tests.rs`): each tab; the detail
  above the speed line; a swap row with its holder's name; a stock longer
  than its window at its first and last row; the message; the leave, sale
  and special-weapon questions; the longest item and unit names.
- Integration (harness): `crates/playdate/src/chapter_1.rs` already plays
  Chapter 1 from New Game into Chapter 2 on the Playdate's start; go on
  from there through the scenes to `preparations` and the steps of the
  first criterion, reading the view and the battle's state, not cells. The
  same test checks that every file read is in the Playdate's bundle, so a
  file the new part reads must not be listed in
  `crates/content/playdate-bundle.txt` (what the bundle leaves out).
  Collect the music `tracks` before the new part, as today: Chapter 2's
  music is 1260's.
- Integration, on the public test content: `crates/ui/tests/it/playdate.rs`
  with `playdate_skins`, buy then `Fight!` in Quick Battle (its chapter,
  number 5, has the basic shop).

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
