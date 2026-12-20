//! The glyph look of a tip box: paints a [`TipView`] as a slim strip
//! across the map view against its top (ticket 1518, Nick's layout A),
//! the guide's name over its top border, the face (if any) on the left at
//! the 64×64 bust's own size, and in the wide middle the tip's heading,
//! the guide's lines under it, then the tip's instructions (`how`, 0475)
//! under a blank row, so what she says and what to press stay apart; the
//! close hint sits right-aligned on the heading's row. A lesson's box
//! ([`LessonView`], 0456) is the same strip against the map's top or
//! bottom edge, its "x of y done" on the heading's row and its checklist
//! under the text: `[ ]` before an item to do, `[x]` in the done colour
//! (`hp_high`) with the label dimmed before one done, in two columns when
//! every item fits half the room, the keys the labels end in lined up in
//! each column. Everything about the look lives here; nothing here
//! decides what a tip or a lesson says.
//!
//! The box stays over the map view (0459): text with a line too long for
//! the room beside the face is wrapped again at its spaces, and so is an
//! item, its further rows under its label.
//!
//! A tip's or lesson's Guides picture (ticket 1321), when the view has
//! one, sits at the box's top right at half size ([`PICTURE_PLACE`],
//! 1518: the frame's backdrop behind see-through cells), the text between
//! it and the face.
//!
//! A box put away (ticket 1517) is one small strip where the box would
//! be, at the left of the map view and as narrow as its text: her head at
//! 1× ([`HEAD_CELLS`]), and on one line the heading, a lesson's "x of y
//! done" and the hint that shows the box whole again.

use alloc::rc::Rc;

use super::view::{FaceView, LessonView, LessonsEndView, TipView};
use crate::color::UiColor;
use crate::frames;
use crate::glyph_buffer::{BackdropScale, BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::portrait::{draw_portrait_in, draw_portrait_top};
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::{MAP_VIEW, map_boxes};
use crate::widgets::help::{frame_widths, wrap_styled};
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;
use shuyi_ui::text::{StyledText, TextRole, TextSpan};

/// The face's area, in cells: 64×64 console pixels, the 64×64 bust at 1×
/// (ticket 1518: the box is a slim strip; it was 16 × 8, the bust at 2×).
pub const FACE_CELLS: (i32, i32) = (8, 4);

/// Cells between the border and what is inside, and between the face or
/// the picture and the text.
pub(crate) const MARGIN: i32 = 2;

/// The picture's frame, in cells: the part of the staged screen each
/// topic shows (ticket 1459; each topic's region fits it). Vix's box
/// shows it at half size, in [`PICTURE_PLACE`] (1518); Guides at 1:1.
pub const PICTURE_CELLS: (i32, i32) = (22, 12);

/// The picture's place in the box, in cells: [`PICTURE_CELLS`] at half
/// size (ticket 1518, Nick's layout A), so the strip stays about a
/// quarter of the map's height.
pub const PICTURE_PLACE: (i32, i32) = (PICTURE_CELLS.0 / 2, PICTURE_CELLS.1 / 2);

/// Cells between the face or the picture and the text: one, so the
/// strip's text has room for a checklist in two columns (1518).
const GAP: i32 = 1;

/// The row the face starts on, under the box's top border: a row lower
/// than the text, so the title plate the picture look hangs over the
/// border's left end (ADR-0136's frames) never covers her ears.
const FACE_ROW: i32 = 2;

/// The mark before an item to do, and before one done: glyphs of the box,
/// like its borders, not text.
const MARKS: [[char; 3]; 2] = [['[', ' ', ']'], ['[', 'x', ']']];

/// Cells across the mark before an item, with the gap after it.
const MARK_CELLS: i32 = 4;

/// The head's area in a box put away (ticket 1517): the 64×64 bust's top
/// three rows at 1× (48 console pixels: her ears to her chin).
pub const HEAD_CELLS: (i32, i32) = (FACE_CELLS.0, 3);

/// The one line of a box put away (1517): `heading`, then what is done
/// (`progress`, a lesson's) and the hint that shows it whole, two cells
/// apart.
fn strip_line(heading: &str, progress: Option<&str>, hint: &StyledText) -> StyledText {
    let mut line = StyledText::from(heading);
    for part in progress.map(StyledText::from).iter().chain([hint]) {
        line.push_plain("  ").append(part);
    }
    line
}

/// Where a box put away goes in `area` (1517): against its left edge and
/// its top (or its bottom edge if `at_bottom`), as wide as `line` and the
/// head beside it (no wider than `area`), as tall as the head (from the
/// row under the top border) or the line, and the borders.
fn strip_rect(
    area: Rect,
    face: Option<&FaceView>,
    line: &StyledText,
    at_bottom: bool,
    widths: &CellWidths,
) -> Rect {
    let head = if face.is_some() {
        HEAD_CELLS.0 + GAP
    } else {
        0
    };
    let w = (MARGIN + head + cells(line.width(widths)) + MARGIN).min(area.w);
    let h = if face.is_some() { HEAD_CELLS.1 } else { 1 } + 2;
    let mut rect = strip(area, h, at_bottom);
    rect.w = w;
    rect
}

/// Paints a box put away at `rect` (1517): its frame with no title, her
/// head (if the game has her portrait) at the left, then `line` on the
/// middle row: the heading highlighted, the rest dimmed.
fn paint_strip(
    ctx: &Ctx,
    rect: Rect,
    face: Option<&FaceView>,
    (heading, line): (&str, &StyledText),
    buf: &mut GlyphBuffer,
) {
    paint_panel(ctx, (rect, 1.0), None, buf);
    let mut x = rect.x + MARGIN;
    if let Some(face) = face {
        if let Some(portrait) = ctx.game.content.portraits.get(&face.portrait) {
            let at = (x, rect.y + 1);
            draw_portrait_top(buf, at, HEAD_CELLS, portrait, &face.expression);
        }
        x += HEAD_CELLS.0 + GAP;
    }
    // The whole line dimmed, then its heading over it highlighted.
    let y = rect.y + rect.h / 2;
    let bg = frames::bg(ctx, frames::PANEL);
    let dim = ctx.palette.get(UiColor::TextDim);
    buf.print_styled(x, y, line, ctx.palette.text_colors_on(dim, bg));
    let highlight = ctx.palette.get(UiColor::TextHighlight);
    buf.print(x, y, heading, highlight, bg);
}

/// The cells across a box beside its text, its borders included: the
/// left margin and the face's place, if it has `face`; the picture's
/// place against the right border, if it has one, else the right margin.
fn beside(face: Option<&FaceView>, picture: bool) -> i32 {
    let face_w = if face.is_some() {
        FACE_CELLS.0 + GAP
    } else {
        0
    };
    let right = if picture {
        GAP + PICTURE_PLACE.0 + 1
    } else {
        MARGIN
    };
    MARGIN + face_w + right
}

/// The widest text a box with `face` or none, and a picture or none,
/// holds: `area`'s width (the map view, or the picture look's room for
/// boxes over it: [`map_boxes`]), which the strip spans, less the margins
/// and the places beside the text.
fn text_room(area: Rect, face: Option<&FaceView>, picture: bool) -> usize {
    usize::try_from(area.w - beside(face, picture)).unwrap_or(1)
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

/// The height of a strip with `rows` rows of text between its borders,
/// `face` or none and a picture or none: at least as tall as the face
/// (from [`FACE_ROW`]) or the picture, and the borders.
fn height(face: Option<&FaceView>, picture: bool, rows: usize) -> i32 {
    let mut h = cells(rows) + 2;
    if face.is_some() {
        h = h.max(FACE_ROW + FACE_CELLS.1 + 1);
    }
    if picture {
        h = h.max(PICTURE_PLACE.1 + 2);
    }
    h
}

/// The strip `h` rows tall across `area`: against its top edge, or its
/// bottom edge if `at_bottom`.
fn strip(area: Rect, h: i32, at_bottom: bool) -> Rect {
    let y = if at_bottom {
        area.y + area.h - h
    } else {
        area.y
    };
    Rect::new(area.x, y, area.w, h)
}

/// Whether `end` fits on the heading's row after `heading` and a gap, in
/// `room` cells: a lesson's count or a tip's close hint, right-aligned
/// there (1518); else it takes a row of its own at the bottom.
fn fits_beside(heading: &str, end: &StyledText, room: usize, widths: &CellWidths) -> bool {
    text_width(heading, widths) + 2 + end.width(widths) <= room
}

/// `label` with spaces before its last span, so that span (a key's cap,
/// when the label ends in one) starts `key_at` cells in, when the label
/// ends in a key and is narrower; else `label` as it is.
fn key_padded(label: &StyledText, key_at: usize, widths: &CellWidths) -> StyledText {
    let Some((head, last)) = ends_in_key(label) else {
        return label.clone();
    };
    let head_w = head.width(widths);
    let mut out = head;
    out.push_plain(&" ".repeat(key_at.saturating_sub(head_w)));
    out.push(&last.text, last.role);
    out
}

/// The label's text before its last span, and that span, when the last
/// span is a key or the arrows (what [`key_padded`] lines up).
fn ends_in_key(label: &StyledText) -> Option<(StyledText, TextSpan)> {
    let (last, head) = label.spans().split_last()?;
    let key = matches!(last.role, Some(TextRole::Key | TextRole::Arrows));
    if !key || head.is_empty() {
        return None;
    }
    let mut text = StyledText::new();
    for span in head {
        text.push(&span.text, span.role);
    }
    Some((text, last.clone()))
}

/// A lesson's checklist laid out in `room` cells (1518): in two columns,
/// item by item along the rows, when every item fits half the room, else
/// in one; in each column the keys the labels end in start on one column
/// ("align the columns for the key icons", Nick).
struct Checklist {
    /// Each item's place: its cell offset from the text's left, its row
    /// from the checklist's top, and its rows (after its mark).
    items: Vec<(i32, i32, Vec<StyledText>)>,
    /// How many rows it takes.
    rows: usize,
}

impl Checklist {
    fn new(labels: &[&StyledText], room: usize, widths: &CellWidths) -> Self {
        let mark = usize::try_from(MARK_CELLS).unwrap_or(0);
        let gap = usize::try_from(MARGIN).unwrap_or(0);
        let two = labels.len() > 1 && {
            let w = Self::widths(labels, 2, widths);
            mark + w[0] + gap + mark + w[1] <= room
        };
        let cols = if two { 2 } else { 1 };
        let key_at = Self::key_at(labels, cols, widths);
        let w = Self::widths(labels, cols, widths);
        let item_room = room.saturating_sub(mark);
        let mut items = Vec::new();
        let mut row = 0;
        for (i, label) in labels.iter().enumerate() {
            let padded = key_padded(label, key_at[i % cols], widths);
            let fitted = if padded.width(widths) <= item_room {
                vec![padded]
            } else {
                wrapped(core::slice::from_ref(*label), item_room, widths)
            };
            let x = if i % cols == 1 {
                cells(mark + w[0] + gap)
            } else {
                0
            };
            items.push((x, row, fitted));
            if i % cols == cols - 1 || i + 1 == labels.len() {
                // The row's tallest item.
                let first = items.len() - 1 - i % cols;
                let most = items[first..].iter().map(|(_, _, r)| cells(r.len()));
                row += most.max().unwrap_or(1);
            }
        }
        Self {
            items,
            rows: usize::try_from(row).unwrap_or(0),
        }
    }

    /// Where the keys of each of `cols` columns start: after the widest
    /// text before a key among the column's labels.
    fn key_at(labels: &[&StyledText], cols: usize, widths: &CellWidths) -> [usize; 2] {
        let mut key_at = [0usize; 2];
        for (i, label) in labels.iter().enumerate() {
            if let Some((head, _)) = ends_in_key(label) {
                key_at[i % cols] = key_at[i % cols].max(head.width(widths));
            }
        }
        key_at
    }

    /// The widest label of each of `cols` columns, its key lined up.
    fn widths(labels: &[&StyledText], cols: usize, widths: &CellWidths) -> [usize; 2] {
        let key_at = Self::key_at(labels, cols, widths);
        let mut w = [0usize; 2];
        for (i, label) in labels.iter().enumerate() {
            let padded = key_padded(label, key_at[i % cols], widths);
            w[i % cols] = w[i % cols].max(padded.width(widths));
        }
        w
    }
}

/// The rows of `view`'s text: its lines, wrapped to fit beside the face
/// and the picture, then its instructions (if any) under a blank row,
/// wrapped the same.
fn tip_lines(area: Rect, view: &TipView, widths: &CellWidths) -> Vec<StyledText> {
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let mut rows = wrapped(&styled(&view.lines), room, widths);
    if !view.how.is_empty() {
        rows.push(StyledText::new());
        rows.extend(wrapped(&view.how, room, widths));
    }
    rows
}

/// The rows of lesson `view`'s text and its checklist, laid out to fit
/// beside the face and the picture.
fn lesson_rows(area: Rect, view: &LessonView, widths: &CellWidths) -> (Vec<StyledText>, Checklist) {
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let labels: Vec<&StyledText> = view.items.iter().map(|i| &i.label).collect();
    let items = Checklist::new(&labels, room, widths);
    (wrapped(&styled(&view.lines), room, widths), items)
}

/// Where the box of `view` goes: the strip against the top of the map
/// view (1518). `widths` measure its text, a key as its cap.
pub fn rect(view: &TipView, widths: &CellWidths) -> Rect {
    rect_in(MAP_VIEW, view, widths)
}

/// [`rect`] in `area` ([`map_boxes`]).
fn rect_in(area: Rect, view: &TipView, widths: &CellWidths) -> Rect {
    if let Some(hint) = &view.tucked {
        let line = strip_line(&view.heading, None, hint);
        return strip_rect(area, view.face.as_ref(), &line, false, widths);
    }
    let lines = tip_lines(area, view, widths);
    let picture = view.picture.is_some();
    let room = text_room(area, view.face.as_ref(), picture);
    // The heading (the close hint beside it, if it fits), the lines, and
    // the close hint's own row if it doesn't.
    let close_row = usize::from(!fits_beside(&view.heading, &view.close, room, widths));
    let rows = 1 + lines.len() + close_row;
    strip(area, height(view.face.as_ref(), picture, rows), false)
}

/// Where the box of lesson `view` goes: the strip against the top edge of
/// the map view, or its bottom edge if `at_bottom`. `widths` measure its
/// text, a key as its cap.
pub fn lesson_rect(view: &LessonView, at_bottom: bool, widths: &CellWidths) -> Rect {
    lesson_rect_in(MAP_VIEW, view, at_bottom, widths)
}

/// [`lesson_rect`] against `area`'s top or bottom edge ([`map_boxes`]).
pub fn lesson_rect_in(area: Rect, view: &LessonView, at_bottom: bool, widths: &CellWidths) -> Rect {
    if let Some(hint) = &view.tucked {
        let line = strip_line(&view.heading, Some(&view.progress), hint);
        return strip_rect(area, view.face.as_ref(), &line, at_bottom, widths);
    }
    let (lines, items) = lesson_rows(area, view, widths);
    let picture = view.picture.is_some();
    let room = text_room(area, view.face.as_ref(), picture);
    let progress = StyledText::from(view.progress.as_str());
    let count_row = usize::from(!fits_beside(&view.heading, &progress, room, widths));
    // The heading (the count beside it, if it fits), the lines, a blank
    // row, the checklist, and the count's own row if it doesn't fit.
    let rows = 1 + lines.len() + 1 + items.rows + count_row;
    strip(area, height(view.face.as_ref(), picture, rows), at_bottom)
}

/// The rows of `view`'s text, wrapped to fit beside the face.
fn lessons_end_lines(area: Rect, view: &LessonsEndView, widths: &CellWidths) -> Vec<StyledText> {
    wrapped(
        &view.lines,
        text_room(area, view.face.as_ref(), false),
        widths,
    )
}

/// Where the box at the end of the lessons goes: the strip against the
/// top edge of the map view, or its bottom edge if `at_bottom`.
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
    // The heading, the lines, a blank row, the answers.
    let rows = 1 + lines.len() + 1 + view.answers.len();
    strip(area, height(view.face.as_ref(), false, rows), at_bottom)
}

/// Paints a box at `rect` with `title` over its top border and `face` (if
/// the game has its portrait) at its left, from [`FACE_ROW`]. Returns the
/// column its text starts at: right of the face's place, if it has one.
fn paint_frame(
    ctx: &Ctx,
    rect: Rect,
    title: &str,
    face: Option<&FaceView>,
    buf: &mut GlyphBuffer,
) -> i32 {
    let face = face.map(|f| (f, FACE_CELLS, 0.0));
    paint_frame_at(ctx, (rect, 1.0), title, (face, FACE_ROW, GAP), buf)
}

/// [`paint_frame`] with the face (if any) in an area of its own size in
/// cells, faded by its `dim` (0 none, 1 gone): the guide's note on the
/// title (0842) has a smaller one. A box that fades in, `solid` of the
/// way, has its frame's pictures that solid ([`frames::paint_fading`]); the
/// caller dims its cells.
pub(crate) fn paint_frame_sized(
    ctx: &Ctx,
    at: (Rect, f32),
    title: &str,
    face: Option<(&FaceView, (i32, i32), f32)>,
    buf: &mut GlyphBuffer,
) -> i32 {
    paint_frame_at(ctx, at, title, (face, 1, MARGIN), buf)
}

/// A face to paint in a box: the view, its area in cells and how faded
/// it is (0 none, 1 gone).
type SizedFace<'a> = (&'a FaceView, (i32, i32), f32);

/// [`paint_frame_sized`] with the face from `face_row` rows under the
/// box's top and `face_gap` cells between it and the text.
fn paint_frame_at(
    ctx: &Ctx,
    (rect, solid): (Rect, f32),
    title: &str,
    (face, face_row, face_gap): (Option<SizedFace<'_>>, i32, i32),
    buf: &mut GlyphBuffer,
) -> i32 {
    paint_panel(ctx, (rect, solid), Some(title), buf);
    let x = rect.x + MARGIN;
    let Some((face, face_cells, dim)) = face else {
        return x;
    };
    if let Some(portrait) = ctx.game.content.portraits.get(&face.portrait) {
        let at = (x, rect.y + face_row);
        draw_portrait_in(buf, at, face_cells, portrait, &face.expression, dim, false);
    }
    x + face_cells.0 + face_gap
}

/// Paints the box's frame at `rect`, `solid` of the way faded in, with
/// `title` over its top border if it has one.
fn paint_panel(ctx: &Ctx, (rect, solid): (Rect, f32), title: Option<&str>, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(
        BoxStyle::Double,
        c(UiColor::Text),
        frames::bg(ctx, frames::PANEL),
    )
    .with_border(c(UiColor::PanelBorder))
    .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    frames::paint_fading(buf, rect, solid, |b| b.panel(rect, &look, title));
}

/// Where the picture goes in the box at `rect`: its top right, against
/// its right border, in [`PICTURE_PLACE`].
pub fn picture_place(rect: Rect) -> Rect {
    let x = rect.x + rect.w - 1 - PICTURE_PLACE.0;
    Rect::new(x, rect.y + 1, PICTURE_PLACE.0, PICTURE_PLACE.1)
}

/// Paints `picture`, if any, at the top right of the box at `rect`
/// (1321): the frame of the staged game, painted by the game's skins,
/// shown at half size (1518) as the frame's backdrop behind see-through
/// cells, so it is whole in [`PICTURE_PLACE`].
fn paint_picture(ctx: &Ctx, rect: Rect, picture: Option<&GlyphBuffer>, buf: &mut GlyphBuffer) {
    let Some(picture) = picture else {
        return;
    };
    let place = picture_place(rect);
    let see_through = Cell::see_through(' ', ctx.palette.get(UiColor::Text));
    buf.fill_rect(place, see_through);
    let scene = Rc::new(picture.clone());
    buf.set_backdrop_scaled(scene, place, (0.0, 0.0), BackdropScale::Half);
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

/// Paints `end` dimmed on the heading's row at `y`, right-aligned in the
/// text's `room` from `x`, if it fits beside `heading`; else on the box's
/// last row inside `rect`, at `x`.
fn paint_end(
    ctx: &Ctx,
    (x, y, room): (i32, i32, usize),
    (heading, end): (&str, &StyledText),
    rect: Rect,
    buf: &mut GlyphBuffer,
) {
    let widths = frame_widths(ctx);
    let (dim, bg) = (
        ctx.palette.get(UiColor::TextDim),
        frames::bg(ctx, frames::PANEL),
    );
    let colors = ctx.palette.text_colors_on(dim, bg);
    if fits_beside(heading, end, room, &widths) {
        let at = x + cells(room) - cells(end.width(&widths));
        buf.print_styled(at, y, end, colors);
    } else {
        buf.print_styled(x, rect.y + rect.h - 2, end, colors);
    }
}

/// Paints `view`'s box.
pub fn paint(ctx: &Ctx, view: &TipView, buf: &mut GlyphBuffer) {
    let widths = frame_widths(ctx);
    let area = map_boxes(ctx);
    let rect = rect_in(area, view, &widths);
    if let Some(hint) = &view.tucked {
        let line = strip_line(&view.heading, None, hint);
        let text = (view.heading.as_str(), &line);
        return paint_strip(ctx, rect, view.face.as_ref(), text, buf);
    }
    let x = paint_frame(ctx, rect, &view.title, view.face.as_ref(), buf);
    paint_picture(ctx, rect, view.picture.as_ref(), buf);
    let lines = tip_lines(area, view, &widths);
    paint_text(ctx, (x, rect.y + 1), &view.heading, &lines, buf);
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let head = (view.heading.as_str(), &view.close);
    paint_end(ctx, (x, rect.y + 1, room), head, rect, buf);
}

/// Paints lesson `view`'s box, against the map view's bottom edge if
/// `at_bottom`, else its top edge.
pub fn paint_lesson(ctx: &Ctx, view: &LessonView, at_bottom: bool, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let widths = frame_widths(ctx);
    let area = map_boxes(ctx);
    let rect = lesson_rect_in(area, view, at_bottom, &widths);
    if let Some(hint) = &view.tucked {
        let line = strip_line(&view.heading, Some(&view.progress), hint);
        let text = (view.heading.as_str(), &line);
        return paint_strip(ctx, rect, view.face.as_ref(), text, buf);
    }
    let x = paint_frame(ctx, rect, &view.title, view.face.as_ref(), buf);
    paint_picture(ctx, rect, view.picture.as_ref(), buf);
    let (lines, checklist) = lesson_rows(area, view, &widths);
    // The checklist starts after a blank row.
    let top = paint_text(ctx, (x, rect.y + 1), &view.heading, &lines, buf) + 2;
    for (item, (dx, dy, rows)) in view.items.iter().zip(&checklist.items) {
        let (mark, label) = if item.done {
            (c(UiColor::HpHigh), c(UiColor::TextDim))
        } else {
            (c(UiColor::Text), c(UiColor::Text))
        };
        let glyphs: String = MARKS[usize::from(item.done)].iter().collect();
        let (ix, iy) = (x + dx, top + dy);
        buf.print(ix, iy, &glyphs, mark, bg);
        for (i, row) in rows.iter().enumerate() {
            let colors = ctx.palette.text_colors_on(label, bg);
            buf.print_styled(ix + MARK_CELLS, iy + cells(i), row, colors);
        }
    }
    let room = text_room(area, view.face.as_ref(), view.picture.is_some());
    let progress = StyledText::from(view.progress.as_str());
    let head = (view.heading.as_str(), &progress);
    paint_end(ctx, (x, rect.y + 1, room), head, rect, buf);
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
    let mut y = paint_text(ctx, (x, rect.y + 1), &view.heading, &lines, buf) + 1;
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
            tucked: None,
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

    /// Ticket 1518: a tip is a strip across the map view against its top,
    /// the heading on its first row with the close hint right-aligned, the
    /// lines under it.
    #[test]
    fn a_tip_is_a_strip_across_the_map_at_its_top() {
        let cx = ctx();
        let buf = painted(&cx, &view(false, &"T".repeat(20), &["a", "bb"]));
        let (x, y, w, h) = (MAP_VIEW.x, MAP_VIEW.y, MAP_VIEW.w, 2 + 3);
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(x, y), Some('╔'));
        assert_eq!(glyph(x + w - 1, y), Some('╗'));
        assert_eq!(glyph(x, y + h - 1), Some('╚'));
        assert_eq!(glyph(x, y + h), Some(' '));
        assert_eq!(glyph(x + 2, y + 1), Some('H'));
        assert_eq!(glyph(x + 2, y + 2), Some('a'));
        assert_eq!(glyph(x + 3, y + 3), Some('b'));
        // The close hint at the right end of the heading's row, dimmed.
        assert_eq!(glyph(x + w - 3, y + 1), Some('x'));
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        assert_eq!(fg(x + w - 3, y + 1), Some(cx.palette.get(UiColor::TextDim)));
        // The heading is highlighted, the lines are not.
        assert_eq!(
            fg(x + 2, y + 1),
            Some(cx.palette.get(UiColor::TextHighlight))
        );
        assert_eq!(fg(x + 2, y + 2), Some(cx.palette.get(UiColor::Text)));
        assert_eq!(buf.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
        // A close hint too long to share the heading's row takes the last.
        let mut long = view(false, "T", &["a"]);
        long.close = "c"
            .repeat(usize::try_from(MAP_VIEW.w).unwrap())
            .as_str()
            .into();
        long.heading = "H".into();
        assert_eq!(rect(&long, &N).h, 2 + 3);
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
            tucked: None,
        }
    }

    /// Tickets 0456 and 1518: the lesson's box is a strip: the heading
    /// with the count at its right, the text, a blank row and the
    /// checklist, two items to a row when they fit; against the map's
    /// top edge, or its bottom one.
    #[test]
    fn the_lesson_box_holds_its_rows_at_the_top_or_the_bottom() {
        for (lines, items) in [(1, 3), (2, 1), (2, 6), (1, 1)] {
            let top = lesson_rect(&lesson(lines, items), false, &N);
            let h = i32::try_from(lines + items.div_ceil(2) + 4).unwrap();
            assert_eq!((top.y, top.h), (MAP_VIEW.y, h), "{lines} {items}");
            assert_eq!((top.x, top.w), (MAP_VIEW.x, MAP_VIEW.w));
            let bottom = lesson_rect(&lesson(lines, items), true, &N);
            assert_eq!(bottom.y + bottom.h, MAP_VIEW.y + MAP_VIEW.h);
            assert_eq!((bottom.x, bottom.w, bottom.h), (top.x, top.w, top.h));
        }
        // Painted: the items under the text, two to a row, the count on
        // the heading's row.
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
        // The cells inside the borders and margins.
        let inside = MAP_VIEW.w - 4;
        let gap = usize::try_from(inside - 4 - 11).unwrap();
        let head = format!("Head{}1 of 3 done", " ".repeat(gap));
        // The second column starts after the first's widest item
        // ("[x] xxx") and a gap.
        assert_eq!(rows, [&head, "text", "", "[x] x    [ ] xx", "[x] xxx"]);
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        assert_eq!(fg(r.x + 3, r.y + 4), Some(c.palette.get(UiColor::HpHigh)));
        assert_eq!(fg(r.x + 6, r.y + 4), Some(c.palette.get(UiColor::TextDim)));
        assert_eq!(fg(r.x + 15, r.y + 4), Some(c.palette.get(UiColor::Text)));
        assert_eq!(
            fg(r.x + inside, r.y + 1),
            Some(c.palette.get(UiColor::TextDim))
        );
    }

    /// Ticket 1518: items too wide for two to a row take a row each.
    #[test]
    fn items_too_wide_for_two_columns_take_one() {
        let mut v = lesson(1, 2);
        // 4 + n + 2 + 4 + n cells: over those inside the borders and
        // margins.
        let inside = MAP_VIEW.w - 4;
        let n = usize::try_from((inside - 10) / 2 + 1).unwrap();
        v.items[0].label = "a".repeat(n).as_str().into();
        v.items[1].label = "b".repeat(n).as_str().into();
        let r = lesson_rect(&v, false, &N);
        assert_eq!(r.h, 2 + 1 + 1 + 1 + 2);
        let c = ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &v, false, &mut buf);
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(r.x + 6, r.y + 4), Some('a'));
        assert_eq!(glyph(r.x + 6, r.y + 5), Some('b'));
    }

    /// Ticket 1518 ("align the columns for the key icons", Nick): in each
    /// column the keys the labels end in start on one column; a label
    /// without one at its end is left as it is.
    #[test]
    fn the_keys_of_each_column_line_up() {
        let item = |text: &str, key: &str| {
            let mut label = StyledText::from(text);
            label.push_key(key);
            label
        };
        let labels = [
            item("Move it up: ", "U"),
            item("Move it down: ", "D"),
            item("Move it left: ", "L"),
            item("Move it right: ", "R"),
            StyledText::from("No key at its end"),
        ];
        let refs: Vec<&StyledText> = labels.iter().collect();
        let list = Checklist::new(&refs, 66, &N);
        // Two columns, three rows.
        assert_eq!(list.rows, 3);
        let key_x = |i: usize| -> i32 {
            let (x, _, rows) = &list.items[i];
            let head = rows[0].spans()[0].text.len();
            x + cells(head)
        };
        // Left column (up, left): after "Move it left: "; right column
        // (down, right): after "Move it right: ".
        assert_eq!(key_x(0), key_x(2));
        assert_eq!(key_x(0), cells("Move it left: ".len()));
        assert_eq!(key_x(1), key_x(3));
        assert_eq!(list.items[1].0 + cells("Move it right: ".len()), key_x(3));
        assert_eq!(list.items[4].2[0].plain(), "No key at its end");
        // In one column (too little room for two), the keys still line up.
        let one = Checklist::new(&refs, 30, &N);
        assert_eq!(one.rows, 5);
        let at = |i: usize| one.items[i].2[0].spans()[0].text.len();
        assert!((0..4).all(|i| at(i) == "Move it right: ".len()));
    }

    /// Ticket 1518: a count or close hint shares the heading's row only
    /// when the heading, a two-cell gap and it fit the room exactly.
    #[test]
    fn the_end_fits_beside_the_heading_by_its_width_and_a_gap() {
        let end = StyledText::from("abc");
        assert!(fits_beside("Head", &end, 9, &N));
        assert!(!fits_beside("Head", &end, 8, &N));
        assert!(fits_beside("Hd", &StyledText::from("x"), 5, &N));
        assert!(!fits_beside("Hd", &StyledText::from("x"), 4, &N));
    }

    /// Ticket 1518: a label that is only a key, or that doesn't end in
    /// one, has no key to line up.
    #[test]
    fn only_a_label_with_text_before_its_last_key_lines_up() {
        let mut key_only = StyledText::new();
        key_only.push_key("F");
        assert!(ends_in_key(&key_only).is_none());
        assert!(ends_in_key(&StyledText::from("plain")).is_none());
        let mut ends = StyledText::from("Pick: ");
        ends.push_key("F");
        let (head, key) = ends_in_key(&ends).expect("a key at its end");
        assert_eq!((head.plain().as_str(), key.text.as_str()), ("Pick: ", "F"));
        assert_eq!(key_padded(&key_only, 9, &N), key_only);
    }

    /// Ticket 1518: a count too wide to share the heading's row takes the
    /// box's last row, at the bottom of the map too.
    #[test]
    fn a_count_too_wide_for_the_heading_takes_the_last_row() {
        let mut v = lesson(1, 2);
        // The heading 6 cells short of those inside the borders and
        // margins, and the count's 11: over them.
        v.heading = "H".repeat(usize::try_from(MAP_VIEW.w - 4 - 6).unwrap());
        let beside = lesson_rect(&lesson(1, 2), true, &N);
        let r = lesson_rect(&v, true, &N);
        assert_eq!(r.h, beside.h + 1);
        assert_eq!(r.y + r.h, MAP_VIEW.y + MAP_VIEW.h);
        let c = ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &v, true, &mut buf);
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(r.x + 2, r.y + r.h - 2), Some('1'));
        assert_eq!(glyph(r.x + 2, r.y + r.h - 3), Some('['));
    }

    /// Tickets 0465 and 1518: the box at the end of the lessons is a strip:
    /// the heading, the text, a blank row and the answers; against the
    /// map's top edge, or its bottom one; the mark on the answer the
    /// cursor is on.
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
        assert_eq!((top.y, top.h), (MAP_VIEW.y, 2 + 7));
        assert_eq!((top.x, top.w), (MAP_VIEW.x, MAP_VIEW.w));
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
        assert_eq!(rows, ["Head", "one", "two", "", "    a", ">   bb", &long]);
        let fg = |x, y| buf.get(x, y).map(|c| c.fg);
        let highlight = Some(c.palette.get(UiColor::TextHighlight));
        assert_eq!(fg(top.x + 6, top.y + 6), highlight);
        assert_eq!(fg(top.x + 6, top.y + 5), Some(c.palette.get(UiColor::Text)));
    }

    /// Ticket 1518: the face is on the left at the bust's own size, 64 ×
    /// 64 pixels, from the box's third row; the text beside it a cell on.
    #[test]
    fn the_face_is_on_the_left_at_64_pixels_and_the_text_beside_it() {
        let c = with_guide();
        let v = view(true, "Guide", &["a"]);
        let buf = painted(&c, &v);
        let r = rect(&v, &N);
        // As tall as the face from its row, and the bottom border.
        assert_eq!((r.w, r.h), (MAP_VIEW.w, 2 + 4 + 1));
        let sprites = buf.sprites();
        assert_eq!(sprites.len(), 1);
        let face = &sprites[0];
        assert_eq!(face.image.path(), "portraits/test_lord/happy.png");
        let (px, py) = (8, 16);
        assert_eq!(face.dest, Rect::new((r.x + 2) * px, (r.y + 2) * py, 64, 64));
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        let text = r.x + 2 + 8 + 1;
        assert_eq!(glyph(text, r.y + 1), Some('H'));
        assert_eq!(glyph(text, r.y + 2), Some('a'));
        assert_eq!(glyph(r.x + r.w - 3, r.y + 1), Some('x'));
        // Without the portrait the face's place stays empty.
        let buf = painted(&ctx(), &v);
        assert_eq!(buf.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
    }

    /// Ticket 1517: a tip put away is one strip at the map's top left, as
    /// wide as its line: her head at 1×, the 64×64 bust's top 48 pixels
    /// (ears to chin) in three rows under the top border, and on the
    /// middle row the heading highlighted, then the hint dimmed. No title,
    /// no picture, no lines.
    #[test]
    fn a_tip_put_away_is_one_strip_at_the_left_with_her_head() {
        let mut c = with_guide();
        let guide = c.game.content.portraits.get_mut("guide").unwrap();
        let smile = guide.get("smile").unwrap().clone();
        let size = shuyi_assets::image::ImageInfo::new(64, 64);
        guide.pictures.retain(|p| p.name != "smile");
        guide.pictures.push(trpg_content::portrait::Expression::new(
            "smile",
            smile.image,
            size,
        ));
        let mut v = view(true, "Guide", &["a", "b", "c"]);
        v.picture = Some(picture());
        v.tucked = Some("v show".into());
        let r = rect(&v, &N);
        // "Head  v show": 12 cells; the margins, the head and its gap.
        assert_eq!(
            r,
            Rect::new(MAP_VIEW.x, MAP_VIEW.y, 2 + 8 + 1 + 12 + 2, 2 + 3)
        );
        let buf = painted(&c, &v);
        let sprites = buf.sprites();
        assert_eq!(sprites.len(), 1, "her head, no picture");
        let (px, py) = (8, 16);
        assert_eq!(sprites[0].src, Rect::new(0, 0, 64, 48));
        assert_eq!(
            sprites[0].dest,
            Rect::new((r.x + 2) * px, (r.y + 1) * py, 64, 48)
        );
        assert!(buf.backdrop().is_none());
        let row: String = (r.x..r.x + r.w)
            .map(|x| buf.get(x, r.y + 2).map_or(' ', |c| c.glyph))
            .collect();
        assert_eq!(row, "║          Head  v show ║");
        let fg = |x| buf.get(x, r.y + 2).map(|c| c.fg);
        let text = r.x + 2 + 8 + 1;
        assert_eq!(fg(text), Some(c.palette.get(UiColor::TextHighlight)));
        assert_eq!(fg(text + 6), Some(c.palette.get(UiColor::TextDim)));
        // Without her portrait: the line alone, a row tall.
        let faceless = TipView {
            face: None,
            ..v.clone()
        };
        let r = rect(&faceless, &N);
        assert_eq!(r, Rect::new(MAP_VIEW.x, MAP_VIEW.y, 2 + 12 + 2, 3));
    }

    /// Ticket 1517: a lesson put away says its count between the heading
    /// and the hint, against the map's top edge, or its bottom one when
    /// moved out of the cursor's way.
    #[test]
    fn a_lesson_put_away_is_a_strip_with_its_count_at_the_top_or_the_bottom() {
        let mut v = lesson(2, 4);
        v.tucked = Some("v show".into());
        // "Head  1 of 3 done  v show": 25 cells.
        let w = 2 + 25 + 2;
        let top = lesson_rect(&v, false, &N);
        assert_eq!(top, Rect::new(MAP_VIEW.x, MAP_VIEW.y, w, 3));
        let bottom = lesson_rect(&v, true, &N);
        assert_eq!(
            bottom,
            Rect::new(MAP_VIEW.x, MAP_VIEW.y + MAP_VIEW.h - 3, w, 3)
        );
        let c = ctx();
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &v, true, &mut buf);
        let row: String = (bottom.x + 2..bottom.x + w - 2)
            .map(|x| buf.get(x, bottom.y + 1).map_or(' ', |c| c.glyph))
            .collect();
        assert_eq!(row, "Head  1 of 3 done  v show");
        // Nothing of the box whole under it: the row above is the map's.
        assert_eq!(buf.get(bottom.x, bottom.y - 1).map(|c| c.glyph), Some(' '));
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

    /// Tickets 1321 and 1518: the picture is at the box's top right
    /// against its right border, at half size: its 22 × 12 cells (1459)
    /// are the frame's backdrop behind 11 × 6 see-through cells. The text
    /// is between it and the face.
    #[test]
    fn the_picture_is_at_the_top_right_at_half_size() {
        assert_eq!(PICTURE_CELLS, (22, 12));
        assert_eq!(PICTURE_PLACE, (11, 6));
        let c = with_guide();
        let plain = view(true, "Guide", &["a"]);
        let pictured = TipView {
            picture: Some(picture()),
            ..plain.clone()
        };
        let r = rect(&pictured, &N);
        // Taller than the face: as tall as the picture and the borders.
        assert_eq!((r.w, r.h), (MAP_VIEW.w, 6 + 2));
        let buf = painted(&c, &pictured);
        let place = Rect::new(r.x + r.w - 1 - 11, r.y + 1, 11, 6);
        assert_eq!(picture_place(r), place);
        let backdrop = buf.backdrop().expect("the picture as the backdrop");
        assert_eq!(backdrop.clip(), place);
        assert_eq!(backdrop.scale(), BackdropScale::Half);
        assert_eq!(backdrop.origin_px(), (0.0, 0.0));
        assert_eq!(backdrop.scene(), &picture());
        let see_through = |x, y| buf.get(x, y).is_some_and(|c| c.see_through);
        for (dx, dy) in [(0, 0), (10, 0), (0, 5), (10, 5)] {
            assert!(see_through(place.x + dx, place.y + dy), "{dx} {dy}");
        }
        assert!(!see_through(place.x - 1, place.y));
        assert!(!see_through(place.x, place.y + 6));
        // The face on the left, the text between.
        let glyph = |x, y| buf.get(x, y).map(|c| c.glyph);
        assert_eq!(glyph(r.x + 11, r.y + 1), Some('H'));
        assert_eq!(glyph(r.x + 11, r.y + 2), Some('a'));
        assert_eq!(buf.sprites().len(), 1, "the face");
        // A lesson's box the same, its checklist beside the picture.
        let mut boxed = lesson(1, 2);
        let plain = lesson_rect(&boxed, false, &N);
        boxed.picture = Some(picture());
        let r = lesson_rect(&boxed, false, &N);
        assert_eq!(r.h, plain.h.max(6 + 2));
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&c, &boxed, false, &mut buf);
        let backdrop = buf.backdrop().expect("the lesson's picture");
        assert_eq!(backdrop.clip(), picture_place(r));
        assert_eq!(buf.get(r.x + 2, r.y + 1).map(|c| c.glyph), Some('H'));
        // Without a face, a box of one line is as tall as the picture and
        // its borders, as with the face.
        let faceless = TipView {
            picture: Some(picture()),
            ..view(false, "Guide", &["a"])
        };
        assert_eq!(rect(&view(false, "Guide", &["a"]), &N).h, 2 + 2);
        assert_eq!(rect(&faceless, &N).h, 6 + 2);
    }

    /// Tickets 1459 and 1518: the picture's sprites (a frame of the staged
    /// game in the picture look: its tiles and units) go with it into the
    /// backdrop, so they show at half size in its place; the frame's own
    /// sprites are only the face.
    #[test]
    fn the_pictures_sprites_go_with_it_into_the_backdrop() {
        use shuyi_ui::frame::{Layer, Sprite};
        let c = with_guide();
        let (cols, rows) = PICTURE_CELLS;
        // Any image will do: the face's.
        let face = painted(&c, &view(true, "Guide", &["a"])).sprites();
        let image = face.first().expect("the face").image;
        let mut staged = picture();
        let (pw, ph) = (cols * 8, rows * 16);
        for (x, y) in [(0, 0), (pw - 32, 0), (0, ph - 32), (pw - 32, ph - 32)] {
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
        let buf = painted(&c, &tip);
        assert_eq!(buf.sprites().len(), 1, "the face");
        let scene = buf.backdrop().expect("the picture").scene();
        assert_eq!(scene.sprites().len(), 4);
    }

    /// Tickets 1321 and 1518: beside the face and the picture a line
    /// longer than the room left wraps in it (the map view less 24
    /// cells), and the box stays over the map view, its text a cell clear
    /// of the picture.
    #[test]
    fn beside_the_face_and_the_picture_a_long_line_wraps_in_the_room_left() {
        let room = usize::try_from(MAP_VIEW.w - 24).unwrap();
        let mut v = view(true, "Guide", &[&"word ".repeat(room / 5 + 2)]);
        v.picture = Some(picture());
        let r = rect(&v, &N);
        assert!(r.x >= MAP_VIEW.x && r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w);
        assert_eq!(text_room(MAP_VIEW, v.face.as_ref(), true), room);
        let rows = tip_lines(MAP_VIEW, &v, &N);
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|l| l.width(&N) <= room), "{rows:?}");
        let text_end = r.x + 2 + 8 + 1 + i32::try_from(room).unwrap();
        assert_eq!(text_end + 1, picture_place(r).x);
    }

    /// Tickets 0459 and 1518: beside the face a 60-character line (the
    /// longest a tip has) fits, and the box stays over the map view, clear
    /// of the side panel.
    #[test]
    fn sixty_character_lines_beside_the_face_stay_over_the_map() {
        let c = with_guide();
        let line = "word ".repeat(12).trim_end().to_owned();
        assert_eq!(line.len(), trpg_content::tip::MAX_LINE_CHARS - 1);
        let line = format!("{line}.");
        let v = view(true, "Guide", &[&line, "Short."]);
        let r = rect(&v, &N);
        assert_eq!((r.x, r.w), (MAP_VIEW.x, MAP_VIEW.w));
        assert!(r.y + r.h <= MAP_VIEW.y + MAP_VIEW.h, "{r:?}");
        // The text as written in the 71 cells beside the face: the line,
        // then the next; as tall as the face from its row.
        assert_eq!(r.h, 2 + 4 + 1);
        let buf = painted(&c, &v);
        let row = |y: i32| -> String {
            (r.x + 11..r.x + r.w - 2)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        assert_eq!(row(r.y + 2), line);
        assert_eq!(row(r.y + 3), "Short.");
        assert_eq!(row(r.y + 4), "");
        // Without the face the same line fits on one row.
        let r = rect(&view(false, "Guide", &[&line]), &N);
        assert_eq!(r.h, 2 + 2);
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
        // As many items as the first row holds after the mark, and three
        // and an end more.
        let room = text_room(MAP_VIEW, v.face.as_ref(), false);
        let first = (room - 4 + 1) / 5;
        let label = format!("{} end", "item ".repeat(first + 3).trim_end());
        v.items[0].label = label.as_str().into();
        let r = lesson_rect(&v, false, &N);
        assert!(r.x + r.w <= MAP_VIEW.x + MAP_VIEW.w, "{r:?}");
        // The heading, the line, a blank row and the item's two rows; as
        // tall as the face from its row.
        assert_eq!(r.h, 2 + 5);
        let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
        paint_lesson(&with_guide(), &v, false, &mut buf);
        let row = |y: i32| -> String {
            (r.x + 11..r.x + r.w - 2)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        assert_eq!(
            row(r.y + 4),
            format!("[x] {}", "item ".repeat(first).trim_end())
        );
        assert_eq!(row(r.y + 5), "    item item item end");
    }

    /// Ticket 0459: every tip and lesson the game has, its keys named,
    /// stays over the map view beside the face, with its picture or not
    /// (1321); a lesson's box is a slim strip, at most a third of the map
    /// (1518).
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
            let mut v = LessonView::new(&c, lesson, &[], &[], trpg_core::Pos::new(0, 0));
            v.face = face();
            for picture in [None, Some(picture())] {
                v.picture = picture;
                for at_bottom in [false, true] {
                    let r = lesson_rect(&v, at_bottom, &fw);
                    assert!(inside(r), "{}: {r:?}", lesson.id);
                }
                // A slim strip (1518): at most a third of the map, in
                // the picture look's narrower room too.
                let framed = crate::screens::battle::layout::MAP_BOXES_FRAMED;
                for area in [MAP_VIEW, framed] {
                    let r = lesson_rect_in(area, &v, false, &fw);
                    assert!(r.h <= MAP_VIEW.h / 3, "{}: {r:?}", lesson.id);
                }
            }
            // Put away (1517): its line fits the strip, in both rooms.
            let hint = c.text_styled("battle.hint.guide_back", &[]);
            let line = strip_line(&v.heading, Some(&v.progress), &hint);
            assert!(strip_fits(&line, &fw), "{}: {}", lesson.id, line.plain());
        }
        for tip in &c.game.content.tips.tips {
            let v = TipView::new(&c, tip);
            let hint = c.text_styled("battle.hint.guide_back", &[]);
            let line = strip_line(&v.heading, None, &hint);
            assert!(
                strip_fits(&line, &fw),
                "{:?}: {}",
                tip.trigger,
                line.plain()
            );
        }
    }

    /// Whether a box put away with `line` (as `widths` measure it) and
    /// her head fits the map view and the picture look's narrower room
    /// unclipped (1517).
    fn strip_fits(line: &StyledText, widths: &CellWidths) -> bool {
        let w = MARGIN + FACE_CELLS.0 + GAP + cells(line.width(widths)) + MARGIN;
        let framed = crate::screens::battle::layout::MAP_BOXES_FRAMED;
        w <= MAP_VIEW.w && w <= framed.w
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
            let over_help = MAP_VIEW.y + MAP_VIEW.h - 1;
            assert_eq!(edge, if at_bottom { over_help } else { 1 });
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
