//! The battle map's critters in the glyph look (ticket 1547; *Claude's
//! starting rule*, as the touches': the font's marks, like the title's
//! embers): each [`CritterView`] is its critter's mark (`"` a rabbit, `'`
//! a songbird) in its colour, on the cell of its tile its feet are over
//! (the left one or the right one), on that cell's own background. A
//! critter is never on a unit's tile, so it never hides a label.

use shuyi_ui::grid::glyph::cell_of;

use super::super::grid::Grid;
use super::super::scene::CritterView;
use crate::color::UiColor;
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::screen::Ctx;

/// The cell `critter`'s mark goes on in `grid`: its tile's left cell, or
/// the right one when its feet are on the tile's right half. None for a
/// tile out of the view.
pub fn cell(critter: &CritterView, grid: &Grid) -> Option<(i32, i32)> {
    let (x, y) = cell_of(grid, critter.pos)?;
    let half = i32::try_from(trpg_content::effect::critters::FRAME_PX / 2).unwrap_or(8);
    Some((x + i32::from(critter.feet.0 >= half), y))
}

/// Paints `critters`' marks in `grid`, each in its critter's colour.
pub fn paint(ctx: &Ctx, critters: &[CritterView], grid: &Grid, buf: &mut GlyphBuffer) {
    let kinds = &ctx.game.content.effects.critters.kinds;
    for critter in critters {
        let Some(kind) = kinds.get(&critter.kind) else {
            continue;
        };
        let (Some((x, y)), Some(glyph)) = (cell(critter, grid), kind.glyph.marks.chars().next())
        else {
            continue;
        };
        let ink = ctx.palette.lookup(&kind.glyph.color);
        let ink = ink.unwrap_or_else(|| ctx.palette.get(UiColor::Text));
        if let Some(bg) = buf.get(x, y).map(|c| c.bg) {
            buf.set(x, y, Cell::new(glyph, ink, bg));
        }
    }
}

#[cfg(test)]
mod tests;
