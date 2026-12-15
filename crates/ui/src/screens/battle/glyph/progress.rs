//! The glyph look of the EXP bar, level-up and class pages: the EXP bar
//! and the class box where the fight box was; the level-up panel over the
//! map view, the face in a frame on the left (a placeholder without one),
//! the banner lit, the name, what changed and the stat rows on the right,
//! each gain lit. The class change and the results screen paint the same
//! pages.

use super::fight_box::BOX;
use super::print_clipped;
use crate::color::{Rgb, UiColor};
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::portrait::draw_portrait;
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::MAP_VIEW;
use crate::screens::battle::progress::stat_row_parts;
use crate::screens::battle::units::meter_cells;
use crate::screens::battle::view::{ClassProgressView, ExpView, GainsView, ProgressView};

/// The EXP box: where the combat playback's box was.
pub const EXP_BOX: Rect = Rect::new(BOX.x, BOX.y, BOX.w, 3);

/// Length of the EXP bar, in cells (5 EXP each).
pub const EXP_BAR_CELLS: i32 = 20;

/// Widest unit name in the EXP and class boxes.
const NAME_W: usize = 12;

/// Where the EXP bar or the class line starts, after the name.
const NAME_COL: i32 = 13;

/// Widest class line (the box's inside, less the name column and padding).
const CLASS_W: usize = 27;

/// Widest line of what was learned or stowed in the class box.
const LINE_W: usize = 38;

/// The level-up panel, centred in the map view.
pub const LEVEL_PANEL: Rect = Rect::new(
    MAP_VIEW.x + (MAP_VIEW.w - LEVEL_PANEL_W) / 2,
    MAP_VIEW.y + (MAP_VIEW.h - 20) / 2,
    LEVEL_PANEL_W,
    20,
);

/// How wide the level-up panel is.
const LEVEL_PANEL_W: i32 = 60;

/// The portrait frame in the level-up panel: a 32×16-cell portrait and its
/// border.
pub const PORTRAIT_FRAME: Rect = Rect::new(LEVEL_PANEL.x + 2, LEVEL_PANEL.y + 1, 34, 18);

/// The text column of the level-up panel.
pub const LEVEL_TEXT_X: i32 = PORTRAIT_FRAME.x + PORTRAIT_FRAME.w + 2;

/// Row of the `LEVEL UP!` banner.
pub const LEVEL_BANNER_ROW: i32 = LEVEL_PANEL.y + 2;

/// Row of the first stat.
pub const STAT_ROW: i32 = LEVEL_PANEL.y + 7;

/// Widest text in the level-up panel's text column.
const LEVEL_TEXT_W: usize = 20;

/// How many of an EXP bar's [`EXP_BAR_CELLS`] `exp` of `max` fills.
pub fn bar_cells(exp: u32, max: u32) -> i32 {
    let cells = u32::try_from(EXP_BAR_CELLS).unwrap_or(0);
    let filled = (exp.min(max) * cells).checked_div(max).unwrap_or(0);
    i32::try_from(filled).unwrap_or(EXP_BAR_CELLS)
}

/// The EXP bar of `exp` of `max` across `rect` on `bg` ([`bar_cells`]):
/// `█` in the EXP colour, the rest `░` dim.
pub fn paint_exp_bar(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    rect: Rect,
    (exp, max): (u32, u32),
    bg: Rgb,
) {
    let c = |u| ctx.palette.get(u);
    let full = Cell::new('█', c(UiColor::ExpBar), bg);
    let empty = Cell::new('░', c(UiColor::TextDim), bg);
    meter_cells(buf, rect, bar_cells(exp, max), full, empty);
}

/// Paints the page `view`.
pub fn paint(ctx: &Ctx, view: &ProgressView, buf: &mut GlyphBuffer) {
    match view {
        ProgressView::Exp(p) => paint_exp(ctx, p, buf),
        ProgressView::Gains(p) => paint_gains(ctx, p, buf),
        ProgressView::Class(p) => paint_class(ctx, p, buf),
    }
}

/// The EXP box: `Test Lord   EXP ████████░░░░ 80`.
fn paint_exp(ctx: &Ctx, page: &ExpView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorderFocus));
    let look = frames::framed(ctx, frames::PANEL, look);
    let bg = look.bg;
    buf.panel(EXP_BOX, &look, None);
    let y = EXP_BOX.y + 1;
    let x = EXP_BOX.x + 2;
    // check-text: not a data name (the view's own)
    print_clipped(buf, (x, y), NAME_W, &page.name, c(UiColor::Player));
    let bar_x = x + NAME_COL;
    buf.print(bar_x, y, &page.exp_name, c(UiColor::TextDim), bg);
    let bar = Rect::new(bar_x + 4, y, EXP_BAR_CELLS, 1);
    paint_exp_bar(ctx, buf, bar, (page.exp, page.max), bg);
    let n = format!("{:>2}", page.exp);
    buf.print(bar_x + 5 + EXP_BAR_CELLS, y, &n, c(UiColor::Text), bg);
}

/// The level-up panel: the face (or a placeholder), the banner, the name,
/// what changed, and the stat rows shown so far.
fn paint_gains(ctx: &Ctx, page: &GainsView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let focus = c(UiColor::PanelBorderFocus);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg));
    let look = frames::framed(ctx, frames::PANEL, look.with_border(focus));
    let bg = look.bg;
    buf.panel(LEVEL_PANEL, &look, None);
    let border = c(UiColor::PanelBorder);
    buf.draw_box(PORTRAIT_FRAME, BoxStyle::Single, border, bg);
    let drawn = page.face.as_ref().is_some_and(|face| {
        ctx.game
            .content
            .portraits
            .get(&face.portrait)
            .is_some_and(|art| {
                let at = (PORTRAIT_FRAME.x + 1, PORTRAIT_FRAME.y + 1);
                draw_portrait(buf, at, art, &face.expression, 0.0, false)
            })
    });
    if !drawn {
        // The row through the frame's middle, the label centred by cells.
        let (frame, mid) = (PORTRAIT_FRAME, PORTRAIT_FRAME.h / 2);
        let row = Rect::new(frame.x, frame.y + mid, frame.w, 1);
        buf.print_centered(row, &page.placeholder, c(UiColor::TextDim));
    }
    let x = LEVEL_TEXT_X;
    let hi = c(UiColor::TextHighlight);
    buf.print(x, LEVEL_BANNER_ROW, &page.banner, hi, bg);
    let at = |row| (x, LEVEL_BANNER_ROW + row);
    // check-text: not a data name (the view's own)
    print_clipped(buf, at(2), LEVEL_TEXT_W, &page.name, c(UiColor::Player));
    print_clipped(buf, at(3), LEVEL_TEXT_W, &page.line, c(UiColor::Text));
    for (y, stat) in (STAT_ROW..).zip(&page.stats) {
        // check-text: not a data name (the view's own)
        let (row, gain) = stat_row_parts(&stat.name, stat.before, stat.gain);
        match gain {
            Some(gain) => {
                let n = buf.print(x, y, &row, c(UiColor::Text), bg);
                // The `+1` in the highlight colour.
                buf.print(x + i32::from(n), y, &gain, hi, bg);
            }
            None => {
                buf.print(x, y, &row, c(UiColor::TextDim), bg);
            }
        }
    }
}

/// The class box: the name and the class line, then the mastery, and a
/// line each for what was learned or stowed.
fn paint_class(ctx: &Ctx, page: &ClassProgressView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let mastery = i32::from(page.mastered.is_some());
    let h = 3 + mastery + i32::try_from(page.lines.len()).unwrap_or(0);
    let rect = Rect::new(BOX.x, BOX.y, BOX.w, h);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorderFocus));
    buf.panel(rect, &frames::framed(ctx, frames::PANEL, look), None);
    let x = rect.x + 2;
    let mut y = rect.y + 1;
    // check-text: not a data name (the view's own)
    print_clipped(buf, (x, y), NAME_W, &page.name, c(UiColor::Player));
    print_clipped(
        buf,
        (x + NAME_COL, y),
        CLASS_W,
        &page.line,
        c(UiColor::Text),
    );
    if let Some(mastered) = &page.mastered {
        y += 1;
        buf.print(x, y, mastered, c(UiColor::TextHighlight), bg);
    }
    for line in &page.lines {
        y += 1;
        print_clipped(buf, (x, y), LINE_W, line, c(UiColor::Text));
    }
}

/// Whether `buf` draws a picture of the portrait of `id` (any of its
/// expressions): for tests of whose face a page shows.
#[cfg(test)]
pub(crate) fn shows_face_of(buf: &GlyphBuffer, ctx: &Ctx, id: &str) -> bool {
    let portrait = &ctx.game.content.portraits[id];
    buf.sprites()
        .iter()
        .any(|s| portrait.pictures.iter().any(|e| e.image == s.image))
}

#[cfg(test)]
mod tests;
