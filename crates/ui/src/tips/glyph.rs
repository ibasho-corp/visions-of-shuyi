//! The glyph look of a tip box: paints a [`TipView`] as a double-line box
//! near the top of the map view, the guide's name over its top border, the
//! face (if any) on the left at twice the size of a 64×64 bust, and the
//! guide's lines to its right, then the tip's instructions (`how`, 0475)
//! under a blank row, so what she says and what to press stay apart. A lesson's box ([`LessonView`], 0456) is the same
//! box against the map's top or bottom edge, its checklist under the text:
//! `[ ]` before an item to do, `[x]` in the done colour (`hp_high`) with
//! the label dimmed before one done, then how many are done. Everything
//! about the look lives here; nothing here decides what a tip or a lesson
//! says.
//!
//! The box stays over the map view (0459): text with a line too long for
//! the room beside the face is wrapped again at its spaces, and so is an
//! item, its further rows under its label. Without the face every line of
//! the formats fits.
//!
//! A tip's or lesson's Guides picture (ticket 1321), when the view has
//! one, sits at the box's top right ([`PICTURE_CELLS`], 1459), the text
//! between it and the face: the box widens by its place as far as the
//! map view allows, and the text wraps again in the room left.

use super::view::{FaceView, LessonView, LessonsEndView, TipView};
use crate::color::UiColor;
use crate::frames;
use crate::glyph_buffer::{BoxStyle, GlyphBuffer, PanelLook, Rect};
use crate::portrait::draw_portrait_in;
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::{MAP_VIEW, map_boxes};
use crate::widgets::help::{frame_widths, wrap_styled};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;
use shuyi_ui::text::StyledText;

/// The face's area, in cells: 128×128 console pixels, a 64×64 bust at 2×
/// (ADR-0043: the largest whole scale that fits).
pub const FACE_CELLS: (i32, i32) = (16, 8);

/// Cells between the border and what is inside, and between the face or
/// the picture and the text.
pub(crate) const MARGIN: i32 = 2;

/// The picture's area, in cells: the largest the box's rules allow
/// (ticket 1459; 1321 made it the face's, 16 × 8). Every tip and lesson
/// still fits over the map view beside the face and the picture, a
/// lesson's box within half of it; 22 × 13 does too, but 12 rows keep a
/// row of room and are six map tiles at the map's 2× zoom. Each topic's
/// region fits it, so it shows whole at 1:1. *Claude's starting rule*,
/// tunable.
pub const PICTURE_CELLS: (i32, i32) = (22, 12);

/// The mark before an item to do, and before one done: glyphs of the box,
/// like its borders, not text.
const MARKS: [[char; 3]; 2] = [['[', ' ', ']'], ['[', 'x', ']']];

/// Cells across the mark before an item, with the gap after it.
const MARK_CELLS: i32 = 4;

/// The cells across a box beside its text: the face's place, if it has
/// `face`, and the picture's, if it has one.
fn beside(face: Option<&FaceView>, picture: bool) -> i32 {
    let face_w = if face.is_some() {
        FACE_CELLS.0 + MARGIN
    } else {
        0
    };
    let picture_w = if picture { PICTURE_CELLS.0 + MARGIN } else { 0 };
    face_w + picture_w
}

/// The widest text a box with `face` or none, and a picture or none,
/// holds without reaching past `area` (the map view, or the picture
/// look's room for boxes over it: [`map_boxes`]): its width less the
/// margins and the places beside the text.
fn text_room(area: Rect, face: Option<&FaceView>, picture: bool) -> usize {
    usize::try_from(area.w - MARGIN - beside(face, picture) - MARGIN).unwrap_or(1)
}

/// `lines` fitted to `room` cells as `widths` measure them (a key as its
/// cap). A paragraph (lines between blank ones) whose lines all fit stays
/// as written; one with a longer line is joined and wrapped at its spaces,
/// so no word is left alone on a row.
fn wrapped(lines: &[StyledText], room: usize, widths: &CellWidths) -> Vec<StyledText> {
    let mut rows = Vec::new();
    let blank = |l: &StyledText| l.plain().trim().is_empty();
    for (i, paragraph) in lines.split(blank).enumerate() {
        if i > 0 {
            rows.push(StyledText::new());
        }
        if paragraph.iter().all(|l| l.width(widths) <= room) {
            rows.extend_from_slice(paragraph);
        } else {
            // The lines one after another, a space after each: the wrap
            // breaks at spaces and keeps none at a row's ends.
            let mut joined = StyledText::new();
            for line in paragraph {
                joined.append(line).push_plain(" ");
            }
            rows.extend(wrap_styled(&joined, room, widths));
        }
    }
    rows
}

/// `lines`, plain text, as styled text.
fn styled(lines: &[String]) -> Vec<StyledText> {
    lines.iter().map(|l| StyledText::from(l.as_str())).collect()
}

/// A count of cells as an `i32`.
fn cells(n: usize) -> i32 {
    i32::try_from(n).unwrap_or(0)
}

/// The size of a box with `title` over its border, `face` or none, a
/// picture or none, text `widest` cells wide beside them, and `rows` rows
/// of text between its borders: at least as tall as the face or the
/// picture and the borders.
fn size(
    title: &str,
    (face, picture): (Option<&FaceView>, bool),
    (widest, rows): (i32, usize),
    widths: &CellWidths,
) -> (i32, i32) {
    let widest = widest.max(cells(text_width(title, widths)) + 2);
    let w = MARGIN + beside(face, picture) + widest + MARGIN;
    let mut h = cells(rows) + 2;
    if face.is_some() {
        h = h.max(FACE_CELLS.1 + 2);
    }
    if picture {
        h = h.max(PICTURE_CELLS.1 + 2);
    }
    (w, h)
}

/// The widest of `texts`, in cells as `widths` measure them.
fn widest<'a>(texts: impl Iterator<Item = &'a StyledText>, widths: &CellWidths) -> i32 {
    texts.map(|t| cells(t.width(widths))).max().unwrap_or(0)
}

/// The column a box `w` cells wide starts at: centred on `area`. Its
/// text wraps to fit it (`text_room`), so only a title or a hint longer
/// than any the formats allow could make it wider; it would start at the
/// screen's left edge.
fn left(area: Rect, w: i32) -> i32 {
    (area.x + (area.w - w) / 2).max(0)
}

/// The rows of `view`'s text: its lines, wrapped to fit beside the face,
/// then its instructions (if any) under a blank row, wrapped the same.
fn tip_lines(area: Rect, view: &TipView, widths: &CellWidths) -> Vec<StyledText> {
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let mut rows = wrapped(&styled(&view.lines), room, widths);
    if !view.how.is_empty() {
        rows.push(StyledText::new());
        rows.extend(wrapped(&view.how, room, widths));
    }
    rows
}

/// The rows of lesson `view`'s text and of each of its items, wrapped to
/// fit beside the face (an item's after its mark).
fn lesson_rows(
    area: Rect,
    view: &LessonView,
    widths: &CellWidths,
) -> (Vec<StyledText>, Vec<Vec<StyledText>>) {
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let item_room = room.saturating_sub(usize::try_from(MARK_CELLS).unwrap_or(0));
    let items = view
        .items
        .iter()
        .map(|i| wrapped(core::slice::from_ref(&i.label), item_room, widths))
        .collect();
    (wrapped(&styled(&view.lines), room, widths), items)
}

/// Where the box of `view` goes: near the top of the map view, centred on
/// it (`left`). `widths` measure its text, a key as its cap.
pub fn rect(view: &TipView, widths: &CellWidths) -> Rect {
    rect_in(MAP_VIEW, view, widths)
}

/// [`rect`] in `area` ([`map_boxes`]): a row under its top.
fn rect_in(area: Rect, view: &TipView, widths: &CellWidths) -> Rect {
    let lines = tip_lines(area, view, widths);
    let heading = StyledText::from(view.heading.as_str());
    let wide = widest(lines.iter().chain([&heading, &view.close]), widths);
    // A blank row, the heading, the lines, a blank row, the close hint.
    let rows = lines.len() + 4;
    let beside = (view.face.as_ref(), view.picture.is_some());
    let (w, h) = size(&view.title, beside, (wide, rows), widths);
    Rect::new(left(area, w), area.y + 1, w, h)
}

/// Where the box of lesson `view` goes: against the top edge of the map
/// view, or its bottom edge if `at_bottom`, centred on it (`left`).
/// `widths` measure its text, a key as its cap.
pub fn lesson_rect(view: &LessonView, at_bottom: bool, widths: &CellWidths) -> Rect {
    lesson_rect_in(MAP_VIEW, view, at_bottom, widths)
}

/// [`lesson_rect`] against `area`'s top or bottom edge ([`map_boxes`]).
pub fn lesson_rect_in(area: Rect, view: &LessonView, at_bottom: bool, widths: &CellWidths) -> Rect {
    let (lines, items) = lesson_rows(area, view, widths);
    let ends = styled(&[view.heading.clone(), view.progress.clone()]);
    let text = widest(lines.iter().chain(&ends), widths);
    let item_rows = items.iter().map(Vec::len).sum::<usize>();
    let items = MARK_CELLS + widest(items.iter().flatten(), widths);
    // A blank row, the heading, the lines, a blank row, the items, a blank
    // row, the count.
    let rows = lines.len() + item_rows + 5;
    let (w, h) = size(
        &view.title,
        (view.face.as_ref(), view.picture.is_some()),
        (text.max(items), rows),
        widths,
    );
    let y = if at_bottom {
        area.y + area.h - h
    } else {
        area.y
    };
    Rect::new(left(area, w), y, w, h)
}

/// The rows of `view`'s text, wrapped to fit beside the face.
fn lessons_end_lines(area: Rect, view: &LessonsEndView, widths: &CellWidths) -> Vec<StyledText> {
    wrapped(
        &view.lines,
        text_room(area, view.face.as_ref(), false),
        widths,
    )
}

/// Where the box at the end of the lessons goes: against the top edge of the
/// map view, or its bottom edge if `at_bottom`, centred on it (`left`).
pub fn lessons_end_rect(view: &LessonsEndView, at_bottom: bool, widths: &CellWidths) -> Rect {
    lessons_end_rect_in(MAP_VIEW, view, at_bottom, widths)
}

/// [`lessons_end_rect`] against `area`'s top or bottom edge
/// ([`map_boxes`]).
pub fn lessons_end_rect_in(
    area: Rect,
    view: &LessonsEndView,
    at_bottom: bool,
    widths: &CellWidths,
) -> Rect {
    let lines = lessons_end_lines(area, view, widths);
    let heading = StyledText::from(view.heading.as_str());
    let text = widest(lines.iter().chain([&heading]), widths);
    let answers = MARK_CELLS + widest(styled(&view.answers).iter(), widths);
    // A blank row, the heading, the lines, a blank row, the answers, a blank
    // row.
    let rows = lines.len() + view.answers.len() + 4;
    let (w, h) = size(
        &view.title,
        (view.face.as_ref(), false),
        (text.max(answers), rows),
        widths,
    );
    let y = if at_bottom {
        area.y + area.h - h
    } else {
        area.y
    };
    Rect::new(left(area, w), y, w, h)
}

/// Paints a box at `rect` with `title` over its top border and `face` (if
/// the game has its portrait) at its top left. Returns the column its text
/// starts at: right of the face's place, if it has one.
fn paint_frame(
    ctx: &Ctx,
    rect: Rect,
    title: &str,
    face: Option<&FaceView>,
    buf: &mut GlyphBuffer,
) -> i32 {
    let face = face.map(|f| (f, FACE_CELLS, 0.0));
    paint_frame_sized(ctx, (rect, 1.0), title, face, buf)
}

/// [`paint_frame`] with the face (if any) in an area of its own size in
/// cells, faded by its `dim` (0 none, 1 gone): the guide's note on the
/// title (0842) has a smaller one. A box that fades in, `solid` of the
/// way, has its frame's pictures that solid ([`frames::paint_fading`]); the
/// caller dims its cells.
pub(crate) fn paint_frame_sized(
    ctx: &Ctx,
    (rect, solid): (Rect, f32),
    title: &str,
    face: Option<(&FaceView, (i32, i32), f32)>,
    buf: &mut GlyphBuffer,
) -> i32 {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(
        BoxStyle::Double,
        c(UiColor::Text),
        frames::bg(ctx, frames::PANEL),
    )
    .with_border(c(UiColor::PanelBorder))
    .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    frames::paint_fading(buf, rect, solid, |b| b.panel(rect, &look, Some(title)));
    let x = rect.x + MARGIN;
    let Some((face, face_cells, dim)) = face else {
        return x;
    };
    if let Some(portrait) = ctx.game.content.portraits.get(&face.portrait) {
        let at = (x, rect.y + 1);
        draw_portrait_in(buf, at, face_cells, portrait, &face.expression, dim, false);
    }
    x + face_cells.0 + MARGIN
}

/// Paints `picture`, if any, at the top right of the box at `rect`
/// (1321): the frame of the staged game, painted by the game's skins.
fn paint_picture(rect: Rect, picture: Option<&GlyphBuffer>, buf: &mut GlyphBuffer) {
    if let Some(picture) = picture {
        let x = rect.x + rect.w - MARGIN - PICTURE_CELLS.0;
        buf.blit(picture, x, rect.y + 1);
    }
}

/// Paints `heading` highlighted at `(x, y)`, then `lines` under it.
/// Returns the row of the last.
pub(crate) fn paint_text(
    ctx: &Ctx,
    (x, mut y): (i32, i32),
    heading: &str,
    lines: &[StyledText],
    buf: &mut GlyphBuffer,
) -> i32 {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    buf.print(x, y, heading, c(UiColor::TextHighlight), bg);
    for line in lines {
        y += 1;
        buf.print_styled(x, y, line, ctx.palette.text_colors_on(c(UiColor::Text), bg));
    }
    y
}

/// Paints `view`'s box.
pub fn paint(ctx: &Ctx, view: &TipView, buf: &mut GlyphBuffer) {
    let widths = frame_widths(ctx);
    let area = map_boxes(ctx);
    let rect = rect_in(area, view, &widths);
    let x = paint_frame(ctx, rect, &view.title, view.face.as_ref(), buf);
    paint_picture(rect, view.picture.as_ref(), buf);
    let lines = tip_lines(area, view, &widths);
    paint_text(ctx, (x, rect.y + 2), &view.heading, &lines, buf);
    let (dim, bg) = (
        ctx.palette.get(UiColor::TextDim),
        frames::bg(ctx, frames::PANEL),
    );
    let colors = ctx.palette.text_colors_on(dim, bg);
    buf.print_styled(x, rect.y + rect.h - 2, &view.close, colors);
}

/// Paints lesson `view`'s box, against the map view's bottom edge if
/// `at_bottom`, else its top edge.
pub fn paint_lesson(ctx: &Ctx, view: &LessonView, at_bottom: bool, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let widths = frame_widths(ctx);
    let area = map_boxes(ctx);
    let rect = lesson_rect_in(area, view, at_bottom, &widths);
    let x = paint_frame(ctx, rect, &view.title, view.face.as_ref(), buf);
    paint_picture(rect, view.picture.as_ref(), buf);
    let (lines, item_rows) = lesson_rows(area, view, &widths);
    // The checklist starts after a blank row.
    let mut y = paint_text(ctx, (x, rect.y + 2), &view.heading, &lines, buf) + 1;
    for (item, rows) in view.items.iter().zip(&item_rows) {
        let (mark, label) = if item.done {
            (c(UiColor::HpHigh), c(UiColor::TextDim))
        } else {
            (c(UiColor::Text), c(UiColor::Text))
        };
        let glyphs: String = MARKS[usize::from(item.done)].iter().collect();
        buf.print(x, y + 1, &glyphs, mark, bg);
        for row in rows {
            y += 1;
            let colors = ctx.palette.text_colors_on(label, bg);
            buf.print_styled(x + MARK_CELLS, y, row, colors);
        }
    }
    buf.print(
        x,
        rect.y + rect.h - 2,
        &view.progress,
        c(UiColor::TextDim),
        bg,
    );
}

/// Paints the box at the end of the lessons, against the map view's bottom
/// edge if `at_bottom`, else its top edge: the answer the cursor is on
/// highlighted, with a mark before it.
pub fn paint_lessons_end(ctx: &Ctx, view: &LessonsEndView, at_bottom: bool, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let widths = frame_widths(ctx);
    let area = map_boxes(ctx);
    let rect = lessons_end_rect_in(area, view, at_bottom, &widths);
    let x = paint_frame(ctx, rect, &view.title, view.face.as_ref(), buf);
    let lines = lessons_end_lines(area, view, &widths);
    let mut y = paint_text(ctx, (x, rect.y + 2), &view.heading, &lines, buf) + 1;
    for (i, answer) in view.answers.iter().enumerate() {
        y += 1;
        if i == view.focus {
            let highlight = c(UiColor::TextHighlight);
            buf.print(x, y, ">", highlight, bg);
            buf.print(x + MARK_CELLS, y, answer, highlight, bg);
        } else {
            buf.print(x + MARK_CELLS, y, answer, c(UiColor::Text), bg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb;
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    use crate::screen::tests::ctx;
    use crate::tips::view::FaceView;

    /// Cells one a character: the widths the tests measure by, with no caps.
    const N: CellWidths = CellWidths::NARROW;

    fn view(face: bool, title: &str, lines: &[&str]) -> TipView {
        TipView {
            title: title.into(),
            face: face.then(|| FaceView {
                portrait: "guide".into(),
                expression: "smile".into(),
            }),
            heading: "Head".into(),
            lines: lines.iter().map(|&l| l.to_owned()).collect(),
            how: Vec::new(),
            close: "x".into(),
            picture: None,
        }
    }

    fn painted(c: &Ctx, view: &TipView) -> GlyphBuffer {
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint(c, view, &mut buf);
        buf
    }

    /// A context whose guide is the test lord's portrait, smiling.
    fn with_guide() -> Ctx {
        let mut c = ctx();
        let mut guide = c.game.content.portraits["test_lord"].clone();
        let smile = guide.pictures[1].clone();
        guide.pictures.push(trpg_content::portrait::Expression::new(
            "smile",
            smile.image,
            smile.size,
        ));
        c.game.content.portraits.insert("guide".into(), guide);
        c
    }

    #[test]
    fn the_box_is_as_wide_as_its_widest_line_or_title() {
        let cx = ctx();
        // A title of 20 cells gives 22 inside the borders, plus 2 margins.
        let buf = painted(&cx, &view(false, &"T".repeat(20), &["a", "bb"]));
        let (w, h) = (26, 2 + 6);
        let x = MAP_VIEW.x + (MAP_VIEW.w - w) / 2;
        let y = MAP_VIEW.y + 1;
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(x, y), Some('╔'));
        assert_eq!(glyph(x + w - 1, y), Some('╗'));
        assert_eq!(glyph(x + w, y), Some(' '));
        assert_eq!(glyph(x, y + h - 1), Some('╚'));
        assert_eq!(glyph(x + 2, y + 2), Some('H'));
        assert_eq!(glyph(x + 2, y + 3), Some('a'));
        assert_eq!(glyph(x + 3, y + 4), Some('b'));
        assert_eq!(glyph(x + 2, y + 6), Some('x'));
        // The heading is highlighted, the lines are not.
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        assert_eq!(
            fg(x + 2, y + 2),
            Some(cx.palette.get(UiColor::TextHighlight))
        );
        assert_eq!(fg(x + 2, y + 3), Some(cx.palette.get(UiColor::Text)));
        assert_eq!(buf.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
    }

    /// A lesson's box with `lines` lines of text and `items` items.
    fn lesson(lines: usize, items: usize) -> LessonView {
        LessonView {
            title: "Guide".into(),
            face: None,
            heading: "Head".into(),
            lines: vec!["text".to_owned(); lines],
            items: (0..items)
                .map(|i| super::super::view::LessonItemView {
                    label: "x".repeat(i + 1).into(),
                    done: i % 2 == 0,
                })
                .collect(),
            progress: "1 of 3 done".into(),
            clear_of: trpg_core::Pos::new(0, 0),
            picture: None,
        }
    }

    /// Ticket 0456: the lesson's box is its border, a blank row, the
    /// heading, the text, a blank row, the items, a blank row and the
    /// count; against the map's top edge, or its bottom one.
    #[test]
    fn the_lesson_box_holds_its_rows_at_the_top_or_the_bottom() {
        for (lines, items) in [(1, 3), (2, 1), (2, 6), (1, 1)] {
            let top = lesson_rect(&lesson(lines, items), false, &N);
            let h = i32::try_from(lines + items + 7).unwrap();
            assert_eq!((top.y, top.h), (MAP_VIEW.y, h), "{lines} {items}");
            let bottom = lesson_rect(&lesson(lines, items), true, &N);
            assert_eq!(bottom.y + bottom.h, MAP_VIEW.y + MAP_VIEW.h);
            assert_eq!((bottom.x, bottom.w, bottom.h), (top.x, top.w, top.h));
        }
        // An item as the widest line: its mark and its label, in the margins.
        let mut wide = lesson(1, 1);
        wide.items[0].label = "l".repeat(30).into();
        assert_eq!(lesson_rect(&wide, false, &N).w, 2 + 4 + 30 + 2);
        // Painted: the items under the text, the count above the border.
        let c = ctx();
        let v = lesson(1, 3);
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &v, false, &mut buf);
        let r = lesson_rect(&v, false, &N);
        let row = |y: i32| -> String {
            (r.x + 2..r.x + r.w - 2)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        let rows: Vec<String> = (r.y + 1..r.y + r.h - 1).map(row).collect();
        assert_eq!(
            rows,
            [
                "",
                "Head",
                "text",
                "",
                "[x] x",
                "[ ] xx",
                "[x] xxx",
                "",
                "1 of 3 done"
            ]
        );
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        assert_eq!(fg(r.x + 3, r.y + 5), Some(c.palette.get(UiColor::HpHigh)));
        assert_eq!(fg(r.x + 6, r.y + 5), Some(c.palette.get(UiColor::TextDim)));
        assert_eq!(fg(r.x + 6, r.y + 6), Some(c.palette.get(UiColor::Text)));
    }

    /// Ticket 0465: the box at the end of the lessons is its border, a blank
    /// row, the heading, the text, a blank row, the answers and a blank row;
    /// against the map's top edge, or its bottom one; the mark on the answer
    /// the cursor is on.
    #[test]
    fn the_lessons_end_box_holds_its_rows_at_the_top_or_the_bottom() {
        let v = LessonsEndView {
            title: "Guide".into(),
            face: None,
            heading: "Head".into(),
            lines: vec!["one".into(), "two".into()],
            answers: vec!["a".to_owned(), "bb".to_owned(), "l".repeat(30)],
            focus: 1,
            clear_of: trpg_core::Pos::new(0, 0),
        };
        let top = lessons_end_rect(&v, false, &N);
        assert_eq!((top.y, top.h), (MAP_VIEW.y, 2 + 9));
        // The widest answer: its mark and its label, in the margins.
        assert_eq!(top.w, 2 + 4 + 30 + 2);
        let bottom = lessons_end_rect(&v, true, &N);
        assert_eq!(bottom.y + bottom.h, MAP_VIEW.y + MAP_VIEW.h);
        assert_eq!((bottom.x, bottom.w, bottom.h), (top.x, top.w, top.h));
        let c = ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lessons_end(&c, &v, false, &mut buf);
        let row = |y: i32| -> String {
            (top.x + 2..top.x + top.w - 2)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        let rows: Vec<String> = (top.y + 1..top.y + top.h - 1).map(row).collect();
        let long = format!("    {}", "l".repeat(30));
        assert_eq!(
            rows,
            ["", "Head", "one", "two", "", "    a", ">   bb", &long, ""]
        );
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        let highlight = Some(c.palette.get(UiColor::TextHighlight));
        assert_eq!(fg(top.x + 6, top.y + 7), highlight);
        assert_eq!(fg(top.x + 6, top.y + 6), Some(c.palette.get(UiColor::Text)));
    }

    #[test]
    fn the_face_is_on_the_left_at_128_pixels_and_the_text_beside_it() {
        let c = with_guide();
        let v = view(true, "Guide", &["a"]);
        let buf = painted(&c, &v);
        let r = rect(&v, &N);
        // Face, margin, the widest line (the title " Guide "), and the
        // margins.
        assert_eq!((r.w, r.h), (16 + 2 + 7 + 4, 10));
        let sprites = buf.sprites();
        assert_eq!(sprites.len(), 1);
        let face = &sprites[0];
        assert_eq!(face.image.path(), "portraits/test_lord/happy.png");
        let (px, py) = (8, 16);
        assert_eq!(
            face.dest,
            Rect::new((r.x + 2) * px, (r.y + 1) * py, 128, 128)
        );
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(r.x + 20, r.y + 2), Some('H'));
        assert_eq!(glyph(r.x + 20, r.y + 3), Some('a'));
        assert_eq!(glyph(r.x + 20, r.y + r.h - 2), Some('x'));
        // Without the portrait the face's place stays empty.
        let buf = painted(&ctx(), &v);
        assert_eq!(buf.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
    }

    /// A picture of `PICTURE_CELLS`, every cell `#` on a colour of its own.
    fn picture() -> GlyphBuffer {
        let (w, h) = PICTURE_CELLS;
        let spec = ConsoleSpec {
            cols: u16::try_from(w).unwrap(),
            rows: u16::try_from(h).unwrap(),
            ..ConsoleSpec::PC
        };
        GlyphBuffer::with_spec(spec, Cell::new('#', Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)))
    }

    /// Ticket 1321: the picture is at the box's top right, the text
    /// between it and the face; the box widens by its place. Its place is
    /// 22 × 12 cells (1459).
    #[test]
    fn the_picture_is_at_the_top_right_and_the_text_beside_it() {
        assert_eq!(PICTURE_CELLS, (22, 12));
        let c = with_guide();
        let plain = view(true, "Guide", &["a"]);
        let pictured = TipView {
            picture: Some(picture()),
            ..plain.clone()
        };
        let (r, without) = (rect(&pictured, &N), rect(&plain, &N));
        // Taller than the face: as tall as the picture and the borders.
        assert_eq!((r.w, r.h), (without.w + 22 + 2, 12 + 2));
        assert_eq!(r.x, left(MAP_VIEW, r.w));
        let buf = painted(&c, &pictured);
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        // Its 22 x 12 cells, from the row under the border to the margin
        // before the right one; a margin cell either side of it.
        let (x, y) = (r.x + r.w - 2 - 22, r.y + 1);
        for (dx, dy) in [(0, 0), (21, 0), (0, 11), (21, 11)] {
            assert_eq!(glyph(x + dx, y + dy), Some('#'), "{dx} {dy}");
        }
        assert_eq!(buf.get(x, y).map(|c| c.bg), Some(Rgb::new(4, 5, 6)));
        assert_eq!(glyph(x - 1, y), Some(' '));
        assert_eq!(glyph(x + 22, y), Some(' '));
        // Its last row is over the bottom border.
        assert_eq!(glyph(x, y + 12), Some('═'));
        // The face on the left, the text between.
        assert_eq!(glyph(r.x + 20, r.y + 2), Some('H'));
        assert_eq!(glyph(r.x + 20, r.y + 3), Some('a'));
        assert_eq!(buf.sprites().len(), 1, "the face");
        // A lesson's box the same, its checklist beside the picture.
        let mut boxed = lesson(1, 2);
        let plain = lesson_rect(&boxed, false, &N);
        boxed.picture = Some(picture());
        let r = lesson_rect(&boxed, false, &N);
        assert_eq!(r.w, plain.w + 22 + 2);
        assert_eq!(r.h, plain.h.max(12 + 2));
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &boxed, false, &mut buf);
        let at = (r.x + r.w - 2 - 22, r.y + 1);
        assert_eq!(buf.get(at.0, at.1).map(|c| c.glyph), Some('#'));
        assert_eq!(buf.get(r.x + 2, r.y + 2).map(|c| c.glyph), Some('H'));
        // Without a face, a box of one line is as tall as the picture and
        // its borders, as with the face.
        let faceless = TipView {
            picture: Some(picture()),
            ..view(false, "Guide", &["a"])
        };
        assert_eq!(rect(&view(false, "Guide", &["a"]), &N).h, 1 + 4 + 2);
        assert_eq!(rect(&faceless, &N).h, 12 + 2);
    }

    /// Ticket 1459: the picture's sprites (a frame of the staged game in
    /// the picture look: its tiles and units) are drawn inside the
    /// picture's place, the face's beside them, none past the box.
    #[test]
    fn the_pictures_sprites_are_drawn_inside_its_place() {
        use shuyi_ui::frame::{Layer, Sprite};
        let c = with_guide();
        let (cols, rows) = PICTURE_CELLS;
        // Any image will do: the face's.
        let face = painted(&c, &view(true, "Guide", &["a"])).sprites();
        let image = face.first().expect("the face").image;
        let mut staged = picture();
        // A tile at each corner of the picture, half of each cut by its
        // edges: 32 × 32 pixels, a map tile at 2×.
        let (pw, ph) = (cols * 8, rows * 16);
        for (x, y) in [
            (-16, -16),
            (pw - 16, -16),
            (-16, ph - 16),
            (pw - 16, ph - 16),
        ] {
            staged.add_sprite(Sprite::new(
                image,
                Rect::new(0, 0, 16, 16),
                Rect::new(x, y, 32, 32),
                Layer::Over,
            ));
        }
        assert_eq!(staged.sprites().len(), 4);
        let tip = TipView {
            picture: Some(staged),
            ..view(true, "Guide", &["a"])
        };
        let boxed = rect(&tip, &N);
        let buf = painted(&c, &tip);
        let place = Rect::new(
            (boxed.x + boxed.w - 2 - cols) * 8,
            (boxed.y + 1) * 16,
            pw,
            ph,
        );
        let tiles: Vec<Sprite> = buf
            .sprites()
            .into_iter()
            .filter(|s| s.dest.w == 32)
            .collect();
        assert_eq!(tiles.len(), 4, "{tiles:?}");
        for tile in tiles {
            assert_eq!(tile.clip.intersect(&place), Some(tile.clip), "{tile:?}");
        }
    }

    /// Ticket 1321: beside the face and the picture a 60-character line
    /// wraps in the room left (24 cells beside the 1459 picture), and the
    /// box stays over the map view.
    #[test]
    fn beside_the_face_and_the_picture_a_long_line_wraps_in_the_room_left() {
        let mut v = view(true, "Guide", &[&"word ".repeat(12)]);
        v.picture = Some(picture());
        let r = rect(&v, &N);
        assert!(r.x >= MAP_VIEW.x && r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w);
        let rows = tip_lines(MAP_VIEW, &v, &N);
        assert_eq!(rows.len(), 3);
        assert!(rows.iter().all(|l| l.width(&N) <= 24), "{rows:?}");
        // Its text ends a margin before the picture.
        let text_end = r.x + 2 + 16 + 2 + widest(rows.iter(), &N);
        assert!(text_end <= r.x + r.w - 2 - 22 - 2);
    }

    /// Ticket 0459: beside the face a 60-character line wraps, and the box
    /// stays over the map view, clear of the side panel.
    #[test]
    fn sixty_character_lines_beside_the_face_stay_over_the_map() {
        let c = with_guide();
        let line = "word ".repeat(12).trim_end().to_owned();
        assert_eq!(line.len(), trpg_content::tip::MAX_LINE_CHARS - 1);
        let line = format!("{line}.");
        let v = view(true, "Guide", &[&line, "Short."]);
        let r = rect(&v, &N);
        assert!(
            r.x >= MAP_VIEW.x && r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w,
            "{r:?}"
        );
        assert!(r.y + r.h <= MAP_VIEW.y + MAP_VIEW.h, "{r:?}");
        // The text wrapped again: 48 cells of words, then the rest; as
        // tall as the face.
        assert_eq!(r.h, 2 + FACE_CELLS.1);
        let buf = painted(&c, &v);
        let row = |y: i32| -> String {
            (r.x + 20..r.x + r.w - 1)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        assert_eq!(row(r.y + 3), "word ".repeat(9).trim_end());
        assert_eq!(row(r.y + 4), "word word word. Short.");
        assert_eq!(row(r.y + 5), "");
        // Without the face the same line fits on one row.
        let r = rect(&view(false, "Guide", &[&line]), &N);
        assert_eq!(r.w, 2 + 60 + 2);
        assert_eq!(r.h, 2 + 5);
    }

    /// Text that fits stays as written; a paragraph with a longer line is
    /// wrapped again as one, the blank line between paragraphs kept.
    #[test]
    fn only_a_paragraph_with_a_long_line_is_wrapped_again() {
        let lines = |ls: &[&str]| ls.iter().map(|&l| StyledText::from(l)).collect::<Vec<_>>();
        let fits = lines(&["a  b", "c"]);
        assert_eq!(wrapped(&fits, 5, &N), fits);
        assert_eq!(
            wrapped(&lines(&["aaa bbb", "ccc", "", "dd", "e"]), 5, &N),
            lines(&["aaa", "bbb", "ccc", "", "dd", "e"])
        );
        assert_eq!(
            wrapped(&lines(&["aa bb cc dd"]), 5, &N),
            lines(&["aa bb", "cc dd"])
        );
        assert_eq!(wrapped(&[], 5, &N), [] as [StyledText; 0]);
    }

    /// Ticket 0459: an item too long for the room beside the face goes on
    /// under its label, its mark only on the first row.
    #[test]
    fn a_long_item_beside_the_face_wraps_under_its_label() {
        let mut v = lesson(1, 1);
        v.face = Some(FaceView {
            portrait: "guide".into(),
            expression: "smile".into(),
        });
        v.items[0].label = format!("{} end", "item ".repeat(9).trim_end()).into();
        let r = lesson_rect(&v, false, &N);
        assert!(r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w, "{r:?}");
        assert_eq!(r.h, 1 + 1 + 1 + 1 + 2 + 2 + 1 + 1);
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&with_guide(), &v, false, &mut buf);
        let row = |y: i32| -> String {
            (r.x + 20..r.x + r.w - 1)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        assert_eq!(
            row(r.y + 5),
            format!("[x] {}", "item ".repeat(9).trim_end())
        );
        assert_eq!(row(r.y + 6), "    end");
        assert_eq!(row(r.y + 8), "1 of 3 done");
    }

    /// Ticket 0459: every tip and lesson the game has, its keys named,
    /// stays over the map view beside the face, with its picture or not
    /// (1321); a lesson's box keeps to half the map, so it is clear of
    /// the cursor at one edge or the other.
    #[test]
    fn every_tip_and_lesson_fits_beside_the_face() {
        let c = with_guide();
        let face = || {
            Some(FaceView {
                portrait: "guide".into(),
                expression: "smile".into(),
            })
        };
        let inside = |r: Rect| {
            r.x >= MAP_VIEW.x
                && r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w
                && r.y >= MAP_VIEW.y
                && r.y + r.h <= MAP_VIEW.y + MAP_VIEW.h
        };
        assert_ne!(
            c.game.content.tips.tips,
            [] as [shuyi_assets::tip::Tip<trpg_content::TipTrigger>; 0]
        );
        // Measured as the frame measures them: a key as its cap.
        let fw = frame_widths(&c);
        // And beside a picture too (1321).
        for tip in &c.game.content.tips.tips {
            let mut v = TipView::new(&c, tip);
            v.face = face();
            for picture in [None, Some(picture())] {
                v.picture = picture;
                assert!(
                    inside(rect(&v, &fw)),
                    "{:?}: {:?}",
                    tip.trigger,
                    rect(&v, &fw)
                );
            }
        }
        let mut end = LessonsEndView::new(
            &c,
            &crate::tips::EndAnswer::ask(),
            trpg_core::Pos::new(0, 0),
        );
        end.face = face();
        for at_bottom in [false, true] {
            let r = lessons_end_rect(&end, at_bottom, &fw);
            assert!(inside(r), "the end of the lessons: {r:?}");
        }
        assert_ne!(
            c.game.content.lessons.lessons,
            [] as [trpg_content::Lesson; 0]
        );
        for lesson in &c.game.content.lessons.lessons {
            let mut v = LessonView::new(&c, lesson, &[], trpg_core::Pos::new(0, 0));
            v.face = face();
            for picture in [None, Some(picture())] {
                v.picture = picture;
                for at_bottom in [false, true] {
                    let r = lesson_rect(&v, at_bottom, &fw);
                    assert!(inside(r), "{}: {r:?}", lesson.id);
                }
                // Clear of a tile in the other half of the map (0456).
                let r = lesson_rect(&v, false, &fw);
                assert!(r.h <= MAP_VIEW.h / 2, "{}: {r:?}", lesson.id);
            }
        }
    }

    /// The picture look frames the tip and the lesson's box, the tip's title
    /// on its plate (1381).
    #[test]
    fn the_picture_look_frames_the_tip_and_the_lesson() {
        use crate::frames::tests::{assert_framed, assert_plated, framed_ctx};
        let c = framed_ctx();
        let tip = view(false, "Moving", &["Walk."]);
        let buf = painted(&c, &tip);
        // In the boxes' room over the map in the picture look (1460).
        let area = map_boxes(&c);
        let at = rect_in(area, &tip, &frame_widths(&c));
        assert_framed(&buf, "ui/panel.png", at);
        assert_plated(&buf, Rect::new(at.x + 3, at.y, buf.text_cells("Moving"), 1));
        crate::frames::guard_tests::assert_apart(&buf, &[]);
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        for at_bottom in [false, true] {
            let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
            let shown = lesson(2, 2);
            paint_lesson(&c, &shown, at_bottom, &mut buf);
            let at = lesson_rect_in(area, &shown, at_bottom, &frame_widths(&c));
            assert_framed(&buf, "ui/panel.png", at);
            crate::frames::guard_tests::assert_apart(&buf, &[]);
            // Against the room's edge: a row in from the screen's top, a
            // row over the help bar.
            let edge = if at_bottom { at.y + at.h } else { at.y };
            assert_eq!(edge, if at_bottom { 29 } else { 1 });
        }
    }

    /// A box that fades in (the title's note) has its frame and plate as
    /// solid as it; a box at full strength has them whole (1381).
    #[test]
    fn a_fading_box_fades_its_frame_and_plate() {
        let c = crate::frames::tests::framed_ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let rect = Rect::new(10, 5, 30, 8);
        let brightness = |solid: f32| {
            let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
            paint_frame_sized(&c, (rect, solid), "Note", None, &mut buf);
            crate::frames::tests::assert_framed(&buf, "ui/panel.png", rect);
            let plate = buf
                .sprites()
                .iter()
                .any(|s| s.image.path() == "ui/plate.png");
            assert!(plate, "the title's plate");
            assert_eq!(buf.get(rect.x + 3, rect.y).unwrap().glyph, 'N');
            let mut all: Vec<_> = buf.sprites().iter().map(|s| s.brightness).collect();
            all.dedup();
            all
        };
        assert_eq!(brightness(0.5), [128]);
        assert_eq!(brightness(1.0), [u8::MAX]);
    }
}
