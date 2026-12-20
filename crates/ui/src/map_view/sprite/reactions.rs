//! A pair reaction's burst on the battle map (ticket 1536;
//! `docs/design/look-and-feel.md`, *When a reaction fires*): with combat
//! animations off, the bursts of the content's table for the reaction
//! ([`Bursts::of_reaction`]) play once on the struck unit, from the
//! scene's [`ReactionView`], at the map's pixel size; one at the unit's
//! feet under its picture (melt's thaw), the rest over it at its middle.
//! Only on a tier they play at (none on the Playdate's). The name rising
//! over it is the battle screen's, as the heal numbers are.

use crate::prelude::*;

use trpg_content::effect::Bursts;
use trpg_content::effect::bursts::Spot;
use trpg_content::flipbook::Flipbook;
use trpg_content::motion::Drawn;

use super::super::grid::Grid;
use super::super::scene::{MapScene, ReactionView};
use super::units::place;
use super::{side, src_rect};
use crate::glyph_buffer::{GlyphBuffer, Layer, PxRect, Rect, Sprite};
use crate::screen::Ctx;
use trpg_core::Pos;

/// Where a burst at `spot` goes on a tile, in the tile's art pixels: the
/// feet at the middle of its bottom row, else its middle.
pub fn point(spot: Spot, art_tile: PxRect) -> (i32, i32) {
    let x = art_tile.x + art_tile.w / 2;
    match spot {
        Spot::Feet => (x, art_tile.y + art_tile.h - 1),
        Spot::Edge => (x, art_tile.y + art_tile.h / 2),
    }
}

/// The frames `reaction`'s bursts show now, those at the feet or the
/// rest: each burst's sheet id, its frame of its first take, and where
/// its anchor goes in the tile's art pixels. None once a burst has played.
pub fn frames<'a>(
    table: &'a Bursts,
    reaction: &ReactionView,
    feet: bool,
    art_tile: PxRect,
) -> Vec<(&'a str, u32, (i32, i32))> {
    let bursts = table.of_reaction(&reaction.id).iter();
    let bursts = bursts.filter(|b| (b.at == Spot::Feet) == feet);
    bursts
        .filter_map(|b| {
            let sheet = table.sheets.get(&b.sheet)?;
            let frame = sheet.book.frame_at(0, reaction.ms)?;
            Some((b.sheet.as_str(), frame, point(b.at, art_tile)))
        })
        .collect()
}

/// Paints the bursts of the reactions playing on `scene`'s units and
/// `on_tiles`, on the tiles of units that fell to them (1548), those at
/// their feet (`feet`, under the pictures) or the rest (over them), cut to
/// the grid's view.
pub fn paint(
    ctx: &Ctx,
    (scene, on_tiles): (&MapScene, &[(Pos, ReactionView)]),
    grid: &Grid,
    feet: bool,
    buf: &mut GlyphBuffer,
) {
    let table = &ctx.game.content.effects.bursts;
    let on_units = scene.units.iter().filter_map(|unit| {
        let reaction = unit.reaction.as_ref()?;
        Some((place(scene, grid, unit)?.tile, reaction))
    });
    let on_tiles = on_tiles
        .iter()
        .filter_map(|(pos, reaction)| Some((grid.rect(*pos)?, reaction)));
    for (tile, reaction) in on_units.chain(on_tiles) {
        for (id, frame, (x, y)) in frames(table, reaction, feet, grid.art_tile()) {
            let Some(sheet) = table.sheets.get(id) else {
                continue;
            };
            if sheet.motion.drawn(ctx.platform.graphics) != Drawn::Moving {
                continue;
            }
            add_frame(&sheet.book, (0, frame), (tile, (x, y)), grid, buf);
        }
    }
}

/// Adds frame `frame` of row `row` of `book` over the map, its anchor on
/// `point` (in the art pixels of `tile`, a tile of `grid` on screen), cut
/// to the grid's view; nothing without the sheet's picture. A reaction's
/// burst and the map's touches (1334) are each such frames.
pub fn add_frame(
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
