//! The glyph look of the results screen: the tally as one double-bordered
//! panel (the gold, rewind and bonus lines, a rule, then a row with an EXP
//! bar for each unit), and a level-up page over the middle of the screen.
//! Everything about the look lives here; nothing here decides what the
//! screen shows. Another look is another `paint` of the same view
//! (ADR-0054).

use super::view::{ResultsBody, ResultsView, TallyView, UnitView};
use crate::color::UiColor;
use crate::console::PC_COLS;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::glyph::progress::{self, EXP_BAR_CELLS};
use crate::screens::battle::layout::MAP_VIEW;
use crate::screens::center_x;
use crate::screens::clip;
use shuyi_ui::screens::print_centered_styled;

/// The panel.
const PANEL: Rect = Rect::new(
    (PC_COLS - 72) / 2,
    crate::console::centred_down(32) + 3,
    72,
    24,
);
/// Column of the labels and the unit names.
const X: i32 = PANEL.x + 4;
/// Column of the numbers on the gold, rewinds and bonus lines.
const VALUE_X: i32 = X + 44;
/// Row of the gold line.
const GOLD_ROW: i32 = PANEL.y + 2;
/// Row of the rewinds line; the bonus line is the next one.
const REWINDS_ROW: i32 = PANEL.y + 4;
/// Row of the rule between the lines and the units.
const RULE_ROW: i32 = PANEL.y + 7;
/// Row of the first unit.
const UNIT_ROW: i32 = PANEL.y + 9;
/// Unit rows the panel has room for.
const UNIT_ROWS: i32 = PANEL.y + PANEL.h - 1 - UNIT_ROW;
/// Columns of a unit row, from [`X`]: class, level, `EXP`, bar, number, mark.
const COLS: [i32; 6] = [14, 23, 29, 33, 54, 58];
/// Widest name and class shown.
const NAME_W: usize = 13;
const CLASS_W: usize = 8;

/// Paints `view` over the whole of `buf`.
pub fn paint(ctx: &Ctx, view: &ResultsView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let blank = Cell::new(' ', c(UiColor::Text), c(UiColor::Black));
    buf.fill_rect(buf.bounds(), blank);
    match &view.body {
        ResultsBody::LevelUp(None) => {}
        ResultsBody::LevelUp(Some(view)) => {
            // The pages are laid out on the battle's map view: drawn
            // there, then moved to the middle of the screen.
            let (w, h) = (MAP_VIEW.x + MAP_VIEW.w, MAP_VIEW.y + MAP_VIEW.h);
            let size = |v: i32| u16::try_from(v).unwrap_or(0);
            let mut page = GlyphBuffer::new(size(w), size(h), blank);
            progress::paint(ctx, view, &mut page);
            buf.blit(&page, center_x(buf, usize::from(page.width())), 0);
        }
        ResultsBody::Tally(tally) => paint_tally(ctx, tally, buf),
    }
    let bottom = i32::from(buf.height()) - 1;
    let (dim, bg) = (c(UiColor::TextDim), c(UiColor::Black));
    print_centered_styled(buf, bottom, &view.help, ctx.palette.text_colors_on(dim, bg));
}

/// The gold, rewinds and bonus lines and the units' bars.
fn paint_tally(ctx: &Ctx, tally: &TallyView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let (text, dim, hi) = (
        c(UiColor::Text),
        c(UiColor::TextDim),
        c(UiColor::TextHighlight),
    );
    let look = PanelLook::new(BoxStyle::Double, text, bg)
        .with_border(c(UiColor::PanelBorderFocus))
        .with_title(hi);
    let look = frames::framed(ctx, frames::PANEL, look);
    buf.panel(PANEL, &look, Some(&tally.heading));
    if let Some(gold) = &tally.gold {
        buf.print(X, GOLD_ROW, &gold.label, text, bg);
        let n = buf.print(VALUE_X, GOLD_ROW, &format!("+{}", gold.gained), hi, bg);
        buf.print(VALUE_X + i32::from(n) + 1, GOLD_ROW, &gold.now, dim, bg);
    }
    buf.print(X, REWINDS_ROW, &tally.rewinds.label, text, bg);
    buf.print(VALUE_X, REWINDS_ROW, &tally.rewinds.left, hi, bg);
    let Some(bonus) = &tally.bonus else {
        return;
    };
    buf.print(X, REWINDS_ROW + 1, &bonus.label, text, bg);
    buf.print(VALUE_X, REWINDS_ROW + 1, &format!("+{}", bonus.exp), hi, bg);
    for x in X..PANEL.x + PANEL.w - 4 {
        buf.set(x, RULE_ROW, Cell::new('─', c(UiColor::PanelBorder), bg));
    }
    // A blank row between units while they all fit that way.
    let spaced = (0..UNIT_ROWS).step_by(2).len();
    let step = if tally.units.len() <= spaced { 2 } else { 1 };
    let rows = (0..UNIT_ROWS).step_by(step).zip(&tally.units);
    for (dy, unit) in rows {
        paint_unit(ctx, unit, buf, UNIT_ROW + dy);
    }
}

/// One unit's name, class, level, EXP bar and number on row `y`.
fn paint_unit(ctx: &Ctx, unit: &UnitView, buf: &mut GlyphBuffer, y: i32) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let (text, dim, hi) = (
        c(UiColor::Text),
        c(UiColor::TextDim),
        c(UiColor::TextHighlight),
    );
    // check-text: not a data name (the view's own)
    let name: String = clip(&unit.name, NAME_W, buf.widths());
    let class: String = clip(&unit.class, CLASS_W, buf.widths());
    buf.print(X, y, &name, c(UiColor::Player), bg);
    buf.print(X + COLS[0], y, &class, dim, bg);
    buf.print(X + COLS[1], y, &unit.level, text, bg);
    buf.print(X + COLS[2], y, &unit.exp_label, dim, bg);
    let bar = Rect::new(X + COLS[3], y, EXP_BAR_CELLS, 1);
    progress::paint_exp_bar(ctx, buf, bar, (unit.exp, unit.exp_max), bg);
    buf.print(X + COLS[4], y, &format!("{:>2}", unit.exp), text, bg);
    if let Some(mark) = &unit.level_up {
        buf.print(X + COLS[5], y, mark, hi, bg);
    }
}

#[cfg(test)]
mod tests;
