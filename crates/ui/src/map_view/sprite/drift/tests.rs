//! The drifting effect's look on the sprite skin: its sprite items at fixed
//! times, read from the test effect (`assets-test/effects/test_drift`: 4
//! frames of 32×32 px, 250 ms each) over the test tileset's 16 px tiles.

use super::*;

use trpg_content::motion::GraphicsTier;

use crate::glyph_buffer::{Item, Sprite};
use crate::map_view::sprite::tests::{blank, zoomed};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::tests::ctx;
use crate::settings::MapZoom;

const TEST_DRIFT: &str = "test_drift";

fn drift_ctx(idle: IdleMotion, tier: GraphicsTier) -> Ctx {
    let mut c = ctx();
    c.idle_motion = idle;
    c.platform = c.platform.clone().with_graphics(tier);
    c
}

fn drift(seed: u64) -> Drift {
    Drift {
        effect: TEST_DRIFT.to_owned(),
        seed,
    }
}

fn effect(c: &Ctx) -> &Effect {
    &c.game.content.effects.effects[TEST_DRIFT]
}

/// `w × h` tiles of grass seen from `origin`, `clock_ms` into the clock.
fn scene(c: &Ctx, origin: Pos, (w, h): (i32, i32), clock_ms: u64) -> MapScene {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(origin, (w, h));
    scene.set_terrain(|_| id);
    scene.clock_ms = clock_ms;
    scene
}

/// The effect's sprites `skin` paints over `scene` (the whole map, or a
/// view of `map`), in order.
fn sprites(
    c: &Ctx,
    skin: &MapSkin,
    scene: &MapScene,
    map: Option<&Grid<TerrainId>>,
    drift: &Drift,
) -> Vec<Sprite> {
    let zoom = skin.zoom().map_or(1, MapZoom::factor);
    let (w, h) = scene.size;
    // A cell is 8 × 16 px: a 16 px tile is two cells across, one down.
    let area = Rect::new(0, 0, w * 2 * zoom, h * zoom);
    let mut buf = blank();
    let over = MapOver {
        drift: Some(drift),
        touches: &[],
        reactions: &[],
        critters: &[],
    };
    skin.paint_battle(c, scene, map, over, area, &mut buf);
    let image = effect(c).image;
    buf.items()
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if Some(s.image) == image => Some(*s),
            _ => None,
        })
        .collect()
}

fn sprite_skin(c: &Ctx) -> MapSkin {
    MapSkin::sprite(c.game.content.tilesets["test_auto"].clone())
}

/// The frame `drift` shows at `clock_ms`, as a source rectangle.
fn frame_at(c: &Ctx, drift: &Drift, clock_ms: u64) -> PxRect {
    let e = effect(c);
    src_rect(e.frame_rect(e.placed(drift.seed, clock_ms).frame))
}

#[test]
fn the_test_effect_loads_with_its_picture_and_the_quick_battle_names_it() {
    let c = ctx();
    assert!(effect(&c).image.is_some());
    assert_eq!(Drift::of_battle(&c, "quick"), Some(drift(seed_of("quick"))));
    assert_eq!(Drift::of_battle(&c, "test"), None);
}

/// Copies of one frame side by side cover the whole map, each 32 px, cut
/// at the map's edges, laid from the map's corner shifted by the seed's
/// amount.
#[test]
fn the_frame_tiles_the_whole_map() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let d = drift(7);
    let s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    let drawn = sprites(&c, &sprite_skin(&c), &s, None, &d);
    let map = Rect::new(0, 0, 80, 48);
    let shift = effect(&c).placed(d.seed, 0).shift;
    let (sx, sy) = (side(shift.0), side(shift.1));
    assert_ne!(drawn, []);
    let mut covered = 0;
    for sprite in &drawn {
        assert_eq!(sprite.src, frame_at(&c, &d, 0));
        assert_eq!((sprite.dest.w, sprite.dest.h), (32, 32));
        assert_eq!(
            ((sprite.dest.x + sx) % 32, (sprite.dest.y + sy) % 32),
            (0, 0)
        );
        assert_eq!(sprite.dest.intersect(&map), Some(sprite.clip));
        assert_eq!(sprite.layer, Layer::Over);
        covered += sprite.clip.w * sprite.clip.h;
    }
    // No two copies overlap, and together they cover the map.
    assert_eq!(covered, map.w * map.h);
}

/// The same seed and time give the same sprites; the frame changes with
/// the clock at the art's speed, a step every 250 ms.
#[test]
fn the_same_seed_and_time_give_the_same_sprites() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let d = drift(3);
    let at = |clock_ms| {
        sprites(
            &c,
            &skin,
            &scene(&c, Pos::new(0, 0), (4, 2), clock_ms),
            None,
            &d,
        )
    };
    for clock_ms in [0, 249, 250, 1_000, 123_456] {
        assert_eq!(at(clock_ms), at(clock_ms), "{clock_ms} ms");
        assert_eq!(
            at(clock_ms)[0].src,
            frame_at(&c, &d, clock_ms),
            "{clock_ms} ms"
        );
    }
    let frames: alloc::collections::BTreeSet<(i32, i32)> = (0..4)
        .map(|step| at(step * 250)[0].src)
        .map(|src| (src.x, src.y))
        .collect();
    assert_eq!(frames.len(), 4);
    assert_eq!(at(0)[0].src, at(1_000)[0].src);
}

/// Two battles with the same effect start at their own points of it.
#[test]
fn another_seed_places_the_loop_elsewhere() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let s = scene(&c, Pos::new(0, 0), (4, 2), 0);
    let quick = sprites(&c, &skin, &s, None, &drift(seed_of("quick")));
    let other = sprites(&c, &skin, &s, None, &drift(seed_of("ch01")));
    assert_ne!(quick, other);
}

/// The Playdate's tier (`Reduced`) and the lowest (`Minimal`, a GBA one
/// day) draw no effect, at any time.
#[test]
fn the_playdate_tier_draws_no_effect() {
    for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
        let c = drift_ctx(IdleMotion::On, tier);
        let skin = sprite_skin(&c);
        for clock_ms in [0, 250, 600] {
            let s = scene(&c, Pos::new(0, 0), (4, 2), clock_ms);
            assert_eq!(sprites(&c, &skin, &s, None, &drift(1)), [], "{tier}");
        }
    }
}

/// With idle motion off, the effect holds its frame at time 0.
#[test]
fn with_idle_motion_off_the_effect_holds_its_first_moment() {
    let c = drift_ctx(IdleMotion::Off, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let at = |clock_ms| {
        sprites(
            &c,
            &skin,
            &scene(&c, Pos::new(0, 0), (4, 2), clock_ms),
            None,
            &drift(1),
        )
    };
    let still = at(0);
    assert_ne!(still, []);
    for clock_ms in [250, 500, 750] {
        assert_eq!(at(clock_ms), still, "{clock_ms} ms");
    }
}

/// The glyph looks show none: the effect is pictures.
#[test]
fn the_glyph_look_draws_no_effect() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let s = scene(&c, Pos::new(0, 0), (4, 2), 0);
    for skin in [MapSkin::glyph(), MapSkin::playdate()] {
        assert_eq!(
            sprites(&c, &skin, &s, None, &drift(1)),
            [],
            "{}",
            skin.name()
        );
    }
}

/// The loop is laid on the map, not the view: scrolled a tile right, every
/// copy is drawn a tile further left.
#[test]
fn the_effect_moves_with_the_map_as_the_view_scrolls() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let id = c.game.content.terrain.display.id_of("plain");
    let map = Grid::filled(8, 4, id.expect("the plain"));
    let corner = |origin: Pos| {
        let s = scene(&c, origin, (4, 2), 0);
        let first = sprites(&c, &skin, &s, Some(&map), &drift(5))[0];
        (first.dest.x, first.dest.y)
    };
    let (x0, y0) = corner(Pos::new(0, 0));
    let (x1, y1) = corner(Pos::new(1, 0));
    assert_eq!((x0 - x1).rem_euclid(32), 16);
    assert_eq!(y1, y0);
}

#[test]
fn the_effect_is_drawn_bigger_at_every_zoom() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = zoomed(sprite_skin(&c), MapZoom::X2);
    let s = scene(&c, Pos::new(0, 0), (4, 2), 0);
    let drawn = sprites(&c, &skin, &s, None, &drift(1));
    assert_ne!(drawn, []);
    for sprite in drawn {
        assert_eq!((sprite.dest.w, sprite.dest.h), (64, 64));
    }
}

/// In the map's light, as the ground is; fireflies' light is their own.
#[test]
fn the_effect_is_in_the_maps_light_unless_it_glows() {
    let mut c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let mut s = scene(&c, Pos::new(0, 0), (4, 2), 0);
    let paint = |c: &Ctx, s: &MapScene| sprites(c, &skin, s, None, &drift(1))[0].paint;
    assert_eq!(paint(&c, &s), Paint::Image);
    "dusk".clone_into(&mut s.look.light);
    let dusk = c.game.content.lighting.get("dusk").expect("the dusk light");
    assert_eq!(paint(&c, &s), Paint::Shaded(dusk));
    c.game
        .content
        .effects
        .effects
        .get_mut(TEST_DRIFT)
        .unwrap()
        .glows = true;
    assert_eq!(paint(&c, &s), Paint::Image);
}

/// An effect whose picture this build lacks draws nothing.
#[test]
fn an_effect_without_its_picture_draws_nothing() {
    let mut c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let skin = sprite_skin(&c);
    let s = scene(&c, Pos::new(0, 0), (4, 2), 0);
    let image = effect(&c).image;
    c.game
        .content
        .effects
        .effects
        .get_mut(TEST_DRIFT)
        .unwrap()
        .image = None;
    let mut buf = blank();
    let drift = drift(1);
    let over = MapOver {
        drift: Some(&drift),
        touches: &[],
        reactions: &[],
        critters: &[],
    };
    skin.paint_battle(&c, &s, None, over, Rect::new(0, 0, 8, 2), &mut buf);
    let theirs = buf
        .items()
        .iter()
        .filter(|item| matches!(item, Item::Sprite(s) if Some(s.image) == image));
    assert_eq!(theirs.count(), 0);
}
