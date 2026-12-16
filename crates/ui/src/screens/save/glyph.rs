//! The glyph look of the save screens: the save prompt as a centred
//! question over a menu box, and the slot picker as a table in one panel
//! (slot, chapter, mode, army, playtime) with the focused row as a bar and
//! the overwrite question in a double-bordered box over it. Everything
//! about the look lives here; nothing here decides what the screens show.
//! Another look is another `paint` of the same view (ADR-0054).

use super::view::{SavePromptView, SlotColumnsView, SlotEntryView, SlotPickerView, SlotView};
use crate::color::UiColor;
use crate::console::PC_COLS;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::clip;
use crate::screens::{center_x, files, print_centered};
use crate::widgets::ask::glyph as ask_glyph;
use crate::widgets::menu::glyph as menu_glyph;
use shuyi_ui::screens::print_centered_styled;

/// Row of the question: as far above the middle as on the old 32-row
/// screen.
const QUESTION_ROW: i32 = crate::console::centred_down(32) + 10;
/// Top row of the question's menu.
const MENU_ROW: i32 = QUESTION_ROW + 3;

/// The slot picker's panel, in cells.
const PANEL: Rect = Rect::new(2, 1, PC_COLS - 4, crate::console::rows_between(1, 5));
/// Row of the column headings.
const HEADING_ROW: i32 = PANEL.y + 2;
/// Row of the first slot shown.
const FIRST_ROW: i32 = PANEL.y + 4;
/// Column of the slot numbers.
const SLOT_X: i32 = PANEL.x + 3;
/// Column of the chapter titles.
const CHAPTER_X: i32 = SLOT_X + 6;
/// Cells a chapter title may take.
const CHAPTER_W: usize = 48;
/// Column of the game modes.
const MODE_X: i32 = CHAPTER_X + 50;
/// Column of the army sizes.
const ARMY_X: i32 = MODE_X + 10;
/// Column where the playtimes end (they are right-aligned).
const TIME_END_X: i32 = PANEL.x + PANEL.w - 3;
/// Row of the message under the panel.
const MESSAGE_ROW: i32 = PANEL.y + PANEL.h + 1;

// engine-friction: engine#3257, moves (game 1418 deletes it)
/// Paints the save prompt over the whole of `buf`.
pub fn paint_prompt(ctx: &Ctx, view: &SavePromptView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let black = c(UiColor::Black);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(UiColor::Text), black));
    let highlight = c(UiColor::TextHighlight);
    print_centered(buf, QUESTION_ROW, &view.question, highlight, black);
    let (w, _) = menu_glyph::size(ctx, &view.menu);
    let x = center_x(buf, usize::try_from(w).unwrap_or(0));
    frames::paint_menu(ctx, &view.menu, buf, (x, MENU_ROW), frames::PANEL);
    let bottom = i32::from(buf.height()) - 1;
    print_centered_styled(
        buf,
        bottom,
        &view.help,
        ctx.palette.text_colors_on(c(UiColor::TextDim), black),
    );
}

/// Paints the slot picker over the whole of `buf`.
pub fn paint_slots(ctx: &Ctx, view: &SlotPickerView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (black, bg) = (c(UiColor::Black), frames::bg(ctx, frames::PANEL));
    let (text, dim) = (c(UiColor::Text), c(UiColor::TextDim));
    buf.fill_rect(buf.bounds(), Cell::new(' ', text, black));
    // In the top border, its text over the slot numbers.
    let look = PanelLook::new(BoxStyle::Single, text, bg)
        .with_border(c(UiColor::PanelBorder))
        .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    buf.panel(PANEL, &look, Some(&view.title));
    paint_columns(ctx, &view.columns, buf);
    // Which slots are on show, in the bottom border.
    let range = format!(" {} ", view.range);
    let range_x = PANEL.x + PANEL.w - 2 - buf.text_cells(&range);
    buf.print(range_x, PANEL.y + PANEL.h - 1, &range, dim, bg);
    for (y, slot) in (FIRST_ROW..).zip(&view.slots) {
        paint_slot(ctx, slot, buf, y);
    }
    if let Some(message) = &view.message {
        print_centered(buf, MESSAGE_ROW, message, c(UiColor::HpLow), black);
    } else if let Some(notice) = &view.notice {
        print_centered(buf, MESSAGE_ROW, notice, c(UiColor::TextHighlight), black);
    }
    if let Some(place) = &view.place {
        files::paint_place(ctx, place, buf);
    }
    if let Some(question) = view.question.as_ref().or(view.export_question.as_ref()) {
        frames::sync(ctx);
        ask_glyph::paint_in(ctx, question, buf);
    }
    let bottom = i32::from(buf.height()) - 1;
    print_centered_styled(
        buf,
        bottom,
        &view.help,
        ctx.palette.text_colors_on(dim, black),
    );
}

/// The column headings.
fn paint_columns(ctx: &Ctx, columns: &SlotColumnsView, buf: &mut GlyphBuffer) {
    let bg = frames::bg(ctx, frames::PANEL);
    let dim = ctx.palette.get(UiColor::TextDim);
    buf.print(SLOT_X, HEADING_ROW, &columns.slot, dim, bg);
    buf.print(CHAPTER_X, HEADING_ROW, &columns.chapter, dim, bg);
    buf.print(MODE_X, HEADING_ROW, &columns.mode, dim, bg);
    buf.print(ARMY_X, HEADING_ROW, &columns.army, dim, bg);
    let x = TIME_END_X - buf.text_cells(&columns.time);
    buf.print(x, HEADING_ROW, &columns.time, dim, bg);
}

/// Slot `slot` on console row `y`.
fn paint_slot(ctx: &Ctx, slot: &SlotView, buf: &mut GlyphBuffer, y: i32) {
    let color = |u| ctx.palette.get(u);
    let panel = frames::bg(ctx, frames::PANEL);
    let row = Rect::new(PANEL.x + 1, y, PANEL.w - 2, 1);
    let white = frames::cursor::TEXT;
    let (bg, text, dim, bad) =
        if slot.focused && frames::cursor::focus_row(ctx, buf, row, (white, panel)) {
            // The picture look's cursor (1382): white text on its bar.
            (panel, white, white, color(UiColor::HpLow))
        } else if slot.focused {
            let bar = color(UiColor::PanelBorderFocus);
            buf.fill_rect(
                Rect::new(PANEL.x + 1, y, PANEL.w - 2, 1),
                Cell::new(' ', panel, bar),
            );
            // On the focus bar every colour is the bar's text colour.
            (bar, panel, panel, panel)
        } else {
            (
                panel,
                color(UiColor::Text),
                color(UiColor::TextDim),
                color(UiColor::HpLow),
            )
        };
    buf.print(SLOT_X, y, &format!("{:02}", slot.number), text, bg);
    match &slot.entry {
        SlotEntryView::Saved {
            chapter,
            mode_name,
            army,
            playtime,
            ..
        } => {
            let title: String = clip(chapter, CHAPTER_W, buf.widths());
            buf.print(CHAPTER_X, y, &title, text, bg);
            buf.print(MODE_X, y, mode_name, text, bg);
            buf.print(ARMY_X, y, army, text, bg);
            buf.print(TIME_END_X - buf.text_cells(playtime), y, playtime, text, bg);
        }
        SlotEntryView::Unreadable(why) => {
            buf.print(CHAPTER_X, y, why, bad, bg);
        }
        SlotEntryView::Empty(label) => {
            buf.print(CHAPTER_X, y, label, dim, bg);
        }
    }
}

#[cfg(test)]
mod tests;
