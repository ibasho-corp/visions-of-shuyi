//! The battle map's critters on the sprite skin (ticket 1547;
//! `look-and-feel.md`, *Creatures on the map*): each [`CritterView`]'s
//! frame of its sheet, a sprite item at the map's pixel size, its feet
//! (the frame's row 14) on its spot of its tile, flipped when it faces
//! left; those on the ground under the units' pictures, the fliers over
//! them. The game draws none of its pixels (ADR-0038). Which critters
//! show at all (the tier, idle motion, the cursor, the dark) the battle's
//! view has decided.

use trpg_content::effect::critters::{FEET_ROW, FRAME_PX, Facing, rect};

use super::super::grid::Grid;
use super::super::scene::CritterView;
use super::{side, src_rect};
use crate::glyph_buffer::{GlyphBuffer, Layer, Rect, Sprite};
use crate::screen::Ctx;

/// Paints `critters`, the fliers (`flying`) or those on the ground, cut to
/// the grid's view; nothing for one whose sheet this build lacks.
pub fn paint(
    ctx: &Ctx,
    critters: &[CritterView],
    grid: &Grid,
    flying: bool,
    buf: &mut GlyphBuffer,
) {
    let kinds = &ctx.game.content.effects.critters.kinds;
    let art = grid.art_tile();
    for c in critters.iter().filter(|c| c.flies == flying) {
        let image = kinds.get(&c.kind).and_then(|k| k.image);
        let (Some(image), Some(tile)) = (image, grid.rect(c.pos)) else {
            continue;
        };
        let frame = side(FRAME_PX);
        let (x, y) = (
            art.x + c.feet.0 - frame / 2,
            art.y + c.feet.1 - side(FEET_ROW),
        );
        let dest = grid.zoomed((tile.x, tile.y), Rect::new(x, y, frame, frame));
        let src = src_rect(rect(c.act, c.facing, c.frame));
        let mut sprite = Sprite::new(image, src, dest, Layer::Over);
        sprite.base = Some(tile);
        sprite.flip_x = c.facing == Facing::Left;
        if let Some(clip) = dest.intersect(&grid.bounds()) {
            sprite.clip = clip;
            buf.add_sprite(sprite);
        }
    }
}

#[cfg(test)]
mod tests;
