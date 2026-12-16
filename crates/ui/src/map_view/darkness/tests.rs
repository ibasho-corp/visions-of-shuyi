//! Tests of how the skins paint a dark floor (ticket 1278): a test of a
//! look, so it reads cells, colours and items.

use super::*;
use crate::glyph_buffer::{Item, Paint};
use crate::map_view::MapSkin;
use crate::map_view::sprite::tests::{p, painted, plains, sheets, skin};
use crate::screen::tests::ctx;

/// [`plains`] with (2, 0) and (2, 1) unlit, eyes on (2, 1), and (0, 1)
/// glowing strongly.
fn dark_plains(c: &Ctx) -> MapScene {
    let mut scene = plains(c);
    scene.tint([p(2, 0), p(2, 1)], dark::UNLIT);
    scene.tint([p(2, 1)], dark::EYES);
    scene.tint([p(0, 1)], dark::GLOW[2]);
    scene
}

/// The colours of the two cells of tile `(dx, dy)` of a glyph map painted
/// at (2, 1).
fn cells(buf: &GlyphBuffer, dx: i32, dy: i32) -> [Cell; 2] {
    let x = 2 + dx * TILE_W_CELLS;
    [0, 1].map(|i| *buf.get(x + i, 1 + dy).unwrap())
}

#[test]
fn the_layers_come_off_the_scene_and_a_lit_scene_has_none() {
    let c = ctx();
    let mut scene = dark_plains(&c);
    let night = Night::take(&mut scene).unwrap();
    assert_eq!(scene.ranges, []);
    assert_eq!(night.unlit, [p(2, 0), p(2, 1)].into_iter().collect());
    assert_eq!(night.eyes, [p(2, 1)]);
    assert_eq!(night.glow, [vec![], vec![], vec![p(0, 1)]]);
    assert_eq!(Night::take(&mut plains(&c)), None);
}

#[test]
fn the_glyph_look_washes_an_unlit_tile_towards_navy_and_draws_open_eyes() {
    let c = ctx();
    let skin = MapSkin::glyph();
    let lit = painted(&c, &skin, &plains(&c));
    let mut scene = dark_plains(&c);
    // At a moment the eyes on (2, 1) are open.
    scene.clock_ms = (0..20_000).find(|&t| eyes_open(p(2, 1), t)).unwrap();
    let dark = painted(&c, &skin, &scene);
    // The unlit tile beside a lit one: on the light's edge, its colours
    // shaded by the `dark_edge` light, darker and bluer.
    let edge = c.game.content.lighting.get(UNLIT.1).unwrap();
    let shade = |c: Rgb| Rgb::from(edge.apply([c.r, c.g, c.b]));
    let [before, after] = [cells(&lit, 2, 0)[0], cells(&dark, 2, 0)[0]];
    assert_eq!(after.bg, shade(before.bg));
    assert_eq!(after.fg, shade(before.fg));
    // Both its cells, and nothing past the map.
    let [second_before, second_after] = [cells(&lit, 2, 0)[1], cells(&dark, 2, 0)[1]];
    assert_eq!(second_after.bg, shade(second_before.bg));
    assert_eq!(dark.get(8, 1), lit.get(8, 1));
    assert_eq!(dark.get(9, 2), lit.get(9, 2));
    assert!(after.fg.r < before.fg.r && after.fg.b > after.fg.r / 2);
    // A lit tile is as it was.
    assert_eq!(cells(&dark, 0, 0), cells(&lit, 0, 0));
    // The eyes: a pair of eye glyphs in their colour.
    let eyes = c.palette.get(UiColor::TextHighlight);
    for cell in cells(&dark, 2, 1) {
        assert_eq!((cell.glyph, cell.fg), (EYE, eyes));
    }
    // The glowing tile is washed towards the enemy's red, as strongly as
    // its level and the pulse say.
    let red = c.palette.get(UiColor::Enemy);
    let strength = GLOW[2] * pulse(scene.clock_ms);
    let [before, after] = [cells(&lit, 0, 1)[0], cells(&dark, 0, 1)[0]];
    assert_eq!(after.bg, before.bg.lerp(red, strength));
    assert!(after.bg.r > before.bg.r);
}

#[test]
fn eyes_blink_on_beats_of_their_own() {
    let shut = |pos| {
        (0..20_000u64)
            .step_by(50)
            .filter(|&t| !eyes_open(pos, t))
            .count()
    };
    let (a, b) = (shut(p(2, 1)), shut(p(5, 7)));
    // Each is shut part of the time, open most of it.
    for n in [a, b] {
        assert!(n > 0 && n < 400 / 2, "{n}");
    }
    let open_at = |pos| {
        (0..400u64)
            .map(|i| eyes_open(pos, i * 50))
            .collect::<Vec<_>>()
    };
    assert_ne!(open_at(p(2, 1)), open_at(p(5, 7)));
}

#[test]
fn the_playdate_fills_an_unlit_tile_with_its_dither() {
    let c = ctx();
    let lit = painted(&c, &MapSkin::playdate(), &plains(&c));
    // Two tiles across show beside the map's side cells: (1, 0) unlit.
    let mut scene = plains(&c);
    scene.tint([p(1, 0)], dark::UNLIT);
    let dark = painted(&c, &MapSkin::playdate(), &scene);
    // The Playdate palette's dither; the PC's has none, and falls back.
    let unlit = c
        .palette
        .lookup("map_unlit")
        .unwrap_or_else(|| c.palette.get(UiColor::Black));
    let filled = |buf: &GlyphBuffer| {
        (0..crate::console::PC_ROWS)
            .flat_map(|y| (0..crate::console::PC_COLS).map(move |x| (x, y)))
            .filter(|&(x, y)| buf.get(x, y).is_some_and(|c| c.bg == unlit))
            .count()
    };
    assert_eq!(filled(&lit), 0);
    assert_eq!(filled(&dark), 2);
}

#[test]
fn the_picture_look_draws_the_ground_again_in_the_dark_light() {
    let c = ctx();
    let s = skin(&c);
    let lit = painted(&c, &s, &plains(&c));
    // Only 2 × 2 tiles of the test tileset show: (1, 1) unlit.
    let mut scene = plains(&c);
    scene.tint([p(1, 1)], dark::UNLIT);
    let dark = painted(&c, &s, &scene);
    let shaded = |buf: &GlyphBuffer| {
        buf.items()
            .iter()
            .filter(|i| matches!(i, Item::Sprite(sp) if matches!(sp.paint, Paint::Shaded(_))))
            .count()
    };
    assert_eq!(shaded(&lit), 0);
    assert!(shaded(&dark) > 0);
    let light = c.game.content.lighting.get("dark_edge").unwrap();
    assert!(
        dark.items()
            .iter()
            .any(|i| matches!(i, Item::Sprite(sp) if sp.paint == Paint::Shaded(light)))
    );
}

#[test]
fn each_pair_of_eyes_keeps_its_own_beat() {
    // Pinned (worked out by hand from the tile's hash), to the
    // millisecond: how many of the first 20 seconds' milliseconds the
    // eyes are shut, whether they start shut, and when they first change.
    let beat = |pos| {
        let ticks: Vec<bool> = (0..20_000u64).map(|t| eyes_open(pos, t)).collect();
        let shut = ticks.iter().filter(|o| !**o).count();
        let first_change = ticks.iter().position(|&o| o != ticks[0]);
        (shut, ticks[0], first_change)
    };
    assert_eq!(beat(p(2, 1)), (7533, false, Some(1747)));
    assert_eq!(beat(p(5, 7)), (7449, false, Some(1017)));
}

#[test]
fn the_glow_pulses_from_four_fifths_to_full_and_back() {
    let at = |ms| (pulse(ms) * 1000.0).round();
    assert_eq!(at(0), 800.0);
    assert_eq!(at(600), 900.0);
    assert_eq!(at(1200), 1000.0);
    assert_eq!(at(1800), 900.0);
    assert_eq!(at(2400), 800.0);
}

#[test]
fn the_picture_looks_eyes_sit_in_the_middle_of_their_tile() {
    let c = ctx();
    let s = skin(&c);
    let mut scene = plains(&c);
    scene.tint([p(1, 1)], dark::UNLIT);
    scene.tint([p(1, 1)], dark::EYES);
    scene.clock_ms = (0..20_000).find(|&t| eyes_open(p(1, 1), t)).unwrap();
    let buf = painted(&c, &s, &scene);
    let image = c.game.content.images.id(EYES_PATH).unwrap();
    let eyes: Vec<Sprite> = buf
        .items()
        .iter()
        .filter_map(|i| match i {
            Item::Sprite(sp) if sp.image == image => Some(*sp),
            _ => None,
        })
        .collect();
    assert_eq!(eyes.len(), 1);
    let dest = eyes[0].dest;
    // The test tileset's 24-pixel tiles at 1×: tile (1, 1) from (40, 48),
    // the map 8 pixels down in its 64-pixel area. The 9 × 3 picture is
    // 7 in from the left and 10 down: centred, the odd pixel right and
    // below.
    assert_eq!(dest, Rect::new(40 + 7, 48 + 10, 9, 3));
}

/// A 5 × 5 view of plains.
fn field(c: &Ctx) -> MapScene {
    let display = &c.game.content.terrain.display;
    let mut scene = MapScene::new(p(0, 0), (5, 5));
    for tile in &mut scene.tiles {
        tile.terrain = display.id_of("plain");
    }
    scene
}

#[test]
fn an_unlit_tile_beside_a_lit_one_is_on_the_lights_edge_corners_too() {
    let c = ctx();
    let scene = field(&c);
    // Only (0, 0) and (4, 4) are lit.
    let unlit = (0..5)
        .flat_map(|y| (0..5).map(move |x| p(x, y)))
        .filter(|&t| t != p(0, 0) && t != p(4, 4))
        .collect();
    let night = Night {
        unlit,
        ..Night::default()
    };
    assert_eq!(night.depth(&scene, p(1, 1)), UNLIT.1);
    assert_eq!(night.depth(&scene, p(1, 0)), UNLIT.1);
    assert_eq!(night.depth(&scene, p(3, 3)), UNLIT.1);
    assert_eq!(night.depth(&scene, p(4, 3)), UNLIT.1);
    for deep in [p(1, 2), p(2, 1), p(2, 2), p(2, 4)] {
        assert_eq!(night.depth(&scene, deep), UNLIT.0, "{deep:?}");
    }
}

#[test]
fn the_playdate_fills_a_glowing_tile_with_the_glows_lines() {
    let c = ctx();
    let mut scene = plains(&c);
    scene.tint([p(1, 0)], dark::GLOW[1]);
    let buf = painted(&c, &MapSkin::playdate(), &scene);
    let glow = c
        .palette
        .lookup("map_glow")
        .unwrap_or_else(|| c.palette.get(UiColor::Enemy));
    let filled = (0..crate::console::PC_ROWS)
        .flat_map(|y| (0..crate::console::PC_COLS).map(move |x| (x, y)))
        .filter(|&(x, y)| buf.get(x, y).is_some_and(|c| c.bg == glow))
        .count();
    assert_eq!(filled, 2);
}

#[test]
fn the_picture_looks_glow_is_a_wash_as_strong_as_its_level_and_pulse() {
    let c = ctx();
    let mut scene = plains(&c);
    scene.tint([p(1, 1)], dark::GLOW[2]);
    scene.clock_ms = 600;
    let buf = painted(&c, &skin(&c), &scene);
    let red = c.palette.get(UiColor::Enemy);
    let washes: Vec<u8> = buf
        .items()
        .iter()
        .filter_map(|i| match i {
            Item::Sprite(sp) if sp.paint == Paint::Solid(red) => Some(sp.opacity),
            _ => None,
        })
        .collect();
    assert_ne!(washes, [] as [u8; 0]);
    let expected = crate::color::to_channel(255.0 * GLOW[2] * pulse(600));
    assert!(
        washes.iter().all(|&o| o == expected),
        "{washes:?} {expected}"
    );
}

#[test]
fn units_pictures_on_glyph_terrain_darken_as_the_glyph_look_does() {
    let c = ctx();
    let s = sheets(&c);
    let lit = painted(&c, &s, &plains(&c));
    let dark = painted(&c, &s, &dark_plains(&c));
    let edge = c.game.content.lighting.get(UNLIT.1).unwrap();
    let [before, after] = [cells(&lit, 2, 0)[0], cells(&dark, 2, 0)[0]];
    assert_eq!(
        after.bg,
        Rgb::from(edge.apply([before.bg.r, before.bg.g, before.bg.b]))
    );
}

#[test]
fn the_picture_look_draws_a_ranges_lines_again_over_the_dark() {
    let c = ctx();
    let s = skin(&c);
    let rects = |scene: &MapScene| {
        let buf = painted(&c, &s, scene);
        buf.items()
            .iter()
            .filter(|i| matches!(i, Item::Rect(_)))
            .count()
    };
    let mut ranged = plains(&c);
    ranged.tint([p(1, 1)], crate::map_view::range::MOVE);
    let lines = rects(&ranged);
    assert!(lines > 0);
    ranged.tint([p(1, 1)], dark::UNLIT);
    assert!(rects(&ranged) > lines);
}

#[test]
fn the_units_are_painted_on_a_dark_floor_as_on_a_lit_one() {
    let c = ctx();
    let skin = MapSkin::glyph();
    let mut lit = plains(&c);
    lit.push_unit(crate::map_view::sprite::tests::brigand(p(0, 0)));
    let mut dark = dark_plains(&c);
    dark.push_unit(crate::map_view::sprite::tests::brigand(p(0, 0)));
    let [a, b] = [painted(&c, &skin, &lit), painted(&c, &skin, &dark)];
    assert_eq!(cells(&b, 0, 0)[0].glyph, 'B');
    assert_eq!(cells(&b, 0, 0), cells(&a, 0, 0));
}
