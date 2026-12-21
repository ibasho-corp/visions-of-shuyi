//! The frame of an effect the game makes itself (the cloud shadows,
//! ticket 1550, ADR-0147): no sheet holds it, so the skin paints it into a
//! picture of the frame's table (the engine's `Painted`, its ADR-0078)
//! and [`super::paint`] tiles that picture as it tiles a sheet's cell.
//!
//! Working a frame out costs a few milliseconds ([`Clouds::shade`]), and
//! the loop shows a new one only a few times a second, so the picture is
//! made again only when what it shows changes. The table keeps a picture
//! between frames but nothing about it, so the picture carries its own
//! label: one more row under the frame, never drawn, whose first pixels
//! say which frame of which drift it holds and in what colour.

use shuyi_ui::frame::painted::{Painted, PaintedId};
use trpg_content::effect::{Clouds, Effect};

use crate::glyph_buffer::{GlyphBuffer, PxRect, Rect};
use crate::screen::{Ctx, Staging};

use super::{Drift, side};

/// The picture's name in the frame's table. A map shows one effect the
/// game makes (the content's loader refuses a battle naming two).
pub(super) const PICTURE: PaintedId = PaintedId::new("drift.made");
/// Its name in a game staged for a picture (Guides): that game's frame is
/// copied into the player's, where one name is one picture.
pub(super) const STAGED: PaintedId = PaintedId::new("drift.made.staged");

/// How many bytes the label is: the frame's number, the shade's colour
/// and darkness, and the drift's seed.
const LABEL: usize = 16;

/// Bytes a pixel.
const RGBA: usize = 4;

/// Puts frame `frame` of `effect`'s `clouds` in `buf`'s pictures, its
/// shade `ink` (red, green, blue), and answers the picture's name and the
/// part of it that is the frame. Makes the picture only when the table's
/// isn't this one already. `None` for a frame too big to be a picture.
pub(super) fn picture(
    ctx: &Ctx,
    drift: &Drift,
    (effect, clouds): (&Effect, &Clouds),
    (frame, ink): (u32, [u8; 3]),
    buf: &mut GlyphBuffer,
) -> Option<(PaintedId, PxRect)> {
    let (wide, high) = effect.frame_px;
    let size = (
        u16::try_from(wide).ok()?,
        u16::try_from(high.checked_add(1)?).ok()?,
    );
    let id = match ctx.game.staging {
        Staging::Players => PICTURE,
        Staging::Picture => STAGED,
    };
    let label = label(drift.seed, frame, ink, clouds.alpha);
    let pictures = buf.pictures_mut();
    let kept = pictures
        .get(id)
        .is_some_and(|p| p.size() == size && label_of(p) == Some(&label[..]));
    if !kept {
        let mut picture = Painted::rgba(size.0, size.1);
        let pixels = picture.pixels_mut();
        let shaded = [ink[0], ink[1], ink[2], clouds.alpha];
        let shade = clouds.shade(frame, effect.frames, (wide, high));
        let (all, _) = pixels.as_chunks_mut::<RGBA>();
        for (pixel, _) in all.iter_mut().zip(shade).filter(|(_, shade)| *shade) {
            *pixel = shaded;
        }
        // engine-friction: engine#4151, moves (game 1552 deletes it)
        // A frame too narrow for the label has none, and is made each time.
        let row = pixels.len() - usize::from(size.0) * RGBA;
        if let Some(place) = pixels.get_mut(row..row + LABEL) {
            place.copy_from_slice(&label);
        }
        pictures.insert(id, picture);
    }
    Some((id, Rect::new(0, 0, side(wide), side(high))))
}

/// What a picture of `frame` in `ink` at `alpha`, for the drift seeded
/// `seed`, says of itself.
fn label(seed: u64, frame: u32, [r, g, b]: [u8; 3], alpha: u8) -> [u8; LABEL] {
    let mut label = [0; LABEL];
    label[..4].copy_from_slice(&frame.to_le_bytes());
    label[4..8].copy_from_slice(&[r, g, b, alpha]);
    label[8..].copy_from_slice(&seed.to_le_bytes());
    label
}

// engine-friction: engine#4151, moves (game 1552 deletes it)
/// The label `picture` carries: the start of its last row, if that row is
/// long enough.
fn label_of(picture: &Painted) -> Option<&[u8]> {
    let pixels = picture.pixels();
    let row = pixels
        .len()
        .checked_sub(usize::from(picture.size().0) * RGBA)?;
    pixels.get(row..row + LABEL)
}

#[cfg(test)]
mod tests;
