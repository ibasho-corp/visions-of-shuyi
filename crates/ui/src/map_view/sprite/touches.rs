//! The battle map's small touches on the sprite skin (ticket 1334;
//! `look-and-feel.md`, *Particles and small touches*): each
//! [`TouchView`]'s frame of its sheet at its time (or the one frame it
//! holds), a sprite item at the map's pixel size, its anchor on its tile's
//! feet or middle ([`reactions::point`]). A step's touches go under the
//! units' pictures, the heal's, the level up's and the hit star over them.
//! The game draws none of its pixels (ADR-0038). Which touches show at all
//! (the tier, idle motion, the dark) the battle's view has decided.

use super::super::grid::Grid;
use super::super::scene::TouchView;
use super::reactions::{self, add_frame};
use crate::glyph_buffer::GlyphBuffer;
use crate::screen::Ctx;

/// Which of its sheet's takes (rows) a touch on tile `(x, y)` plays, of
/// `rows`: the tiles take them in turn across and down (*Claude's starting
/// rule*), so dust on two tiles side by side doesn't look the same.
pub fn take(x: i32, y: i32, rows: usize) -> u32 {
    let rows = i32::try_from(rows.max(1)).unwrap_or(1);
    u32::try_from((x + y).rem_euclid(rows)).unwrap_or(0)
}

/// Paints those of `touches` under the units' pictures (`under`) or over
/// them, cut to the grid's view.
pub fn paint(ctx: &Ctx, touches: &[TouchView], grid: &Grid, under: bool, buf: &mut GlyphBuffer) {
    let table = &ctx.game.content.effects.bursts;
    for touch in touches.iter().filter(|t| t.under() == under) {
        let (Some(sheet), Some(tile)) = (table.sheets.get(&touch.sheet), grid.rect(touch.pos))
        else {
            continue;
        };
        let book = &sheet.book;
        let (row, frame) = match touch.frame {
            Some(frame) => (0, Some(frame)),
            None => {
                let row = take(touch.pos.x, touch.pos.y, book.clips.len());
                (row, book.frame_at(row, touch.ms))
            }
        };
        let Some(frame) = frame else {
            continue;
        };
        let point = reactions::point(touch.at, grid.art_tile());
        add_frame(book, (row, frame), (tile, point), grid, buf);
    }
}

#[cfg(test)]
mod tests;
