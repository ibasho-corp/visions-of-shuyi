//! The picture of an effect the game makes, on the sprite skin: read from
//! the test clouds (`assets-test/effects/test_clouds.ron`: two puffs, 4
//! frames of 32×32 px, 500 ms each, ground shade) over the test tileset's
//! 16 px tiles.

use super::*;

use shuyi_ui::frame::painted::{PaintedKind, PaintedSprite};
use trpg_content::motion::GraphicsTier;
use trpg_core::Pos;

use crate::glyph_buffer::Layer;
use crate::map_view::scene::MapScene;
use crate::map_view::sprite::drift::tests::{drift_ctx, scene, sprite_skin};
use crate::map_view::sprite::tests::{blank, zoomed};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::IdleMotion;
use crate::settings::MapZoom;

const TEST_CLOUDS: &str = "test_clouds";

fn full() -> Ctx {
    drift_ctx(IdleMotion::On, GraphicsTier::Full)
}

fn clouds(seed: u64) -> Drift {
    Drift {
        effect: TEST_CLOUDS.to_owned(),
        seed,
        under_units: false,
    }
}

fn effect(c: &Ctx) -> &Effect {
    &c.game.content.effects.effects[TEST_CLOUDS]
}

fn effect_mut(c: &mut Ctx) -> &mut Effect {
    let effects = &mut c.game.content.effects.effects;
    effects.get_mut(TEST_CLOUDS).expect("the test clouds")
}

/// Paints `drift` over `scene` with `skin` into `buf`, which keeps its
/// pictures from the last time.
fn paint(c: &Ctx, skin: &MapSkin, scene: &MapScene, drift: &Drift, buf: &mut GlyphBuffer) {
    let zoom = skin.zoom().map_or(1, MapZoom::factor);
    let (w, h) = scene.size;
    let over = MapOver {
        drifts: core::slice::from_ref(drift),
        touches: &[],
        reactions: &[],
        critters: &[],
    };
    let area = Rect::new(0, 0, w * 2 * zoom, h * zoom);
    skin.paint_battle(c, scene, None, over, area, buf);
}

/// 5 × 3 tiles of grass at `clock_ms`, painted with `drift` afresh: the
/// frame.
fn painted(c: &Ctx, drift: &Drift, clock_ms: u64) -> GlyphBuffer {
    let mut buf = blank();
    let s = scene(c, Pos::new(0, 0), (5, 3), clock_ms);
    paint(c, &sprite_skin(c), &s, drift, &mut buf);
    buf
}

fn revision(buf: &GlyphBuffer, id: PaintedId) -> Option<u32> {
    buf.pictures().get(id).map(Painted::revision)
}

/// The colour of the picture's shaded pixels, checking that every pixel
/// of the frame `drift` shows at `clock_ms` is that or clear, as the
/// clouds say.
fn ink(c: &Ctx, buf: &GlyphBuffer, drift: &Drift, clock_ms: u64) -> [u8; 4] {
    let e = effect(c);
    let frame = e.placed(drift.seed, clock_ms).frame;
    let shade = e
        .clouds
        .as_ref()
        .expect("its clouds")
        .shade(frame, e.frames, e.frame_px);
    let picture = buf.pictures().get(PICTURE).expect("the picture");
    let lit = shade.iter().position(|&s| s).expect("some shade");
    let (x, y) = (lit % 32, lit / 32);
    let ink = picture.rgba_at(u16::try_from(x).unwrap(), u16::try_from(y).unwrap());
    for (at, &shaded) in shade.iter().enumerate() {
        let (x, y) = (
            u16::try_from(at % 32).unwrap(),
            u16::try_from(at / 32).unwrap(),
        );
        let want = if shaded { ink } else { [0; 4] };
        assert_eq!(picture.rgba_at(x, y), want, "({x}, {y})");
    }
    assert!(shade.contains(&false));
    ink
}

/// The test clouds have no picture file, and are ground shade.
#[test]
fn the_test_clouds_are_made_by_the_game() {
    let c = full();
    let e = effect(&c);
    assert!(e.image.is_none() && e.clouds.is_some() && e.ground);
    assert_eq!((e.frame_px, e.frames, e.loop_ms()), ((32, 32), 4, 2_000));
}

/// Copies of the made frame cover the whole map as a sheet's would: each
/// 32 px, the picture without its label row, cut at the map's edges, laid
/// from the map's corner shifted by the seed's amount.
#[test]
fn the_made_frame_tiles_the_whole_map() {
    let c = full();
    let d = clouds(7);
    let buf = painted(&c, &d, 0);
    let drawn = buf.painted_sprites();
    let map = Rect::new(0, 0, 80, 48);
    let shift = effect(&c).placed(d.seed, 0).shift;
    let (sx, sy) = (side(shift.0), side(shift.1));
    assert_ne!(drawn, []);
    let mut covered = 0;
    for item in &drawn {
        assert_eq!(item.picture, PICTURE);
        assert_eq!(item.src, Rect::new(0, 0, 32, 32));
        assert_eq!((item.dest.w, item.dest.h), (32, 32));
        assert_eq!(((item.dest.x + sx) % 32, (item.dest.y + sy) % 32), (0, 0));
        assert_eq!(item.dest.intersect(&map), Some(item.clip));
        assert_eq!((item.layer, item.brightness), (Layer::Over, u8::MAX));
        covered += item.clip.w * item.clip.h;
    }
    assert_eq!(covered, map.w * map.h);
    // Kept off the units, the same copies lie under them.
    let under = Drift {
        under_units: true,
        ..d
    };
    let ground = painted(&c, &under, 0).painted_sprites();
    let lowered = |item: &PaintedSprite| {
        let mut item = *item;
        item.layer = Layer::Under;
        item
    };
    assert_eq!(ground, drawn.iter().map(lowered).collect::<Vec<_>>());
}

/// The picture is the frame the clouds make, in their colour and
/// darkness, with one more row for its label.
#[test]
fn the_picture_is_the_frames_shade_in_the_clouds_colour() {
    let c = full();
    let d = clouds(7);
    for clock_ms in [0, 500, 1_250] {
        let buf = painted(&c, &d, clock_ms);
        let picture = buf.pictures().get(PICTURE).expect("the picture");
        assert_eq!(
            (picture.kind(), picture.size()),
            (PaintedKind::Rgba, (32, 33))
        );
        assert_eq!(ink(&c, &buf, &d, clock_ms), [20, 24, 38, 62], "{clock_ms}");
        assert_eq!(buf.pictures().len(), 1);
    }
}

/// The picture is made again when the loop shows its next frame, and only
/// then: twice a second for the test clouds, whatever the frame rate.
#[test]
fn the_picture_is_made_again_only_when_its_frame_changes() {
    let c = full();
    let (skin, d) = (sprite_skin(&c), clouds(3));
    let mut buf = blank();
    let mut last: Option<(u32, u32)> = None;
    let mut made = 0;
    for clock_ms in (0..=4_000).step_by(100) {
        let s = scene(&c, Pos::new(0, 0), (5, 3), clock_ms);
        paint(&c, &skin, &s, &d, &mut buf);
        let frame = effect(&c).placed(d.seed, clock_ms).frame;
        let rev = revision(&buf, PICTURE).expect("the picture");
        if let Some((shown, was)) = last {
            assert_eq!(rev != was, frame != shown, "{clock_ms} ms");
            made += u32::from(rev != was);
        }
        last = Some((frame, rev));
        assert_eq!(ink(&c, &buf, &d, clock_ms), [20, 24, 38, 62], "{clock_ms}");
    }
    // Two loops of four frames.
    assert_eq!(made, 8);
}

/// The shade is in the map's light, as the ground is, and made again when
/// the light changes; an effect that glows keeps its own colour.
#[test]
fn the_shade_is_in_the_maps_light_unless_it_glows() {
    let mut c = full();
    let (skin, drift) = (sprite_skin(&c), clouds(1));
    let mut s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    let mut buf = blank();
    paint(&c, &skin, &s, &drift, &mut buf);
    let plain = revision(&buf, PICTURE);
    "dusk".clone_into(&mut s.look.light);
    let dusk = c.game.content.lighting.get("dusk").expect("the dusk light");
    let dusky = dusk.apply([20, 24, 38]);
    assert_ne!(dusky, [20, 24, 38]);
    paint(&c, &skin, &s, &drift, &mut buf);
    assert_ne!(revision(&buf, PICTURE), plain);
    assert_eq!(ink(&c, &buf, &drift, 0), [dusky[0], dusky[1], dusky[2], 62]);
    // The same light again keeps the picture.
    let lit = revision(&buf, PICTURE);
    paint(&c, &skin, &s, &drift, &mut buf);
    assert_eq!(revision(&buf, PICTURE), lit);
    effect_mut(&mut c).glows = true;
    paint(&c, &skin, &s, &drift, &mut buf);
    assert_ne!(revision(&buf, PICTURE), lit);
    assert_eq!(ink(&c, &buf, &drift, 0), [20, 24, 38, 62]);
}

/// The label tells one picture from another: another drift's (its seed),
/// a darker shade's, or a frame of another size isn't taken for this one.
#[test]
fn a_picture_of_something_else_is_made_again() {
    let mut c = full();
    let skin = sprite_skin(&c);
    let s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    let mut buf = blank();
    let mut moved = |c: &Ctx, d: &Drift| {
        let before = revision(&buf, PICTURE);
        paint(c, &skin, &s, d, &mut buf);
        let picture = buf.pictures().get(PICTURE).expect("the picture");
        (revision(&buf, PICTURE) != before, picture.size())
    };
    // The same frame number (the loop held at its first moment) for two
    // seeds whose loops start on the same frame.
    let made = effect(&c);
    let first = made.placed(1, 0).frame;
    let same = (2..1000).find(|&seed| made.placed(seed, 0).frame == first);
    let (one, other) = (clouds(1), clouds(same.expect("a seed")));
    assert_eq!(moved(&c, &one), (true, (32, 33)));
    assert_eq!(moved(&c, &one), (false, (32, 33)));
    assert_eq!(moved(&c, &other), (true, (32, 33)));
    assert_eq!(moved(&c, &other), (false, (32, 33)));
    effect_mut(&mut c).clouds.as_mut().unwrap().alpha = 80;
    assert_eq!(moved(&c, &other), (true, (32, 33)));
    assert_eq!(moved(&c, &other), (false, (32, 33)));
    effect_mut(&mut c).frame_px = (32, 16);
    assert_eq!(moved(&c, &other), (true, (32, 17)));
    assert_eq!(moved(&c, &other), (false, (32, 17)));
    effect_mut(&mut c).frame_px = (16, 34);
    assert_eq!(moved(&c, &other), (true, (16, 35)));
    assert_eq!(moved(&c, &other), (false, (16, 35)));
}

/// A frame too narrow to hold the label is made each time; one too big
/// for a picture isn't drawn.
#[test]
fn a_frame_too_narrow_or_too_big_for_a_picture() {
    let mut c = full();
    let (skin, d) = (sprite_skin(&c), clouds(1));
    let s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    effect_mut(&mut c).frame_px = (3, 8);
    let mut buf = blank();
    paint(&c, &skin, &s, &d, &mut buf);
    let first = revision(&buf, PICTURE);
    assert_eq!(buf.pictures().get(PICTURE).map(Painted::size), Some((3, 9)));
    paint(&c, &skin, &s, &d, &mut buf);
    assert_ne!(revision(&buf, PICTURE), first);
    // Four pixels across hold it.
    effect_mut(&mut c).frame_px = (4, 8);
    paint(&c, &skin, &s, &d, &mut buf);
    let held = revision(&buf, PICTURE);
    paint(&c, &skin, &s, &d, &mut buf);
    assert_eq!(revision(&buf, PICTURE), held);
    for too_big in [(70_000, 8), (8, 65_535), (8, u32::MAX)] {
        effect_mut(&mut c).frame_px = too_big;
        let mut buf = blank();
        paint(&c, &skin, &s, &d, &mut buf);
        assert_eq!(buf.painted_sprites(), [], "{too_big:?}");
        assert!(buf.pictures().is_empty(), "{too_big:?}");
    }
    // The tallest a picture holds: 65,534 rows and the label's.
    effect_mut(&mut c).frame_px = (4, 65_534);
    let mut buf = blank();
    paint(&c, &skin, &s, &d, &mut buf);
    assert_eq!(
        buf.pictures().get(PICTURE).map(Painted::size),
        Some((4, 65_535))
    );
}

/// A game staged for a Guides picture keeps its frame under a name of its
/// own, so the player's frame holds both.
#[test]
fn a_staged_game_names_its_picture_apart() {
    let mut c = full();
    let d = clouds(1);
    c.game.staging = crate::screen::Staging::Picture;
    let buf = painted(&c, &d, 0);
    assert!(revision(&buf, STAGED).is_some() && revision(&buf, PICTURE).is_none());
    let drawn = buf.painted_sprites();
    assert_ne!(drawn, []);
    assert!(drawn.iter().all(|item| item.picture == STAGED));
    assert_ne!(STAGED, PICTURE);
}

/// The Playdate's tier and the lowest draw none of it and make no picture;
/// with idle motion off it holds its first moment.
#[test]
fn the_made_effect_keeps_the_tiers_and_idle_motion() {
    for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
        let c = drift_ctx(IdleMotion::On, tier);
        let buf = painted(&c, &clouds(1), 500);
        assert_eq!(buf.painted_sprites(), [], "{tier}");
        assert!(buf.pictures().is_empty(), "{tier}");
    }
    let c = drift_ctx(IdleMotion::Off, GraphicsTier::Full);
    let (skin, d) = (sprite_skin(&c), clouds(1));
    let mut buf = blank();
    let mut revisions = alloc::collections::BTreeSet::new();
    for clock_ms in [0, 500, 1_000, 1_500] {
        let s = scene(&c, Pos::new(0, 0), (5, 3), clock_ms);
        paint(&c, &skin, &s, &d, &mut buf);
        revisions.insert(revision(&buf, PICTURE));
        assert_eq!(ink(&c, &buf, &d, 0), [20, 24, 38, 62]);
    }
    assert_eq!(revisions.len(), 1);
}

/// The glyph looks show none, and the picture is drawn bigger at every
/// zoom from the same pixels.
#[test]
fn the_made_effect_is_the_sprite_skins_at_every_zoom() {
    let c = full();
    let s = scene(&c, Pos::new(0, 0), (5, 3), 0);
    for skin in [MapSkin::glyph(), MapSkin::playdate()] {
        let mut buf = blank();
        paint(&c, &skin, &s, &clouds(1), &mut buf);
        assert_eq!(buf.painted_sprites(), [], "{}", skin.name());
        assert!(buf.pictures().is_empty(), "{}", skin.name());
    }
    let skin = zoomed(sprite_skin(&c), MapZoom::X2);
    let mut buf = blank();
    paint(&c, &skin, &s, &clouds(1), &mut buf);
    let drawn = buf.painted_sprites();
    assert_ne!(drawn, []);
    for item in drawn {
        assert_eq!((item.dest.w, item.dest.h), (64, 64));
        assert_eq!(item.src, Rect::new(0, 0, 32, 32));
    }
    assert_eq!(
        buf.pictures().get(PICTURE).map(Painted::size),
        Some((32, 33))
    );
}
