---
id: "1410"
title: "Text padded, clipped and wrapped in cells by the engine: pad_cells, clip, wrap_indented and wrap_notes go"
type: feature
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1410 — Text padded, clipped and wrapped in cells by the engine

## Context

The third engine-friction sweep (1397, `docs/engine/friction.md`) found
cell-width text helpers in the game that any translated game needs,
about 130 production lines in `crates/ui/src`:
- `screens/mod.rs`: `clip` and `pad_cells` (about 16 calls in 12
  files, tests aside);
- "the widest name, then pad each" written 5–6 times
  (`screens/battle/map_menu.rs`, `objective.rs`, `items.rs`, `magic.rs`,
  `skills.rs`);
- `widgets/mod.rs`: `wrap_indented` and `after_line`;
  `screens/battle/notes.rs`: `wrap_notes`.

Engine ticket 2291 (at the pin, `shuyi_assets::text`) adds `pad_cells`,
`pad_cells_left`, `clip_cells`, `column_width` and `wrap_hanging`. Each item it replaces is marked
`// engine-friction: engine#2291, moves (game 1410 deletes it)`.

The sweep also found `unwrap_notes` (`notes.rs`), which rebuilds the
notes' texts from their wrapped lines so the Playdate skin can wrap them
again at its own width. That is a game-side structure (ADR-0054: the
view carries the texts, each skin wraps), done here too. The round trip
also puts a space inside a long word that the first wrap split.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)): some columns don't pad in cells at
all. `format!`'s widths count characters and `len()` counts bytes, but a
Chinese or Japanese character is two cells wide, so the column after a wide
name moves out of line: a two-character item name takes 4 cells and is
padded as 2, so its row's numbers sit 2 cells too far right. No player sees
it until a wide-character pack ships (0726); English looks the same after.
The places, all in `crates/ui/src/screens`:

| File | What |
| ---- | ---- |
| `preparations.rs` | a stock weapon's `{stats:<21}` before its wear |
| `preparations/glyph.rs` | the slot rows, the stock rows (`{:<15}`), `consumable_row`; `split_at_gaps` measures with `chars().count()` |
| `class_change.rs` | `mov_line`, `weapon_lines` |
| `class_change/glyph.rs` | the tier (`{:<9}`) and Mov (`{mov:<12}`) rows |
| `battle/progress.rs` | `stat_row_parts` (level-up and class change, both skins) |
| `battle/skills.rs` | `menu_line`'s cost, `{text:>6}` |
| `battle/glyph/info.rs` | `paint_skills` places a cost by `cost.len()`, `paint_weapon` the wear or its "broken" word by `dur.len()` |
| `battle/playdate/shop.rs` | the item's name, `{:<name_w$}` after a cut in cells |
| `playdate.rs` | `bar` pads the focused row's text the same way |

## Nick input

None. Nothing on screen changes in English: the snapshots show it.

## Scope

**In:**
- ~~Move the pin past engine 2291 if it isn't (`engine-change` §7).~~ (done by the pin move of 2026-12-01, `4a7b556f` → `81ff016f`)
- Every call onto the engine's functions, the arts menu's two in
  `battle/art_list.rs` (1422) included; `clip`, `pad_cells`,
  `wrap_indented`, `after_line` and `wrap_notes` go; the widest-then-pad
  copies use `column_width`.
- The notes' view carries the note texts; each skin wraps them with
  `wrap_hanging`; `unwrap_notes` goes. This ticket alone owns that change
  (1077 and 1234 leave it here).
- Every column of the table above is padded with the engine's `pad_cells`
  (`pad_cells_left` for a right-aligned one) and the buffer's `CellWidths`,
  and `split_at_gaps` measures with `text_width`. The skin pads (ADR-0054):
  where the logic builds a padded line today (`preparations.rs`,
  `class_change.rs`), the view carries its parts instead.

**Out (do not do):**
- Widths of plain numbers (`{:>2}`, `{:>3}`): digits are one cell in every
  language.
- `wrap_step` and the `cells` copies (other tickets of the sweep).

## Implementation steps

1. Estimate: about 150 lines removed, 90 added, and about 150 of tests.
2. ~~Move the pin if needed.~~ (done by the pin move of 2026-12-01, `4a7b556f` → `81ff016f`)
3. The padding and clipping calls (mechanical), then the wraps, then the
   notes' view, with the snapshot tests after each:
   - `NotesView.lines` becomes `texts`, one string a note, in the player's
     language, for the notes box and the `Objective` page
     (`BattleScreen::view` and `dialog_view`). The tests' reader of a view's
     text (`note_texts` in `battle/view/texts.rs`) reads the texts too.
   - The glyph skin wraps at `NOTE_WIDTH`, the Playdate skin at its
     window's width, both with `MARKER` first and an indent as wide after.
   - `every_battles_notes_fit_the_map_view` wraps the texts as the glyph
     skin does.
4. The table's columns, one screen at a time, each with its failing test
   first. `stat_row_parts` takes the `CellWidths` from its callers.
   `mov_line` and `weapon_lines` give parts (the name, now, then) that the
   glyph skin puts together; a stock row's wear becomes its own field.
5. If `cargo xtask pr-size` nears 2,000 lines, take step 4 out into its own
   bug ticket (`write-ticket`) that blocks 0726, and finish without it.

## Acceptance criteria

- [ ] `grep -rn "engine#2291" crates/` finds nothing.
- [ ] `grep -rn "fn pad_cells\|fn clip\|fn wrap_indented\|fn wrap_notes\|fn unwrap_notes" crates/ui/src`
      finds nothing.
- [ ] `grep -n "cost.len()\|dur.len()" crates/ui/src/screens/battle/glyph/info.rs`
      finds nothing.
- [ ] Every snapshot test passes unchanged.
- [ ] In each list of the table, the column after a wide name starts at the
      same cell as after a Latin one, and a right-aligned cost or "broken"
      word in wide characters ends at the same cell as the English one
      (the tests below).
- [ ] A battle note with a word longer than the PC's width wraps on the
      Playdate with no space put inside the word (a test).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The existing snapshot tests, unchanged; view tests change only where a
  view now carries parts or texts.
- Paint, one per list of the table: one wide and one Latin name, with
  `CellWidths::wide` and `cells_before` (`screens/mod.rs`) as the tests of
  `pad_cells`' columns do. The names are made up in the test, not taken
  from a script.
- Unit: `split_at_gaps` keeps a wide line within its width in cells; the
  Playdate skin's notes, wrapped from the texts, in Latin and wide text.

## Completion notes

*(Filled in by the session that completes the ticket.)*
