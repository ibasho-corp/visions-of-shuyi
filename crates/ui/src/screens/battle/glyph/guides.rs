//! The glyph look of the Guides list (ticket 0458): a double box over the
//! map and the side panel, its title over the top border; the topics down
//! the left, the highlighted one inverted and scrolled into view; a line
//! between; the highlighted topic's title (lit) and text on the right,
//! its picture under the text in a thin frame (ticket 0469). The help row
//! under it, as on the battle screen.

use super::{clear, paint_help};
use crate::color::UiColor;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::screen::Ctx;
use crate::screens::battle::layout::{MAP_VIEW, SIDE_PANEL};
use crate::screens::battle::view::{GuidesScreenView, GuidesView};

/// The box: the map view and the side panel together.
pub const AREA: Rect = Rect::new(
    MAP_VIEW.x,
    MAP_VIEW.y,
    MAP_VIEW.w + SIDE_PANEL.w,
    MAP_VIEW.h,
);

/// The box in the picture look (ticket 1460): a row down, so its title
/// lies whole on its plate, and its list as long, the blank row over the
/// bottom border given up; its frame then clears the help row.
pub const AREA_FRAMED: Rect = Rect::new(AREA.x, AREA.y + DOWN, AREA.w, AREA.h - 1);

/// How many rows [`AREA_FRAMED`] stands below [`AREA`].
const DOWN: i32 = 1;

/// First column of the topics.
pub const LIST_X: i32 = AREA.x + 2;

/// Widest topic title, in cells: a tip's or lesson's longest title.
pub const LIST_W: i32 = 30;

/// Column of the line between the list and the text.
pub const DIVIDER_X: i32 = LIST_X + LIST_W + 2;

/// First column of the text.
pub const TEXT_X: i32 = DIVIDER_X + 3;

/// Row of the first topic, and of the highlighted topic's title.
pub const TOP_ROW: i32 = AREA.y + 2;

/// Rows the list has, above the bottom border and a blank row.
pub const LIST_ROWS: i32 = AREA.h - 4;

/// The topic's picture (ticket 0469): 32 × 12 cells (8 × 6 map tiles at
/// the map's 2× zoom), under the text, its frame's bottom on the list's
/// last row. The text above it has [`PICTURE_TEXT_ROWS`] rows.
pub const PICTURE: Rect = Rect::new(TEXT_X, TOP_ROW + LIST_ROWS - 1 - 12, 32, 12);

/// Rows the text has above the picture's frame: from the heading's row
/// to the frame's, less 4 (the heading, a blank row, a blank row before
/// the frame, the frame).
pub const PICTURE_TEXT_ROWS: i32 = PICTURE.y - TOP_ROW - 4;

/// Paints the whole Guides screen `view`: the list and the help row.
pub fn paint(ctx: &Ctx, view: &GuidesScreenView, buf: &mut GlyphBuffer) {
    clear(ctx, buf);
    paint_list(ctx, &view.list, buf);
    paint_help(ctx, &view.help, view.debug_hint.as_ref(), buf);
}

/// Paints `view` over the map and the side panel.
pub fn paint_list(ctx: &Ctx, view: &GuidesView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let border = c(UiColor::PanelBorder);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(border)
        .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    let bg = look.bg;
    let area = frames::place(ctx, AREA, AREA_FRAMED);
    // Everything moves down with the box.
    let dy = frames::place(ctx, 0, DOWN);
    let top_row = TOP_ROW + dy;
    buf.panel(area, &look, Some(&view.title));
    for y in area.y + 1..area.y + area.h - 1 {
        buf.set(DIVIDER_X, y, Cell::new('│', border, bg));
    }
    let shown = view.topics.iter().enumerate().skip(view.first);
    for ((i, title), y) in shown.zip(top_row..top_row + LIST_ROWS) {
        let (fg, row_bg) = if i == view.focus {
            (bg, c(UiColor::PanelBorderFocus))
        } else {
            (c(UiColor::Text), bg)
        };
        buf.fill_rect(
            Rect::new(LIST_X - 1, y, LIST_W + 2, 1),
            Cell::new(' ', fg, row_bg),
        );
        buf.print(LIST_X, y, title, fg, row_bg);
        if i == view.focus {
            let row = Rect::new(LIST_X - 1, y, LIST_W + 2, 1);
            frames::cursor::focus_row(ctx, buf, row, (frames::cursor::TEXT, bg));
        }
    }
    buf.print(
        TEXT_X,
        top_row,
        &view.heading,
        c(UiColor::TextHighlight),
        bg,
    );
    // The text starts after a blank row.
    let mut y = top_row + 1;
    for line in &view.lines {
        y += 1;
        buf.print(TEXT_X, y, line, c(UiColor::Text), bg);
    }
    if let Some(picture) = &view.picture {
        let at = PICTURE.y + dy;
        let frame = Rect::new(PICTURE.x - 1, at - 1, PICTURE.w + 2, PICTURE.h + 2);
        let thin = PanelLook::new(BoxStyle::Single, c(UiColor::Text), bg).with_border(border);
        buf.panel(frame, &thin, None);
        buf.blit(picture, PICTURE.x, at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_covers_the_map_and_the_panel_and_the_text_fits() {
        assert_eq!(AREA, Rect::new(0, 0, crate::console::PC_COLS, MAP_VIEW.h));
        // The picture's frame ends on the list's last row; the text above
        // it has the rest less 4, a blank row before the frame.
        assert_eq!(PICTURE, Rect::new(37, AREA.h - 15, 32, 12));
        assert_eq!(PICTURE.y + PICTURE.h, TOP_ROW + LIST_ROWS - 1);
        assert_eq!(PICTURE_TEXT_ROWS, AREA.h - 21);
        // A text line of 60 cells ends inside the right border.
        let line = i32::try_from(trpg_content::tip::MAX_LINE_CHARS).unwrap();
        assert!(TEXT_X + line < AREA.x + AREA.w - 1);
        assert_eq!(
            LIST_W,
            i32::try_from(trpg_content::tip::MAX_TITLE_CHARS).unwrap()
        );
    }

    /// The text of row `y` of `buf`.
    fn row(buf: &GlyphBuffer, y: i32) -> String {
        (0..AREA.w)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect()
    }

    /// A long list stays inside the box: as many topics as it has rows,
    /// from the top or scrolled to the last; the text starts a blank row
    /// under its heading.
    #[test]
    fn a_long_list_fits_in_the_box() {
        use crate::Rgb;
        use crate::console::{ConsoleSizes, ConsoleSpec};
        let c = crate::screen::tests::ctx();
        // 14 topics more than the list has rows.
        let rows = usize::try_from(LIST_ROWS).unwrap();
        let n = rows + 14;
        let paint_at = |focus: usize, first: usize| {
            let view = GuidesView {
                title: "G".into(),
                topics: (0..n).map(|i| format!("t{i}")).collect(),
                focus,
                first,
                heading: "Head".into(),
                lines: vec!["one".into(), "two".into()],
                picture: None,
            };
            let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
            let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
            paint_list(&c, &view, &mut buf);
            buf
        };
        let last = TOP_ROW + LIST_ROWS - 1;
        assert_eq!(last, AREA.h - 3);
        let top = paint_at(0, 0);
        assert!(row(&top, TOP_ROW).contains("t0 "));
        assert!(row(&top, last).contains(&format!("t{} ", rows - 1)));
        assert!(!row(&top, last + 1).contains('t'));
        assert!(row(&top, AREA.h - 1).starts_with("╚═══"));
        let end = paint_at(n - 1, 14);
        assert!(row(&end, TOP_ROW).contains("t14 "));
        assert!(row(&end, last).contains(&format!("t{} ", n - 1)));
        // The heading, a blank row, then the text.
        assert!(row(&top, TOP_ROW).contains("Head"));
        assert!(!row(&top, TOP_ROW + 1).contains("one"));
        assert!(row(&top, TOP_ROW + 2).contains("one"));
        assert!(row(&top, TOP_ROW + 3).contains("two"));
    }

    /// Ticket 1380: the guides' box wears the panel frame in the picture
    /// look, its title on the plate.
    #[test]
    fn the_picture_look_frames_the_guides_and_plates_their_title() {
        use crate::Rgb;
        use crate::console::{ConsoleSizes, ConsoleSpec};
        use crate::frames::tests::{assert_framed, assert_plated, framed_ctx};
        let view = GuidesView {
            title: "Guides".into(),
            topics: vec!["t0".into()],
            focus: 0,
            first: 0,
            heading: "Head".into(),
            lines: vec!["one".into()],
            picture: None,
        };
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_list(&framed_ctx(), &view, &mut buf);
        // Ticket 1460: a row down, its title's plate whole on the screen.
        assert_framed(&buf, "ui/panel.png", AREA_FRAMED);
        assert_plated(&buf, Rect::new(AREA.x + 3, AREA_FRAMED.y, 6, 1));
        crate::frames::guard_tests::assert_apart(&buf, &[]);
        // Ticket 1382: the cursor on the focused topic, the second; 1460:
        // the list as long, its last row over the bottom border.
        let rows = usize::try_from(LIST_ROWS).unwrap();
        let all = GuidesView {
            topics: (0..rows + 14).map(|i| format!("t{i}")).collect(),
            focus: 1,
            ..view
        };
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_list(&framed_ctx(), &all, &mut buf);
        let row = Rect::new(LIST_X - 1, TOP_ROW + 2, LIST_W + 2, 1);
        crate::frames::tests::assert_cursor_on(&buf, row);
        let bottom = AREA_FRAMED.y + AREA_FRAMED.h - 1;
        let last = format!("t{} ", rows - 1);
        assert!(self::row(&buf, bottom - 1).contains(&last));
        assert!(!self::row(&buf, bottom).contains('t'));
        // The topic's picture comes down with the box, its frame's top-left
        // a row lower than in the glyph look.
        let pictured = GuidesView {
            picture: Some(GlyphBuffer::new(
                u16::try_from(PICTURE.w).unwrap(),
                u16::try_from(PICTURE.h).unwrap(),
                blank,
            )),
            ..all
        };
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_list(&framed_ctx(), &pictured, &mut buf);
        let corner = |buf: &GlyphBuffer, y| buf.get(PICTURE.x - 1, y).map(|c| c.glyph);
        assert_eq!(corner(&buf, PICTURE.y), Some('┌'));
    }
}
