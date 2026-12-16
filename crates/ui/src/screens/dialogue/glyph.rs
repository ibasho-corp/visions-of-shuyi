//! The glyph look of the dialogue screen: paints a [`DialogueView`].
//! Everything about the look lives here (where things go, the frames, the
//! colours, how the listener is dimmed); nothing here decides what the
//! screen shows or does (ADR-0054).
//!
//! The scene's place, if it names one, is painted first by the map skin
//! over the whole screen and darkened to [`PLACE_BRIGHTNESS`], or to the
//! brightness its `@place` line asks for (0738); an overlay with no place
//! darkens the screen below it (the battle map) the same way. Everything
//! else goes on top at full brightness. While an opening plays (0734), or
//! the place fades in after a battle (0738), the place goes from full
//! brightness down to that brightness as it darkens, under the caption
//! alone.
//!
//! Layout (on the 114 × 32 console, placed from its size): 32×16-cell
//! portraits in 34×18 frames a column in from each side (`x = 1` and
//! `x = 79`) from row 5, name plates on row 23, the text box on the last 7
//! rows (its bottom on the last row, so in full screen it sits low, 0763).
//! While the lead's replies are up, the text box grows upward to list them
//! under the line being answered (Nick, 0708: like Stardew Valley).
//!
//! In the picture look (ticket 1381) the portraits wear the Dragon Regalia
//! frame at 1.5x, drawn outside them so its corners show whole, one row
//! higher (from row 4) so it clears the text box, each name on a title
//! plate in the frame's band under its portrait; the text box wears
//! `F-UI_Panel_G`, its speaker on the plate (the engine's text box, through
//! [`frames::engine_look`]).

use trpg_content::Side;

use super::log;
use super::view::{DialogueView, FaceView};
use crate::color::UiColor;
use crate::console::{PC_COLS, PC_ROWS};
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, PanelLook, Rect};
use crate::portrait::draw_portrait;
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::print_centered;
use shuyi_ui::dialogue::text_box::{
    self,
    glyph::{BoxPlace, NarrationAlign},
};

/// Top row of the portrait frames: 27 rows above the console's bottom,
/// so the frames, their name plates and the text box stay together.
const FRAME_Y: i32 = PC_ROWS - 27;
/// Top row of the portrait frames in the picture look: a row higher, so
/// the frame drawn round them clears the text box (Nick, 1379: *"with the
/// portraits pushed up a bit so they dont overlap the dialogue box"*).
pub const FRAMED_Y: i32 = FRAME_Y - 1;
/// How many console pixels higher than their row the portraits and their
/// frames are drawn in the picture look (ticket 1460): the frame, 43
/// pixels round the portrait, then spans pixels 17 to 391, clear of the
/// place's caption on the top row (0 to 16) and of the speaker's plate,
/// which reaches 8 pixels above the text box (392). On whole rows it
/// can't: a row higher, it meets the caption; as it was, the plate.
pub const FRAMED_LIFT: i32 = 4;
/// Portrait frame size: a 32×16-cell portrait plus its border.
pub const FRAME: (i32, i32) = (34, 18);
/// Left column of the left frame.
const LEFT_X: i32 = 1;
/// Left column of the right frame: as far from the right edge as the
/// left frame is from the left.
const RIGHT_X: i32 = PC_COLS - LEFT_X - FRAME.0;
/// The text box: the console's whole width, its bottom on the last row.
pub const TEXT_BOX: Rect = Rect::new(0, PC_ROWS - 7, PC_COLS, 7);
/// Left column of the text.
const TEXT_X: i32 = 4;
/// First text row.
const TEXT_Y: i32 = TEXT_BOX.y + 2;
/// How much the listener (and both portraits during narration) is dimmed.
pub const LISTENER_DIM: f32 = 0.45;
/// How bright the place behind the talk is, and the battle map behind a
/// battle's scene: about 40% (`docs/design/look-and-feel.md`, *Places
/// behind conversations*, a little darker than the dimmed listener's
/// portrait so the faces stand out; *tunable*).
pub const PLACE_BRIGHTNESS: f32 = 0.4;

/// Paints `view`: the log over the whole of `buf` while it is open;
/// otherwise the caption, portraits and text box over the scene's place,
/// darkened, or over black; or, for an overlay with no place, leaving the
/// screen below showing around them, darkened.
pub fn paint(ctx: &Ctx, view: &DialogueView, buf: &mut GlyphBuffer) {
    if let Some(log) = &view.log {
        log::glyph::paint(ctx, log, buf);
        return;
    }
    let c = |u| ctx.palette.get(u);
    let blank = Cell::new(' ', c(UiColor::Text), c(UiColor::Black));
    let dark = view.bright.unwrap_or(PLACE_BRIGHTNESS).clamp(0.0, 1.0);
    if let Some(opening) = &view.opening {
        buf.fill_rect(buf.bounds(), blank);
        if let Some(place) = &view.place {
            let map = view.place_map.as_ref();
            ctx.game
                .map_skin
                .paint_on(ctx, place, map, buf.bounds(), buf);
        }
        let darkened = opening.darkened.clamp(0.0, 1.0);
        buf.fade(1.0 + (dark - 1.0) * darkened);
        paint_caption(ctx, buf, view);
        return;
    }
    if let Some(place) = &view.place {
        buf.fill_rect(buf.bounds(), blank);
        let map = view.place_map.as_ref();
        ctx.game
            .map_skin
            .paint_on(ctx, place, map, buf.bounds(), buf);
        buf.fade(dark);
    } else if view.overlay {
        // The text box, on the bottom rows, covers the battle's key help,
        // whose keys do nothing while the scene plays.
        buf.fade(PLACE_BRIGHTNESS);
    } else {
        buf.fill_rect(buf.bounds(), blank);
    }
    paint_stage(ctx, buf, view);
    paint_text_box(ctx, buf, view);
}

/// The caption, on the top row.
fn paint_caption(ctx: &Ctx, buf: &mut GlyphBuffer, view: &DialogueView) {
    let c = |u| ctx.palette.get(u);
    if let Some(caption) = &view.caption {
        let text = format!(" {caption} ");
        print_centered(buf, 0, &text, c(UiColor::TextHighlight), c(UiColor::Black));
    }
}

/// The caption and both sides' portraits.
fn paint_stage(ctx: &Ctx, buf: &mut GlyphBuffer, view: &DialogueView) {
    paint_caption(ctx, buf, view);
    for side in [Side::Left, Side::Right] {
        if let Some(face) = view.face(side) {
            paint_side(ctx, buf, side, face, view.speaker == Some(side));
        }
    }
}

/// One side's frame, portrait and name plate.
fn paint_side(ctx: &Ctx, buf: &mut GlyphBuffer, side: Side, face: &FaceView, speaking: bool) {
    let x = match side {
        Side::Left => LEFT_X,
        Side::Right => RIGHT_X,
    };
    let y = if frames::frame(ctx, frames::PORTRAIT).is_some() {
        FRAMED_Y
    } else {
        FRAME_Y
    };
    let frame = FaceFrame {
        at: (x, y),
        portrait: &face.portrait,
        expression: &face.expression,
        // check-text: not a data name (the view's own)
        name: &face.name,
        speaking,
        mirror: side == Side::Right,
    };
    draw_face(ctx, buf, &frame);
}

/// A portrait in its frame with a name plate under it.
#[derive(Debug, Clone, Copy)]
pub struct FaceFrame<'a> {
    /// The frame's top-left cell.
    pub at: (i32, i32),
    /// The portrait's id (an empty frame if the content has none).
    pub portrait: &'a str,
    /// Its expression.
    pub expression: &'a str,
    /// The name on the plate.
    pub name: &'a str,
    /// Lit, with a double border, as whoever speaks is; else dimmed.
    pub speaking: bool,
    /// Whether the portrait is flipped left to right.
    pub mirror: bool,
}

/// Draws `face`: a [`FRAME`] with its portrait, and the name centred on
/// the row under it. Clipped to the buffer. In the picture look the frame
/// is the portraits' (1.5x, round the box) and the name sits on a title
/// plate, inside that frame's band.
pub fn draw_face(ctx: &Ctx, buf: &mut GlyphBuffer, face: &FaceFrame) {
    let c = |u| ctx.palette.get(u);
    let bg = c(UiColor::PanelBg);
    let (x, y) = face.at;
    let frame = Rect::new(x, y, FRAME.0, FRAME.1);
    let (style, border, dim, name_fg) = if face.speaking {
        (
            BoxStyle::Double,
            UiColor::PanelBorderFocus,
            0.0,
            UiColor::Text,
        )
    } else {
        (
            BoxStyle::Single,
            UiColor::PanelBorder,
            LISTENER_DIM,
            UiColor::TextDim,
        )
    };
    let look = PanelLook::new(style, c(UiColor::Text), bg).with_border(c(border));
    let look = frames::framed(ctx, frames::PORTRAIT, look);
    let art = ctx.game.content.portraits.get(face.portrait);
    let paint = |buf: &mut GlyphBuffer| {
        buf.panel(frame, &look, None);
        if let Some(art) = art {
            let at = (x + 1, y + 1);
            draw_portrait(buf, at, art, face.expression, dim, face.mirror);
        }
    };
    if look.frame.is_some() {
        frames::paint_lifted(buf, frame, FRAMED_LIFT, paint);
    } else {
        paint(buf);
    }
    let plate = Rect::new(x, y + FRAME.1, FRAME.0, 1);
    if look.frame.is_some() {
        // check-text: not a data name (the view's own)
        frames::centred_title(ctx, buf, plate, face.name, c(name_fg));
        return;
    }
    buf.fill_rect(plate, Cell::new(' ', c(UiColor::Text), bg));
    // check-text: not a data name (the view's own)
    buf.print_centered(plate, face.name, c(name_fg));
}

/// Where the text box goes: rows 25–31, the text from column 4 of row 27,
/// narration from there too, like speech.
pub const BOX_PLACE: BoxPlace =
    BoxPlace::new(TEXT_BOX, TEXT_X, TEXT_Y).with_narration(NarrationAlign::Left);

/// The text box ([`shuyi_ui::dialogue::text_box::glyph::paint`]), with the
/// name of whoever speaks on its border.
fn paint_text_box(ctx: &Ctx, buf: &mut GlyphBuffer, view: &DialogueView) {
    // check-text: not a data name (the view's own)
    let speaker = view.speaking().map(|face| face.name.as_str());
    frames::sync(ctx);
    text_box::glyph::paint(ctx, buf, BOX_PLACE, &view.text, speaker);
}

#[cfg(test)]
mod tests;
