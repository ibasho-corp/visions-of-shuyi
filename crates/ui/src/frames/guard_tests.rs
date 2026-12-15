//! The guard of ticket 1460 (`docs/design/look-and-feel.md`, *Windows
//! (the picture look)*): in the picture look, every window's frame and
//! title plate lie whole on the screen, and two windows shown side by side
//! never overlap their frames; a window opened over others ([`Over`]) may
//! cover them.
//!
//! [`check`] finds the frames in a painted buffer from their sprite items
//! (each frame's four corners, by the picture's corners they show, as
//! [`assert_framed`](super::tests::assert_framed) reads them) and the
//! title plates (`ui/plate.png`), and lists what breaks the rule:
//!
//! - a frame or a plate past the screen's edge (a frame at the edge is
//!   pulled in whole by the engine, which is fine; a plate is not);
//! - a frame whose outline isn't whole: something painted after it (a bar,
//!   a window beside it) cut it;
//! - a frame or a plate over another frame's band (the frame less the
//!   window's inside): two windows' frames overlap, or a box inside a
//!   window touches the window's own frame.
//!
//! The console is the same 114 × 32 cells at every window size (the Steam
//! Deck's 1280 × 800 shows it × 1.40), so what holds at 912 × 512 holds
//! there: the check reads console pixels.

use crate::prelude::*;

use crate::glyph_buffer::{GlyphBuffer, PxRect, Rect, Sprite};
use trpg_content::frames::UiFrames;

/// A window opened over others, which may cover their frames: each with
/// the reason it does.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum Over {
    /// A question asked over the screen it asks about (the battle's, the
    /// save screen's, the shop's): it waits for the answer, so nothing
    /// under it is read.
    Question,
    /// The shop's sale box opens over its list, as the list's own step.
    SaleBox,
    /// Lead select's box for the lead's name opens over the two portraits
    /// it was chosen from, while the name is typed.
    NameEntry,
    /// Unit info covers the map and the side panel while it is open.
    UnitInfo,
}

/// A frame found in a buffer.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    /// Its picture's path.
    pub image: &'static str,
    /// The console pixels its corners and edges span (the window widened
    /// by the frame's outset, pulled in at the screen's edge).
    pub outer: PxRect,
    /// The window's inside, where the frame never lies.
    pub hole: PxRect,
    /// Its sprite items.
    pub pieces: Vec<Sprite>,
}

/// The cells `w` in console pixels.
fn px(buf: &GlyphBuffer, w: Rect) -> PxRect {
    let (cw, ch) = buf.spec().cell_px();
    PxRect::new(w.x * cw, w.y * ch, w.w * cw, w.h * ch)
}

/// Whether `a` and `b` share a pixel.
fn meet(a: &PxRect, b: &PxRect) -> bool {
    a.intersect(b).is_some_and(|r| r.w > 0 && r.h > 0)
}

/// Whether `inner` lies inside `outer`.
fn inside(inner: &PxRect, outer: &PxRect) -> bool {
    outer.intersect(inner) == Some(*inner)
}

/// The rectangles the frames of one picture span among `of` (its sprites,
/// `r` the picture's place in its image): each frame's four corners, by
/// the corners of the picture they show, joined by its edges.
fn outers(of: &[Sprite], r: PxRect) -> Vec<PxRect> {
    // A corner: the piece of the picture at its (left, top) corner.
    let corner = |s: &Sprite, left: bool, top: bool| {
        let x = if left {
            s.src.x == r.x
        } else {
            s.src.x + s.src.w == r.x + r.w
        };
        let y = if top {
            s.src.y == r.y
        } else {
            s.src.y + s.src.h == r.y + r.h
        };
        x && y
    };
    // The corner (left, top) whose outer corner is at (x, y).
    let at = |left: bool, top: bool, x: i32, y: i32| {
        of.iter().find(|s| {
            corner(s, left, top)
                && if left { s.dest.x } else { s.dest.x + s.dest.w } == x
                && if top { s.dest.y } else { s.dest.y + s.dest.h } == y
        })
    };
    // Two corners of one side meet, or one edge piece spans the room
    // between them: the corners are one frame's.
    let joined = |a: Rect, b: Rect, across: bool| {
        let (from, to) = if across {
            (a.x + a.w, b.x)
        } else {
            (a.y + a.h, b.y)
        };
        from == to
            || of.iter().any(|s| {
                let (start, end, line) = if across {
                    (s.dest.x, s.dest.x + s.dest.w, s.dest.y == a.y)
                } else {
                    (s.dest.y, s.dest.y + s.dest.h, s.dest.x == a.x)
                };
                line && start == from && end == to
            })
    };
    let mut tops: Vec<(i32, i32)> = of
        .iter()
        .filter(|s| corner(s, true, true))
        .map(|s| (s.dest.x, s.dest.y))
        .collect();
    tops.sort_unstable();
    tops.dedup();
    let mut found = Vec::new();
    for (x0, y0) in tops {
        let Some(tl) = at(true, true, x0, y0) else {
            continue;
        };
        let far = of
            .iter()
            .filter(|s| corner(s, false, false))
            .map(|s| (s.dest.x + s.dest.w, s.dest.y + s.dest.h))
            .filter(|&(x1, y1)| x1 > x0 && y1 > y0)
            .filter(|&(x1, y1)| {
                let (Some(tr), Some(bl), Some(br)) = (
                    at(false, true, x1, y0),
                    at(true, false, x0, y1),
                    at(false, false, x1, y1),
                ) else {
                    return false;
                };
                joined(tl.dest, tr.dest, true)
                    && joined(tl.dest, bl.dest, false)
                    && joined(bl.dest, br.dest, true)
                    && joined(tr.dest, br.dest, false)
            })
            .min_by_key(|&(x1, y1)| (x1 - x0) * (y1 - y0));
        if let Some((x1, y1)) = far {
            found.push(PxRect::new(x0, y0, x1 - x0, y1 - y0));
        }
    }
    found
}

/// The frames in `buf` that wear one of `ui`'s frames.
pub(crate) fn frames_in(buf: &GlyphBuffer, ui: &UiFrames) -> Vec<Found> {
    let (cw, ch) = buf.spec().cell_px();
    let bounds = buf.pixel_bounds();
    let sprites = buf.sprites();
    let mut found = Vec::new();
    for frame in ui.frames.values() {
        let pic = frame.slice.picture;
        let of: Vec<Sprite> = sprites
            .iter()
            .copied()
            .filter(|s| s.image == pic.image)
            .collect();
        let out = i32::from(frame.outset);
        let mut mine: Vec<Found> = outers(&of, pic.rect.into())
            .into_iter()
            .map(|outer| {
                // The window: the frame less its outset, but at an edge the
                // engine pulled it in to, where the window meets the edge.
                let side = |at: i32, edge: i32, toward: i32| {
                    if at == edge { at } else { at + toward * out }
                };
                let wx0 = side(outer.x, bounds.x, 1);
                let wy0 = side(outer.y, bounds.y, 1);
                let wx1 = side(outer.x + outer.w, bounds.x + bounds.w, -1);
                let wy1 = side(outer.y + outer.h, bounds.y + bounds.h, -1);
                let hole = PxRect::new(wx0 + cw, wy0 + ch, wx1 - wx0 - 2 * cw, wy1 - wy0 - 2 * ch);
                Found {
                    image: pic.image.path(),
                    outer,
                    hole,
                    pieces: Vec::new(),
                }
            })
            .collect();
        // Each piece to the smallest frame that holds it (a box inside a
        // window of the same picture holds its own).
        for s in of {
            let home = mine
                .iter_mut()
                .filter(|f| inside(&s.dest, &f.outer))
                .min_by_key(|f| f.outer.w * f.outer.h);
            if let Some(f) = home {
                f.pieces.push(s);
            }
        }
        found.extend(mine);
    }
    found
}

/// The title plates in `buf`: each run of `ui/plate.png` pieces side by
/// side on one row, as the rectangle they span, with its sprite items.
pub(crate) fn plates_in(buf: &GlyphBuffer) -> Vec<(PxRect, Vec<Sprite>)> {
    let mut pieces: Vec<Sprite> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == "ui/plate.png")
        .collect();
    pieces.sort_by_key(|s| (s.dest.y, s.dest.x));
    let mut plates: Vec<(PxRect, Vec<Sprite>)> = Vec::new();
    for s in pieces {
        match plates.last_mut() {
            Some((r, of)) if r.y == s.dest.y && r.x + r.w >= s.dest.x && r.x <= s.dest.x => {
                let right = (r.x + r.w).max(s.dest.x + s.dest.w);
                r.w = right - r.x;
                of.push(s);
            }
            _ => plates.push((s.dest, vec![s])),
        }
    }
    plates
}

/// The pixels of `r`.
fn area(r: &PxRect) -> i64 {
    i64::from(r.w.max(0)) * i64::from(r.h.max(0))
}

/// Whether the sprites `of`, cut by what was painted after them (their
/// clips never overlap), show all of `need`.
fn shows(of: &[Sprite], need: &PxRect) -> bool {
    let seen: i64 = of
        .iter()
        .filter_map(|s| s.clip.intersect(need))
        .map(|r| area(&r))
        .sum();
    seen >= area(need)
}

/// The pixels of the line `line` (one pixel tall or wide) that none of
/// `clips` covers.
fn uncovered(line: PxRect, clips: &[PxRect]) -> Vec<PxRect> {
    let along_x = line.h == 1;
    let mut spans: Vec<(i32, i32)> = clips
        .iter()
        .filter_map(|c| c.intersect(&line))
        .filter(|c| c.w > 0 && c.h > 0)
        .map(|c| {
            if along_x {
                (c.x, c.x + c.w)
            } else {
                (c.y, c.y + c.h)
            }
        })
        .collect();
    spans.sort_unstable();
    let (start, end) = if along_x {
        (line.x, line.x + line.w)
    } else {
        (line.y, line.y + line.h)
    };
    let mut gaps = Vec::new();
    let mut at = start;
    for (a, b) in spans {
        if a > at {
            gaps.push((at, a));
        }
        at = at.max(b);
    }
    if at < end {
        gaps.push((at, end));
    }
    gaps.into_iter()
        .map(|(a, b)| {
            if along_x {
                PxRect::new(a, line.y, b - a, 1)
            } else {
                PxRect::new(line.x, a, 1, b - a)
            }
        })
        .collect()
}

/// What breaks the rule in `buf`, painted with the frames `ui`: one line
/// each. `over` names the windows opened over others, each by cells
/// inside it (the smallest frame round them): what they cover or cut is
/// theirs to.
pub(crate) fn problems(buf: &GlyphBuffer, ui: &UiFrames, over: &[(Rect, Over)]) -> Vec<String> {
    let bounds = buf.pixel_bounds();
    let frames = frames_in(buf, ui);
    // The frames of the windows opened over others: each the smallest
    // frame round the cells it is named by.
    let mut out = Vec::new();
    let mut tops: Vec<PxRect> = Vec::new();
    for &(cells, why) in over {
        let at = px(buf, cells);
        let top = frames
            .iter()
            .filter(|f| inside(&at, &f.outer))
            .min_by_key(|f| area(&f.outer));
        match top {
            Some(f) => tops.push(f.outer),
            None => out.push(format!("no window round {cells:?} ({why:?})")),
        }
    }
    let is_over = |f: &Found| tops.contains(&f.outer);
    let under_over = |r: &PxRect| tops.iter().any(|t| meet(t, r));
    let name = |f: &Found| format!("{} at {:?}", f.image, f.outer);
    for f in &frames {
        if !inside(&f.outer, &bounds) {
            out.push(format!("{} past the screen", name(f)));
        }
        let clips: Vec<PxRect> = f.pieces.iter().map(|s| s.clip).collect();
        let o = f.outer;
        let lines = [
            PxRect::new(o.x, o.y, o.w, 1),
            PxRect::new(o.x, o.y + o.h - 1, o.w, 1),
            PxRect::new(o.x, o.y, 1, o.h),
            PxRect::new(o.x + o.w - 1, o.y, 1, o.h),
        ];
        for line in lines {
            for gap in uncovered(line, &clips) {
                if !under_over(&gap) || is_over(f) {
                    out.push(format!("{} cut at {gap:?}", name(f)));
                }
            }
        }
    }
    // Overlaps: two frames meet, a plate lies over another's band (its
    // frame less its inside).
    let band_hit = |r: &PxRect, f: &Found| meet(r, &f.outer) && !inside(r, &f.hole);
    for (i, a) in frames.iter().enumerate() {
        for b in &frames[i + 1..] {
            // Apart, or one wholly inside the other's inside (a box in a
            // window, clear of its frame).
            let nested = inside(&a.outer, &b.hole) || inside(&b.outer, &a.hole);
            if !meet(&a.outer, &b.outer) || nested {
                continue;
            }
            if is_over(a) || is_over(b) {
                continue;
            }
            out.push(format!("{} overlaps {}", name(a), name(b)));
        }
    }
    // A plate is its window's when its middle lies across the window and
    // it lies on its top band (a title on the border, or on a tab just
    // above it).
    let owns = |f: &Found, plate: &PxRect| {
        let middle = plate.x + plate.w / 2;
        (f.outer.x..f.outer.x + f.outer.w).contains(&middle)
            && plate.y < f.hole.y
            && plate.y + plate.h > f.outer.y
    };
    for (plate, of) in plates_in(buf) {
        if !inside(&plate, &bounds) {
            out.push(format!("plate at {plate:?} past the screen"));
        }
        let own = frames
            .iter()
            .filter(|f| owns(f, &plate))
            .min_by_key(|f| area(&f.outer));
        // Its own window may cover its lower part (a tab under its box's
        // top border); nothing else may cut it.
        let need = match own {
            Some(f) => PxRect::new(plate.x, plate.y, plate.w, (f.outer.y - plate.y).max(0)),
            None => plate,
        };
        let cut = of.iter().any(|s| s.clip != s.dest);
        let need = need.intersect(&bounds).unwrap_or(need);
        if cut && (own.is_none() || !shows(&of, &need)) && !under_over(&plate) {
            out.push(format!("plate at {plate:?} cut"));
        }
        for f in &frames {
            let mine = own.is_some_and(|o| o.outer == f.outer);
            if !mine && band_hit(&plate, f) && !is_over(f) && !under_over(&plate) {
                out.push(format!("plate at {plate:?} over {}", name(f)));
            }
        }
    }
    out
}

/// Asserts that `buf`, painted with the bought frames' stand-ins
/// ([`bought_frames`](super::tests::bought_frames), as
/// [`framed_ctx`](super::tests::framed_ctx) has them), keeps the rule
/// ([`problems`]), the windows `over` opened over others.
pub(crate) fn assert_apart(buf: &GlyphBuffer, over: &[(Rect, Over)]) {
    let found = problems(buf, &super::tests::bought_frames(), over);
    assert!(
        found.is_empty(),
        "frames cut or overlapping:\n{}",
        found.join("\n")
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Rgb;
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::frames::tests::{bought_frames, framed_ctx};
    use crate::frames::{PANEL, framed};
    use crate::glyph_buffer::{BoxStyle, Cell, PanelLook};

    /// The windows `rects` (each with or without a title) painted in turn
    /// in the picture look on the PC's console.
    fn painted(rects: &[(Rect, Option<&str>)]) -> GlyphBuffer {
        let c = framed_ctx();
        let black = Rgb::new(0, 0, 0);
        let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
        let plain = PanelLook::new(BoxStyle::Single, Rgb::new(9, 9, 9), black);
        for &(rect, title) in rects {
            buf.panel(rect, &framed(&c, PANEL, plain), title);
        }
        buf
    }

    fn found(rects: &[(Rect, Option<&str>)], over: &[(Rect, Over)]) -> Vec<String> {
        problems(&painted(rects), &bought_frames(), over)
    }

    #[test]
    fn each_window_is_found_by_its_frame() {
        let flush = [
            (Rect::new(0, 3, 16, 20), None),
            (Rect::new(16, 3, 30, 20), None),
            (Rect::new(20, 6, 10, 5), None),
        ];
        let frames = frames_in(&painted(&flush), &bought_frames());
        let outers: Vec<_> = frames.iter().map(|f| f.outer).collect();
        // The first at the screen's edge, pulled in there; none made of two
        // windows' corners.
        assert_eq!(
            outers,
            [
                PxRect::new(0, 43, 133, 330),
                PxRect::new(123, 43, 250, 330),
                PxRect::new(155, 91, 90, 90),
            ]
        );
    }

    #[test]
    fn windows_two_columns_apart_keep_apart() {
        let apart = [
            (Rect::new(1, 3, 16, 20), Some("One")),
            (Rect::new(19, 3, 30, 20), Some("Two")),
            (Rect::new(51, 3, 48, 20), None),
        ];
        assert_eq!(found(&apart, &[]), Vec::<String>::new());
        // A window inside another, clear of its frame.
        let nested = [
            (Rect::new(10, 3, 40, 20), None),
            (Rect::new(13, 6, 10, 5), None),
        ];
        assert_eq!(found(&nested, &[]), Vec::<String>::new());
    }

    #[test]
    fn neighbours_flush_or_a_column_apart_overlap() {
        for gap in [0, 1] {
            let two = [
                (Rect::new(1, 3, 16, 20), None),
                (Rect::new(17 + gap, 3, 30, 20), None),
            ];
            let found = found(&two, &[]);
            assert!(
                found.iter().any(|p| p.contains("overlaps")),
                "{gap}: {found:?}"
            );
        }
        // A box inside a window, its frame on the window's.
        let nested = [
            (Rect::new(10, 3, 40, 20), None),
            (Rect::new(12, 4, 10, 5), None),
        ];
        let found = found(&nested, &[]);
        assert!(found.iter().any(|p| p.contains("overlaps")), "{found:?}");
    }

    #[test]
    fn a_title_on_the_top_row_has_its_plate_cut() {
        let top = [(Rect::new(10, 0, 30, 10), Some("Title"))];
        let found = found(&top, &[]);
        assert!(
            found.iter().any(|p| p.ends_with("past the screen")),
            "{found:?}"
        );
        // A row down, whole.
        let down = [(Rect::new(10, 1, 30, 10), Some("Title"))];
        assert_eq!(super::tests::found(&down, &[]), Vec::<String>::new());
    }

    #[test]
    fn a_frame_cut_by_a_fill_painted_after_it_is_found() {
        // To the row over the battle's help bar.
        let help_bar = crate::screens::battle::layout::HELP_BAR;
        let mut buf = painted(&[(Rect::new(10, 1, 30, help_bar.y - 1), None)]);
        // As the battle's help bar is, over the frame's bottom.
        let black = Rgb::new(0, 0, 0);
        buf.fill_rect(
            crate::screens::battle::layout::HELP_BAR,
            Cell::new(' ', black, black),
        );
        let found = problems(&buf, &bought_frames(), &[]);
        assert!(found.iter().any(|p| p.contains("cut at")), "{found:?}");
    }

    #[test]
    fn a_window_opened_over_others_may_cover_them() {
        let under = [
            (Rect::new(1, 1, 40, 20), None),
            (Rect::new(10, 5, 50, 6), Some("Ask")),
        ];
        assert_ne!(found(&under, &[]), Vec::<String>::new());
        let named = [(Rect::new(30, 7, 1, 1), Over::Question)];
        assert_eq!(found(&under, &named), Vec::<String>::new());
        // A name for no window says so.
        let nowhere = [(Rect::new(80, 28, 1, 1), Over::Question)];
        let found = found(&under, &nowhere);
        assert!(
            found.iter().any(|p| p.starts_with("no window round")),
            "{found:?}"
        );
    }
}
