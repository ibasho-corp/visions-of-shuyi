//! A map skin: how a [`MapScene`] looks (ADR-0038). Each is one of the
//! tactics kit's grid skins (`shuyi_ui::grid`, tickets 1115 and 2313) and
//! which of this game's unit painters goes with it ([`Units`]), built each
//! frame from the frame's context; [`with_looks`] gives the kit's skins
//! this game's palette, terrains and lights.

use alloc::rc::Rc;
use alloc::vec::Vec;

use shuyi_ui::grid::skin::{GridSkin, Looks, UnitPainter};
use trpg_content::Tileset;
use trpg_core::{Grid, Pos, TerrainId};

use super::darkness::{InTheDark, Look, Night};
use super::glyph::{GLYPH, GlyphUnits};
use super::playdate::{ONE_BIT, OneBitUnits};
use super::scene::{
    CritterView, MapScene, ReactionView, TerrainLooks, TouchView, UnitView, dark, states,
};
use super::sprite::SpriteUnits;
use super::sprite::drift::Drift;
use super::states::{Grounds, OnTheGround};
use crate::glyph_buffer::{GlyphBuffer, Rect};
use crate::screen::{Ctx, IdleMotion};
use crate::settings::{MapZoom, RangeStyle, ThreatArrows};
use shuyi_ui::grid::glyph::GlyphSkin;
use shuyi_ui::grid::ranges::RangeShow;
use trpg_content::motion::GraphicsTier;

/// How strongly the picture look tints ranges, in percent of the glyph
/// look's strength. Nick picked 150% from renders (ticket 1343,
/// 2026-11-23): at 100% the red attack tint over the bought tiles' bright
/// green grass blends to rust; at 150% it reads red.
pub const SPRITE_RANGE_STRENGTH: u16 = 150;

/// Calls `paint` with what the kit's skins paint with in `ctx`: its
/// palette, this game's terrains and its lights.
pub fn with_looks<R>(ctx: &Ctx, paint: impl FnOnce(&Looks) -> R) -> R {
    let terrains = TerrainLooks(&ctx.game.content.terrain.display);
    paint(&Looks::new(
        &ctx.palette,
        &terrains,
        &ctx.game.content.lighting,
    ))
}

/// Paints battle maps: a kit skin and the painter of this game's units
/// that goes with it. Its tile size, its view, where its tiles are and its
/// walk speeds are the kit skin's (it derefs to it). A skin never changes
/// the game: only the frame, how many tiles are on screen, and how fast a
/// walk is shown.
#[derive(Debug, Clone)]
pub struct MapSkin {
    grid: Rc<dyn GridSkin<UnitView>>,
    units: Units,
    /// A sprite skin's glyph skin (its colours and marks), to build it
    /// again at the art's size with ([`at_art_size`](Self::at_art_size)).
    sprite_glyph: Option<GlyphSkin>,
    /// `grid` with its tileset's moving tiles moving, on each graphics
    /// tier at which one moves ([`moving`](super::sprite::moving)).
    moving: Vec<(GraphicsTier, Rc<dyn GridSkin<UnitView>>)>,
}

/// Which of this game's painters paints the units on a skin.
#[derive(Debug, Clone, PartialEq)]
pub enum Units {
    /// Two-letter labels and HP bars ([`GlyphUnits`]).
    Glyph,
    /// The pictures of a tileset ([`SpriteUnits`]).
    Sprite(Rc<Tileset>),
    /// The Playdate's labels in one bit, and the danger zone's edge
    /// ([`OneBitUnits`]).
    OneBit,
}

impl MapSkin {
    /// The kit's skin `grid`, its units painted by `units`.
    pub fn new(grid: Rc<dyn GridSkin<UnitView>>, units: Units) -> Self {
        Self {
            grid,
            units,
            sprite_glyph: None,
            moving: Vec::new(),
        }
    }

    /// The same skin, a sprite skin with `glyph`'s colours and marks,
    /// painting with `moving`'s skin of the graphics tier it plays at
    /// ([`moving_skins`](super::sprite::moving::moving_skins)).
    pub(super) fn with_sprite(
        mut self,
        glyph: GlyphSkin,
        moving: Vec<(GraphicsTier, Rc<dyn GridSkin<UnitView>>)>,
    ) -> Self {
        self.sprite_glyph = Some(glyph);
        self.moving = moving;
        self
    }

    /// The battle map as coloured glyphs: today's look.
    pub fn glyph() -> Self {
        Self::new(Rc::new(GLYPH), Units::Glyph)
    }

    /// The battle map for the Playdate's one-bit screen.
    pub fn playdate() -> Self {
        Self::new(Rc::new(ONE_BIT), Units::OneBit)
    }

    /// A stable `snake_case` name for the kind of skin: the kit skin's, or
    /// `"playdate"` for the one-bit one (the kit's glyph skin, styled).
    pub fn name(&self) -> &'static str {
        match self.units {
            Units::OneBit => "playdate", // check-text: not player text (the skin's id)
            _ => self.grid.name(),
        }
    }

    /// The tileset it paints from, if it paints from one.
    pub fn tileset(&self) -> Option<&Tileset> {
        match &self.units {
            Units::Sprite(tileset) => Some(tileset),
            Units::Glyph | Units::OneBit => None,
        }
    }

    /// The id of the tileset it paints from, if it paints from one.
    pub fn tileset_id(&self) -> Option<&str> {
        self.tileset().map(|t| t.id.as_str())
    }

    /// Whether it can zoom: only a skin that paints the whole map from
    /// pictures does.
    pub fn can_zoom(&self) -> bool {
        self.grid.zoom().is_some()
    }

    /// The zoom it draws the map at: `None` if it can't zoom, or draws at
    /// the art's own size ([`at_art_size`](Self::at_art_size)), which is
    /// none of the player's zooms.
    pub fn zoom(&self) -> Option<MapZoom> {
        self.grid.zoom().and_then(MapZoom::from_factor)
    }

    /// The same skin at the art's own size, a pixel of the art a console
    /// pixel (the cinematic's shots zoom the picture themselves): a
    /// picture skin built again from its tileset and marks; the others as
    /// they are, never zoomed.
    #[must_use]
    pub fn at_art_size(&self) -> Self {
        match (&self.units, self.sprite_glyph) {
            (Units::Sprite(tileset), Some(glyph)) => {
                Self::sprite_on(Tileset::clone(tileset), glyph)
            }
            _ => self.clone(),
        }
    }

    /// The same skin drawing at `zoom`, or `None` if it can't zoom.
    pub fn at_zoom(&self, zoom: MapZoom) -> Option<Self> {
        let factor = zoom.factor();
        let grid = self.grid.at_zoom(factor)?;
        let moving = self.moving.iter();
        let moving = moving.filter_map(|(tier, skin)| Some((*tier, skin.at_zoom(factor)?)));
        Some(Self {
            grid,
            moving: moving.collect(),
            ..self.clone()
        })
    }

    /// The same skin, at the same zoom, drawing the threat arrows as
    /// `arrows` (ticket 0908) and the ranges as `ranges` (ticket 0923).
    #[must_use]
    pub fn with_marks(&self, arrows: ThreatArrows, ranges: RangeStyle) -> Self {
        let (shape, show) = (arrows.shape(), self.range_show(ranges));
        let glyph = |skin: GlyphSkin| skin.with_threat_shape(shape).with_range_show(show);
        let skin = match &self.units {
            Units::Glyph => Self::new(Rc::new(glyph(GLYPH)), Units::Glyph),
            Units::OneBit => Self::new(Rc::new(glyph(ONE_BIT)), Units::OneBit),
            Units::Sprite(tileset) => Self::sprite_on(Tileset::clone(tileset), glyph(GLYPH)),
        };
        match self.zoom() {
            Some(zoom) => skin.at_zoom(zoom).unwrap_or(skin),
            None => skin,
        }
    }

    /// How this kind of skin shows ranges drawn as `ranges`: the picture
    /// look tints them [`SPRITE_RANGE_STRENGTH`] percent as strongly as
    /// the glyph and one-bit looks.
    fn range_show(&self, ranges: RangeStyle) -> RangeShow {
        match self.units {
            Units::Sprite(_) => ranges.show().with_strength(SPRITE_RANGE_STRENGTH),
            Units::Glyph | Units::OneBit => ranges.show(),
        }
    }

    /// Paints `scene` into the cells of `area`, its units by the painter of
    /// this frame's `ctx`. Touches nothing outside it. What stands on more
    /// than one tile (the trees, ticket 1356) is placed on the scene's own
    /// tiles: [`paint_on`](Self::paint_on) a part of a bigger map.
    pub fn paint(&self, ctx: &Ctx, scene: &MapScene, area: Rect, buf: &mut GlyphBuffer) {
        self.paint_on(ctx, scene, None, area, buf);
    }

    /// [`paint`](Self::paint) `scene`, a part of the map whose terrain is
    /// `map` (`None`: the scene is the map): the trees stand where they do
    /// on the whole map, however the view is scrolled.
    pub fn paint_on(
        &self,
        ctx: &Ctx,
        scene: &MapScene,
        map: Option<&Grid<TerrainId>>,
        area: Rect,
        buf: &mut GlyphBuffer,
    ) {
        self.paint_battle(ctx, scene, map, MapOver::default(), area, buf);
    }

    /// [`paint_on`](Self::paint_on) the battle map, with what the battle
    /// paints with its scene, `over`: the effects drifting over it (tickets
    /// 1316, 1550: the picture look paints them, at the tier they play at;
    /// the glyph looks show none) and the small touches (ticket 1334: the picture
    /// look's frames, the glyph look's marks).
    pub fn paint_battle(
        &self,
        ctx: &Ctx,
        scene: &MapScene,
        map: Option<&Grid<TerrainId>>,
        over: MapOver<'_>,
        area: Rect,
        buf: &mut GlyphBuffer,
    ) {
        let ground_from = buf.items().len();
        let grid = self.grid_in(ctx);
        // engine-friction: engine#3286
        // A dark floor's layers (1278) and the element states (1440) are
        // this game's to paint.
        let mut lit = None;
        let ours = |k| dark::is_dark(k) || states::is_state(k);
        let (night, grounds) = if scene.ranges.iter().any(|l| ours(l.kind)) {
            let mut rest = scene.clone();
            let taken = (Night::take(&mut rest), Grounds::take(&mut rest));
            lit = Some(rest);
            taken
        } else {
            (None, None)
        };
        let scene = lit.as_ref().unwrap_or(scene);
        let look = match &self.units {
            Units::Glyph => Look::Glyph,
            Units::OneBit => Look::OneBit,
            Units::Sprite(tileset) if tileset.terrain.is_none() => Look::Glyph,
            Units::Sprite(_) => Look::Pictures { ground_from },
        };
        with_looks(ctx, |looks| {
            let mut paint = |units: &dyn UnitPainter<UnitView>| {
                let on_ground = grounds.as_ref().map(|grounds| OnTheGround {
                    units,
                    grounds,
                    look,
                    palette: &ctx.palette,
                });
                let units: &dyn UnitPainter<UnitView> = match &on_ground {
                    Some(g) => g,
                    None => units,
                };
                match &night {
                    Some(night) => {
                        let dark = InTheDark {
                            units,
                            night,
                            look,
                            ctx,
                        };
                        grid.paint(looks, scene, area, &dark, buf);
                    }
                    None => grid.paint(looks, scene, area, units, buf),
                }
            };
            match &self.units {
                Units::Glyph => paint(&GlyphUnits {
                    palette: &ctx.palette,
                }),
                Units::Sprite(tileset) => paint(&SpriteUnits {
                    ctx,
                    tileset,
                    map,
                    ground_from,
                    drifts: over.drifts,
                    grounds: grounds.as_ref(),
                    touches: over.touches,
                    reactions: over.reactions,
                    critters: over.critters,
                }),
                Units::OneBit => paint(&OneBitUnits::new(ctx, area)),
            }
        });
        // The glyph look's critters and touches: the font's marks, over
        // the map (1547, 1334).
        if matches!(look, Look::Glyph) && !(over.touches.is_empty() && over.critters.is_empty()) {
            let grid = grid.grid(scene, area);
            super::glyph::critters::paint(ctx, over.critters, &grid, buf);
            super::glyph::touches::paint(ctx, over.touches, (scene, &grid), buf);
        }
    }
}

/// What the battle paints with its map scene, beside it: the effects
/// drifting over the map (tickets 1316, 1550), the small touches (ticket 1334)
/// and the critters (ticket 1547). Nothing by default.
#[derive(Debug, Clone, Copy, Default)]
pub struct MapOver<'a> {
    /// The effects drifting over the map, bottom first: those the battle
    /// names.
    pub drifts: &'a [Drift],
    /// The small touches on the map now.
    pub touches: &'a [TouchView],
    /// The reactions playing on fallen units' tiles (ticket 1548).
    pub reactions: &'a [(Pos, ReactionView)],
    /// The critters on the map now (ticket 1547).
    pub critters: &'a [CritterView],
}

impl MapSkin {
    /// The kit's skin to paint with in `ctx`: the tileset's moving tiles
    /// move at the graphics tier it plays at, while idle motion is on
    /// (ticket 1315); otherwise every cell shows its first frame.
    fn grid_in(&self, ctx: &Ctx) -> &dyn GridSkin<UnitView> {
        let moving = match ctx.idle_motion {
            IdleMotion::On => self
                .moving
                .iter()
                .find(|(t, _)| *t == ctx.platform.graphics),
            IdleMotion::Off => None,
        };
        moving.map_or(self.grid.as_ref(), |(_, skin)| skin.as_ref())
    }
}

impl core::ops::Deref for MapSkin {
    type Target = dyn GridSkin<UnitView>;

    fn deref(&self) -> &Self::Target {
        self.grid.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::tests::ctx;

    #[test]
    fn only_a_sprite_skin_has_a_tileset_and_only_its_terrain_zooms() {
        for skin in [MapSkin::glyph(), MapSkin::playdate()] {
            assert_eq!(skin.tileset_id(), None);
            // A skin can't zoom unless it says it can.
            assert!(!skin.can_zoom());
            assert_eq!(skin.zoom(), None);
            assert!(skin.at_zoom(MapZoom::X2).is_none());
            assert_eq!(skin.at_art_size().name(), skin.name());
        }
        assert_eq!(MapSkin::glyph().name(), "glyph");
        assert_eq!(MapSkin::playdate().name(), "playdate");
    }

    /// Ticket 1522: a sprite skin zooms to 2× and 4× only. At the art's
    /// own size (as it is built, or [`MapSkin::at_art_size`]) it can zoom
    /// but is at neither, and it keeps its marks.
    #[test]
    fn a_sprite_skin_zooms_to_two_and_four_and_back_to_the_arts_size() {
        let art = MapSkin::sprite(ctx().game.content.tilesets["test"].clone());
        assert!(art.can_zoom());
        assert_eq!(art.zoom(), None);
        let (w, h) = art.tile_size();
        for zoom in MapZoom::ALL {
            let zoomed = art.at_zoom(zoom).unwrap();
            assert_eq!(zoomed.zoom(), Some(zoom));
            let f = zoom.factor();
            assert_eq!(zoomed.tile_size(), (w * f, h * f), "{zoom:?}");
            let marked = zoomed.with_marks(ThreatArrows::Straight, RangeStyle::Still);
            assert_eq!(marked.zoom(), Some(zoom));
            let back = marked.at_art_size();
            assert_eq!((back.zoom(), back.tile_size()), (None, (w, h)));
            assert!(back.can_zoom());
            assert_eq!(back.sprite_glyph, marked.sprite_glyph);
            assert_eq!(back.tileset_id(), Some("test"));
        }
    }

    #[test]
    fn the_picture_look_tints_ranges_at_150_percent_and_the_others_at_100() {
        let sprite = MapSkin::sprite(ctx().game.content.tilesets["test"].clone());
        for ranges in RangeStyle::ALL {
            let percent = |skin: &MapSkin| skin.range_show(ranges).strength_percent;
            assert_eq!(percent(&sprite), 150, "{ranges:?}");
            assert_eq!(percent(&MapSkin::glyph()), 100, "{ranges:?}");
            assert_eq!(percent(&MapSkin::playdate()), 100, "{ranges:?}");
            // The rest of the look is the range style's own.
            assert_eq!(sprite.range_show(ranges).with_strength(100), ranges.show());
        }
    }
}
