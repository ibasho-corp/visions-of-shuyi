use proptest::prelude::*;
use trpg_core::{ClassId, Faction, TerrainId, UnitId};

use super::*;
use crate::glyph_buffer::Cell;
use crate::map_view::grid::px_rect;
use shuyi_ui::grid::skin::GridSkin;
use shuyi_ui::grid::{Ends, MapEdges};
use trpg_core::Pos;

use crate::color::Rgb;
use crate::glyph_buffer::Rect;
use crate::map_view::scene::{
    CursorStyle, CursorView, Facing, RangeLayer, RangeName, STANDING_FRAME, ThreatView, TileView,
    UnitEffects, range,
};
use crate::map_view::skin::{MapSkin, with_looks};
use crate::map_view::threat;
use crate::screen::tests::ctx;
use crate::screens::battle::layout::MAP_VIEW;

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

#[test]
fn the_battle_map_area_shows_a_tile_per_two_cells_across_and_one_down() {
    assert_eq!(MapSkin::glyph().name(), "glyph");
    let view = (MAP_VIEW.w / 2, MAP_VIEW.h);
    assert_eq!(MapSkin::glyph().view_tiles(MAP_VIEW), view);
    // Where a tile is: the kit's glyph skin's. A 14 × 8 map centred.
    let origin = Pos::new(-(view.0 - 14) / 2, -(view.1 - 8) / 2);
    let scene = MapScene::new(origin, view);
    let tile = MapSkin::glyph().tile_px(&scene, MAP_VIEW, Pos::new(0, 0));
    assert_eq!(
        tile,
        Some(Rect::new(-origin.x * 16, -origin.y * 16, 16, 16))
    );
    let past = Pos::new(origin.x + view.0, origin.y + view.1);
    assert_eq!(MapSkin::glyph().tile_px(&scene, MAP_VIEW, past), None);
    let (w, h) = (MAP_VIEW.w * 8, MAP_VIEW.h * 16);
    assert_eq!(px_rect(MAP_VIEW), Rect::new(0, 0, w, h));
    // An odd cell is left over; an empty area shows nothing.
    assert_eq!(MapSkin::glyph().view_tiles(Rect::new(3, 4, 7, 5)), (3, 5));
    assert_eq!(MapSkin::glyph().view_tiles(Rect::new(0, 0, -4, -1)), (0, 0));
}

#[test]
fn ranges_have_their_palette_colours() {
    // The kit's skin walks at this game's glyph pace, and its cursor stays
    // above the HP bar.
    assert_eq!(GridSkin::<UnitView>::walk(&GLYPH), GLYPH_WALK);
    assert_eq!(GLYPH.foot_px, units::HP_BAR_H);
    let p = &ctx().palette;
    let colour = |kind: RangeName| p.lookup(kind.0);
    assert_eq!(colour(range::DANGER), Some(p.get(UiColor::DangerZone)));
    assert_eq!(colour(range::MOVE), Some(p.get(UiColor::MoveRange)));
    assert_eq!(colour(range::ATTACK), Some(p.get(UiColor::AttackRange)));
    assert_eq!(colour(range::HEAL), Some(p.get(UiColor::HealRange)));
}

/// A buffer the size of the console, every cell `fill()`.
fn blank() -> GlyphBuffer {
    GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        fill(),
    )
}

fn fill() -> Cell {
    Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(4, 5, 6))
}

fn brigand(pos: Pos) -> UnitView {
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

/// The glyph skin's look doesn't turn, step or glide (ticket 0440): a
/// unit's facing, walking frame and offset change nothing it paints.
#[test]
fn a_units_facing_frame_and_offset_change_nothing() {
    let c = ctx();
    let mut scene = MapScene::new(Pos::new(0, 0), (3, 2));
    scene.push_unit(brigand(Pos::new(1, 1)));
    let paint = |scene: &MapScene| {
        let mut buf = blank();
        MapSkin::glyph().paint(&c, scene, Rect::new(2, 1, 6, 4), &mut buf);
        buf
    };
    let still = paint(&scene);
    assert_ne!(still, blank());
    for facing in [Facing::Left, Facing::Right, Facing::Up] {
        for frame in [0, 2] {
            let mut walking = scene.clone();
            walking.units[0].facing = facing;
            walking.units[0].frame = frame;
            walking.units[0].offset = (0.5, -0.5);
            assert_eq!(paint(&walking), still, "{facing:?} {frame}");
        }
    }
}

/// Someone on a conversation's place, on no side (0738), has their label
/// in the text's colour, not a side's, and no HP bar.
#[test]
fn a_unit_on_no_side_is_labelled_in_the_text_colour() {
    let c = ctx();
    let paint = |unit: UnitView| {
        let mut scene = MapScene::new(Pos::new(0, 0), (3, 2));
        scene.push_unit(unit);
        let mut buf = blank();
        MapSkin::glyph().paint(&c, &scene, Rect::new(2, 1, 6, 4), &mut buf);
        buf
    };
    // Tile (1, 1): cells (4, 2) and (5, 2). Hurt: both parts of the bar.
    let hurt = UnitView {
        hp: (20, 30),
        ..brigand(Pos::new(1, 1))
    };
    let sided = paint(hurt.clone());
    let label = |buf: &GlyphBuffer| buf.get(4, 2).map(|cell| (cell.glyph, cell.fg));
    assert_eq!(label(&sided), Some(('B', c.palette.get(UiColor::Enemy))));
    let none = paint(hurt.on_no_side());
    assert_eq!(label(&none), Some(('B', c.palette.get(UiColor::Text))));
    assert_eq!(none.overlays().len() + 2, sided.overlays().len());
}

/// A highlighted unit (one a battle note is about, 0411) has its tile's
/// colours swapped: its letters in the terrain's background colour on
/// its side's.
#[test]
fn a_highlighted_unit_has_its_tiles_colours_swapped() {
    let c = ctx();
    let pal = &c.palette;
    let display = &c.game.content.terrain.display;
    let plain_id = display.id_of("plain").unwrap();
    let bg = pal.lookup(&display.get(plain_id).unwrap().bg).unwrap();
    let mut scene = MapScene::new(p(0, 0), (1, 1));
    scene.set_terrain(|_| Some(plain_id));
    let paint = |scene: &MapScene| {
        let mut buf = blank();
        MapSkin::glyph().paint(&c, scene, Rect::new(0, 0, 2, 1), &mut buf);
        (*buf.get(0, 0).unwrap(), *buf.get(1, 0).unwrap())
    };
    let enemy = pal.get(UiColor::Enemy);
    scene.push_unit(brigand(p(0, 0)));
    assert_eq!(
        paint(&scene),
        (Cell::new('B', enemy, bg), Cell::new('r', enemy, bg))
    );
    scene.units[0].highlight = true;
    assert_eq!(
        paint(&scene),
        (Cell::new('B', bg, enemy), Cell::new('r', bg, enemy))
    );
}

/// The threat arrows are the kit's (`shuyi_ui::grid::threat`), in this
/// game's colours: the enemy's. The glyph skin draws them as arcs by
/// default, and as each Threat arrows option's shape (ticket 0908).
#[test]
fn each_threat_arrows_option_draws_its_shape() {
    let c = ctx();
    let area = Rect::new(10, 5, 8, 3);
    let mut scene = MapScene::new(p(2, 2), (4, 3));
    scene.push_unit(brigand(p(5, 3)));
    let threat = ThreatView::new(p(3, 2), vec![p(5, 3)]);
    let paint = |skin: &MapSkin, scene: &MapScene| {
        let mut buf = blank();
        skin.paint(&c, scene, area, &mut buf);
        buf.overlays()
    };
    let before = paint(&MapSkin::glyph(), &scene).len();
    scene.threat = Some(threat.clone());
    let colors = with_looks(&c, |looks| looks.threat(&MAP_COLORS));
    assert_eq!(colors.arrow, c.palette.get(UiColor::Enemy));
    let grid = Layout::new(&scene, area).grid();
    let shaped =
        |shape| threat::threat_overlays_shaped(&threat, &grid, threat::Start::Edge, shape, colors);
    let arrows = |skin: &MapSkin| paint(skin, &scene)[before..].to_vec();
    assert_eq!(arrows(&MapSkin::glyph()), shaped(threat::Shape::Arc));
    for option in crate::ThreatArrows::ALL {
        let skin = MapSkin::glyph().with_marks(option, crate::RangeStyle::Slab);
        assert_eq!(arrows(&skin), shaped(option.shape()), "{option:?}");
    }
}

/// The building tiles (ticket 0322): the house, the gate and the throne
/// are each one picture over the tile's two cells, our own glyphs, in
/// their colours; the fort keeps its battlements.
#[test]
fn the_building_tiles_are_one_picture_each() {
    let c = ctx();
    let pal = &c.palette;
    let display = &c.game.content.terrain.display;
    let tiles = [
        ("fort", ['╦', '╦'], "fort", "fort_bg"),
        ("house", ['☖', '☗'], "wood", "wood_bg"),
        ("gate", ['⛨', '⛩'], "fort", "stone_bg"),
        ("throne", ['♔', '♕'], "fort", "floor_bg"),
    ];
    let mut scene = MapScene::new(p(0, 0), (4, 1));
    for (x, (id, ..)) in (0..).zip(tiles) {
        scene.tile_mut(p(x, 0)).unwrap().terrain = display.id_of(id);
    }
    let mut buf = blank();
    MapSkin::glyph().paint(&c, &scene, Rect::new(0, 0, 8, 1), &mut buf);
    for (x, (id, [left, right], fg, bg)) in (0..).zip(tiles) {
        let (fg, bg) = (pal.lookup(fg).unwrap(), pal.lookup(bg).unwrap());
        let cells = (*buf.get(2 * x, 0).unwrap(), *buf.get(2 * x + 1, 0).unwrap());
        let expected = (Cell::new(left, fg, bg), Cell::new(right, fg, bg));
        assert_eq!(cells, expected, "{id}");
    }
}

#[test]
fn an_arrow_in_the_cursors_colour_on_each_edge_the_map_goes_on_past() {
    let c = ctx();
    let pal = &c.palette;
    let plain_id = c.game.content.terrain.display.id_of("plain").unwrap();
    let plain = c.game.content.terrain.display.get(plain_id).unwrap();
    let bg = pal.lookup(&plain.bg).unwrap();
    let area = Rect::new(10, 5, 8, 3);
    let mut scene = MapScene::new(p(2, 2), (4, 3));
    scene.set_terrain(|_| Some(plain_id));
    // On the right edge's tile: the second letter of its label gives way.
    scene.push_unit(brigand(p(5, 3)));
    let paint = |scene: &MapScene| {
        let mut buf = blank();
        MapSkin::glyph().paint(&c, scene, area, &mut buf);
        buf
    };
    let none = paint(&scene);
    let all = Ends {
        before: true,
        after: true,
    };
    scene.more = MapEdges { x: all, y: all };
    let arrows = [
        ((17, 6), '→'),
        ((10, 6), '←'),
        ((12, 7), '↓'),
        ((12, 5), '↑'),
    ];
    for (clock_ms, k) in [(0, 1.0), (500, edges::FAINTEST)] {
        scene.clock_ms = clock_ms;
        let buf = paint(&scene);
        let fg = bg.lerp(pal.get(UiColor::Cursor), k);
        for ((x, y), glyph) in arrows {
            assert_eq!(buf.get(x, y), Some(&Cell::new(glyph, fg, bg)), "{glyph}");
        }
        // Every other cell is as without the arrows; the overlays too.
        for y in 5..8 {
            for x in 10..18 {
                if !arrows.iter().any(|&(at, _)| at == (x, y)) {
                    assert_eq!(buf.get(x, y), none.get(x, y), "({x}, {y})");
                }
            }
        }
        assert_eq!(buf.overlays(), none.overlays());
    }
    assert_eq!(none.get(16, 6).map(|c| c.glyph), Some('B'));
}

prop_compose! {
    pub(crate) fn any_pos()(x in -25..60i32, y in -25..60i32) -> Pos {
        Pos::new(x, y)
    }
}

prop_compose! {
    pub(crate) fn any_tile()(
        // Past the last terrain too: an id no terrain has.
        terrain in prop::option::of(0u16..36),
        flashes in prop::collection::vec(0.0f32..1.0, 0..2),
        becomes in prop::option::of(0u16..36),
    ) -> TileView {
        let mut tile = TileView::new(terrain.map(TerrainId));
        tile.flashes = flashes;
        tile.becomes = becomes.map(TerrainId);
        tile
    }
}

prop_compose! {
    pub(crate) fn any_range()(
        kind in prop::sample::select(range::ALL.to_vec()),
        tiles in prop::collection::vec(any_pos(), 0..30),
    ) -> RangeLayer {
        RangeLayer::new(kind, tiles)
    }
}

prop_compose! {
    pub(crate) fn any_unit()(
        pos in any_pos(),
        label in "[A-Za-z]{0,4}",
        hp in -5..40i32,
        flags in 0u8..16,
        fade in -0.5f32..1.5,
        facing in prop::sample::select(vec![
            Facing::Down,
            Facing::Left,
            Facing::Right,
            Facing::Up,
        ]),
        frame in 0u8..5,
        offset in prop::option::of((-1.5f32..1.5, -1.5f32..1.5)),
    ) -> UnitView {
        UnitView {
            label,
            acted: flags & 1 != 0,
            fight: crate::map_view::scene::Fight::In,
            effects: UnitEffects {
                bonus: flags & 2 != 0,
                penalty: flags & 8 != 0,
            },
            highlight: flags & 4 != 0,
            hp: (hp, 30),
            fade,
            facing,
            frame,
            offset: offset.unwrap_or_default(),
            ..brigand(pos)
        }
    }
}

prop_compose! {
    pub(crate) fn any_cursor()(
        pos in any_pos(),
        brightness in 0.5f32..1.0,
        style in prop::sample::select(vec![
            CursorStyle::Corners,
            CursorStyle::LargeCorners,
            CursorStyle::TileGlow,
        ]),
    ) -> CursorView {
        CursorView::new(pos, brightness, style)
    }
}

prop_compose! {
    pub(crate) fn any_scene()(
        origin in any_pos(),
        size in (-2..45i32, -2..40i32),
        tiles in prop::collection::vec(any_tile(), 0..200),
        ranges in prop::collection::vec(any_range(), 0..4),
        rim in prop::collection::vec(prop::option::of(0u16..36), 0..180),
        look in prop::sample::select(vec!["outdoor", "indoor", "cave"]),
        light in prop::sample::select(vec!["noon", "dusk", "night", "midnight"]),
        units in prop::collection::vec(any_unit(), 0..8),
        cursor in prop::option::of(any_cursor()),
        path in prop::collection::vec(any_pos(), 0..6),
        threat in prop::option::of((any_pos(), prop::collection::vec(any_pos(), 1..4))),
        clock_ms in 0u64..5000,
        more in any::<[bool; 4]>(),
    ) -> MapScene {
        let rim = rim.into_iter().map(|id| id.map(TerrainId)).collect();
        let look = trpg_content::MapLook::new(look, light);
        let threat = threat.map(|(tile, enemies)| ThreatView::new(tile, enemies));
        let [left, right, up, down] = more;
        let more = MapEdges {
            x: Ends { before: left, after: right },
            y: Ends { before: up, after: down },
        };
        let mut scene = MapScene::new(origin, size);
        scene.more = more;
        scene.tiles = tiles;
        scene.ranges = ranges;
        scene.rim = rim;
        scene.look = look;
        scene.units = units;
        scene.cursor = cursor;
        scene.path = path;
        scene.threat = threat;
        scene.clock_ms = clock_ms;
        scene
    }
}

proptest! {
    /// Whatever the scene and the area (even one partly off the
    /// console), the skin changes no cell outside the area and adds no
    /// item (rectangle or sprite) outside its pixels.
    #[test]
    fn glyph_skin_paints_only_the_area(
        scene in any_scene(),
        area in (-6..104i32, -4..34i32, -2..110i32, -2..40i32),
    ) {
        let c = ctx();
        let area = Rect::new(area.0, area.1, area.2, area.3);
        let mut buf = blank();
        MapSkin::glyph().paint(&c, &scene, area, &mut buf);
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

/// Whether `a` and `b` have the same cells.
fn same_cells(a: &GlyphBuffer, b: &GlyphBuffer) -> bool {
    (0..crate::console::PC_ROWS)
        .all(|y| (0..crate::console::PC_COLS).all(|x| a.get(x, y) == b.get(x, y)))
}

/// Ticket 0923: by default a selected unit's ranges spread out from it,
/// outlined, and glint; Still tints them at once and draws nothing over
/// them, as before.
#[test]
fn the_ranges_spread_from_the_unit_then_glint_by_default() {
    use shuyi_ui::grid::scene::RangesShown;
    let c = ctx();
    let area = Rect::new(10, 5, 8, 3);
    let mut scene = MapScene::new(p(2, 2), (4, 3));
    scene.set_terrain(|_| Some(TerrainId(0)));
    let ground = scene.clone();
    scene.tint([p(2, 2), p(3, 2), p(4, 2)], range::MOVE);
    scene.tint([p(5, 2)], range::ATTACK);
    scene.ranges_shown = Some(RangesShown::new(p(2, 2), 1000));
    let at = |skin: &MapSkin, scene: &MapScene, ms| {
        let mut scene = scene.clone();
        scene.clock_ms = ms;
        let mut buf = blank();
        skin.paint(&c, &scene, area, &mut buf);
        buf
    };
    let skin = MapSkin::glyph();
    let bare = at(&skin, &ground, 1000);
    // Opened this moment: nothing shows yet.
    let opening = at(&skin, &scene, 1000);
    assert!(same_cells(&opening, &bare));
    assert!(opening.overlays().is_empty(), "{:?}", opening.overlays());
    // The unit's own tile first, the attack tile three steps later.
    let first = at(&skin, &scene, 1060);
    assert!(!same_cells(&first, &bare));
    assert!(!first.overlays().is_empty(), "no outline yet");
    let all = at(&skin, &scene, 5000);
    assert!(all.overlays().len() > first.overlays().len());
    // Two moments of the glint: the tints differ, the outline doesn't.
    let later = at(&skin, &scene, 5900);
    assert!(!same_cells(&all, &later));
    assert_eq!(all.overlays(), later.overlays());
    // Still: everything at once, nothing over the tints, and still.
    let still = MapSkin::glyph().with_marks(crate::ThreatArrows::Arcs, crate::RangeStyle::Still);
    let now = at(&still, &scene, 1000);
    assert!(!same_cells(&now, &bare));
    assert!(now.overlays().is_empty(), "{:?}", now.overlays());
    assert!(same_cells(&now, &at(&still, &scene, 5900)));
}
