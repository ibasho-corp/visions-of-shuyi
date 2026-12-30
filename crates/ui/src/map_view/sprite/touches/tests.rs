//! The battle map's small touches on the sprite skin (ticket 1334): their
//! sprite items over the test tileset's 16 px grass, the sheets of
//! `assets/data/bursts.ron` laid on the test sheet
//! (`assets-test/effects/test_sheet.png`).

use super::*;

use core::fmt::Write as _;

use trpg_content::effect::bursts::from_source;
use trpg_core::Pos;

use crate::glyph_buffer::{Item, Paint};
use crate::map_view::scene::{MapScene, TouchKind};
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::IdleMotion;
use crate::screen::tests::ctx;

/// The test sheet the touches' sheets are laid on.
const TEST_SHEET: &str = "effects/test_sheet.png";

/// The context, idle motion on, the dust's, the heal's and the hit star's
/// sheets the test sheet.
fn touch_ctx() -> Ctx {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    let mut source = include_str!("../../../../../../assets/data/bursts.ron").to_owned();
    for id in ["dust_small", "heal", "hit_star"] {
        source = source.replace(&format!("effects/bursts/{id}.png"), TEST_SHEET);
    }
    let images = &c.game.content.images;
    c.game.content.effects.bursts = from_source("bursts.ron", &source, images).expect("loads");
    c
}

/// A touch of `kind` and sheet `sheet` on `pos`, `ms` in.
fn touch(kind: TouchKind, sheet: &str, pos: Pos, ms: u64) -> TouchView {
    let at = if kind == TouchKind::Hit {
        Spot::Edge
    } else {
        Spot::Feet
    };
    TouchView {
        kind,
        sheet: sheet.into(),
        pos,
        at,
        ms,
        frame: (kind == TouchKind::Hit).then_some(2),
    }
}

/// 5 × 4 tiles of grass with the brigand on (1, 1), painted by the test
/// skin with `touches`: the items.
fn items(c: &Ctx, touches: &[TouchView]) -> Vec<Item> {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let mut buf = blank();
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    let over = MapOver {
        drifts: &[],
        touches,
        critters: &[],
    };
    skin.paint_battle(c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
    buf.items().to_vec()
}

/// The sprites among `items`, each with its place among them.
fn sprites(items: &[Item]) -> Vec<(usize, Sprite)> {
    let sprites = items.iter().filter_map(|item| match item {
        Item::Sprite(s) => Some(*s),
        _ => None,
    });
    sprites.enumerate().collect()
}

/// Those of `items`' sprites from the test sheet.
fn sheet_sprites(c: &Ctx, items: &[Item]) -> Vec<(usize, Sprite)> {
    let image = c.game.content.images.id(TEST_SHEET);
    let all = sprites(items).into_iter();
    all.filter(|(_, s)| Some(s.image) == image).collect()
}

/// Where the brigand's picture is among `items`' sprites: the first
/// painted on its tile that isn't the test sheet's.
fn picture(c: &Ctx, items: &[Item]) -> usize {
    let (tile, sheet) = (
        Rect::new(16, 16, 16, 16),
        c.game.content.images.id(TEST_SHEET),
    );
    let all = sprites(items).into_iter();
    let mut pictures = all.filter(|(_, s)| s.base == Some(tile) && Some(s.image) != sheet);
    pictures.next().expect("the brigand's picture").0
}

#[test]
fn a_steps_dust_plays_its_frame_at_the_tiles_feet_over_the_units() {
    let c = touch_ctx();
    // On the brigand's tile (1, 1), 160 ms in: frame 2 of the take (1 +
    // 1) % 3 = 2, the 24 px frame's anchor (12, 20) on the feet (8, 15).
    let dust = [touch(TouchKind::Step, "dust_small", p(1, 1), 160)];
    let all = items(&c, &dust);
    let drawn = sheet_sprites(&c, &all);
    assert_eq!(drawn.len(), 1);
    let (at, s) = drawn[0];
    assert_eq!(s.dest, Rect::new(16 + 8 - 12, 16 + 15 - 20, 24, 24));
    assert_eq!(s.src, PxRect::new(2 * 24, 2 * 24, 24, 24));
    assert_eq!((s.layer, s.paint), (Layer::Over, Paint::Image));
    // Over the unit standing there: a wading unit's splash at its feet.
    assert!(at > picture(&c, &all), "over the unit");
    // The next tile across plays the next take.
    let next = items(&c, &[touch(TouchKind::Step, "dust_small", p(2, 1), 0)]);
    assert_eq!(sheet_sprites(&c, &next)[0].1.src.y, 0);
    // The picture look's touches are sprites only: no glyph marks.
    let cells = |touches: &[TouchView]| {
        let id = c.game.content.terrain.display.id_of("plain");
        let mut scene = MapScene::new(p(0, 0), (5, 4));
        scene.set_terrain(|_| id);
        let mut buf = blank();
        let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
        let over = MapOver {
            drifts: &[],
            touches,
            critters: &[],
        };
        skin.paint_battle(&c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
        let at = |(x, y)| buf.get(x, y).copied();
        (0..40).map(|i| at((i % 10, i / 10))).collect::<Vec<_>>()
    };
    assert_eq!(cells(&dust), cells(&[]));
    // Played once: gone after its 10 frames of 80 ms.
    let done = [touch(TouchKind::Step, "dust_small", p(1, 1), 800)];
    assert_eq!(sheet_sprites(&c, &items(&c, &done)), []);
}

#[test]
fn the_heal_and_the_hit_star_go_over_the_unit() {
    let c = touch_ctx();
    let heal = [touch(TouchKind::Heal, "heal", p(1, 1), 90)];
    let all = items(&c, &heal);
    let (at, s) = sheet_sprites(&c, &all)[0];
    assert_eq!(s.dest, Rect::new(16 + 8 - 24, 16 + 15 - 40, 48, 48));
    assert_eq!(s.src.x, 48);
    assert!(at > picture(&c, &all), "over the unit");
    // The star: its third frame whatever the time, on the tile's middle.
    for ms in [0, 99] {
        let star = [touch(TouchKind::Hit, "hit_star", p(1, 1), ms)];
        let all = items(&c, &star);
        let (at, s) = sheet_sprites(&c, &all)[0];
        assert_eq!(s.dest, Rect::new(16, 16, 16, 16));
        assert_eq!(s.src, PxRect::new(2 * 16, 0, 16, 16));
        assert!(at > picture(&c, &all));
    }
}

#[test]
fn a_touch_takes_its_tiles_turn_of_the_sheets_takes() {
    assert_eq!(
        [take(0, 0, 3), take(1, 0, 3), take(1, 1, 3), take(4, 3, 3)],
        [0, 1, 2, 1]
    );
    assert_eq!(take(-1, 0, 3), 2);
    assert_eq!(take(5, 5, 1), 0);
    assert_eq!(take(5, 5, 0), 0);
}

#[test]
fn a_touch_is_at_the_tiles_feet_or_its_middle() {
    let tile = Rect::new(0, 0, 16, 16);
    assert_eq!(point(Spot::Feet, tile), (8, 15));
    assert_eq!(point(Spot::Edge, tile), (8, 8));
}

/// One snapshot of the sprite skin: a step's dust, a heal and a star.
#[test]
fn the_touches_on_the_sprite_skin_snapshot() {
    let c = touch_ctx();
    let touches = [
        touch(TouchKind::Step, "dust_small", p(0, 2), 240),
        touch(TouchKind::Heal, "heal", p(1, 1), 450),
        touch(TouchKind::Hit, "hit_star", p(3, 1), 50),
    ];
    let mut buf = blank();
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    let over = MapOver {
        drifts: &[],
        touches: &touches,
        critters: &[],
    };
    skin.paint_battle(&c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
    let snapshot = buf.to_snapshot(&c.palette);
    let mut text = String::new();
    for line in snapshot.lines().filter(|l| l.contains(TEST_SHEET)) {
        let _ = writeln!(text, "{line}");
    }
    insta::assert_snapshot!(text);
}
