//! How this game's map skins paint the element states on the battle map's
//! tiles (ticket 1440, `docs/design/look-and-feel.md`, *Element states,
//! marks and reactions on the map*): the [`states`] layers of the scene,
//! taken off it before the kit's skin paints the rest ([`Grounds::take`]),
//! then painted on the ground by [`OnTheGround`], round the skin's own
//! painter of units.
//!
//! *The agent's starting rule* for the glyph looks (the picture look's
//! pictures are the sprite skin's, `sprite::states`): each state is a glyph of the font on both cells of its tile,
//! in a colour of the palette, its background washed towards that colour
//! so the state still shows under a unit's letters:
//!
//! | State | Glyph | Colour |
//! | ----- | ----- | ------ |
//! | wet | `~` | the water's |
//! | burning | `^` | the fire's |
//! | frozen | `▒` (as ice) | the ice's |
//! | steam | `░` | the text's |
//! | charged | `*` | the highlight's |
//! | oily | `•` | the dim text's |
//!
//! The Playdate's one bit keeps the cell's inks and changes only its glyph.

use crate::prelude::*;

use shuyi_ui::grid::glyph::{TILE_W_CELLS, cell_of};
use shuyi_ui::grid::skin::UnitPainter;
use trpg_core::{Element, Pos};

use super::darkness::Look;
use super::glyph::units::HP_BAR_H;
use super::grid::{CELL_PX, Grid};
use super::scene::{MapScene, UnitView, states};
use crate::color::{Palette, Rgb};
use crate::glyph_buffer::{Cell, GlyphBuffer, PxRect, Rect};

/// How much of its colour a state's tile's background takes (`0` = none,
/// `1` = all of it). *Tunable.*
pub const GROUND_BLEND: f32 = 0.35;

/// How a state is drawn in the glyph looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateInk {
    /// Its glyph, on both cells of the tile.
    pub glyph: char,
    /// Its colour, by the palette's name.
    pub color: &'static str,
}

/// How state `id` is drawn in the glyph looks, if it is one of the six.
// check-text: not player text (the palette's colour names)
pub fn ink(id: &str) -> Option<StateInk> {
    let (glyph, color) = match id {
        "wet" => ('~', "water"),
        "burning" => ('^', "fire"),
        "frozen" => ('▒', "ice"),
        "steam" => ('░', "text"),
        "charged" => ('*', "text_highlight"),
        "oily" => ('•', "text_dim"),
        _ => return None,
    };
    Some(StateInk { glyph, color })
}

/// The side of a unit's mark in the glyph looks, in pixels: a square in its
/// tile's top-left corner, one pixel in. *Tunable.*
pub const MARK_PX: i32 = 3;

/// The colour of a mark of `element` in the glyph look, by the palette's
/// name (*the agent's starting rule*: the colour of the terrain it acts
/// on most); `None` for no element.
// check-text: not player text (the palette's colour names)
pub const fn mark_color(element: Element) -> Option<&'static str> {
    Some(match element {
        Element::Fire => "fire",
        Element::Ice => "ice",
        Element::Water => "water",
        Element::Lightning => "text_highlight",
        Element::Wind => "forest",
        Element::Oil => "wood",
        Element::None => return None,
    })
}

/// Where the mark of a unit on the tile whose left cell is `(x, y)` goes,
/// in pixels.
pub fn mark_rect((x, y): (i32, i32)) -> PxRect {
    let (cw, ch) = CELL_PX;
    Rect::new(x * cw + 1, y * ch + 1, MARK_PX, MARK_PX)
}

/// Where the mark of a unit's own element (1537) goes on the tile whose
/// left cell is `(x, y)`, in pixels: as [`mark_rect`]'s, in the
/// bottom-left corner, a pixel over the HP bar.
pub fn own_mark_rect((x, y): (i32, i32)) -> PxRect {
    let (cw, ch) = CELL_PX;
    let bottom = (y + 1) * ch - HP_BAR_H - 1;
    Rect::new(x * cw + 1, bottom - MARK_PX, MARK_PX, MARK_PX)
}

/// The states taken off a scene: each tile's, by its id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Grounds(pub Vec<(Pos, &'static str)>);

impl Grounds {
    /// `scene`'s state layers, taken off it; `None` if it has none.
    pub fn take(scene: &mut MapScene) -> Option<Grounds> {
        let layers = states::take(scene);
        let tiles = layers.into_iter().filter_map(|l| {
            let id = states::id(l.kind)?;
            Some(l.tiles.into_iter().map(move |p| (p, id)))
        });
        let grounds: Vec<(Pos, &'static str)> = tiles.flatten().collect();
        (!grounds.is_empty()).then_some(Grounds(grounds))
    }
}

/// A skin's painter of units, `units`, with the element states painted on
/// the ground under them.
pub struct OnTheGround<'a> {
    /// The skin's own painter.
    pub units: &'a dyn UnitPainter<UnitView>,
    /// What to paint.
    pub grounds: &'a Grounds,
    /// How.
    pub look: Look,
    /// The colours.
    pub palette: &'a Palette,
}

impl OnTheGround<'_> {
    /// The states in cells: the glyph look in colour, the Playdate's in
    /// its own inks (`one_bit`).
    fn paint_cells(&self, grid: &Grid, buf: &mut GlyphBuffer, one_bit: bool) {
        for &(pos, id) in &self.grounds.0 {
            let (Some(ink), Some((x, y))) = (ink(id), cell_of(grid, pos)) else {
                continue;
            };
            let color: Option<Rgb> = self.palette.lookup(ink.color);
            for x in x..x + TILE_W_CELLS {
                let Some(&cell) = buf.get(x, y) else {
                    continue;
                };
                let cell = match (one_bit, color) {
                    (false, Some(c)) => Cell {
                        glyph: ink.glyph,
                        fg: c,
                        bg: cell.bg.lerp(c, GROUND_BLEND),
                        ..cell
                    },
                    _ => Cell {
                        glyph: ink.glyph,
                        ..cell
                    },
                };
                buf.set(x, y, cell);
            }
        }
    }
}

impl UnitPainter<UnitView> for OnTheGround<'_> {
    fn paint_under(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        match self.look {
            Look::Glyph => self.paint_cells(grid, buf, false),
            Look::OneBit => self.paint_cells(grid, buf, true),
            // The sprite skin's own painter lays the picture look's
            // (`sprite::states`, ticket 1535).
            Look::Pictures { .. } => {}
        }
        self.units.paint_under(scene, grid, buf);
    }

    fn paint(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        self.units.paint(scene, grid, buf);
    }

    fn paint_over(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        self.units.paint_over(scene, grid, buf);
    }
}

#[cfg(test)]
mod tests;
