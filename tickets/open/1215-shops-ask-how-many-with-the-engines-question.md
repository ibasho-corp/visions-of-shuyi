---
id: "1215"
title: "The shops ask how many with the engine's how-many question"
type: infra
milestone: "Engine: carve"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: blocked
blocked_by: ["engine#3205"]
nick_input: none
completed:
---

# 1215 — The shops ask how many with the engine's how-many question

## Context

The shops' "Sell how many?" box names nothing of the game (the
game/engine boundary audit of 2026-11-03). Today it is:

- `SellConfirm { line, count }` and its stepping in the shop flow,
  `ShopPicker` (`crates/ui/src/screens/shop.rs`, 1216): up adds 1, down
  takes 1, `1..=count` with no wrap, Confirm sells, Cancel backs out. The
  battle's, Preparations' and the town's shops all use it;
- its view, `SellConfirmView { question, count, max, gold }`
  (`battle/view/shop.rs`);
- **two painters named `paint_sell`**: the glyph one
  (`battle/glyph/shop.rs`), which the picture look uses too, and the
  Playdate's one-bit one (`battle/playdate/shop.rs`).

[engine#3205](https://github.com/ibasho-corp/shuyi-engine/blob/main/tickets/open/3205-a-how-many-question-widget.md)
adds `shuyi_ui::widgets::Count`, its `CountView` (question, value, most,
note) and a glyph painter in this look, next to `Ask`. It adds no one-bit
painter, so the Playdate's stays the game's.

In the picture look the box wears the battle's panel frame
(`frames::framed(ctx, frames::PANEL, ..)`, filled with `frames::bg`). The
engine's `Ask` gets it by asking the game: at the pin its `paint_in`
takes the `Ctx` and paints with `ctx.panel_look(PanelKind::Question, ..)`
(engine#2338 and #3280, done), and the game answers with the same
`panel` frame for any kind but two (`frames::engine_frame`).

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the Playdate's painter stays, and the picture look keeps its frame.

**Needs an engine change (Nick's OK first, the `engine-change` skill).**
engine#3205's `paint_in(palette, view, rect, buf)` has no `Ctx`, so the
box would lose its frame. It should have `Ask`'s shape of today: a
painter that takes the `Ctx`, paints its box through `ctx.panel_look`,
and accepts a rectangle.

## Nick input

None. The look stays the same: verified by the shop snapshots and a
picture before and after.

## Scope

**In:**
- The shop flow holds the sale as the line and an engine `Count`;
  `ShopScreenView::selling` becomes `Option<CountView>`.
- `SellConfirm`, `SellConfirmView` and the **glyph** `paint_sell` are
  deleted. The shop's glyph skin paints the sale with the engine's
  painter that takes the `Ctx`, in `sell_box(area)`, over the list as now.
- The **Playdate's** `paint_sell` stays as the game's one-bit painter:
  renamed `paint_count`, over `CountView`, without its marker "game 1215
  deletes it", its tests updated.

**Out (do not do):**
- The special-weapon question (already the engine's `Ask`), the help
  keys and text (`battle.shop.help_sell` stays the game's), and the
  shop flow itself (1216).
- A step of more than one, or wrapping (not in the engine's widget).

## Implementation steps

1. Take the "before" picture of a sale in the picture look (`cargo shuyi
   frame-png`; never committed). **Move the pin** past engine#3205's
   merge, unless an open `engine-pin` PR has already (`engine-change` §7,
   the `engine-pin` skill: review the engine PRs it passes).
2. Re-export `Count`, `CountEvent`, `CountView` and the `count` module
   from `crates/ui/src/widgets/mod.rs`, beside `Ask`.
3. In `screens/shop.rs` (`ShopPicker`): `selling:
   Option<(usize, Count)>`, opened with `Count::new(
   "battle.shop.sell_question", row.count)`. The sale step calls
   `Count::handle(action, audio)`: `Chosen(n)` makes the trade `n`
   times as today, `Cancelled` closes it with `MenuSound::Cancel`. The
   view is `count.view_with_keys(ctx, ctx.help_keys(), &[("item",
   &item)])` `.noted(...)` with `battle.shop.sell_for` and the total.
   The accessors the tests use (`selling()`) return the line and value.
4. In `battle/glyph/shop.rs`, replace `paint_sell` with the engine's
   `count::glyph` painter that takes the `Ctx` and a rectangle, given
   `sell_box(area)`. The engine's roles map to the game's colors one to
   one (`crate::color::engine_color`: `Panel`, `Focus`, `Highlight`,
   `Text`, `TextDim`), so the shop snapshots must not change. If a cell,
   or the picture look's frame, still differs, keep `paint_sell` as the
   game's painter of the engine's `CountView` and say why in the friction
   row.
5. In `battle/playdate/shop.rs`, `paint_sell` becomes `paint_count` over
   `CountView` (`value` for `count`, `note` for `gold`).
6. Update every other reader of `ShopScreenView::selling` (`grep -rn
   "selling" crates --include=*.rs`: `battle/view/texts.rs`,
   `crates/tools/src/game_tools/scene.rs`, the shops' tests), and drop
   `the_sale_arrows_dim_at_the_ends` (the engine tests it); keep
   `the_sale_box_sits_over_the_list` and the Playdate's tests.
7. **Expected size:** about 45 production lines removed and 10 added;
   about 30 test lines fewer. Measure with `cargo xtask code-lines` and
   add the friction row (`docs/engine/friction.md`).

## Acceptance criteria

- [ ] `SellConfirm`, `SellConfirmView` and the glyph `paint_sell` no
      longer exist (`grep -rn` in `crates/`; the glyph one stays only if
      step 4 said why). The Playdate's painter is `paint_count`.
- [ ] The shop snapshots of the battle, Preparations and town shops are
      unchanged, the Playdate's included.
- [ ] In the picture look the sale's box has the same frame and fill as
      before (a `frame-png` before and after, compared, not committed).
- [ ] Up and down in a sale still stop at 1 and at the line's count,
      and Confirm sells that many (the existing tests, on `Count`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the shop flow's sale with `Count` (ends, Confirm, Cancel, the
  total in the note).
- Snapshot / integration: the existing shop snapshots and harness tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*
