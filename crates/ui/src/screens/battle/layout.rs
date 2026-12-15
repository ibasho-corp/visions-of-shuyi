//! Where the parts of the battle screen go on the PC's console
//! ([`ConsoleSpec::PC`]; ADR-0018, `docs/design/look-and-feel.md`), and
//! where its map goes on the Playdate's (ticket 1038). Each part is
//! placed from the console's size (ticket 0267): the side panel and the
//! help bar keep their size, the map view takes the rest.

use crate::console::{PC_COLS as COLS, PC_ROWS as ROWS};
use crate::glyph_buffer::Rect;
use crate::screen::{Ctx, SkinSet};

/// How wide the side panel is, in cells.
const SIDE_PANEL_W: i32 = 30;

/// How tall the help bar is, in cells.
const HELP_BAR_H: i32 = 2;

/// The map viewport, in cells: every column left of the side panel, every
/// row over the help bar. How many tiles it shows is the map skin's to
/// say (ADR-0038).
pub const MAP_VIEW: Rect = Rect::new(0, 0, COLS - SIDE_PANEL_W, ROWS - HELP_BAR_H);

/// The map area of `ctx`'s skin set, in cells: [`MAP_VIEW`] on the PC,
/// the whole console on the Playdate, whose map fills the screen
/// (`docs/design/playdate.md`, *Layout*). The camera shows as many tiles
/// as the map skin fits in it.
pub fn map_area(ctx: &Ctx) -> Rect {
    match ctx.game.skin_set {
        SkinSet::Glyph => MAP_VIEW,
        SkinSet::Playdate => Rect::new(
            0,
            0,
            i32::from(ctx.console.cols),
            i32::from(ctx.console.rows),
        ),
    }
}

/// How many pages the unit info screen has on `ctx`'s skin set: one on
/// the PC, whose screen holds it all; on the Playdate, a page at a time,
/// its skin's [`PAGES`](super::playdate::info::PAGES) (ticket 1039).
pub fn info_pages(ctx: &Ctx) -> u8 {
    match ctx.game.skin_set {
        SkinSet::Glyph => 1,
        SkinSet::Playdate => super::playdate::info::PAGES,
    }
}

/// The side panel (single-line box), right of the map.
pub const SIDE_PANEL: Rect = Rect::new(MAP_VIEW.w, 0, SIDE_PANEL_W, MAP_VIEW.h);

/// The side panel in the picture look (ticket 1460): a row down, so the
/// forecast's title plate lies whole on the screen, and a row shorter at
/// the bottom, so its frame clears the help bar painted after it.
pub const SIDE_PANEL_FRAMED: Rect = Rect::new(
    SIDE_PANEL.x,
    SIDE_PANEL.y + SIDE_PANEL_DOWN,
    SIDE_PANEL.w,
    SIDE_PANEL.h - 2,
);

/// How many rows [`SIDE_PANEL_FRAMED`] stands below [`SIDE_PANEL`].
pub const SIDE_PANEL_DOWN: i32 = 1;

/// How many rows the side panel's rows (the forecast's, the rewind
/// list's) move down in `ctx`'s window look: [`SIDE_PANEL_DOWN`] in the
/// picture look, none in the glyph look.
pub fn side_panel_down(ctx: &Ctx) -> i32 {
    crate::frames::place(ctx, 0, SIDE_PANEL_DOWN)
}

/// Where the side panel goes in `ctx`'s window look ([`SIDE_PANEL`],
/// [`SIDE_PANEL_FRAMED`]): the forecast and the rewind list take its
/// place too.
pub fn side_panel(ctx: &Ctx) -> Rect {
    crate::frames::place(ctx, SIDE_PANEL, SIDE_PANEL_FRAMED)
}

/// Where the boxes over the map go in the picture look (ticket 1460): the
/// map view less a column at its left (the screen's edge), two at its
/// right (the side panel's frame), its top row (a title plate reaches
/// above its box) and its bottom row (the help bar is painted after
/// them).
pub const MAP_BOXES_FRAMED: Rect = Rect::new(1, 1, MAP_VIEW.w - 3, MAP_VIEW.h - 2);

/// Where the boxes over the map (the menus, questions, notes, tips and
/// lessons, the warning) go in `ctx`'s window look: [`MAP_VIEW`], or
/// [`MAP_BOXES_FRAMED`] in the picture look.
pub fn map_boxes(ctx: &Ctx) -> Rect {
    crate::frames::place(ctx, MAP_VIEW, MAP_BOXES_FRAMED)
}

/// The two-row message and key-help bar under the map and panel.
pub const HELP_BAR: Rect = Rect::new(0, MAP_VIEW.h, COLS, HELP_BAR_H);

/// Row of the key-help line (the bar's second row; the first is for
/// messages).
pub const HELP_ROW: i32 = HELP_BAR.y + 1;

/// The help bar's first row, for a message over the key help.
pub const MESSAGE_ROW: Rect = Rect::new(HELP_BAR.x, HELP_BAR.y, HELP_BAR.w, 1);

/// Everything over the help bar: a battle snapshot's frame without it
/// (1290).
#[cfg(test)]
pub const ABOVE_HELP_BAR: Rect = Rect::new(0, 0, HELP_BAR.w, HELP_BAR.y);

/// Everything over the bottom row, where a screen over the battle (a
/// shop, the guides, a class change) puts its help line (1290).
#[cfg(test)]
pub const ABOVE_HELP_ROW: Rect = Rect::new(0, 0, HELP_BAR.w, HELP_ROW);

/// The cells `area` of `buf` covers, as a snapshot
/// ([`snapshot_of`](crate::harness::snapshot_of)): a battle test's
/// snapshot shows the part of the screen it is about (1290).
#[cfg(test)]
pub fn snap(buf: &crate::glyph_buffer::GlyphBuffer, ctx: &Ctx, area: Rect) -> String {
    crate::harness::snapshot_of(buf, area, &ctx.palette)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::{ConsoleSizes, ConsoleSpec};

    #[test]
    fn regions_tile_the_console() {
        assert_eq!(MAP_VIEW.x + MAP_VIEW.w, SIDE_PANEL.x);
        assert_eq!(SIDE_PANEL.x + SIDE_PANEL.w, i32::from(ConsoleSpec::PC.cols));
        assert_eq!(MAP_VIEW.h, SIDE_PANEL.h);
        assert_eq!(HELP_BAR.y, MAP_VIEW.h);
        assert_eq!(HELP_BAR.y + HELP_BAR.h, i32::from(ConsoleSpec::PC.rows));
        assert_eq!(HELP_BAR.w, i32::from(ConsoleSpec::PC.cols));
        assert_eq!(HELP_ROW, i32::from(ConsoleSpec::PC.rows) - 1);
    }
}
