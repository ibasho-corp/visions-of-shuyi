//! The drifting effects' look on the sprite skin: their sprite items at
//! fixed times, read from the test effects (`assets-test/effects/`:
//! `test_drift`, 4 frames of 32×32 px, 250 ms each, and `test_shade`, a
//! ground effect of 2 frames of 32×32 px) over the test tileset's 16 px
//! tiles.

use super::*;

use trpg_content::motion::GraphicsTier;

use crate::glyph_buffer::{Item, Sprite};
use crate::map_view::sprite::tests::{blank, brigand, zoomed};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::tests::ctx;
use crate::settings::MapZoom;

const TEST_DRIFT: &str = "test_drift";
/// The test ground effect: shade, as the cloud shadows are (ticket 1550).
const TEST_SHADE: &str = "test_shade";

pub(super) fn drift_ctx(idle: IdleMotion, tier: GraphicsTier) -> Ctx {
    let mut c = ctx();
    c.idle_motion = idle;
    c.platform = c.platform.clone().with_graphics(tier);
    c
}

fn drift(seed: u64) -> Drift {
    Drift {
        effect: TEST_DRIFT.to_owned(),
        seed,
        under_units: false,
    }
}

/// The test shade with seed `seed`, on the ground only (`under_units`) or
/// over the units too.
fn shade(seed: u64, under_units: bool) -> Drift {
    Drift {
        effect: TEST_SHADE.to_owned(),
        seed,
        under_units,
    }
}

fn effect(c: &Ctx) -> &Effect {
    &c.game.content.effects.effects[TEST_DRIFT]
}

/// `w × h` tiles of grass seen from `origin`, `clock_ms` into the clock.
pub(super) fn scene(c: &Ctx, origin: Pos, (w, h): (i32, i32), clock_ms: u64) -> MapScene {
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
        drifts: core::slice::from_ref(drift),
        touches: &[],
        reactions: &[],
        critters: &[],
    };
    skin.paint_battle(c, scene, map, over, area, &mut buf);
    let image = c.game.content.effects.effects[&drift.effect].image;
    buf.items()
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if Some(s.image) == image => Some(*s),
            _ => None,
        })
        .collect()
}

pub(super) fn sprite_skin(c: &Ctx) -> MapSkin {
    MapSkin::sprite(c.game.content.tilesets["test_auto"].clone())
}

/// The frame `drift` shows at `clock_ms`, as a source rectangle.
fn frame_at(c: &Ctx, drift: &Drift, clock_ms: u64) -> PxRect {
    let e = effect(c);
    src_rect(e.frame_rect(e.placed(drift.seed, clock_ms).frame))
}

/// The Quick Battle names two effects, bottom first, each with its own
/// seed; the test chapter's battle none.
#[test]
fn the_test_effects_load_with_their_pictures_and_the_quick_battle_names_both() {
    let c = ctx();
    let effects = &c.game.content.effects.effects;
    assert!(effect(&c).image.is_some() && !effect(&c).ground);
    assert!(effects[TEST_SHADE].image.is_some() && effects[TEST_SHADE].ground);
    assert_ne!(effects[TEST_SHADE].image, effect(&c).image);
    let named = [
        shade(seed_of("quick", TEST_SHADE), false),
        drift(seed_of("quick", TEST_DRIFT)),
    ];
    assert_eq!(Drift::of_battle(&c, "quick"), named);
    assert_eq!(Drift::of_battle(&c, "test"), []);
}

/// A seed is the FNV-1a hash of the battle's id, a `/` and the effect's:
/// two effects on one map get their own, and so the same effect on two
/// maps.
#[test]
fn a_seed_is_the_battles_and_the_effects_own() {
    assert_eq!(seed_of("quick", TEST_DRIFT), 0xf570_cb76_07cf_a9d1);
    assert_eq!(seed_of("quick", TEST_SHADE), 0xdcbd_e25f_19d8_de93);
    assert_eq!(seed_of("a", "b"), 0xe620_c319_0468_cf61);
    assert_ne!(seed_of("ab", "c"), seed_of("a", "bc"));
}

/// With the player's setting off, shade (a ground effect) lies under the
/// units; an effect that isn't shade stays over them (ticket 1550).
#[test]
fn the_setting_keeps_only_shade_off_the_units() {
    let mut c = ctx();
    let under = |c: &Ctx| {
        let drifts = Drift::of_battle(c, "quick");
        drifts.iter().map(|d| d.under_units).collect::<Vec<_>>()
    };
    assert_eq!(under(&c), [false, false]);
    assert!(c.preview_settings(|s| s.game.cloud_shade = crate::CloudShade::GroundOnly));
    assert_eq!(under(&c), [true, false]);
    // An effect the content hasn't is no shade.
    let ids = c.game.content.effects.battles.get_mut("quick").unwrap();
    ids.push("gone".to_owned());
    assert_eq!(under(&c), [true, false, false]);
}

/// 4 × 2 tiles of grass with the brigand on (1, 1), painted with `drifts`:
/// every sprite as (which of [`TEST_SHADE`], [`TEST_DRIFT`] or the
/// brigand's picture it is, its layer), in the frame's order.
fn order(c: &Ctx, drifts: &[Drift]) -> Vec<(&'static str, Layer)> {
    let skin = sprite_skin(c);
    let mut s = scene(c, Pos::new(0, 0), (4, 2), 0);
    s.push_unit(brigand(Pos::new(1, 1)));
    let mut buf = blank();
    let over = MapOver {
        drifts,
        touches: &[],
        reactions: &[],
        critters: &[],
    };
    skin.paint_battle(c, &s, None, over, Rect::new(0, 0, 8, 2), &mut buf);
    let effects = &c.game.content.effects.effects;
    let unit = skin.tileset().unwrap().classes[&brigand(Pos::new(0, 0)).class].image;
    let which = |sprite: &Sprite| {
        let image = Some(sprite.image);
        if image == effects[TEST_SHADE].image {
            Some("shade")
        } else if image == effects[TEST_DRIFT].image {
            Some("specks")
        } else {
            (sprite.image == unit && sprite.layer == Layer::Over).then_some("unit")
        }
    };
    let sprites = buf.items().iter().filter_map(|item| match item {
        Item::Sprite(s) => Some((which(s)?, s.layer)),
        _ => None,
    });
    let mut seen: Vec<(&'static str, Layer)> = sprites.collect();
    seen.dedup();
    seen
}

/// Two effects on one map are painted in the battle's order, bottom first,
/// both after the units' pictures and on the layer over them.
#[test]
fn two_effects_are_painted_over_the_units_in_their_order() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let over = Layer::Over;
    let both = [shade(1, false), drift(2)];
    assert_eq!(
        order(&c, &both),
        [("unit", over), ("shade", over), ("specks", over)]
    );
    let turned = [drift(2), shade(1, false)];
    assert_eq!(
        order(&c, &turned),
        [("unit", over), ("specks", over), ("shade", over)]
    );
}

/// Shade kept off the units is painted before their pictures, on the
/// layer under them, whatever its place in the battle's list; the other
/// effect stays over them (ticket 1550).
#[test]
fn shade_kept_off_the_units_is_painted_under_them() {
    let c = drift_ctx(IdleMotion::On, GraphicsTier::Full);
    let (under, over) = (Layer::Under, Layer::Over);
    let expected = [("shade", under), ("unit", over), ("specks", over)];
    assert_eq!(order(&c, &[shade(1, true), drift(2)]), expected);
    assert_eq!(order(&c, &[drift(2), shade(1, true)]), expected);
    // On the ground it is still the whole map's, tile for tile.
    let s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    let skin = sprite_skin(&c);
    let ground = sprites(&c, &skin, &s, None, &shade(7, true));
    let above = sprites(&c, &skin, &s, None, &shade(7, false));
    assert_ne!(ground, []);
    assert_eq!(ground.len(), above.len());
    for (ground, above) in ground.iter().zip(&above) {
        assert_eq!(ground.layer, Layer::Under);
        assert_eq!(above.layer, Layer::Over);
        assert_eq!((ground.src, ground.dest), (above.src, above.dest));
    }
}

/// Two effects with one battle's seeds don't line up: each starts at its
/// own point and shift.
#[test]
fn two_effects_of_one_battle_dont_line_up() {
    let c = ctx();
    let e = effect(&c);
    let (a, b) = (seed_of("ch01", "one"), seed_of("ch01", "other"));
    assert_ne!(e.placed(a, 0).shift, e.placed(b, 0).shift);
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
    let quick = sprites(&c, &skin, &s, None, &drift(seed_of("quick", TEST_DRIFT)));
    let other = sprites(&c, &skin, &s, None, &drift(seed_of("ch01", TEST_DRIFT)));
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
        drifts: core::slice::from_ref(&drift),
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
