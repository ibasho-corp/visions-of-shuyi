//! The glyph look of the shop screen (ticket 0409): a double box over the
//! map and the side panel, the shop's name over the top border on the
//! left and the party's gold on the right; the unit and the tabs under it,
//! the shown tab inverted; then a line per item (name, gold right-aligned,
//! what it is), the highlighted one inverted and scrolled into view, the
//! ones that can't be chosen dimmed. A sale being asked about is a small
//! double box over the list: the question, the count between ▲ and ▼ (an
//! arrow dims at its end), and the gold. The question before selling a
//! special weapon is the engine's question box in the middle. The help row
//! under it, as on the battle screen.

use super::{clear, paint_help};
use crate::color::UiColor;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::{MAP_VIEW, SIDE_PANEL};
use crate::screens::battle::view::{SellConfirmView, ShopScreenView};
use crate::widgets::ask::glyph as ask_glyph;

/// The box: the map view and the side panel together.
pub const AREA: Rect = Rect::new(
    MAP_VIEW.x,
    MAP_VIEW.y,
    MAP_VIEW.w + SIDE_PANEL.w,
    MAP_VIEW.h,
);

/// The box in the picture look (ticket 1460): a row down, so the shop's
/// name and gold lie whole on their plates, and its list as long, the
/// blank row over the bottom border given up; its frame then clears the
/// help row.
pub const AREA_FRAMED: Rect = Rect::new(AREA.x, AREA.y + 1, AREA.w, AREA.h - 1);

/// First column of the text in a box at `area`.
pub const fn list_x(area: Rect) -> i32 {
    area.x + 3
}

/// First column of the text.
pub const LIST_X: i32 = list_x(AREA);

/// Row of the unit and the tabs in a box at `area`.
pub const fn tab_row(area: Rect) -> i32 {
    area.y + 2
}

/// Row of the unit and the tabs.
pub const TAB_ROW: i32 = tab_row(AREA);

/// Column of the first tab, from the text's first column `list_x`.
pub const fn tabs_x(list_x: i32) -> i32 {
    list_x + 30
}

/// Column of the first tab.
pub const TABS_X: i32 = tabs_x(LIST_X);

/// Row of the first line in a box at `area`: a blank row under the tabs.
pub const fn top_row(area: Rect) -> i32 {
    area.y + 4
}

/// Row of the first line.
pub const TOP_ROW: i32 = top_row(AREA);

/// Widest item name, its count included, in cells.
pub const NAME_W: i32 = 24;

/// Widest gold, in cells (`99 999`).
pub const GOLD_W: i32 = 7;

/// First column of what the item is, from the text's first column.
pub const fn detail_x(list_x: i32) -> i32 {
    list_x + NAME_W + GOLD_W + 3
}

/// First column of what the item is.
pub const DETAIL_X: i32 = detail_x(LIST_X);

/// Width of a line's highlight in a box at `area`: from a cell left of
/// the text to two cells inside the right border.
pub const fn row_w(area: Rect) -> i32 {
    area.x + area.w - 1 - list_x(area)
}

/// Width of a line's highlight.
pub const ROW_W: i32 = row_w(AREA);

/// Rows the list has in a box at `area`, above the bottom border and a
/// blank row.
pub const fn list_rows(area: Rect) -> i32 {
    area.y + area.h - 2 - top_row(area)
}

/// Rows the list has.
pub const LIST_ROWS: i32 = list_rows(AREA);

/// Paints the whole shop screen `view`: the box and the help row.
pub fn paint(ctx: &Ctx, view: &ShopScreenView, buf: &mut GlyphBuffer) {
    clear(ctx, buf);
    let area = frames::place(ctx, AREA, AREA_FRAMED);
    paint_box(ctx, view, (area, LIST_ROWS), buf);
    paint_help(ctx, &view.help, view.debug_hint.as_ref(), buf);
}

/// Paints `view`'s box at `area`, its list `rows` long: everything but
/// the help row (the Preparations screen's Shop tab paints it in its own
/// place, 0443).
pub fn paint_box(
    ctx: &Ctx,
    view: &ShopScreenView,
    (area, rows): (Rect, i32),
    buf: &mut GlyphBuffer,
) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let text = c(UiColor::Text);
    let lit = c(UiColor::TextHighlight);
    let focus_bg = c(UiColor::PanelBorderFocus);
    let (list_x, top_row) = (list_x(area), top_row(area));
    let look = PanelLook::new(BoxStyle::Double, text, c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder));
    buf.panel(area, &frames::framed(ctx, frames::PANEL, look), None);
    frames::title_at(ctx, buf, (list_x, area.y), &view.shop, (lit, bg));
    let gold_x = area.x + area.w - 5 - buf.text_cells(&view.gold);
    frames::title_at(ctx, buf, (gold_x, area.y), &view.gold, (lit, bg));
    buf.print(list_x, tab_row(area), &view.unit, lit, bg);
    let mut x = tabs_x(list_x);
    for (i, tab) in view.tabs.iter().enumerate() {
        let label = format!(" {tab} ");
        let (fg, tab_bg) = if i == view.tab {
            (bg, focus_bg)
        } else {
            (c(UiColor::TextDim), bg)
        };
        buf.print(x, tab_row(area), &label, fg, tab_bg);
        x += buf.text_cells(&label) + 1;
    }
    if view.lines.is_empty() {
        buf.print(list_x, top_row, &view.empty, c(UiColor::TextDim), bg);
    }
    let shown = view.lines.iter().enumerate().skip(view.first);
    for ((i, line), y) in shown.zip(top_row..top_row + rows) {
        let fg = if line.enabled {
            text
        } else {
            c(UiColor::TextDim)
        };
        let (fg, row_bg) = if i == view.focus {
            (bg, focus_bg)
        } else {
            (fg, bg)
        };
        let row = Rect::new(list_x - 1, y, row_w(area), 1);
        buf.fill_rect(row, Cell::new(' ', fg, row_bg));
        // The item's icon before its name, in the picture look (1382).
        let icon = frames::icons::icon(ctx, line.icon);
        let shift = if icon.is_some() {
            frames::icons::CELLS
        } else {
            0
        };
        // check-text: not a data name (the view's own)
        buf.print(list_x + shift, y, &line.name, fg, row_bg);
        let gold_x = list_x + NAME_W + GOLD_W - buf.text_cells(&line.gold);
        buf.print(gold_x, y, &line.gold, fg, row_bg);
        buf.print(detail_x(list_x), y, &line.detail, fg, row_bg);
        if i == view.focus {
            let fg = if line.enabled {
                frames::cursor::TEXT
            } else {
                c(UiColor::TextDim)
            };
            frames::cursor::focus_row(ctx, buf, row, (fg, bg));
        }
        // After the cursor's bar, so the icon shows over it.
        if let Some(picture) = icon {
            frames::icons::draw(buf, picture, (list_x, y));
        }
    }
    if let Some(sell) = &view.selling {
        // The rows under the sale's box show nothing right of it (0493):
        // a long line or the highlight would poke out beside its border.
        let sell_box = sell_box(area);
        let right = sell_box.x + sell_box.w;
        let border = area.x + area.w - 1;
        let past = Rect::new(right, sell_box.y, border - right, sell_box.h);
        buf.fill_rect(past, Cell::new(' ', text, bg));
        paint_sell(ctx, sell, sell_box, buf);
    }
    if let Some(ask) = &view.special {
        frames::sync(ctx);
        ask_glyph::paint_in(ctx, ask, buf);
    }
}

/// Width of the sale's box, in cells.
pub const SELL_W: i32 = 30;

/// Height of the sale's box: the question, ▲, the count, ▼ and the gold,
/// inside its border with a blank row above and below.
pub const SELL_H: i32 = 9;

/// The sale's box in the middle of the list of a box at `area`.
pub const fn sell_box(area: Rect) -> Rect {
    Rect::new(
        area.x + (area.w - SELL_W) / 2,
        top_row(area) + 2,
        SELL_W,
        SELL_H,
    )
}

/// The sale's box, in the middle of the list.
pub const SELL_BOX: Rect = sell_box(AREA);

// engine-friction: engine#3205, moves (game 1215 deletes it)
/// Paints the confirmation `sell` over the list, in `sell_box`.
fn paint_sell(ctx: &Ctx, sell: &SellConfirmView, sell_box: Rect, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let text = c(UiColor::Text);
    let dim = c(UiColor::TextDim);
    let look = PanelLook::new(BoxStyle::Double, text, c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorderFocus));
    buf.panel(sell_box, &frames::framed(ctx, frames::PANEL, look), None);
    let centred = |buf: &mut GlyphBuffer, y: i32, line: &str, fg| {
        let x = sell_box.x + (sell_box.w - buf.text_cells(line)) / 2;
        buf.print(x, y, line, fg, bg);
    };
    let top = sell_box.y + 2;
    centred(buf, top, &sell.question, c(UiColor::TextHighlight));
    let up = if sell.count < sell.max { text } else { dim };
    let down = if sell.count > 1 { text } else { dim };
    centred(buf, top + 1, "▲", up);
    centred(
        buf,
        top + 2,
        &format!("{} / {}", sell.count, sell.max),
        text,
    );
    centred(buf, top + 3, "▼", down);
    centred(buf, top + 4, &sell.gold, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::color::Rgb;
    use crate::console::{ConsoleSizes, ConsoleSpec, PC_COLS};
    use crate::screens::battle::view::ShopLineView;
    use shuyi_assets::font::CellWidths;
    use shuyi_assets::lang::text_width;

    /// A view of `n` lines named `l0`, `l1`, …, the `focus`ed one
    /// highlighted.
    fn view(n: usize, focus: usize) -> ShopScreenView {
        let line = |i: usize| ShopLineView {
            name: format!("l{i}"),
            gold: "1 250".into(),
            detail: "Mt 5".into(),
            enabled: i != 1,
            icon: None,
        };
        ShopScreenView {
            shop: "Armory".into(),
            gold: "Gold 1 250".into(),
            unit: "Lord".into(),
            tabs: vec!["Buy".into(), "Sell".into()],
            tab: 1,
            lines: (0..n).map(line).collect(),
            focus,
            first: crate::widgets::ListCursor::new(n)
                .at(focus)
                .window(LIST_ROWS as usize)
                .start,
            empty: "Nothing here.".into(),
            selling: None,
            special: None,
            help: "help".into(),
            debug_hint: None,
        }
    }

    fn painted(view: &ShopScreenView) -> GlyphBuffer {
        let c = crate::screen::tests::ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint(&c, view, &mut buf);
        buf
    }

    /// The text of row `y` from column `x`, `n` cells.
    fn text(buf: &GlyphBuffer, x: i32, y: i32, n: i32) -> String {
        (x..x + n)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect()
    }

    #[test]
    fn the_tabs_lines_and_gold_go_in_their_columns() {
        let buf = painted(&view(3, 2));
        assert_eq!(text(&buf, TABS_X, TAB_ROW, 12), " Buy   Sell ");
        assert_eq!((TAB_ROW, TOP_ROW, ROW_W), (2, 4, PC_COLS - 4));
        assert_eq!(text(&buf, LIST_X, TOP_ROW, 2), "l0");
        // The gold right-aligned, then the detail.
        let gold_end = LIST_X + NAME_W + GOLD_W;
        assert_eq!(text(&buf, gold_end - 5, TOP_ROW, 5), "1 250");
        assert_eq!(text(&buf, DETAIL_X, TOP_ROW, 4), "Mt 5");
        // The gold over the top border, two cells in from its corner.
        let top = text(&buf, AREA.x + AREA.w - 15, AREA.y, 15);
        assert_eq!(top, " Gold 1 250 ══╗");
    }

    #[test]
    fn the_highlight_fills_the_row_inside_the_border() {
        let c = crate::screen::tests::ctx();
        let focus = c.palette.get(UiColor::PanelBorderFocus);
        let buf = painted(&view(3, 2));
        let y = TOP_ROW + 2;
        let bg = |x| buf.get(x, y).map(|c| c.bg);
        assert_eq!(bg(LIST_X - 1), Some(focus));
        assert_eq!(bg(AREA.x + AREA.w - 3), Some(focus));
        assert_ne!(bg(AREA.x + AREA.w - 2), Some(focus));
        assert_ne!(bg(LIST_X - 2), Some(focus));
        // A line that can't be chosen is dimmed.
        let dim = c.palette.get(UiColor::TextDim);
        assert_eq!(buf.get(LIST_X, TOP_ROW + 1).map(|c| c.fg), Some(dim));
        assert_ne!(buf.get(LIST_X, TOP_ROW).map(|c| c.fg), Some(dim));
    }

    #[test]
    fn a_long_list_scrolls_to_its_focus() {
        let rows = usize::try_from(LIST_ROWS).unwrap();
        // 16 lines more than the box has rows.
        let n = rows + 16;
        let buf = painted(&view(n, n - 1));
        let last = TOP_ROW + LIST_ROWS - 1;
        assert_eq!(last, AREA.h - 3);
        assert_eq!(text(&buf, LIST_X, last, 3), format!("l{}", n - 1));
        // Nothing under it: a blank row, then the border.
        assert_eq!(text(&buf, LIST_X, last + 1, 3), "   ");
        assert_eq!(text(&buf, LIST_X, last + 2, 3), "═══");
        // At the top of the list, the lines past the box stay unshown.
        let top = painted(&view(n, 0));
        assert_eq!(text(&top, LIST_X, last, 3), format!("l{}", rows - 1));
        assert_eq!(text(&top, LIST_X, last + 1, 3), "   ");
        assert_eq!(text(&top, LIST_X, last + 2, 3), "═══");
        let first = n - rows;
        assert_eq!(text(&buf, LIST_X, TOP_ROW, 3), format!("l{first}"));
    }

    /// An arrow dims at its end: ▼ at 1, ▲ at all of them.
    #[test]
    fn the_sale_arrows_dim_at_the_ends() {
        let c = crate::screen::tests::ctx();
        let dim = c.palette.get(UiColor::TextDim);
        let arrows = |count: usize| {
            let mut v = view(1, 0);
            v.selling = Some(SellConfirmView {
                question: "Sell?".into(),
                count,
                max: 3,
                gold: "For 1 gold".into(),
            });
            let buf = painted(&v);
            let x = SELL_BOX.x + (SELL_BOX.w - 1) / 2;
            let fg = |y| buf.get(x, y).map(|c| (c.glyph, c.fg == dim));
            (fg(SELL_BOX.y + 3), fg(SELL_BOX.y + 5))
        };
        assert_eq!(arrows(1), (Some(('▲', false)), Some(('▼', true))));
        assert_eq!(arrows(2), (Some(('▲', false)), Some(('▼', false))));
        assert_eq!(arrows(3), (Some(('▲', true)), Some(('▼', false))));
    }

    /// No text of a line under the sale's box shows right of it, and the
    /// highlight stops at its border too (0493).
    #[test]
    fn nothing_of_the_lines_shows_beside_the_sale_box() {
        let c = crate::screen::tests::ctx();
        let bg = c.palette.get(UiColor::PanelBg);
        let mut v = view(9, 3);
        // Two weapons' numbers: long enough to run past the box's right
        // edge on any console.
        for line in &mut v.lines {
            line.detail = "Mt 10  Hit 100  Crit 10  Rng 1-2  Wt 10  ".repeat(2);
        }
        v.selling = Some(SellConfirmView {
            question: "Sell?".into(),
            count: 1,
            max: 3,
            gold: "For 1 gold".into(),
        });
        let buf = painted(&v);
        let right = SELL_BOX.x + SELL_BOX.w;
        let inner = AREA.x + AREA.w - 1;
        // Without the sale, the lines run past where the box's right edge is.
        let mut open = v.clone();
        open.selling = None;
        let open = painted(&open);
        assert_ne!(text(&open, right, SELL_BOX.y, inner - right).trim(), "");
        for y in SELL_BOX.y..SELL_BOX.y + SELL_BOX.h {
            assert_eq!(text(&buf, right, y, inner - right).trim(), "", "row {y}");
            for x in right..inner {
                assert_eq!(buf.get(x, y).map(|c| c.bg), Some(bg), "({x}, {y})");
            }
            // Up to the shop's right border, which stays.
            assert_eq!(text(&buf, inner, y, 1), "║", "row {y}");
        }
        // The lines above and below the box keep their text.
        assert_ne!(text(&buf, right, SELL_BOX.y - 1, inner - right).trim(), "");
    }

    #[test]
    fn the_sale_box_sits_over_the_list() {
        const { assert!(SELL_BOX.y >= TOP_ROW) };
        const { assert!(SELL_BOX.y + SELL_BOX.h <= TOP_ROW + LIST_ROWS) };
        assert_eq!(SELL_BOX.x + SELL_BOX.w / 2, AREA.x + AREA.w / 2);
    }

    #[test]
    fn the_columns_fit_in_the_box() {
        let rows = crate::screens::battle::layout::MAP_VIEW.h;
        assert_eq!(AREA, Rect::new(0, 0, PC_COLS, rows));
        assert_eq!(TOP_ROW, 4);
        assert_eq!(LIST_ROWS, rows - 6);
        // The widest weapon numbers fit inside the right border.
        let numbers = "Mt 10  Hit 100  Crit 10  Rng 1-2  Wt 10";
        let numbers = i32::try_from(text_width(numbers, &CellWidths::NARROW)).unwrap();
        assert!(DETAIL_X + numbers < AREA.x + AREA.w - 1);
    }

    /// Ticket 1380: the shop's box wears the panel frame in the picture
    /// look, its name and the gold on title plates; 1460: a row down
    /// there, the plates whole on the screen, its list as long, the sale's
    /// box opened over it.
    #[test]
    fn the_picture_look_frames_the_shop_and_plates_its_name() {
        use crate::frames::guard_tests::{Over, assert_apart};
        use crate::frames::tests::{assert_framed, assert_plated, framed_ctx};
        let c = framed_ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        let mut v = view(40, 0);
        paint(&c, &v, &mut buf);
        assert_framed(&buf, "ui/panel.png", AREA_FRAMED);
        assert_plated(&buf, Rect::new(LIST_X + 1, AREA_FRAMED.y, 6, 1));
        let plates = buf
            .sprites()
            .iter()
            .filter(|s| s.image.path() == "ui/plate.png")
            .count();
        assert_eq!(plates, 6, "two plates of three pieces");
        assert_apart(&buf, &[]);
        let top = top_row(AREA_FRAMED);
        let last = top + LIST_ROWS - 1;
        assert_eq!(text(&buf, LIST_X, last, 3), format!("l{}", LIST_ROWS - 1));
        assert_eq!(last, AREA_FRAMED.y + AREA_FRAMED.h - 2, "over the border");
        v.selling = Some(SellConfirmView {
            question: "Sell?".into(),
            count: 1,
            max: 3,
            gold: "For 1 gold".into(),
        });
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint(&c, &v, &mut buf);
        assert_apart(&buf, &[(sell_box(AREA_FRAMED), Over::SaleBox)]);
    }

    /// Ticket 1382: in the picture look each line's item has its icon
    /// before its name, and the focused line the cursor, its icon over
    /// the bar; the glyph look has neither.
    #[test]
    fn the_picture_look_shows_the_items_icons_and_the_cursor() {
        use crate::frames::icons::IconKind;
        use crate::frames::tests::{assert_cursor_on, framed_ctx, sprites_of};
        let mut v = view(3, 2);
        for line in &mut v.lines {
            line.icon = Some(IconKind::Consumable);
        }
        let paint_in = |c: &Ctx| {
            let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
            let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
            paint(c, &v, &mut buf);
            buf
        };
        let buf = paint_in(&framed_ctx());
        let icons = sprites_of(&buf, "ui/icons/consumable.png");
        assert_eq!(icons.len(), 3);
        let (cw, ch) = buf.spec().cell_px();
        // A row down in the picture look (1460).
        let top = top_row(AREA_FRAMED);
        assert_eq!((icons[0].dest.x, icons[0].dest.y), (LIST_X * cw, top * ch));
        // The name after the icon's two cells.
        assert_eq!(text(&buf, LIST_X + 2, top, 2), "l0");
        assert_cursor_on(&buf, Rect::new(LIST_X - 1, top + 2, ROW_W, 1));
        let last = |path: &str| buf.sprites().iter().rposition(|s| s.image.path() == path);
        assert!(last("ui/icons/consumable.png") > last("ui/focus.png"));
        let buf = paint_in(&crate::screen::tests::ctx());
        assert!(
            buf.sprites()
                .iter()
                .all(|s| !s.image.path().starts_with("ui/"))
        );
        assert_eq!(text(&buf, LIST_X, TOP_ROW, 2), "l0");
    }
}
