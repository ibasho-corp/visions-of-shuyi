//! The menus' cursor in the picture look (ticket 1382;
//! `docs/design/look-and-feel.md`, *Windows (the picture look)*, question
//! 3): the focused row on Pixel Quest's dark red bar, its text white, and
//! a white glove pointing at it from the window's left edge, nudging
//! toward the row and back. A skin paints its list as before, then calls
//! [`focus_row`] on the focused row; in the glyph look, without the
//! pictures or on the `minimal` tier it does nothing and the row keeps its
//! bar of cells.

use shuyi_ui::GraphicsTier;
use trpg_content::frames::Cursor;

use super::{pictures, px};
use crate::color::Rgb;
use crate::glyph_buffer::{GlyphBuffer, Layer, PxRect, Rect, Sprite};
use crate::screen::{Ctx, loop_clock_s};

/// The focused row's text in the picture look.
pub const TEXT: Rgb = Rgb::new(255, 255, 255);

/// How far the hand stands from the row at each step of its nudge, in
/// console pixels: 0, 1, 1, 2, 1, 1 (a console pixel is two screen pixels
/// at window scale 2, so this is the nearest to 1379's 0, 1, 2, 3, 2, 1
/// screen pixels a sprite can stand at: *tunable*).
pub const NUDGE: [i32; 6] = [0, 1, 1, 2, 1, 1];

/// How long each step of the nudge lasts, in seconds: the cycle is about
/// 0.6 s (*tunable*).
pub const NUDGE_STEP_S: f64 = 0.1;

/// The hand's size in console pixels ([`hand_dest`]).
const HAND: (i32, i32) = (14, 10);

/// The cursor's pictures, when the windows wear pictures, this build has
/// them and the tier draws more than the glyph cursor (`minimal` keeps
/// it, ADR-0131).
pub fn cursor(ctx: &Ctx) -> Option<Cursor> {
    let shown = pictures(ctx) && ctx.platform.graphics != GraphicsTier::Minimal;
    shown.then_some(ctx.game.content.frames.cursor).flatten()
}

/// How far the hand stands from the row `since_s` seconds after the focus
/// came to it ([`NUDGE`]): from 0, so a held key that moves the focus
/// every step keeps the hand still.
pub fn nudge(since_s: f64) -> i32 {
    if !since_s.is_finite() || since_s <= 0.0 {
        return 0;
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let step = (since_s / NUDGE_STEP_S) as u64;
    let at = usize::try_from(step % NUDGE.len() as u64).unwrap_or(0);
    NUDGE[at]
}

/// Where the hand is drawn for a focused row on the console pixels `row`
/// (its bar), `nudge` console pixels toward it: its fingertip a pixel
/// short of the row at rest, over the window's left border, centred on
/// the row. Its picture is 28 × 20 at 14 × 10 console pixels: half the
/// font's pixel, exact at window scale 2.
pub const fn hand_dest(row: PxRect, nudge: i32) -> PxRect {
    let (w, h) = HAND;
    Rect::new(row.x - w - 1 + nudge, row.y + (row.h - h) / 2, w, h)
}

/// Paints the cursor on the focused row on the cells `row` (one row, or
/// the rows of an entry that wraps) of a window whose inside is `bg`: the
/// bar behind it, its text in `fg` ([`TEXT`] for an enabled row), the
/// hand pointing at it, centred on it. Returns whether it did
/// (the picture look with the cursor's pictures); otherwise it leaves the
/// row as the skin painted it.
pub fn focus_row(ctx: &Ctx, buf: &mut GlyphBuffer, row: Rect, (fg, bg): (Rgb, Rgb)) -> bool {
    let Some(cursor) = cursor(ctx) else {
        return false;
    };
    for y in row.y..row.y + row.h {
        for x in row.x..row.x + row.w {
            if let Some(&cell) = buf.get(x, y) {
                let mut cell = cell;
                (cell.fg, cell.bg) = (fg, bg);
                buf.set(x, y, cell);
            }
        }
    }
    let Some(at) = px(buf, row) else {
        return true;
    };
    buf.nine_slice(&cursor.bar, at, Layer::Under);
    let still = ctx.platform.graphics != GraphicsTier::Full;
    let step = if still {
        0
    } else {
        nudge(since_focused(ctx, at))
    };
    let hand = Sprite::new(
        cursor.hand.image,
        PxRect::from(cursor.hand.rect),
        hand_dest(at, step),
        Layer::Over,
    );
    buf.add_sprite(hand);
    true
}

/// Seconds since the focused row came to `at` (the loop clock, so a test's
/// frame shows the hand at rest): the game keeps where the cursor was
/// last drawn and when it got there.
fn since_focused(ctx: &Ctx, at: PxRect) -> f64 {
    let now = loop_clock_s(ctx);
    let place = (at.x, at.y);
    let (was, since) = ctx.game.cursor_at.get();
    // A new row starts the nudge now; so does a clock that went back.
    let since = if was == place { since.min(now) } else { now };
    ctx.game.cursor_at.set((place, since));
    now - since
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hand_nudges_toward_the_row_and_back_in_about_0_6_s() {
        let at = |s: f64| nudge(s);
        let steps: Vec<i32> = (0..12).map(|i| at(f64::from(i) * 0.1 + 0.05)).collect();
        assert_eq!(steps, [0, 1, 1, 2, 1, 1, 0, 1, 1, 2, 1, 1]);
        assert_eq!(at(0.0), 0);
        assert_eq!(at(-1.0), 0);
        assert_eq!(at(f64::NAN), 0);
        assert_eq!(at(f64::INFINITY), 0);
    }

    #[test]
    fn the_hand_hangs_over_the_left_edge_pointing_at_the_row() {
        let row = Rect::new(80, 32, 64, 16);
        assert_eq!(hand_dest(row, 0), Rect::new(65, 35, 14, 10));
        // Nudged two pixels: its tip a pixel into the bar.
        let nudged = hand_dest(row, 2);
        assert_eq!(nudged.x + nudged.w, row.x + 1);
    }
}
