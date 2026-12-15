//! The glyph look of the class-choice screen: the title and the unit's
//! line at the top (the seals in stock on the right, in the warning colour
//! when there are none), the columns as boxes side by side (the focused one
//! double-bordered, a refused one dimmed whole with its reason in the
//! warning colour, each gain and `MAX` mark lit), the question as a box in
//! the middle, and the change's pages where the battle screen puts them.
//! Everything about the look lives here; nothing here decides what the
//! screen shows. Another look is another `paint` of the same view
//! (ADR-0054).

use super::COLUMNS;
use super::view::{
    ClassChangeBody, ClassChangeView, ColumnView, ColumnsView, QuestionView, StatRowView,
};
use crate::color::UiColor;
use crate::console::PC_COLS;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::glyph::print_clipped;
use crate::screens::battle::glyph::progress as pages_skin;
use crate::screens::battle::glyph::{self as text_box};
use crate::screens::battle::progress;
use shuyi_ui::text::StyledText;

/// Width of a column's box, in cells.
const COLUMN_W: i32 = 24;

/// Column of the first column's box: the four boxes centred on the
/// console.
const COLUMNS_X: i32 = (PC_COLS - COLUMN_W * COLUMNS_I32) / 2;

/// [`COLUMNS`] as a number of cells' worth of boxes.
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // 4
const COLUMNS_I32: i32 = COLUMNS as i32;

/// Row of the columns' top border.
const COLUMNS_Y: i32 = 4;

/// Height of a column's box.
const COLUMN_H: i32 = crate::console::rows_between(COLUMNS_Y, 3);

/// Widest text in a column (one blank cell inside each border).
const TEXT_W: usize = 20;

/// Row of the title.
const TITLE_ROW: i32 = 1;

/// Row of the unit's line.
const UNIT_ROW: i32 = 2;

/// Row of the `← more` / `more →` marks.
const MORE_ROW: i32 = 3;

/// Shown for a class with no weapons or no active skill.
const NOTHING: &str = "--";

/// Where the columns go in `ctx`'s window look: the first one's left
/// edge, how far apart they start, and each one's width. In the picture
/// look (ticket 1460) a cell narrower and two cells apart, so no frame lies
/// over its neighbour's, the four a cell in from each side of the screen.
fn columns(ctx: &Ctx) -> (i32, i32, i32) {
    let framed = (COLUMNS_X - 1, COLUMN_W + 1, COLUMN_W - 1);
    frames::place(ctx, (COLUMNS_X, COLUMN_W, COLUMN_W), framed)
}

/// The right edge of the columns: text aligned right ends here.
fn right_edge(ctx: &Ctx) -> i32 {
    let (x, apart, w) = columns(ctx);
    x + apart * (i32::try_from(COLUMNS).unwrap_or(0) - 1) + w
}

/// The text of a stat row: `Str   9 → 12  +3` if it grows, else
/// `Mag   1`; with the `mark` after a stat that ends at its ceiling.
pub fn stat_line(row: &StatRowView, mark: &str) -> String {
    let (head, lit) = stat_parts(row, mark);
    head + &lit
}

/// [`stat_line`] in two parts: the plain text, then what is lit (the gain
/// and the mark, from the gain's `+` on, or just the mark).
fn stat_parts(row: &StatRowView, mark: &str) -> (String, String) {
    // check-text: not a data name (the view's own)
    let name = &row.name;
    let (mut head, gain) = progress::stat_row_parts(name, row.before, row.after - row.before);
    let mut lit = gain.unwrap_or_default();
    if row.at_max {
        if lit.is_empty() {
            head.push(' ');
        } else {
            lit.push(' ');
        }
        lit.push_str(mark);
    }
    (head, lit)
}

/// Paints the class-choice screen over the whole of `buf`.
pub fn paint(ctx: &Ctx, view: &ClassChangeView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let black = c(UiColor::Black);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(UiColor::Text), black));
    match &view.body {
        ClassChangeBody::Columns(columns) => {
            paint_header(ctx, columns, buf);
            paint_columns(ctx, columns, buf);
            if let Some(question) = &columns.question {
                paint_question(ctx, question, buf);
            }
        }
        // The pages name the unit and its classes themselves.
        ClassChangeBody::Result(Some(page)) => pages_skin::paint(ctx, page, buf),
        ClassChangeBody::Result(None) | ClassChangeBody::Done => {}
    }
    let bottom = i32::from(buf.height()) - 1;
    buf.print_styled(
        1,
        bottom,
        &view.help,
        ctx.palette.text_colors_on(c(UiColor::TextDim), black),
    );
}

/// The title, the unit's line and the seals in stock for the focused
/// class.
fn paint_header(ctx: &Ctx, view: &ColumnsView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let black = c(UiColor::Black);
    let hi = c(UiColor::TextHighlight);
    buf.print(COLUMNS_X, TITLE_ROW, &view.title, hi, black);
    let n = buf.print(COLUMNS_X, UNIT_ROW, &view.unit, c(UiColor::Player), black);
    let x = COLUMNS_X + i32::from(n) + 2;
    buf.print(x, UNIT_ROW, &view.class_level, c(UiColor::Text), black);
    let Some(seal) = &view.seal else {
        return;
    };
    // check-text: not a data name (the view's own)
    let text = format!("{} ×{}", seal.name, seal.held);
    let color = if seal.held == 0 {
        UiColor::HpLow
    } else {
        UiColor::Text
    };
    buf.print(
        right_edge(ctx) - buf.text_cells(&text),
        UNIT_ROW,
        &text,
        c(color),
        black,
    );
}

/// The columns on screen, and the marks for those scrolled away.
fn paint_columns(ctx: &Ctx, view: &ColumnsView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (dim, black) = (c(UiColor::TextDim), c(UiColor::Black));
    if let Some(none) = &view.none {
        buf.print(COLUMNS_X, COLUMNS_Y + 1, none, dim, black);
    }
    let (x, apart, _) = columns(ctx);
    for (slot, column) in (0..).zip(&view.columns) {
        paint_column(ctx, view, column, buf, x + slot * apart);
    }
    if let Some(more) = &view.more_left {
        buf.print(COLUMNS_X, MORE_ROW, more, dim, black);
    }
    if let Some(more) = &view.more_right {
        buf.print(
            right_edge(ctx) - buf.text_cells(more),
            MORE_ROW,
            more,
            dim,
            black,
        );
    }
}

/// One class's column, its box's left edge at column `x`. A refused class
/// is dimmed whole.
fn paint_column(ctx: &Ctx, view: &ColumnsView, column: &ColumnView, buf: &mut GlyphBuffer, x: i32) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let rect = Rect::new(x, COLUMNS_Y, columns(ctx).2, COLUMN_H);
    let (style, border) = if column.focused {
        (BoxStyle::Double, UiColor::PanelBorderFocus)
    } else {
        (BoxStyle::Single, UiColor::PanelBorder)
    };
    let look = PanelLook::new(style, c(UiColor::Text), c(UiColor::PanelBg)).with_border(c(border));
    buf.panel(rect, &frames::framed(ctx, frames::PANEL, look), None);
    let shade = |color| {
        if column.offered {
            color
        } else {
            UiColor::TextDim
        }
    };
    let pen = |buf: &mut GlyphBuffer, row: i32, text: &str, color: UiColor| {
        print_clipped(buf, (x + 2, COLUMNS_Y + row), TEXT_W, text, c(shade(color)));
    };
    let title = if column.focused {
        UiColor::TextHighlight
    } else {
        UiColor::Text
    };
    // check-text: not a data name (the view's own)
    pen(buf, 1, &column.name, title);
    let record = column.record.as_deref().unwrap_or_default();
    pen(
        buf,
        2,
        &format!("{:<9}{record}", column.tier),
        UiColor::TextDim,
    );
    let (mov, movement) = (&column.mov, &column.movement);
    pen(buf, 4, &format!("{mov:<12}{movement}"), UiColor::Text);
    pen(buf, 5, &column.tags.join(" "), UiColor::Text);
    pen(buf, 7, &view.weapons_heading, UiColor::TextHighlight);
    if column.weapons.is_empty() {
        pen(buf, 8, NOTHING, UiColor::TextDim);
    }
    for (row, line) in (8..11).zip(&column.weapons) {
        pen(buf, row, line, UiColor::Text);
    }
    pen(buf, 12, &view.active_heading, UiColor::TextHighlight);
    match &column.active {
        Some(name) => pen(buf, 13, name, UiColor::Text),
        None => pen(buf, 13, NOTHING, UiColor::TextDim),
    }
    for (row, stat) in (15..).zip(&column.stats) {
        let color = if stat.after > stat.before {
            UiColor::Text
        } else {
            UiColor::TextDim
        };
        let (head, lit) = stat_parts(stat, &view.max_mark);
        let (tx, ty) = (x + 2, COLUMNS_Y + row);
        let n = buf.print(tx, ty, &head, c(shade(color)), bg);
        // The gain and the mark in the highlight colour.
        let hi = c(shade(UiColor::TextHighlight));
        buf.print(tx + i32::from(n), ty, &lit, hi, bg);
    }
    if let Some(reason) = &column.refused {
        print_clipped(
            buf,
            (x + 2, COLUMNS_Y + 23),
            TEXT_W,
            reason,
            c(UiColor::HpLow),
        );
    }
}

/// The question box, centred: the battle's box sized to its text
/// ([`text_box`]) with the cost on a line of its own between the question
/// and its keys.
fn paint_question(ctx: &Ctx, question: &QuestionView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let keys = question.ask.keys.as_ref().map_or_default(StyledText::plain);
    let lines = [
        (question.ask.text.as_str(), UiColor::Text),
        (question.cost.as_str(), UiColor::Text),
        (keys.as_str(), UiColor::TextDim),
    ]
    .map(|(line, color)| (StyledText::from(line), color));
    let (_, h) = text_box::dialog_size("", &lines, buf.widths());
    let area = Rect::new(0, 0, i32::from(buf.width()), i32::from(buf.height()));
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorderFocus));
    let look = frames::framed(ctx, frames::PANEL, look);
    text_box::paint_text_box(ctx, buf, (area, (area.h - h) / 2), "", &lines, &look);
}

#[cfg(test)]
mod tests;
