//! The battle map's small touches on the sprite skin (ticket 1334;
//! `look-and-feel.md`, *Particles and small touches*): each
//! [`TouchView`]'s frame of its sheet at its time (or the one frame it
//! holds), a sprite item at the map's pixel size, its anchor on its tile's
//! feet or middle ([`point`]), over the units' pictures (a
//! wading unit's splash at its feet, not hidden behind it). The game draws
//! none of its pixels (ADR-0038). Which touches show at all
//! (the tier, idle motion, the dark) the battle's view has decided.

use trpg_content::effect::bursts::Spot;
use trpg_content::flipbook::Flipbook;

use super::super::grid::Grid;
use super::super::scene::TouchView;
use super::{side, src_rect};
use crate::glyph_buffer::{GlyphBuffer, Layer, PxRect, Rect, Sprite};
use crate::screen::Ctx;

/// Which of its sheet's takes (rows) a touch on tile `(x, y)` plays, of
/// `rows`: the tiles take them in turn across and down (*Claude's starting
/// rule*), so dust on two tiles side by side doesn't look the same.
pub fn take(x: i32, y: i32, rows: usize) -> u32 {
    let rows = i32::try_from(rows.max(1)).unwrap_or(1);
    u32::try_from((x + y).rem_euclid(rows)).unwrap_or(0)
}

/// Where a burst at `spot` goes on a tile, in the tile's art pixels: the
/// feet at the middle of its bottom row, else its middle.
pub fn point(spot: Spot, art_tile: PxRect) -> (i32, i32) {
    let x = art_tile.x + art_tile.w / 2;
    match spot {
        Spot::Feet => (x, art_tile.y + art_tile.h - 1),
        Spot::Edge => (x, art_tile.y + art_tile.h / 2),
    }
}

/// Paints `touches` over the units, cut to the grid's view.
pub fn paint(ctx: &Ctx, touches: &[TouchView], grid: &Grid, buf: &mut GlyphBuffer) {
    let table = &ctx.game.content.effects.bursts;
    for touch in touches {
        let (Some(sheet), Some(tile)) = (table.sheets.get(&touch.sheet), grid.rect(touch.pos))
        else {
            continue;
        };
        let book = &sheet.book;
        let (row, frame) = if let Some(frame) = touch.frame {
            (0, Some(frame))
        } else {
            let row = take(touch.pos.x, touch.pos.y, book.clips.len());
            (row, book.frame_at(row, touch.ms))
        };
        let Some(frame) = frame else {
            continue;
        };
        let point = point(touch.at, grid.art_tile());
        add_frame(book, (row, frame), (tile, point), grid, buf);
    }
}

/// Adds frame `frame` of row `row` of `book` over the map, its anchor on
/// `point` (in the art pixels of `tile`, a tile of `grid` on screen), cut
/// to the grid's view; nothing without the sheet's picture.
fn add_frame(
    book: &Flipbook,
    (row, frame): (u32, u32),
    (tile, (x, y)): (PxRect, (i32, i32)),
    grid: &Grid,
    buf: &mut GlyphBuffer,
) {
    let (Some(image), Some(rect)) = (book.image, book.rect(row, frame)) else {
        return;
    };
    let (w, h) = (side(book.frame_px.0), side(book.frame_px.1));
    let (ax, ay) = (side(book.anchor.0), side(book.anchor.1));
    let dest = grid.zoomed((tile.x, tile.y), Rect::new(x - ax, y - ay, w, h));
    let mut sprite = Sprite::new(image, src_rect(rect), dest, Layer::Over);
    sprite.base = Some(tile);
    if let Some(clip) = dest.intersect(&grid.bounds()) {
        sprite.clip = clip;
        buf.add_sprite(sprite);
    }
}

#[cfg(test)]
mod tests;
