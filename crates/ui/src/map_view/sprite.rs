//! The sprite skin (ADR-0038, ADR-0049, ADR-0052): the battle map painted
//! from a tileset (`assets/tilesets/<id>.ron`, `trpg_content::tileset`):
//! the tactics kit's sprite skin (`shuyi_ui::grid::sprite`, ticket 1115)
//! over the tileset's terrain tiles, with this game's units as the
//! tileset's pictures ([`units`]).
//!
//! - A tileset **with terrain tiles** paints the whole map: a tile is the
//!   tileset's `tile_px` times the zoom, a size known only to the kit's
//!   skin (its `tile_size`). The ground is each tile's own picture and
//!   the tileset's layers over them, in the look the map asks for. The
//!   cursor is corner marks with a dark edge, inside its tile (ticket
//!   0444). A unit a battle note picks out stands on a light square
//!   (Claude's placeholder: nothing has decided it).
//! - A tileset **without** them paints only the units: terrain, ranges,
//!   the path and the cursor are the glyph skin's, on its tiles, and each
//!   unit's tile loses its terrain glyphs under the picture.
//!
//! Units look the same either way: see [`units`]. Over them, the arrows
//! at the edges the map goes on past ([`edges`]): the
//! pictures of [`EDGE_MARKS_PATH`] with terrain tiles, the glyph skin's
//! arrows on glyph terrain.

pub mod critters;
pub mod drift;
pub mod moving;
pub mod reactions;
pub mod states;
pub mod touches;
pub mod trees;
pub mod units;

use alloc::rc::Rc;

use shuyi_ui::grid::glyph::GlyphSkin;
use shuyi_ui::grid::skin::UnitPainter;
use shuyi_ui::grid::sprite::SpriteSkin;
use trpg_content::Tileset;
use trpg_content::image::EDGE_MARKS_PATH;

use super::edges::{self, Side};
use super::glyph::units::HP_BAR_H;
use super::glyph::{GLYPH, GlyphUnits, cell_of};
use super::grid::Grid;
use super::scene::{CritterView, MapScene, ReactionView, TouchView, UnitView};
use super::skin::{MapSkin, Units};
use super::states::Grounds;
use crate::color::{UiColor, to_channel};
use crate::glyph_buffer::{GlyphBuffer, Layer, Overlay, PxRect, Rect, Sprite};
use crate::screen::Ctx;
use crate::screens::battle::walk::SPRITE_WALK;
use crate::settings::MapZoom;

pub use shuyi_ui::grid::sprite::{side, src_rect};

impl MapSkin {
    /// The battle map painted from `tileset`, at the art's own size: named
    /// `"sprite"` when the tileset paints the whole map (and then it zooms
    /// to every [`MapZoom`]), `"sprite_units"` when only the units. Its
    /// walk is slower than the glyph skin's: a sprite is seen to walk.
    pub fn sprite(tileset: Tileset) -> Self {
        Self::sprite_on(tileset, GLYPH)
    }

    /// [`sprite`](Self::sprite), its colours and threat arrows `glyph`'s.
    pub(super) fn sprite_on(tileset: Tileset, glyph: GlyphSkin) -> Self {
        let zooms = MapZoom::ALL.map(MapZoom::factor);
        let grid = SpriteSkin::new(tileset.terrain.clone(), glyph, SPRITE_WALK).with_zooms(&zooms);
        let moving = moving::moving_skins(&grid, &tileset.frames);
        Self::new(Rc::new(grid), Units::Sprite(Rc::new(tileset))).with_sprite(glyph, moving)
    }
}

/// This game's units as the sprite skin shows them: under them, the trees
/// of the map's look and a light square for a unit a battle note picks
/// out (with terrain tiles), or the terrain's glyphs taken off a standing
/// unit's tile and the powder kegs' glyphs (on glyph terrain); then their
/// pictures, and their HP bars
/// and marks ([`units`]).
#[derive(Debug, Clone, Copy)]
pub struct SpriteUnits<'a> {
    /// The context: its palette, its images, the lead.
    pub ctx: &'a Ctx,
    /// The tileset the pictures come from.
    pub tileset: &'a Tileset,
    /// The whole map's terrain, if the screen knows it: where its trees
    /// stand ([`trees`]).
    pub map: Option<&'a trpg_core::Grid<trpg_core::TerrainId>>,
    /// The index in the buffer's items of the first the ground painted.
    pub ground_from: usize,
    /// The effects drifting over the map, bottom first (tickets 1316,
    /// 1550).
    pub drifts: &'a [drift::Drift],
    /// The element states on the map's tiles, if any (ticket 1535).
    pub grounds: Option<&'a Grounds>,
    /// The small touches on the map (ticket 1334).
    pub touches: &'a [TouchView],
    /// The reactions playing on fallen units' tiles (ticket 1548).
    pub reactions: &'a [(trpg_core::Pos, ReactionView)],
    /// The critters on the map (ticket 1547).
    pub critters: &'a [CritterView],
}

impl SpriteUnits<'_> {
    /// Paints the drifting effects that lie under the units (`under`), or
    /// those over them, in their order.
    fn paint_drifts(&self, under: bool, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        for drift in self.drifts.iter().filter(|d| d.under_units == under) {
            drift::paint(self.ctx, drift, scene, grid, self.map, buf);
        }
    }
}

impl UnitPainter<UnitView> for SpriteUnits<'_> {
    fn paint_under(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        if self.tileset.terrain.is_some() {
            if let Some(grounds) = self.grounds {
                states::paint_ground(self.ctx, grounds, scene, grid, buf);
            }
            trees::TreePainter {
                ctx: self.ctx,
                tileset: self.tileset,
                map: self.map,
                ground_from: self.ground_from,
            }
            .paint(scene, grid, buf);
            let light = self.ctx.palette.get(UiColor::Text);
            for unit in scene.units.iter().filter(|u| u.highlight) {
                if let Some(tile) = grid.rect(unit.pos) {
                    buf.add_overlay(Overlay::new(tile, light, Layer::Under));
                }
            }
            // Shade the player keeps off the units (1550): on the ground.
            self.paint_drifts(true, scene, grid, buf);
        } else {
            // A unit between two tiles walks over the glyphs of both, so
            // the ground it leaves isn't blank behind it.
            for unit in scene.units.iter().filter(|u| !u.between_tiles()) {
                if let Some((x, y)) = cell_of(grid, unit.pos) {
                    super::glyph::units::clear_glyphs(buf, x, y, unit.fade, unit.highlight);
                }
            }
            // On glyph terrain the kegs are glyphs too (the picture look's
            // are its tileset's props).
            let inks = super::glyph::keg_inks(&self.ctx.palette);
            super::glyph::paint_kegs(scene, grid, buf, inks);
        }
    }

    fn paint(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        // A reaction's burst at a unit's feet goes under it (1536), and so
        // do the critters on the ground (1547).
        let on = (scene, self.reactions);
        reactions::paint(self.ctx, on, grid, true, buf);
        critters::paint(self.ctx, self.critters, grid, false, buf);
        units::paint_pictures(self.ctx, self.tileset, scene, grid, buf);
        // Steam over the units, their outlines over it, then their bars.
        if let (Some(grounds), Some(_)) = (self.grounds, &self.tileset.terrain) {
            let steam = states::paint_steam(self.ctx, grounds, scene, grid, buf);
            let in_steam = (&steam, states::mask(states::IN_STEAM));
            units::paint_outlines(self.ctx, self.tileset, (scene, grid), in_steam, buf);
        }
        units::paint_marks(self.ctx, scene, grid, buf);
        reactions::paint(self.ctx, on, grid, false, buf);
        // The small touches over them all, a step's splash at a wading
        // unit's feet too (1334).
        touches::paint(self.ctx, self.touches, grid, buf);
        // The fliers over them (1547).
        critters::paint(self.ctx, self.critters, grid, true, buf);
    }

    // engine-friction: engine#3203, moves (game 1213 deletes it)
    fn paint_over(&self, scene: &MapScene, grid: &Grid, buf: &mut GlyphBuffer) {
        if self.tileset.terrain.is_none() {
            GlyphUnits {
                palette: &self.ctx.palette,
            }
            .paint_over(scene, grid, buf);
            return;
        }
        self.paint_drifts(false, scene, grid, buf);
        let Some(image) = self.ctx.game.content.images.id(EDGE_MARKS_PATH) else {
            return;
        };
        let opacity = to_channel(255.0 * edges::brightness(scene.clock_ms));
        for (side, tile) in edges::arrows(scene) {
            let Some(at) = grid.rect(tile) else {
                continue;
            };
            let dest = grid.zoomed((at.x, at.y), edge_dest(side, grid.art_tile()));
            let mut sprite = Sprite::new(image, edge_src(side), dest, Layer::Over);
            sprite.opacity = opacity;
            if let Some(clip) = dest.intersect(&grid.bounds()) {
                sprite.clip = clip;
                buf.add_sprite(sprite);
            }
        }
    }
}

// engine-friction: engine#3203, moves (game 1213 deletes it)
/// How far an edge arrow's box sits in from the view's edge, in pixels of
/// the art.
pub const EDGE_GAP: i32 = 1;

// engine-friction: engine#3203, moves (game 1213 deletes it)
/// The box of the `side` edge's arrow in [`EDGE_MARKS_PATH`]: the right
/// and the left arrow 8 × 13, then the down and the up arrow 13 × 8.
pub const fn edge_src(side: Side) -> PxRect {
    match side {
        Side::Right => Rect::new(0, 0, 8, 13),
        Side::Left => Rect::new(8, 0, 8, 13),
        Side::Down => Rect::new(16, 0, 13, 8),
        Side::Up => Rect::new(29, 0, 13, 8),
    }
}

// engine-friction: engine#3203, moves (game 1213 deletes it)
/// Where the `side` edge's arrow goes on its tile `tile` (at the art's
/// size): [`EDGE_GAP`] in from the view's edge, centred along it, and
/// above the HP bar, so it never covers a unit's bar.
pub fn edge_dest(side: Side, tile: PxRect) -> PxRect {
    let src = edge_src(side);
    let (w, h) = (src.w, src.h);
    let across = tile.x + (tile.w - w) / 2;
    let down = tile.y + (tile.h - HP_BAR_H - h) / 2;
    let (x, y) = match side {
        Side::Right => (tile.x + tile.w - EDGE_GAP - w, down),
        Side::Left => (tile.x + EDGE_GAP, down),
        Side::Down => (across, tile.y + tile.h - HP_BAR_H - h),
        Side::Up => (across, tile.y + EDGE_GAP),
    };
    Rect::new(x, y, w, h)
}

#[cfg(test)]
pub(crate) mod tests {
    use insta::assert_snapshot;
    use proptest::prelude::*;
    use trpg_core::{CharacterId, ClassId, Faction, Pos, UnitId};

    use super::*;
    use crate::color::Rgb;
    use crate::glyph_buffer::{Cell, Item, Rect, Sprite};
    use crate::map_view::glyph::tests::any_scene;
    use crate::map_view::grid::px_rect;
    use crate::map_view::scene::{
        CursorStyle, CursorView, Facing, STANDING_FRAME, ThreatView, UnitEffects, UnitView, range,
    };
    use crate::screen::tests::ctx;
    use crate::screens::battle::layout::MAP_VIEW;
    use shuyi_ui::grid::scene::RangesShown;
    use shuyi_ui::grid::{Ends, MapEdges};

    pub(crate) fn p(x: i32, y: i32) -> Pos {
        Pos::new(x, y)
    }

    /// The skin of the test tileset (24 × 24 tiles).
    pub(crate) fn skin(c: &Ctx) -> MapSkin {
        MapSkin::sprite(c.game.content.tilesets["test"].clone())
    }

    /// The skin of the test unit sheets: 16 × 20 units on glyph terrain.
    pub(crate) fn sheets(c: &Ctx) -> MapSkin {
        MapSkin::sprite(c.game.content.tilesets["test_units"].clone())
    }

    /// [`skin`] with `w × h` tiles.
    fn sized(c: &Ctx, w: u32, h: u32) -> MapSkin {
        let mut tileset = c.game.content.tilesets["test"].clone();
        if let Some(terrain) = &mut tileset.terrain {
            terrain.tile_px = (w, h);
        }
        MapSkin::sprite(tileset)
    }

    /// `skin` drawn at `zoom`, or as it is if it can't zoom (only the
    /// units painted from the tileset).
    pub(crate) fn zoomed(skin: MapSkin, zoom: MapZoom) -> MapSkin {
        skin.at_zoom(zoom).unwrap_or(skin)
    }

    /// `skin` with a picture for the test lord: the fallback's, moved to
    /// the left edge of its image.
    pub(crate) fn with_lord(skin: &MapSkin) -> MapSkin {
        let mut tileset = skin.tileset().unwrap().clone();
        let mut lord = tileset.fallback;
        lord.rect.x = 0;
        tileset
            .characters
            .insert(CharacterId("test_lord".into()), lord);
        MapSkin::sprite(tileset)
    }

    /// `skin` with the brigand's picture in a walking sheet: the test unit
    /// sheets' (the test tileset's own pictures don't walk).
    pub(crate) fn with_walking_brigand(c: &Ctx, skin: &MapSkin) -> MapSkin {
        let sheets = &c.game.content.tilesets["test_units"];
        let brigand = ClassId("brigand".into());
        let picture = sheets.classes[&brigand];
        let mut tileset = skin.tileset().unwrap().clone();
        tileset.classes.insert(brigand, picture);
        tileset.walking.insert(picture.image);
        MapSkin::sprite(tileset)
    }

    /// A buffer the size of the console, every cell `fill()`.
    pub(crate) fn blank() -> GlyphBuffer {
        GlyphBuffer::with_spec(
            <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
            fill(),
        )
    }

    pub(crate) fn fill() -> Cell {
        Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(4, 5, 6))
    }

    pub(crate) fn brigand(pos: Pos) -> UnitView {
        UnitView {
            id: UnitId(4),
            pos,
            faction: Faction::Enemy,
            label: "Br".into(),
            class: ClassId("brigand".into()),
            character: None,
            seat: crate::map_view::scene::Seat::AsItsClass,
            acted: false,
            fight: crate::map_view::scene::Fight::In,
            hp: (30, 30),
            effects: UnitEffects::default(),
            mark: None,
            reaction: None,
            own_element: None,
            fade: 0.0,
            highlight: false,
            facing: Facing::Down,
            frame: STANDING_FRAME,
            offset: (0.0, 0.0),
            flash: 0.0,
            sided: true,
        }
    }

    fn threat(tile: Pos, enemies: &[Pos]) -> ThreatView {
        ThreatView::new(tile, enemies.to_vec())
    }

    /// A 3 × 2 view from (0, 0): plains, but a forest at (1, 0).
    pub(crate) fn plains(c: &Ctx) -> MapScene {
        let display = &c.game.content.terrain.display;
        let mut scene = MapScene::new(p(0, 0), (3, 2));
        for tile in &mut scene.tiles {
            tile.terrain = display.id_of("plain");
        }
        scene.tile_mut(p(1, 0)).unwrap().terrain = display.id_of("forest");
        scene
    }

    /// `scene` painted by `skin` into a blank console, in the 6 × 4 cells
    /// from (2, 1): 48 × 64 px from (16, 16), so 2 × 2 tiles of 24 px with
    /// 8 px to spare above and below.
    pub(crate) fn painted(c: &Ctx, skin: &MapSkin, scene: &MapScene) -> GlyphBuffer {
        let mut buf = blank();
        skin.paint(c, scene, Rect::new(2, 1, 6, 4), &mut buf);
        buf
    }

    /// A small scene with one of everything, painted: the frame's items.
    #[test]
    fn sprite_skin_snapshot() {
        let c = ctx();
        let s = skin(&c);
        let mut scene = plains(&c);
        scene.tint([p(0, 0)], range::MOVE);
        scene.tile_mut(p(1, 0)).unwrap().flashes.push(0.5);
        let mut lord = brigand(p(0, 0));
        lord.faction = Faction::Player;
        lord.class = ClassId("exile".into());
        lord.hp = (5, 30);
        scene.push_unit(lord);
        let mut enemy = brigand(p(1, 1));
        enemy.acted = true;
        enemy.effects.penalty = true;
        scene.push_unit(enemy);
        scene.path = vec![p(0, 0), p(0, 1)];
        scene.cursor = Some(CursorView::new(p(0, 1), 1.0, CursorStyle::Corners));
        let text = painted(&c, &s, &scene).to_snapshot(&c.palette);
        let items = text.split("--- overlays ---\n").nth(1).unwrap_or_default();
        assert_snapshot!(items);
    }

    /// The map goes on past every side.
    pub(crate) fn every_edge() -> MapEdges {
        let both = Ends {
            before: true,
            after: true,
        };
        MapEdges { x: both, y: both }
    }

    /// The edge arrows a skin paints for `scene` in `area`: the sprites of
    /// [`EDGE_MARKS_PATH`].
    fn edge_arrows(c: &Ctx, skin: &MapSkin, scene: &MapScene, area: Rect) -> Vec<Sprite> {
        let marks = c.game.content.images.id(EDGE_MARKS_PATH);
        let mut buf = blank();
        skin.paint(c, scene, area, &mut buf);
        let sprites = buf.sprites().into_iter();
        sprites.filter(|s| Some(s.image) == marks).collect()
    }

    #[test]
    fn an_edge_arrow_sits_on_its_middle_tile_above_the_hp_bar_and_fades() {
        let c = ctx();
        let s = skin(&c);
        let area = Rect::new(0, 0, 9, 5);
        let mut scene = MapScene::new(p(0, 0), (3, 3));
        scene.set_terrain(|_| c.game.content.terrain.display.id_of("plain"));
        assert_eq!(edge_arrows(&c, &s, &scene, area), []);
        scene.more = every_edge();
        // 24-px tiles from (0, 4) (72 px centred in 80): the right arrow
        // on (2, 1), the left on (0, 1), the down arrow on (1, 2) and the
        // up arrow on (1, 0).
        let expected = [
            (Rect::new(0, 0, 8, 13), Rect::new(63, 32, 8, 13)),
            (Rect::new(8, 0, 8, 13), Rect::new(1, 32, 8, 13)),
            (Rect::new(16, 0, 13, 8), Rect::new(29, 66, 13, 8)),
            (Rect::new(29, 0, 13, 8), Rect::new(29, 5, 13, 8)),
        ];
        for (clock_ms, opacity) in [(0, 255), (500, 89)] {
            scene.clock_ms = clock_ms;
            let got = edge_arrows(&c, &s, &scene, area);
            let placed: Vec<_> = got.iter().map(|a| (a.src, a.dest)).collect();
            assert_eq!(placed, expected);
            for arrow in got {
                assert_eq!(
                    (arrow.opacity, arrow.clip, arrow.layer),
                    (opacity, arrow.dest, Layer::Over)
                );
                // Never on a tile's HP bar: its bottom 2 px.
                let bottom = ((arrow.dest.y - 4) / 24 + 1) * 24 + 4 - HP_BAR_H;
                assert!(arrow.dest.y + arrow.dest.h <= bottom, "{arrow:?}");
            }
        }
        // Only the sides the map goes on past.
        scene.more = MapEdges::of_view(scene.origin, scene.size, (5, 3));
        let got = edge_arrows(&c, &s, &scene, area);
        assert_eq!(
            got.iter().map(|a| a.src).collect::<Vec<_>>(),
            [expected[0].0]
        );
    }

    #[test]
    fn on_glyph_terrain_the_edge_arrows_are_the_glyph_skins() {
        let c = ctx();
        let mut scene = plains(&c);
        scene.more.x.after = true;
        let s = sheets(&c);
        assert_eq!(edge_arrows(&c, &s, &scene, Rect::new(2, 1, 6, 4)), []);
        let buf = painted(&c, &s, &scene);
        // The view's right column, its middle row: tile (2, 0).
        assert_eq!(buf.get(7, 1).map(|cell| cell.glyph), Some('→'));
    }

    /// One change to a scene the skin must show.
    struct Feature {
        name: &'static str,
        without: MapScene,
        with: MapScene,
    }

    /// The names of the fields at the top of `debug`, a struct's `{:#?}`.
    fn fields(debug: &str) -> Vec<&str> {
        debug
            .lines()
            .filter_map(|line| line.strip_prefix("    "))
            .filter(|line| !line.starts_with(' '))
            .filter_map(|line| line.split_once(':').map(|(name, _)| name))
            .collect()
    }

    /// Names every field of a scene, its tiles, its units and its cursor,
    /// so a new one fails (to compile, or this check) until it is listed
    /// here and given a feature in [`features`], or the reason it has none.
    /// The engine's scene, tile and cursor can't be destructured outside
    /// it (`#[non_exhaustive]`): their fields are checked by name.
    fn every_field_is_listed(scene: &MapScene) {
        let scene_fields = [
            "origin", // where the tiles are: every feature moves with it
            "size",   // how many tiles: likewise
            "more",
            "tiles",
            "ranges",
            // Painted only by a tileset with layers, and one with other
            // looks: the kit's sprite skin's tests (`shuyi_ui::grid`).
            "rim",
            "look",
            "units",
            "cursor",
            "path",
            "threat",
            "clock_ms",
            "ranges_shown",
        ];
        assert_eq!(fields(&format!("{scene:#?}")), scene_fields);
        // A tile is `#[non_exhaustive]` too: the check of its `Debug` fields
        // is what catches a new one.
        assert_eq!(
            fields(&format!("{:#?}", scene.tiles[0])),
            ["terrain", "flashes", "becomes"]
        );
        let UnitView {
            id: _,    // which unit it is: not shown
            label: _, // the glyph skin's; this skin shows the picture instead
            pos: _,
            faction: _,
            class: _,
            character: _,
            seat: _, // the picture on foot (1455), not a field of its own
            acted: _,
            fight: _,
            hp: _,
            effects:
                UnitEffects {
                    bonus: _,
                    penalty: _,
                },
            mark: _, // painted from bursts.ron's sheets (1536): sprite/reactions/tests.rs
            reaction: _,
            own_element: _, // still, from the same sheets (1537): sprite/reactions/tests.rs
            fade: _,
            highlight: _,
            facing: _,
            frame: _,
            offset: _,
            flash: _,
            sided: _,
        } = &scene.units[0];
        let cursor = CursorView::new(p(0, 0), 1.0, CursorStyle::Corners);
        assert_eq!(
            fields(&format!("{cursor:#?}")),
            ["pos", "brightness", "style"]
        );
    }

    /// Every feature of a [`MapScene`], each as a scene without it and the
    /// same scene with it. Every field of the scene is listed below, so a
    /// new one fails until it is listed here too, with a feature or the
    /// reason it has none.
    fn features(c: &Ctx) -> Vec<Feature> {
        let display = &c.game.content.terrain.display;
        let mut base = plains(c);
        base.push_unit(brigand(p(1, 1)));
        every_field_is_listed(&base);
        let feature = |name, change: &dyn Fn(&mut MapScene)| {
            let mut with = base.clone();
            change(&mut with);
            Feature {
                name,
                without: base.clone(),
                with,
            }
        };
        let unit = |change: fn(&mut UnitView)| move |s: &mut MapScene| change(&mut s.units[0]);
        let mut out = vec![
            feature("terrain", &|s| s.tiles[0].terrain = display.id_of("water")),
            feature("flash", &|s| s.tiles[0].flashes.push(0.5)),
            feature("becomes", &|s| s.tiles[0].becomes = display.id_of("water")),
            feature("unit pos", &unit(|u| u.pos = p(0, 1))),
            feature("faction", &unit(|u| u.faction = Faction::Player)),
            feature("class", &unit(|u| u.class = ClassId("mage".into()))),
            feature(
                "character",
                &unit(|u| u.character = Some(CharacterId("test_lord".into()))),
            ),
            feature("acted", &unit(|u| u.acted = true)),
            feature(
                "down",
                &unit(|u| u.fight = crate::map_view::scene::Fight::Down),
            ),
            feature("hp", &unit(|u| u.hp.0 = 10)),
            feature("bonus", &unit(|u| u.effects.bonus = true)),
            feature("penalty", &unit(|u| u.effects.penalty = true)),
            feature("fade", &unit(|u| u.fade = 0.25)),
            feature("highlight", &unit(|u| u.highlight = true)),
            feature("facing", &unit(|u| u.facing = Facing::Left)),
            feature("frame", &unit(|u| u.frame = 0)),
            feature("offset", &unit(|u| u.offset = (-0.5, 0.0))),
            feature("unit flash", &unit(|u| u.flash = 0.5)),
            feature("sided", &unit(|u| u.sided = false)),
            feature("path", &|s| s.path = vec![p(0, 0), p(1, 0)]),
            feature("threat", &|s| s.threat = Some(threat(p(0, 0), &[p(1, 1)]))),
            feature("more", &|s| s.more.x.before = true),
        ];
        // The clock moves the marks: an arrow rests, then is bounced.
        let mut clock = feature("clock", &|s| s.clock_ms = units::BOUNCE_MS);
        clock.without.units[0].effects.bonus = true;
        clock.with.units[0].effects.bonus = true;
        out.push(clock);
        for kind in range::ALL {
            out.push(feature("range", &move |s| s.tint([p(0, 0)], kind)));
        }
        // Ranges opened this moment haven't spread to their tile yet
        // (ticket 0923).
        let opened = RangesShown::new(p(0, 0), 0);
        let mut spread = feature("ranges shown", &move |s| s.ranges_shown = Some(opened));
        spread.without.tint([p(0, 0)], range::MOVE);
        spread.with.tint([p(0, 0)], range::MOVE);
        out.push(spread);
        let styles = [
            CursorStyle::Corners,
            CursorStyle::LargeCorners,
            CursorStyle::TileGlow,
        ];
        for style in styles {
            match style {
                CursorStyle::Corners | CursorStyle::LargeCorners | CursorStyle::TileGlow => {}
                // The engine's styles are `#[non_exhaustive]`: a new one no
                // longer fails to compile here, so add it to `styles` by hand.
                _ => unreachable!("a cursor style missing from this list: {style:?}"),
            }
            let at = move |brightness| CursorView::new(p(0, 1), brightness, style);
            out.push(feature("cursor", &move |s| s.cursor = Some(at(1.0))));
            let mut dim = feature("cursor brightness", &move |s| s.cursor = Some(at(0.5)));
            dim.without.cursor = Some(at(1.0));
            out.push(dim);
        }
        out
    }

    /// For each feature of a scene, the skin's frame with it differs from
    /// the frame without it: nothing in a scene goes unpainted (ADR-0038).
    /// Under the skin of a tileset with terrain tiles, and under the mixed
    /// skin of one without (units as sprites on glyph terrain).
    #[test]
    fn every_scene_feature_is_painted() {
        let c = ctx();
        let own = with_walking_brigand(&c, &with_lord(&skin(&c)));
        for s in [own, with_lord(&sheets(&c))] {
            let features = features(&c);
            // The fields, the ranges, the cursors and the spread (0923).
            assert_eq!(features.len(), 23 + range::ALL.len() + 6 + 1);
            for f in features {
                assert_ne!(f.without, f.with, "{}: no change", f.name);
                let (without, with) = (painted(&c, &s, &f.without), painted(&c, &s, &f.with));
                assert_ne!(without, with, "{} under {}: not painted", f.name, s.name());
            }
        }
    }

    #[test]
    fn a_tileset_without_terrain_paints_units_on_the_glyph_skins_ground() {
        let c = ctx();
        let s = sheets(&c);
        assert_eq!(
            (s.name(), s.tileset_id()),
            ("sprite_units", Some("test_units"))
        );
        assert_eq!(skin(&c).tileset_id(), Some("test"));
        // The glyph skin's tiles: 16 × 16 px, 42 × 30 in the map area.
        assert_eq!(s.tile_size(), (16, 16));
        assert_eq!(
            s.view_tiles(MAP_VIEW),
            MapSkin::glyph().view_tiles(MAP_VIEW)
        );
        let area = Rect::new(2, 1, 6, 2);
        let mut scene = plains(&c);
        scene.tint([p(1, 0)], range::MOVE);
        scene.path = vec![p(0, 0), p(1, 0)];
        scene.cursor = Some(CursorView::new(p(2, 1), 1.0, CursorStyle::Corners));
        assert_eq!(
            s.tile_px(&scene, area, p(1, 1)),
            MapSkin::glyph().tile_px(&scene, area, p(1, 1))
        );
        assert_eq!(
            s.tile_px(&scene, area, p(1, 1)),
            Some(Rect::new(32, 32, 16, 16))
        );
        // With no unit, the frame is the glyph skin's.
        let paint = |skin: &MapSkin, scene: &MapScene| {
            let mut buf = blank();
            skin.paint(&c, scene, area, &mut buf);
            buf
        };
        assert_eq!(paint(&s, &scene), paint(&MapSkin::glyph(), &scene));
        // With one: its tile keeps its background and loses its glyphs,
        // and nothing else of the ground changes.
        let ground = paint(&MapSkin::glyph(), &scene);
        scene.push_unit(brigand(p(1, 0)));
        let buf = paint(&s, &scene);
        for y in 0..32 {
            for x in 0..100 {
                let (ours, theirs) = (buf.get(x, y).unwrap(), ground.get(x, y).unwrap());
                if y == 1 && (4..6).contains(&x) {
                    assert_eq!((ours.glyph, ours.bg), (' ', theirs.bg), "({x}, {y})");
                    assert_ne!(theirs.glyph, ' ');
                } else {
                    assert_eq!(ours, theirs, "({x}, {y})");
                }
            }
        }
        // A unit between two tiles walks over the glyphs: none is cleared,
        // on the tile it leaves or the one it walks to.
        let mut walking = scene.clone();
        walking.units[0].offset = (0.5, 0.0);
        let walked = paint(&s, &walking);
        for x in 4..8 {
            assert_eq!(walked.get(x, 1), ground.get(x, 1), "({x}, 1)");
        }
        // The unit's sprites and bar go between the path's line and its
        // arrowhead; the cursor's marks stay last.
        let path = c.palette.get(UiColor::Path);
        let cursor = c.palette.get(UiColor::Cursor);
        let kinds: Vec<&str> = buf
            .items()
            .iter()
            .map(|i| match i {
                Item::Sprite(s) if s.layer == Layer::Over => "sprite",
                Item::Sprite(_) => "under",
                Item::Rect(o) if o.color == path => "path",
                Item::Rect(o) if o.color == cursor => "cursor",
                Item::Rect(_) => "bar",
                _ => "other",
            })
            .collect();
        // First, under everything, the move tile's outline and its slab's
        // shadow (ticket 0923: four sides, and below and right).
        let mut expect = vec!["bar"; 6];
        expect.push("path");
        expect.extend(["sprite"; 5]);
        expect.push("bar");
        expect.extend(["path"; 6]);
        expect.extend(["cursor"; 8]);
        assert_eq!(kinds, expect);
        // A unit picked out stands on the terrain's glyph colour; one
        // falling fades out as the glyphs come back.
        let display = &c.game.content.terrain.display;
        let forest = display.get(display.id_of("forest").unwrap()).unwrap();
        let fg = c.palette.lookup(&forest.fg).unwrap();
        scene.units[0].highlight = true;
        assert_eq!(paint(&s, &scene).get(4, 1).map(|c| c.bg), Some(fg));
        scene.units[0] = brigand(p(1, 0)).fading(0.75);
        let falling = paint(&s, &scene);
        assert_eq!(falling.get(4, 1).map(|c| c.glyph), Some(forest.glyphs[0]));
        assert_eq!(falling.sprites().len(), 1);
        assert_eq!(falling.sprites()[0].opacity, 64);
    }

    /// The same small scene under the mixed skin: glyph cells and the
    /// units' sprites.
    #[test]
    fn sprite_units_skin_snapshot() {
        let c = ctx();
        let s = sheets(&c);
        let mut scene = plains(&c);
        scene.tint([p(0, 0)], range::MOVE);
        let mut lord = brigand(p(0, 0));
        lord.faction = Faction::Player;
        lord.class = ClassId("exile".into());
        lord.hp = (5, 30);
        lord.effects.bonus = true;
        scene.push_unit(lord);
        // Below the lord: shaved at its tile's top edge, its mark lowered.
        let mut enemy = brigand(p(0, 1));
        enemy.acted = true;
        enemy.effects.penalty = true;
        scene.push_unit(enemy);
        scene.push_unit(brigand(p(2, 1)).highlighted(true));
        scene.cursor = Some(CursorView::new(p(1, 1), 1.0, CursorStyle::Corners));
        let mut buf = GlyphBuffer::new(10, 4, fill());
        s.paint(&c, &scene, Rect::new(2, 1, 6, 2), &mut buf);
        assert_snapshot!(buf.to_snapshot(&c.palette));
    }

    prop_compose! {
        pub(crate) fn any_area()(area in (-6..104i32, -4..34i32, -2..110i32, -2..40i32)) -> Rect {
            Rect::new(area.0, area.1, area.2, area.3)
        }
    }

    proptest! {
        /// Whatever the scene, the area (even one partly off the console),
        /// the tile size and the zoom, the skin changes no cell and adds no
        /// item
        /// (rectangle or sprite) outside the area's pixels.
        #[test]
        fn sprite_skin_paints_only_the_area(
            scene in any_scene(),
            area in any_area(),
            tile in (8..=64u32, 8..=64u32),
            zoom in prop::sample::select(MapZoom::ALL.to_vec()),
        ) {
            let c = ctx();
            let mut buf = blank();
            let skin = zoomed(sized(&c, tile.0, tile.1), zoom);
            skin.paint(&c, &scene, area, &mut buf);
            for y in 0..32 {
                for x in 0..100 {
                    prop_assert_eq!(buf.get(x, y), Some(&fill()), "cell ({}, {})", x, y);
                }
            }
            let px = px_rect(area);
            for item in buf.items() {
                let seen = item.visible();
                prop_assert_eq!(seen.intersect(&px), Some(seen), "{:?} in {:?}", item, area);
            }
        }

        /// Ticket 1522: whatever the scene, at either zoom every picture
        /// the skin paints (ground, trees, units, their marks, the edge
        /// arrows) is its art times the zoom, so a pixel of the art is a
        /// whole number of screen pixels on a 1920 × 1080 screen, where the
        /// console is drawn 1.5 times: six at 4×, three at 2×.
        #[test]
        fn every_picture_is_its_art_times_the_zoom(
            scene in any_scene(),
            zoom in prop::sample::select(MapZoom::ALL.to_vec()),
        ) {
            let c = ctx();
            let mut buf = blank();
            let skin = zoomed(with_walking_brigand(&c, &with_lord(&skin(&c))), zoom);
            skin.paint(&c, &scene, MAP_VIEW, &mut buf);
            let f = zoom.factor();
            // An even zoom: 1.5 times it is whole.
            prop_assert_eq!(f % 2, 0);
            for sprite in buf.sprites() {
                let (w, h) = (sprite.dest.w, sprite.dest.h);
                prop_assert_eq!((w, h), (sprite.src.w * f, sprite.src.h * f), "{:?}", sprite);
            }
        }

        /// Whatever the scene and the area, the mixed skin (units as
        /// sprites on glyph terrain) changes no cell outside the area and
        /// adds no item outside its pixels.
        #[test]
        fn sprite_units_skin_paints_only_the_area(scene in any_scene(), area in any_area()) {
            let c = ctx();
            let mut buf = blank();
            sheets(&c).paint(&c, &scene, area, &mut buf);
            for y in 0..32 {
                for x in 0..100 {
                    if !area.contains(x, y) {
                        prop_assert_eq!(buf.get(x, y), Some(&fill()), "cell ({}, {})", x, y);
                    }
                }
            }
            let px = px_rect(area);
            for item in buf.items() {
                let seen = item.visible();
                prop_assert_eq!(seen.intersect(&px), Some(seen), "{:?} in {:?}", item, area);
            }
        }
    }
}
