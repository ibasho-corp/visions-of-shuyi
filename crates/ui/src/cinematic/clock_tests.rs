//! Tests of a map shot's clock (ticket 0884), on the test cinematic
//! (`assets-test/cinematics/test.ron`, a pan over the test battle's map for
//! its first six seconds) drawn by the test tileset whose water flows
//! (`test_auto`, as `map_view/sprite/moving.rs`'s tests draw it): what the
//! map skin moves by the scene's clock moves in a map shot as on the
//! battle map.

use trpg_content::image::EFFECT_MARKS_PATH;
use trpg_content::motion::GraphicsTier;

use super::*;
use crate::console::ConsoleSizes;
use crate::console::ConsoleSpec;
use crate::glyph_buffer::{Item, PxRect, Sprite};
use crate::map_view::sprite::src_rect;
use crate::screen::tests::ctx;

/// A context drawing the map with the test tileset whose water flows, at
/// the PC's tier, with idle motion `idle`.
fn flowing(idle: IdleMotion) -> Ctx {
    let mut c = ctx();
    c.game.map_skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    c.idle_motion = idle;
    c.platform = c.platform.clone().with_graphics(GraphicsTier::Full);
    c
}

/// The test cinematic's player in `c`; its first shot without its action
/// unless `action`.
fn player(c: &mut Ctx, action: bool) -> CinematicPlayer {
    if !action {
        let def = c.game.content.cinematics.get_mut("test").unwrap();
        match &mut def.shots[0].shot {
            Shot::MapPan { action, .. } => *action = None,
            other => panic!("not a pan: {other:?}"),
        }
    }
    CinematicPlayer::new(c, "test", None).unwrap()
}

/// `player`'s frame at `t`.
fn draw(c: &Ctx, player: &CinematicPlayer, t: f32) -> GlyphBuffer {
    let blank = Cell::new(
        ' ',
        c.palette.get(UiColor::Text),
        c.palette.get(UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    player.draw(c, t, 1.0, &mut buf);
    buf
}

/// The pictures of the map behind `player`'s frame at `t`.
fn backdrop(c: &Ctx, player: &CinematicPlayer, t: f32) -> Vec<Sprite> {
    let buf = draw(c, player, t);
    let scene = buf.backdrop().expect("a map shot has its map behind it");
    let items = scene.scene().items().iter();
    items
        .filter_map(|item| match item {
            Item::Sprite(s) => Some(*s),
            _ => None,
        })
        .collect()
}

/// Tile (3, 0) of the test map, water, in the map's picture (16 px tiles).
const WATER: PxRect = Rect::new(48, 0, 16, 16);

/// The source of each picture drawn on the water tile at `t`.
fn water(c: &Ctx, player: &CinematicPlayer, t: f32) -> Vec<PxRect> {
    let sprites = backdrop(c, player, t).into_iter();
    sprites.filter(|s| s.dest == WATER).map(|s| s.src).collect()
}

/// The water's frames in the test tileset, as source rectangles: 600,
/// 200, 400 and 200 ms.
fn water_frames(c: &Ctx) -> Vec<PxRect> {
    let tileset = &c.game.content.tilesets["test_auto"];
    let tile = tileset.frames.iter().next().expect("the water moves");
    tile.frames.iter().map(|&(r, _)| src_rect(r)).collect()
}

#[test]
fn the_water_of_a_map_shot_flows_by_the_cinematics_time() {
    for action in [false, true] {
        let mut c = flowing(IdleMotion::On);
        let player = player(&mut c, action);
        let frames = water_frames(&c);
        let at = |t: f32| water(&c, &player, t);
        for (t, frame) in [(0.1, 0), (0.7, 1), (0.9, 2), (1.3, 3), (1.5, 0), (2.1, 1)] {
            assert_eq!(
                at(t).first(),
                Some(&frames[frame]),
                "action {action}, {t} s"
            );
        }
        assert_ne!(at(0.1), at(0.7), "action {action}");
        // The same time is the same picture, whatever was drawn between.
        let first = at(0.7);
        at(4.2);
        assert_eq!(at(0.7), first, "action {action}");
    }
}

#[test]
fn with_idle_motion_off_a_map_shots_water_shows_its_first_frame() {
    for action in [false, true] {
        let mut c = flowing(IdleMotion::Off);
        let player = player(&mut c, action);
        let first = water_frames(&c)[0];
        for t in [0.1, 0.7, 0.9, 1.3] {
            assert_eq!(water(&c, &player, t).first(), Some(&first), "{t} s");
        }
    }
}

/// On the Playdate's tier the water stands still, as on its battle map.
#[test]
fn on_a_lesser_tier_a_map_shots_water_stands_still() {
    let mut c = flowing(IdleMotion::On);
    c.platform = c.platform.clone().with_graphics(GraphicsTier::Reduced);
    let player = player(&mut c, false);
    let still = water(&c, &player, 0.1);
    assert_ne!(still.len(), 0, "the water is drawn");
    for t in [0.7, 0.9, 1.3] {
        assert_eq!(water(&c, &player, t), still, "{t} s");
    }
}

/// The test cinematic in `c` with the lead under a bonus in its first
/// shot, which has no action.
fn with_bonus(c: &mut Ctx) -> CinematicPlayer {
    let mut player = player(c, false);
    let shots: Vec<Built> = (0..4)
        .filter_map(|i| player.player.shot(i).cloned())
        .collect();
    let mut shots = shots.into_iter();
    let Some(Built::MapPan {
        stage: Some(stage),
        pan,
        action,
    }) = shots.next()
    else {
        panic!("the first shot is a map pan");
    };
    let mut scene = MapScene::clone(&stage.scene);
    scene.units[0].effects.bonus = true;
    let stage = Stage {
        scene: Rc::new(scene),
        picture: stage.picture,
    };
    let first = Built::MapPan {
        stage: Some(stage),
        pan,
        action,
    };
    let built = core::iter::once(first).chain(shots).collect();
    let timeline = player.timeline().clone();
    player.player = shuyi_ui::cinematic::CinematicPlayer::new(timeline, built);
    player
}

/// A unit's arrow rests, then bounces up a pixel, in a map shot as on the
/// battle map at the same clock: the shot's scene is the battle's at the
/// cinematic's time, painted by the battle's skin.
#[test]
fn a_units_arrow_bounces_in_a_map_shot_as_on_the_battle_map() {
    let mut c = flowing(IdleMotion::On);
    let player = with_bonus(&mut c);
    let marks = c.game.content.images.id(EFFECT_MARKS_PATH);
    let arrow = |sprites: Vec<Sprite>| {
        let mut arrows = sprites.into_iter().filter(|s| Some(s.image) == marks);
        arrows.next().expect("the lead's arrow")
    };
    // On the battle map: the scene at the same clock, by the same skin.
    let battle = |clock_ms: u64| {
        let mut scene = player.scene(0.0).unwrap();
        scene.clock_ms = clock_ms;
        let picture = MapPicture::paint(&c, &shot_skin(&c), &scene).unwrap();
        arrow(picture.scene.sprites())
    };
    let (rest, bounced) = (
        arrow(backdrop(&c, &player, 0.1)),
        arrow(backdrop(&c, &player, 0.5)),
    );
    assert_eq!(rest, battle(100));
    assert_eq!(bounced, battle(500));
    assert_eq!(bounced.dest.y, rest.dest.y - 1);
    assert_eq!(arrow(backdrop(&c, &player, 0.8)), rest);
}
