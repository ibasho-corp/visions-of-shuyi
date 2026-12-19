//! The battle map's small touches in the glyph look (ticket 1334;
//! *Claude's starting rule*, `look-and-feel.md`, *Particles and small
//! touches*): each [`TouchView`] is its sheet's glyph marks (`°` dust,
//! `♣` leaves, `+` the heal's crosses, `*` the hit star), snapped to the
//! tile's two cells and darkening as the sheet plays, like the title's
//! embers. A step's marks go on its tile; the others, and a step's on a
//! tile a unit stands on (the walk's last), on the row over it, so they
//! never hide a unit's label.

use crate::prelude::*;

use shuyi_ui::grid::glyph::cell_of;
use trpg_core::Pos;

use super::super::grid::Grid;
use super::super::scene::{MapScene, TouchKind, TouchView};
use crate::color::UiColor;
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::screen::Ctx;
use crate::screens::battle::stage::glyph::bursts::MARK_GONE;

/// One mark of a touch: its cell, its glyph, how bright.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// Its column.
    pub x: i32,
    /// Its row.
    pub y: i32,
    /// Its glyph.
    pub glyph: char,
    /// How bright: 1 as it starts, darker as it plays.
    pub brightness: f32,
}

/// `touch`'s two marks in `ctx`'s content, on its tile of `scene` in
/// `grid`: none once it has darkened to [`MARK_GONE`], nor for a tile out
/// of the view.
pub fn marks(ctx: &Ctx, touch: &TouchView, (scene, grid): (&MapScene, &Grid)) -> Vec<Mark> {
    let table = &ctx.game.content.effects.bursts;
    let Some(sheet) = table.sheets.get(&touch.sheet) else {
        return Vec::new();
    };
    let stood_on = scene.units.iter().any(|u| u.pos == touch.pos);
    let up = i32::from(touch.kind != TouchKind::Step || stood_on);
    // The tile its marks go on: its own, or the one over it (none when
    // that isn't drawn).
    let Some((x, y)) = cell_of(grid, Pos::new(touch.pos.x, touch.pos.y - up)) else {
        return Vec::new();
    };
    let book = &sheet.book;
    let (frame, part) = if let Some(frame) = touch.frame {
        (frame, 0.0)
    } else {
        let length = book.length_ms(0).max(1);
        #[allow(clippy::cast_precision_loss)] // a few seconds
        let part = touch.ms as f32 / length as f32;
        (book.frame_at(0, touch.ms).unwrap_or(0), part)
    };
    let brightness = 1.0 - part * (1.0 - MARK_GONE);
    if brightness <= MARK_GONE {
        return Vec::new();
    }
    let chars: Vec<char> = sheet.glyph.marks.chars().collect();
    let glyph = |n: u32| {
        let n = usize::try_from(n).unwrap_or(0);
        chars.get(n % chars.len().max(1)).copied().unwrap_or('*')
    };
    [0_u8, 1]
        .into_iter()
        .map(|dx| Mark {
            x: x + i32::from(dx),
            y,
            glyph: glyph(frame + u32::from(dx)),
            brightness,
        })
        .collect()
}

/// Paints `touches`' marks over `scene` in `grid`, on each cell's own
/// background, in each sheet's colour.
pub fn paint(
    ctx: &Ctx,
    touches: &[TouchView],
    (scene, grid): (&MapScene, &Grid),
    buf: &mut GlyphBuffer,
) {
    let table = &ctx.game.content.effects.bursts;
    for touch in touches {
        let Some(sheet) = table.sheets.get(&touch.sheet) else {
            continue;
        };
        let ink = ctx.palette.lookup(&sheet.glyph.color);
        let ink = ink.unwrap_or_else(|| ctx.palette.get(UiColor::Text));
        for m in marks(ctx, touch, (scene, grid)) {
            if let Some(bg) = buf.get(m.x, m.y).map(|c| c.bg) {
                buf.set(m.x, m.y, Cell::new(m.glyph, ink.scale(m.brightness), bg));
            }
        }
    }
}

#[cfg(test)]
mod tests;
