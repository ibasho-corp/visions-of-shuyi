//! Tests of the battle screen's map scene (ADR-0038, ticket 0432): what each
//! mode puts on the map, as data, and that the view is as big as the map
//! skin says. (The skill and item target modes are in `skill_tests.rs` and
//! `item_tests.rs`, the rewind screen's map in `rewind_tests.rs`.)

use std::rc::Rc;

use proptest::prelude::*;
use trpg_content::MapLook;
use trpg_core::{BattleMap, Grid, Pos, TerrainId, UnitId};

use super::BattleScreen;
use super::ai_phase::{AiAction, PACING, Pacing};
use super::layout::MAP_VIEW;
use super::mode::Mode;
use super::testing::{BIG, SMALL_ORIGIN, VIEW_TILES, big_map};
use super::testing::{Stacked, battle, quick_units, skirmish, vaulted};
use super::testing::{p, quick, step};
use super::walk::{SPRITE_HELD_WALK_TILES_PER_S, SPRITE_WALK_TILES_PER_S};
use crate::color::{Rgb, UiColor};
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::input::Action;
use crate::map_view::glyph::GLYPH;
use crate::map_view::{CursorStyle, Facing, MapScene, MapSkin, RangeName, UnitView, Units, range};
use crate::screen::tests::ctx;
use crate::screen::{Ctx, FrameInput, IdleMotion, Screen};
use shuyi_ui::grid::skin::{GridSkin, Looks, UnitPainter, WalkSpeeds};

/// One frame of `seconds` with no keys.
fn wait(s: &mut BattleScreen, c: &mut Ctx, seconds: f32) {
    s.update(c, &FrameInput::new(vec![], seconds, vec![]));
}

/// `tiles` row by row, as [`MapScene::tinted`] lists them.
fn rows(tiles: impl IntoIterator<Item = Pos>) -> Vec<Pos> {
    let mut tiles: Vec<Pos> = tiles.into_iter().collect();
    tiles.sort_by_key(|p| (p.y, p.x));
    tiles
}

/// Every range on the scene, as `(kind, how many tiles)`.
fn ranges(scene: &MapScene) -> Vec<(RangeName, usize)> {
    range::ALL
        .into_iter()
        .map(|k| (k, scene.tinted(k).len()))
        .filter(|&(_, n)| n > 0)
        .collect()
}

#[test]
fn browsing_shows_the_terrain_the_units_and_the_cursor() {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    let s = quick();
    let scene = s.scene(&c);
    // The game's clock, in milliseconds, for a skin's moving marks.
    assert_eq!(scene.clock_ms, 0);
    c.clock_s = 1.5;
    assert_eq!(s.scene(&c).clock_ms, 1500);
    c.clock_s = -3.0;
    assert_eq!(s.scene(&c).clock_ms, 0);
    c.clock_s = 0.0;
    // `test_small` (14 × 8) centred in the glyph skin's view.
    assert_eq!((scene.origin, scene.size), (SMALL_ORIGIN, VIEW_TILES));
    let (w, h) = VIEW_TILES;
    assert_eq!(scene.tiles.len(), usize::try_from(w * h).unwrap());
    let map = &s.state().map().tiles;
    let (xs, ys) = (
        SMALL_ORIGIN.x..SMALL_ORIGIN.x + w,
        SMALL_ORIGIN.y..SMALL_ORIGIN.y + h,
    );
    for pos in ys.flat_map(|y| xs.clone().map(move |x| p(x, y))) {
        let tile = scene.tile(pos).unwrap();
        assert_eq!(tile.terrain, map.get(pos).copied(), "{pos:?}");
        assert!(scene.tints_at(pos).is_empty(), "{pos:?}");
    }
    let sea = c.game.content.terrain.display.id_of("sea");
    assert!(sea.is_some());
    assert_eq!(scene.tile(p(0, 0)).unwrap().terrain, sea);
    assert_eq!(scene.tile(p(-1, 0)).unwrap().terrain, None);
    assert_eq!(scene.tile(p(14, 7)).unwrap().terrain, None);
    assert!(scene.tile(p(13, 7)).unwrap().terrain.is_some());
    // Every unit, in the battle's order, where it stands.
    let shown: Vec<_> = scene
        .units
        .iter()
        .map(|u| (u.id, u.pos, u.label.clone(), u.faction, u.hp))
        .collect();
    let units: Vec<_> = s
        .state()
        .units()
        .iter()
        .map(|u| {
            (
                u.id,
                u.pos,
                u.map_label.clone(),
                u.faction,
                (u.hp, u.stats.hp),
            )
        })
        .collect();
    assert_eq!(shown, units);
    assert_eq!(shown.len(), 8);
    for u in &scene.units {
        assert!(!u.acted && !u.has_effect() && u.fade.abs() < f32::EPSILON);
    }
    // The cursor on the lord, at the start of its pulse.
    let cursor = scene.cursor.unwrap();
    assert_eq!((cursor.pos, cursor.style), (p(3, 5), CursorStyle::Corners));
    assert!((cursor.brightness - 1.0).abs() < 1e-6);
    assert_eq!(scene.path, [] as [trpg_core::Pos; 0]);
}

#[test]
fn the_battle_holds_still_without_idle_motion() {
    // Half a second in: the cursor's pulse at its faintest, the map's
    // clock at 500 ms, when the loops run; at their start when they don't.
    for (motion, brightness, clock_ms) in [
        (IdleMotion::Off, 1.0, 0),
        (IdleMotion::On, super::cursor::BLINK_MIN, 500),
    ] {
        let mut c = ctx();
        c.idle_motion = motion;
        c.clock_s = 0.5;
        let mut s = quick();
        wait(&mut s, &mut c, 0.5);
        let scene = s.scene(&c);
        let cursor = scene.cursor.unwrap();
        assert!((cursor.brightness - brightness).abs() < 1e-6, "{motion:?}");
        assert_eq!(scene.clock_ms, clock_ms, "{motion:?}");
    }
}

#[test]
fn the_cursor_has_the_players_style_and_its_pulse() {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    c.change_settings(|s| s.game.cursor_style = CursorStyle::TileGlow)
        .unwrap();
    let mut s = quick();
    wait(&mut s, &mut c, 0.5);
    let cursor = s.scene(&c).cursor.unwrap();
    assert_eq!(cursor.style, CursorStyle::TileGlow);
    assert!((cursor.brightness - s.cursor().brightness()).abs() < 1e-6);
    assert!((cursor.brightness - 0.5).abs() < 1e-6);
}

#[test]
fn a_selected_unit_shows_its_ranges_and_its_path() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Selected(sel) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let scene = s.scene(&c);
    assert_eq!(scene.tinted(range::MOVE), rows(sel.moves.iter()));
    assert_eq!(scene.tinted(range::ATTACK), rows(sel.attack.iter()));
    assert!(!sel.moves.is_empty() && !sel.attack.is_empty());
    assert_eq!(ranges(&scene).len(), 2);
    // On the unit: the cursor, and a path of its own tile only.
    assert_eq!(scene.cursor.map(|c| c.pos), Some(p(3, 5)));
    assert_eq!(scene.path, [p(3, 5)]);
    // Away from it: the path, and no cursor where its arrowhead points.
    step(&mut s, &mut c, &[Action::CursorRight, Action::CursorRight]);
    let scene = s.scene(&c);
    assert_eq!(scene.path, [p(3, 5), p(4, 5), p(5, 5)]);
    assert_eq!(scene.cursor, None);
    assert_eq!(scene.unit(UnitId(1)).map(|u| u.pos), Some(p(3, 5)));
    // Past its reach: the path stops short and the cursor shows.
    step(&mut s, &mut c, &[Action::CursorRight; 8]);
    let scene = s.scene(&c);
    assert_eq!(scene.path.last(), Some(&p(7, 5)));
    assert_eq!(scene.cursor.map(|c| c.pos), Some(p(13, 5)));
}

#[test]
fn the_danger_zone_lies_under_the_modes_ranges() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::DangerZone]);
    let zone = s.danger().unwrap().clone();
    let scene = s.scene(&c);
    assert_eq!(scene.tinted(range::DANGER), rows(zone.iter()));
    assert_eq!(ranges(&scene), [(range::DANGER, zone.iter().count())]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Selected(sel) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let both = sel.moves.iter().find(|&p| zone.contains(p)).unwrap();
    let scene = s.scene(&c);
    assert_eq!(scene.tints_at(both), [range::DANGER, range::MOVE]);
    assert_eq!(scene.tinted(range::DANGER), rows(zone.iter()));
}

#[test]
fn an_enemys_threat_area_is_an_attack_range() {
    let mut c = ctx();
    let mut s = quick();
    s.cursor.jump(p(8, 2));
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Idle {
        threat: Some(threat),
    } = s.mode()
    else {
        panic!("{:?}", s.mode());
    };
    let scene = s.scene(&c);
    let area = rows(threat.area.iter());
    assert!(area.contains(&p(8, 2)));
    assert_eq!(scene.tinted(range::ATTACK), area);
    assert_eq!(ranges(&scene), [(range::ATTACK, area.len())]);
    assert_eq!(scene.cursor.map(|c| c.pos), Some(p(8, 2)));
    // Hidden again: no range.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(
        ranges(&s.scene(&c)),
        [] as [(shuyi_ui::grid::RangeName, usize); 0]
    );
}

#[test]
fn where_a_unit_may_move_after_its_attack_is_a_move_range() {
    let c = ctx();
    let state = vaulted(&c);
    let tiles = state.move_after_tiles();
    let s = BattleScreen::new(state);
    assert!(matches!(s.mode(), Mode::MoveAfter { .. }), "{:?}", s.mode());
    let scene = s.scene(&c);
    assert_ne!(tiles, [] as [trpg_core::Pos; 0]);
    assert_eq!(scene.tinted(range::MOVE), rows(tiles.iter().copied()));
    assert_eq!(ranges(&scene), [(range::MOVE, tiles.len())]);
    assert_eq!(scene.cursor.map(|c| c.pos), Some(s.cursor().pos));
}

/// The skirmish with the lord (unit 1) walked one step right to (7, 2) and
/// its action menu open.
fn lord_menu(c: &mut Ctx) -> BattleScreen {
    let mut s = BattleScreen::new(skirmish(c, 20));
    step(
        &mut s,
        c,
        &[Action::Confirm, Action::CursorRight, Action::Confirm],
    );
    assert!(matches!(s.mode(), Mode::Moving { .. }), "{:?}", s.mode());
    wait(&mut s, c, 1.0);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

#[test]
fn the_targets_of_an_attack_are_an_attack_range() {
    let mut c = ctx();
    let mut s = lord_menu(&mut c);
    // Attack: the forecast with the equipped weapon.
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Targeting(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let at = |id| s.state().unit(id).unwrap().pos;
    let targets: Vec<Pos> = t.targets.iter().map(|&id| at(id)).collect();
    // The raider above and the brigand to the right.
    assert_eq!(rows(targets.clone()), [p(7, 1), p(8, 2)]);
    let scene = s.scene(&c);
    assert_eq!(scene.tinted(range::ATTACK), rows(targets));
    assert_eq!(ranges(&scene), [(range::ATTACK, 2)]);
    // The attacker where it will stand, the cursor on the target.
    assert_eq!(scene.unit(UnitId(1)).map(|u| u.pos), Some(p(7, 2)));
    assert_eq!(s.state().unit(UnitId(1)).unwrap().pos, p(6, 2));
    assert_eq!(scene.cursor.map(|c| c.pos), Some(at(t.target())));
    assert_eq!(scene.path, [] as [trpg_core::Pos; 0]);
}

#[test]
fn walks_menus_and_boxes_hide_the_cursor_and_show_no_range() {
    let mut c = ctx();
    // A walk: the unit along its path.
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorRight]);
    step(&mut s, &mut c, &[Action::CursorRight, Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Moving { .. }), "{:?}", s.mode());
    wait(&mut s, &mut c, 0.01);
    let scene = s.scene(&c);
    assert_eq!(scene.cursor, None);
    assert!(ranges(&scene).is_empty() && scene.path.is_empty());
    let walker = scene.unit(UnitId(1)).map(|u| u.pos);
    assert_eq!(walker, s.mode().drawn_pos(UnitId(1)));
    // Its action menu: the unit at its path's end.
    wait(&mut s, &mut c, 1.0);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    let scene = s.scene(&c);
    assert_eq!(scene.cursor, None);
    assert!(ranges(&scene).is_empty() && scene.path.is_empty());
    assert_eq!(scene.unit(UnitId(1)).map(|u| u.pos), Some(p(5, 5)));
    // The info screen and the end-turn question.
    for action in [Action::Info, Action::EndTurn] {
        let mut s = quick();
        step(&mut s, &mut c, &[action]);
        let hidden = matches!(s.mode(), Mode::Info { .. } | Mode::EndTurnPrompt { .. });
        assert!(hidden, "{:?}", s.mode());
        assert_eq!(s.scene(&c).cursor, None, "{action:?}");
    }
    // The map menu opens beside the cursor, which stays.
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Cancel]);
    assert!(matches!(s.mode(), Mode::MapMenu { .. }), "{:?}", s.mode());
    assert_eq!(s.scene(&c).cursor.map(|c| c.pos), Some(p(3, 5)));
}

#[test]
fn a_combat_shows_its_units_as_the_playback_has_them() {
    let mut c = ctx();
    // The brigand on 1 HP: the lord's hit fells it.
    let mut s = BattleScreen::new(skirmish(&c, 1));
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::CursorRight, Action::Confirm],
    );
    wait(&mut s, &mut c, 1.0);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Targeting(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    // Onto the brigand (unit 4), then attack.
    if t.target() != UnitId(4) {
        step(&mut s, &mut c, &[Action::CursorDown]);
    }
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Combat(_)), "{:?}", s.mode());
    let mut fades = Vec::new();
    for _ in 0..600 {
        if !matches!(s.mode(), Mode::Combat(_)) {
            break;
        }
        let scene = s.scene(&c);
        assert_eq!(scene.cursor, None);
        assert!(ranges(&scene).is_empty() && scene.path.is_empty());
        let shown: Vec<_> = s
            .shown_units()
            .iter()
            .map(|(u, fade)| (u.id, u.pos, u.hp, u.acted, *fade))
            .collect();
        let drawn: Vec<_> = scene
            .units
            .iter()
            .map(|u| (u.id, u.pos, u.hp.0, u.acted, u.fade))
            .collect();
        assert_eq!(drawn, shown);
        fades.extend(scene.unit(UnitId(4)).map(|u| u.fade));
        wait(&mut s, &mut c, 0.05);
    }
    assert!(
        !matches!(s.mode(), Mode::Combat(_)),
        "the combat never ended"
    );
    // The brigand stood, then faded out.
    assert!(fades.first().is_some_and(|f| f.abs() < f32::EPSILON));
    assert!(fades.iter().any(|&f| f > 0.0 && f < 1.0), "{fades:?}");
    assert_eq!(s.scene(&c).unit(UnitId(4)), None);
}

/// A skin that shows 10 × 8 tiles whatever the area (as bigger tiles would
/// show fewer), drawn as the glyph skin draws them.
#[derive(Debug)]
struct Narrow;

impl GridSkin<UnitView> for Narrow {
    fn name(&self) -> &'static str {
        "narrow"
    }

    fn tile_size(&self) -> (i32, i32) {
        GridSkin::<UnitView>::tile_size(&GLYPH)
    }

    fn view_tiles(&self, _: Rect) -> (i32, i32) {
        (10, 8)
    }

    fn grid(&self, scene: &MapScene, area: Rect) -> crate::map_view::grid::Grid {
        GLYPH.grid(scene, area)
    }

    fn walk(&self) -> WalkSpeeds {
        GridSkin::<UnitView>::walk(&GLYPH)
    }

    fn paint(
        &self,
        looks: &Looks,
        scene: &MapScene,
        area: Rect,
        units: &dyn UnitPainter<UnitView>,
        buf: &mut GlyphBuffer,
    ) {
        GLYPH.paint(looks, scene, area, units, buf);
    }
}

/// [`Narrow`] with the glyph skin's units.
fn narrow_skin() -> MapSkin {
    MapSkin::new(Rc::new(Narrow), Units::Glyph)
}

/// Where [`big_battle`]'s lord stands: 9 tiles right of and 5 below the
/// glyph skin's view's middle, so the view centred on it starts at (9, 5).
const LORD: Pos = Pos::new(VIEW_TILES.0 / 2 + 9, VIEW_TILES.1 / 2 + 5);

/// `LORD` moved `dx` tiles right and `dy` down.
fn from_lord(dx: i32, dy: i32) -> Pos {
    p(LORD.x + dx, LORD.y + dy)
}

/// The Quick Battle's units on a plain bigger than the view ([`BIG`]),
/// the lord at [`LORD`], the knight 4 tiles right of it and the archer 5.
fn big_battle(c: &Ctx) -> BattleScreen {
    let (_, mut units) = quick_units(c);
    units[0].pos = LORD;
    units[1].pos = from_lord(4, 0);
    units[2].pos = from_lord(5, 0);
    BattleScreen::new(battle(c, big_map(), units))
}

/// The sides the map goes on past in `s`'s scene: left, right, up, down.
fn more(s: &BattleScreen, c: &Ctx) -> [bool; 4] {
    let m = s.scene(c).more;
    [m.left(), m.right(), m.up(), m.down()]
}

/// On a map bigger than the view ([`BIG`] under the glyph skin's view),
/// the scene says which sides the map goes on past (ticket 0449): at the
/// left edge, in the middle and at the right edge, and the same down the
/// map; only while the player browses. The Quick Battle's map fits: none.
#[test]
fn the_scene_says_where_the_map_goes_on_past_the_view_while_browsing() {
    let mut c = ctx();
    assert_eq!(more(&quick(), &c), [false; 4]);
    let mut s = big_battle(&c);
    let mut go = |s: &mut BattleScreen, key, times| {
        for _ in 0..times {
            step(s, &mut c, &[key]);
        }
    };
    // The lord at [`LORD`], the view round it.
    assert_eq!(more(&s, &ctx()), [true; 4]);
    go(&mut s, Action::CursorLeft, LORD.x);
    assert_eq!(more(&s, &ctx()), [false, true, true, true]);
    go(&mut s, Action::CursorRight, BIG.0 - 1);
    assert_eq!(more(&s, &ctx()), [true, false, true, true]);
    go(&mut s, Action::CursorUp, LORD.y);
    assert_eq!(more(&s, &ctx()), [true, false, false, true]);
    go(&mut s, Action::CursorDown, BIG.1 - 1);
    assert_eq!(more(&s, &ctx()), [true, false, true, false]);
    // The map menu: the arrows go.
    go(&mut s, Action::Cancel, 1);
    assert!(matches!(s.mode(), Mode::MapMenu { .. }), "{:?}", s.mode());
    assert_eq!(more(&s, &ctx()), [false; 4]);
}

/// The scene holds what a skin with pictures joins tiles by: the terrain
/// of the ring of tiles just outside the view, and the look the map's file
/// names (which the game flow gives the screen), on the rewind screen too.
#[test]
fn the_scene_has_the_terrain_round_the_view_and_the_maps_look() {
    let mut c = ctx();
    // The Quick Battle's map is smaller than the view: nothing round it.
    let s = quick();
    let scene = s.scene(&c);
    assert_eq!(scene.look, MapLook::default());
    let rim = 2 * (VIEW_TILES.0 + 2) + 2 * VIEW_TILES.1;
    assert_eq!(scene.rim.len(), usize::try_from(rim).unwrap());
    assert!(scene.rim.iter().all(Option::is_none));
    // A map bigger than the view, with a column of forest just left of
    // it and a row of water just below: the ring has them.
    c.game.map_skin = narrow_skin();
    let (_, mut units) = quick_units(&c);
    units[0].pos = p(30, 20);
    let (forest, water) = (TerrainId(4), TerrainId(8));
    let cells = (0..40).flat_map(|y| (0..64).map(move |x| (x, y)));
    let terrain = |(x, y)| match (x, y) {
        (24, _) => forest,
        (_, 24) => water,
        _ => TerrainId(0),
    };
    let tiles = Grid::from_cells(64, 40, cells.map(terrain).collect()).unwrap();
    let indoor = MapLook::new("indoor", "dusk");
    let map = BattleMap::new("Big", tiles);
    let s = BattleScreen::new(battle(&c, map, units)).with_look(indoor.clone());
    let scene = s.scene(&c);
    assert_eq!((scene.origin, scene.size), (p(25, 16), (10, 8)));
    assert_eq!(scene.look, indoor);
    assert_eq!(scene.terrain_near(0, 0), Some(TerrainId(0)));
    for dy in -1..=8 {
        assert_eq!(scene.terrain_near(-1, dy), Some(forest), "row {dy}");
    }
    for dx in 0..=10 {
        assert_eq!(scene.terrain_near(dx, 8), Some(water), "column {dx}");
        assert_eq!(
            scene.terrain_near(dx, -1),
            Some(TerrainId(0)),
            "column {dx}"
        );
    }
    // The rewind screen's map: the same terrain round it, the same look.
    let mut s = Stacked::new(s);
    s.press(&mut c, &[Action::Rewind]);
    let rewinding = s.rewind().expect("open").scene(&c);
    assert_eq!(rewinding.look, indoor);
    assert_eq!(rewinding.rim, scene.rim);
    assert_eq!(rewinding.terrain_near(-1, 3), Some(forest));
}

#[test]
fn the_view_is_as_big_as_the_skin_says() {
    let mut c = ctx();
    c.game.map_skin = narrow_skin();
    let mut s = big_battle(&c);
    // The screen starts with the default skin's view in mind…
    assert_eq!(s.camera().origin, p(9, 5));
    // …but its first frame is already this skin's: centred on the cursor.
    let scene = s.scene(&c);
    let centred = from_lord(-5, -4);
    assert_eq!((scene.origin, scene.size), (centred, (10, 8)));
    assert_eq!(scene.tiles.len(), 80);
    let ids: Vec<u32> = scene.units.iter().map(|u| u.id.0).collect();
    assert_eq!(ids, [1, 2], "the archer is one tile off the view");
    assert_eq!(scene.cursor.map(|c| c.pos), Some(LORD));
    // Only those tiles are drawn: the top-left 20 × 8 cells of the map view.
    let stale = Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(1, 2, 3));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    s.draw(&c, &mut buf);
    let (text, bg) = (c.palette.get(UiColor::Text), c.palette.get(UiColor::Black));
    let blank = Cell::new(' ', text, bg);
    assert_ne!(buf.get(19, 7), Some(&blank));
    assert_eq!(buf.get(20, 7), Some(&blank));
    assert_eq!(buf.get(19, 8), Some(&blank));
    assert_eq!(buf.get(MAP_VIEW.w - 1, MAP_VIEW.h - 1), Some(&blank));
    // The lord: tile (5, 4) of the view, cells 10 and 11.
    assert_eq!(buf.get(10, 4).map(|c| c.glyph), Some('L'));
    // An update keeps the camera for that view…
    step(&mut s, &mut c, &[]);
    assert_eq!(s.camera().origin, centred);
    assert_eq!(s.scene(&c).origin, centred);
    // …and it follows the cursor 3 tiles from the edges of 10 × 8.
    step(&mut s, &mut c, &[Action::CursorRight; 4]);
    assert_eq!(s.cursor().pos, from_lord(4, 0));
    let followed = from_lord(-2, -4);
    assert_eq!(s.camera().origin, followed);
    let scene = s.scene(&c);
    assert_eq!(scene.origin, followed);
    assert_eq!(scene.units.len(), 3);
    // Back to the default skin: fitted again, around the cursor.
    c.game.map_skin = MapSkin::glyph();
    let scene = s.scene(&c);
    assert_eq!((scene.origin, scene.size), (p(13, 5), VIEW_TILES));
    assert_eq!(s.camera().origin, followed);
    step(&mut s, &mut c, &[]);
    assert_eq!(s.camera().origin, p(13, 5));
}

#[test]
fn a_skin_switch_refits_the_kept_camera_and_an_ai_pan() {
    let mut c = ctx();
    let mut s = big_battle(&c);
    step(&mut s, &mut c, &[]);
    assert_eq!(s.camera().origin, p(9, 5));
    // As if the player phase had ended with the cursor on the lord, and
    // an enemy's action were panning over to the archer's tile.
    s.player_view = Some((LORD, s.camera));
    let before = s.state.units().to_vec();
    let archer = before[2].id;
    s.cursor.jump(p(BIG.0 - 4, BIG.1 - 5));
    let pan = (s.camera.origin, p(29, 10));
    let action = AiAction::new(archer, before, pan, vec![], Mode::default(), PACING);
    let walk_start = action.walk_start();
    s.mode = Mode::AiAction(Box::new(action));
    // The debug menu switches to a skin showing 10 × 8 tiles.
    c.game.map_skin = narrow_skin();
    s.begin_frame(&c, 0.0);
    // The camera centres on the cursor (kept on the map: its last 10
    // columns); the kept one on the kept cursor.
    let centred = p(BIG.0 - 10, BIG.1 - 9);
    assert_eq!(s.camera().origin, centred);
    let kept = Some(from_lord(-5, -4));
    assert_eq!(s.player_view.map(|(_, c)| c.origin), kept);
    // The pan goes from there to show the archer 3 tiles from the edges,
    // in the same time.
    let Mode::AiAction(a) = &s.mode else {
        panic!("{:?}", s.mode);
    };
    let mut a = a.as_ref().clone();
    assert_eq!(a.camera(), centred);
    assert!((a.walk_start() - walk_start).abs() < 1e-6);
    a.tick(PACING.pan, false);
    assert_eq!(a.camera(), from_lord(5 - 3, -3));
    // The same size again changes nothing.
    let kept = (s.camera, s.player_view);
    s.begin_frame(&c, 0.0);
    assert_eq!((s.camera, s.player_view), kept);
}

#[test]
fn menus_open_beside_the_tile_where_the_skin_has_it() {
    let mut c = ctx();
    c.game.map_skin = narrow_skin();
    let mut s = big_battle(&c);
    step(&mut s, &mut c, &[Action::Cancel]);
    assert!(matches!(s.mode(), Mode::MapMenu { .. }), "{:?}", s.mode());
    let stale = Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(1, 2, 3));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    s.draw(&c, &mut buf);
    // The cursor's tile is at cells (10, 4) and (11, 4) in this view (it
    // would be at (42, 15) in the default one): the menu's box starts one
    // cell right of it, one row up.
    assert_eq!(buf.get(13, 3).map(|c| c.glyph), Some('┌'));
    assert_eq!(buf.get(45, 14).map(|c| c.glyph), Some(' '));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    /// Wherever the units stand, whatever the player presses and however
    /// many tiles the skin shows, the scene has a tile for every tile of
    /// its view, and every unit in it (and the cursor) is on one of them;
    /// while no combat or AI action plays, it has every unit drawn on a
    /// visible tile.
    #[test]
    fn scene_units_are_visible(
        spots in prop::collection::vec((0..BIG.0, 0..6i32), 6),
        keys in prop::collection::vec(0usize..7, 0..40),
        narrow in any::<bool>(),
    ) {
        const KEYS: [Action; 7] = [
            Action::CursorLeft,
            Action::CursorRight,
            Action::CursorUp,
            Action::CursorDown,
            Action::Confirm,
            Action::Cancel,
            Action::NextUnit,
        ];
        let mut c = ctx();
        if narrow {
            c.game.map_skin = narrow_skin();
        }
        let (_, mut units) = quick_units(&c);
        // Each unit in its own band of six rows: no two on one tile.
        for ((unit, (x, dy)), band) in units.iter_mut().zip(spots).zip(0..) {
            unit.pos = p(x, band * 6 + dy);
        }
        let mut s = BattleScreen::new(battle(&c, big_map(), units));
        for key in std::iter::once(None).chain(keys.into_iter().map(Some)) {
            if let Some(key) = key {
                s.update(&mut c, &FrameInput::new(vec![KEYS[key]], 0.1, vec![]));
            }
            let scene = s.scene(&c);
            let (w, h) = scene.size;
            prop_assert_eq!((w, h), if narrow { (10, 8) } else { VIEW_TILES });
            prop_assert_eq!(scene.tiles.len(), usize::try_from(w * h).unwrap());
            for u in &scene.units {
                prop_assert!(scene.contains(u.pos), "{:?} in {:?}", u, s.mode());
            }
            if let Some(cursor) = scene.cursor {
                prop_assert!(scene.contains(cursor.pos), "{:?}", s.mode());
            }
            // The arrows at the map's edges only while the player browses.
            let browsing = s.mode().cursor_free() && !s.ai_phase();
            prop_assert_eq!(scene.more.any(), browsing, "{:?}", s.mode());
            if !s.playing() {
                let drawn = s.state().units().iter().map(|u| s.drawn_pos(u));
                let visible = drawn.filter(|&pos| scene.contains(pos)).count();
                prop_assert_eq!(scene.units.len(), visible, "{:?}", s.mode());
            }
        }
    }
}

/// What the scene shows of unit `id`: its tile, its facing, its offset and
/// its walking frame.
fn shown(s: &BattleScreen, c: &Ctx, id: UnitId) -> (Pos, Facing, (f32, f32), u8) {
    let scene = s.scene(c);
    let u = scene.unit(id).unwrap();
    (u.pos, u.facing, u.offset, u.frame)
}

/// A context whose map skin is the test unit sheets': sprites walk at
/// their own pace.
fn sprite_ctx() -> Ctx {
    let mut c = ctx();
    c.game.map_skin = crate::map_view::skin_named(&c.game.content, "sprite_units").unwrap();
    c
}

/// Under the glyph skin a walk is as quick as it always was: 12 tiles a
/// second, tile by tile in the scene as on screen.
#[test]
fn a_glyph_units_walk_keeps_its_pace() {
    let mut c = ctx();
    let mut s = quick();
    let lord = s.state().units()[0].id;
    step(&mut s, &mut c, &[Action::Confirm]);
    step(&mut s, &mut c, &[Action::CursorRight; 3]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Moving { pace, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert!((pace - 12.0).abs() < 1e-6);
    // Three tiles: over within 0.26 s.
    let mut frames = 0;
    while matches!(s.mode(), Mode::Moving { .. }) {
        wait(&mut s, &mut c, 0.02);
        frames += 1;
        assert!(frames < 100, "the walk never ended");
    }
    assert_eq!(frames, 13);
    assert_eq!(shown(&s, &c, lord).2, (0.0, 0.0));
    // The same walk under a sprite skin: 6 tiles a second, 0.5 s.
    let mut c = sprite_ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm]);
    step(&mut s, &mut c, &[Action::CursorRight; 3]);
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Moving { pace, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert!((pace - 6.0).abs() < 1e-6);
    let mut frames = 0;
    while matches!(s.mode(), Mode::Moving { .. }) {
        wait(&mut s, &mut c, 0.02);
        frames += 1;
        assert!(frames < 100, "the walk never ended");
    }
    assert!((25..=26).contains(&frames), "{frames}");
}

/// The screen takes both walking speeds from the map skin each frame, and
/// an AI unit's action gets them: a sprite's 6 tiles a second, 12 with
/// Confirm held; a glyph unit's 12, and 48 held.
#[test]
fn the_walking_speeds_are_the_map_skins() {
    let speeds = |c: &Ctx| {
        let walk = c.game.map_skin.walk();
        (walk.normal, walk.held)
    };
    let near = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6;
    assert!(near(speeds(&ctx()), (12.0, 48.0)), "{:?}", speeds(&ctx()));
    let c = sprite_ctx();
    assert!(near(speeds(&c), (6.0, 12.0)), "{:?}", speeds(&c));
    let own = crate::map_view::skin_named(&c.game.content, "sprite").unwrap();
    let own = (own.walk().normal, own.walk().held);
    assert!(near(own, (6.0, 12.0)), "{own:?}");
    let mut s = quick();
    assert!(near(s.effects.pace, (12.0, 48.0)), "{:?}", s.effects.pace);
    s.begin_frame(&c, 0.0);
    assert!(near(s.effects.pace, (6.0, 12.0)), "{:?}", s.effects.pace);
    // Fast animations (0805; Nick, 2026-10-04): a sprite walks 8 tiles a
    // second, still 12 at most with Confirm held; the glyph look's walk
    // doesn't change.
    let fast = |mut c: Ctx| {
        let set = c.change_settings(|s| s.game.anim_speed = crate::settings::AnimSpeed::Fast);
        set.unwrap();
        c
    };
    let c = fast(sprite_ctx());
    s.begin_frame(&c, 0.0);
    assert!(near(s.effects.pace, (8.0, 12.0)), "{:?}", s.effects.pace);
    s.begin_frame(&fast(ctx()), 0.0);
    assert!(near(s.effects.pace, (12.0, 48.0)), "{:?}", s.effects.pace);
    let c = sprite_ctx();
    s.begin_frame(&c, 0.0);
    // The enemy's first action under the sprite skin: its walk, with
    // Confirm held, is twice as fast as without, not four times.
    let mut c = sprite_ctx();
    s.apply(&trpg_core::Command::EndPhase);
    for _ in 0..200 {
        if matches!(s.mode(), Mode::AiAction(_)) {
            break;
        }
        s.update(
            &mut c,
            &FrameInput::new(vec![Action::Confirm], 0.05, vec![]),
        );
    }
    let Mode::AiAction(a) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let mut plain = a.clone();
    plain.tick(a.walk_start(), false);
    let mut held = plain.clone();
    plain.tick(0.1, false);
    held.tick(0.05, true);
    assert!((plain.time() - held.time()).abs() < 1e-5);
    assert!(plain.time() > a.walk_start());
}

/// Ticket 0440: a move that goes right and then up.
#[test]
fn a_walking_unit_turns_the_way_it_goes_and_glides_from_tile_to_tile() {
    let mut c = sprite_ctx();
    let mut s = quick();
    let lord = s.state().units()[0].id;
    let start = s.state().units()[0].pos;
    step(&mut s, &mut c, &[Action::Confirm]);
    for action in [Action::CursorRight, Action::CursorRight, Action::CursorUp] {
        step(&mut s, &mut c, &[action]);
    }
    let path = s.scene(&c).path.clone();
    let turn = p(start.x + 2, start.y);
    let end = p(start.x + 2, start.y - 1);
    assert_eq!(path, [start, p(start.x + 1, start.y), turn, end]);
    // Selected, not yet walking: it faces the camera on its own tile.
    assert_eq!(shown(&s, &c, lord), (start, Facing::Down, (0.0, 0.0), 1));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Moving { .. }), "{:?}", s.mode());
    // The walk, in frames of 25 ms: a tile every 167 ms.
    let mut seen = Vec::new();
    while matches!(s.mode(), Mode::Moving { .. }) {
        seen.push(shown(&s, &c, lord));
        // Only the walker turns or leaves its tile.
        for u in s.scene(&c).units.iter().filter(|u| u.id != lord) {
            assert_eq!((u.facing, u.offset), (Facing::Down, (0.0, 0.0)), "{u:?}");
        }
        wait(&mut s, &mut c, 0.025);
        assert!(seen.len() < 100, "the walk never ended");
    }
    // It was on each tile of the path but the last in turn, facing right
    // and then up.
    let mut tiles: Vec<(Pos, Facing)> = seen.iter().map(|&(pos, f, ..)| (pos, f)).collect();
    tiles.dedup();
    assert_eq!(
        tiles,
        [
            (start, Facing::Right),
            (p(start.x + 1, start.y), Facing::Right),
            (turn, Facing::Up),
        ]
    );
    // On each step its offset went from 0 towards 1: right (+x), then up
    // (−y), never across both.
    for step in seen.chunk_by(|a, b| a.0 == b.0) {
        assert!(step.len() >= 6, "{step:?}");
        let facing = step[0].1;
        let along = |&(_, _, (dx, dy), _): &(Pos, Facing, (f32, f32), u8)| {
            if facing == Facing::Right {
                assert!(dy == 0.0, "{step:?}");
                dx
            } else {
                assert!(dx == 0.0, "{step:?}");
                -dy
            }
        };
        assert!(along(&step[0]) < 0.16, "{step:?}");
        for pair in step.windows(2) {
            assert!(along(&pair[0]) < along(&pair[1]), "{step:?}");
        }
        let last = along(&step[step.len() - 1]);
        assert!((0.8..1.0).contains(&last), "{step:?}");
    }
    // Its legs went: a frame every 100 ms of the half second.
    let mut frames: Vec<u8> = seen.iter().map(|&(.., frame)| frame).collect();
    frames.dedup();
    assert_eq!(frames, [0, 1, 2, 1, 0]);
    // Arrived: on the path's last tile, facing the camera, no offset.
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    assert_eq!(shown(&s, &c, lord), (end, Facing::Down, (0.0, 0.0), 1));
    // Nobody else turned or left its tile.
    let scene = s.scene(&c);
    for u in scene.units.iter().filter(|u| u.id != lord) {
        assert_eq!((u.facing, u.offset), (Facing::Down, (0.0, 0.0)), "{u:?}");
    }
}

/// Ticket 0440: a unit that can still act steps on the spot; one that has
/// acted, or is falling, stands still.
#[test]
fn a_unit_that_can_act_steps_on_the_spot_and_an_acted_one_stands_still() {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    let s = quick();
    let frames = |c: &Ctx| -> Vec<u8> { s.scene(c).units.iter().map(|u| u.frame).collect() };
    let count = s.scene(&c).units.len();
    assert!(count > 4);
    // Everyone steps together: standing, a foot, standing, the other foot,
    // a frame every 250 ms.
    for (ms, frame) in [(0, 1), (249, 1), (250, 2), (500, 1), (750, 0), (1000, 1)] {
        c.clock_s = f64::from(ms) / 1000.0;
        assert_eq!(frames(&c), vec![frame; count], "at {ms} ms");
    }
    // One that has acted, and one falling, keep the standing frame.
    let mut scene = s.scene(&c);
    scene.clock_ms = 750;
    for u in &mut scene.units {
        u.frame = 1;
    }
    scene.units[0].acted = true;
    scene.units[1].fade = 0.25;
    super::animate(&mut scene, None);
    let frames: Vec<u8> = scene.units.iter().map(|u| u.frame).collect();
    let mut expect = vec![0; count];
    expect[0] = 1;
    expect[1] = 1;
    assert_eq!(frames, expect);
    assert!(scene.units.iter().all(|u| !u.between_tiles()));
    // The rewind screen's map steps too.
    let mut s = Stacked::new(quick());
    c.clock_s = 0.25;
    s.press(&mut c, &[Action::Rewind]);
    let rewinding = s.rewind().expect("open").scene(&c);
    assert!(rewinding.units.iter().all(|u| u.frame == 2));
}

/// Ticket 0440: an AI unit's walk looks the same, after its pan and its
/// highlight.
#[test]
fn an_ai_units_walk_turns_and_glides_too() {
    let c = ctx();
    let mut s = quick();
    let before = s.state.units().to_vec();
    let (brigand, from) = (before[4].id, before[4].pos);
    let path = vec![from, p(from.x - 1, from.y), p(from.x - 1, from.y + 1)];
    let pan = (s.camera.origin, s.camera.origin);
    let pacing = Pacing {
        walk_tiles_per_s: SPRITE_WALK_TILES_PER_S,
        held_walk_tiles_per_s: SPRITE_HELD_WALK_TILES_PER_S,
        ..PACING
    };
    let action = AiAction::new(brigand, before, pan, path, Mode::default(), pacing);
    let walk_start = action.walk_start();
    s.mode = Mode::AiAction(Box::new(action));
    let tick = |s: &mut BattleScreen, dt: f32, held: bool| {
        if let Mode::AiAction(a) = &mut s.mode {
            a.tick(dt, held);
        }
    };
    // Marked by the cursor: still on its tile, facing the camera.
    assert_eq!(shown(&s, &c, brigand), (from, Facing::Down, (0.0, 0.0), 1));
    // Half a tile left: a twelfth of a second at 6 tiles a second.
    tick(&mut s, walk_start + 1.0 / 12.0, false);
    let (pos, facing, offset, frame) = shown(&s, &c, brigand);
    assert_eq!((pos, facing, frame), (from, Facing::Left, 0));
    assert!(
        (offset.0 + 0.5).abs() < 1e-3 && offset.1 == 0.0,
        "{offset:?}"
    );
    // A quarter of a tile down, on the path's second tile.
    tick(&mut s, 0.125, false);
    let (pos, facing, offset, frame) = shown(&s, &c, brigand);
    let second = p(from.x - 1, from.y);
    assert_eq!((pos, facing, frame), (second, Facing::Down, 2));
    assert!(
        offset.0 == 0.0 && (offset.1 - 0.25).abs() < 1e-3,
        "{offset:?}"
    );
    // Confirm held: 12 tiles a second, twice as fast, legs and all. Half
    // a tile in a 24th of a second.
    tick(&mut s, 1.0 / 24.0, true);
    let (_, _, offset, frame) = shown(&s, &c, brigand);
    assert!((offset.1 - 0.75).abs() < 1e-3, "{offset:?}");
    assert_eq!(frame, 2);
    // Arrived.
    tick(&mut s, 5.0, false);
    let end = p(from.x - 1, from.y + 1);
    assert_eq!(shown(&s, &c, brigand), (end, Facing::Down, (0.0, 0.0), 1));
}
