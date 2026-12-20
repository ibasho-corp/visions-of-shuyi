//! The battle map's critters on the sprite skin (ticket 1547): their
//! sprite items over the test tileset's 16 px grass, the critters' sheets
//! the test sheet (`assets-test/effects/test_states.png`): the bought art
//! is never in the gates (ADR-0040).

use super::*;

use core::fmt::Write as _;

use trpg_content::effect::critters::Act;
use trpg_core::Pos;

use crate::glyph_buffer::{Item, Paint, PxRect};
use crate::map_view::scene::MapScene;
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::IdleMotion;
use crate::screen::tests::ctx;

/// The test sheet the critters' sheets are.
const TEST_SHEET: &str = "effects/test_states.png";

/// The context, idle motion on, every critter's sheet the test sheet.
fn critter_ctx() -> Ctx {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    let sheet = c.game.content.images.id(TEST_SHEET);
    assert!(sheet.is_some(), "the test sheet");
    for kind in c.game.content.effects.critters.kinds.values_mut() {
        kind.image = sheet;
    }
    c
}

/// A critter `kind` on `pos`, its feet at `feet`, frame `frame` of `act`.
fn critter(
    kind: &str,
    pos: Pos,
    feet: (i32, i32),
    (act, facing, frame): (Act, Facing, u32),
) -> CritterView {
    CritterView {
        kind: kind.into(),
        pos,
        feet,
        act,
        facing,
        frame,
        flies: kind == "butterfly",
    }
}

/// 5 × 4 tiles of grass with the brigand on (1, 1), painted by the test
/// skin with `critters`: the items.
fn items(c: &Ctx, critters: &[CritterView]) -> Vec<Item> {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let mut buf = blank();
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    let over = MapOver {
        drift: None,
        touches: &[],
        reactions: &[],
        critters,
    };
    skin.paint_battle(c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
    buf.items().to_vec()
}

/// `items`' sprites from the test sheet, each with its place among all
/// sprites; and the brigand's picture's place.
fn placed(c: &Ctx, items: &[Item]) -> (Vec<(usize, Sprite)>, usize) {
    let sheet = c.game.content.images.id(TEST_SHEET);
    let sprites: Vec<(usize, Sprite)> = items
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) => Some(*s),
            _ => None,
        })
        .enumerate()
        .collect();
    let tile = Rect::new(16, 16, 16, 16);
    let picture = sprites
        .iter()
        .find(|(_, s)| s.base == Some(tile) && Some(s.image) != sheet);
    let picture = picture.expect("the brigand's picture").0;
    let critters = sprites.into_iter().filter(|(_, s)| Some(s.image) == sheet);
    (critters.collect(), picture)
}

#[test]
fn a_critter_is_its_frame_with_its_feet_on_its_spot_under_the_units() {
    let c = critter_ctx();
    // A rabbit on (1, 1), its feet at (6, 13) of the tile, walking left:
    // frame 3 of the side's walk row, flipped.
    let rabbit = critter("rabbit", p(1, 1), (6, 13), (Act::Walk, Facing::Left, 3));
    let all = items(&c, &[rabbit]);
    let (drawn, picture) = placed(&c, &all);
    assert_eq!(drawn.len(), 1);
    let (at, s) = drawn[0];
    // The frame's feet (8, 14) on the spot.
    assert_eq!(s.dest, Rect::new(16 + 6 - 8, 16 + 13 - 14, 16, 16));
    assert_eq!(s.src, PxRect::new(3 * 16, 16, 16, 16));
    assert!(s.flip_x, "facing left: the side flipped");
    assert_eq!(s.paint, Paint::Image);
    assert!(at < picture, "under the unit");
    // Facing right, front and back: the side as drawn, then the front's
    // and the back's rows, ten on.
    let rows = [
        (Facing::Right, 16, false),
        (Facing::Front, 11 * 16, false),
        (Facing::Back, 21 * 16, false),
    ];
    for (facing, y, flip) in rows {
        let r = critter("rabbit", p(1, 1), (6, 13), (Act::Walk, facing, 3));
        let (drawn, _) = placed(&c, &items(&c, &[r]));
        assert_eq!(
            (drawn[0].1.src.y, drawn[0].1.flip_x),
            (y, flip),
            "{facing:?}"
        );
    }
}

#[test]
fn a_flier_goes_over_the_units() {
    let c = critter_ctx();
    let butterfly = critter("butterfly", p(1, 1), (8, 14), (Act::Idle, Facing::Right, 0));
    let all = items(&c, &[butterfly]);
    let (drawn, picture) = placed(&c, &all);
    assert!(drawn[0].0 > picture, "over the unit");
}

#[test]
fn a_critter_without_its_sheet_is_not_painted() {
    let mut c = critter_ctx();
    c.game
        .content
        .effects
        .critters
        .kinds
        .get_mut("rabbit")
        .unwrap()
        .image = None;
    let rabbit = critter("rabbit", p(0, 2), (8, 14), (Act::Idle, Facing::Right, 0));
    assert_eq!(placed(&c, &items(&c, &[rabbit])).0, []);
}

/// One snapshot of the sprite skin: a rabbit running left, a songbird
/// startled, a butterfly over the brigand.
#[test]
fn the_critters_on_the_sprite_skin_snapshot() {
    let c = critter_ctx();
    let critters = [
        critter("rabbit", p(0, 2), (5, 14), (Act::Run, Facing::Left, 2)),
        critter(
            "songbird",
            p(3, 0),
            (10, 12),
            (Act::Startle, Facing::Front, 4),
        ),
        critter("butterfly", p(1, 1), (8, 10), (Act::Idle, Facing::Back, 6)),
    ];
    let mut buf = blank();
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    let over = MapOver {
        drift: None,
        touches: &[],
        reactions: &[],
        critters: &critters,
    };
    skin.paint_battle(&c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
    let snapshot = buf.to_snapshot(&c.palette);
    let mut text = String::new();
    for line in snapshot.lines().filter(|l| l.contains(TEST_SHEET)) {
        let _ = writeln!(text, "{line}");
    }
    insta::assert_snapshot!(text);
}

#[test]
fn the_picture_looks_critters_are_sprites_only() {
    let c = critter_ctx();
    let cells = |critters: &[CritterView]| {
        let id = c.game.content.terrain.display.id_of("plain");
        let mut scene = MapScene::new(p(0, 0), (5, 4));
        scene.set_terrain(|_| id);
        let mut buf = blank();
        let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
        let over = MapOver {
            drift: None,
            touches: &[],
            reactions: &[],
            critters,
        };
        skin.paint_battle(&c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
        (0..40)
            .map(|i| buf.get(i % 10, i / 10).copied())
            .collect::<Vec<_>>()
    };
    let rabbit = critter("rabbit", p(0, 2), (8, 14), (Act::Idle, Facing::Right, 0));
    assert_eq!(cells(&[rabbit]), cells(&[]));
}
