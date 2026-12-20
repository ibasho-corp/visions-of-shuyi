//! The element marks over units and a pair reaction's burst on the sprite
//! skin (ticket 1536): their sprite items over the test tileset's 16 px
//! grass, the sheets of `assets/data/bursts.ron` laid on the test sheet
//! (`assets-test/effects/test_states.png`).

use super::*;

use trpg_content::effect::bursts::from_source;
use trpg_content::motion::GraphicsTier;
use trpg_core::Element;

use crate::glyph_buffer::{Item, Paint};
use crate::map_view::MapSkin;
use crate::map_view::scene::UnitView;
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::screen::IdleMotion;
use crate::screen::tests::ctx;

/// The test sheet the marks' and the reactions' sheets are laid on.
const TEST_SHEET: &str = "effects/test_states.png";

/// The context at `tier`, idle motion on, the marks' sheets and melt's
/// the test sheet.
fn marks_ctx(tier: GraphicsTier) -> Ctx {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    c.platform = c.platform.clone().with_graphics(tier);
    let mut source = include_str!("../../../../../../assets/data/bursts.ron").to_owned();
    for id in ["fire", "ice", "lightning", "water", "wind", "oil"] {
        source = source.replace(&format!("effects/marks/{id}.png"), TEST_SHEET);
    }
    for id in ["melt", "brittle"] {
        source = source.replace(&format!("effects/bursts/{id}.png"), TEST_SHEET);
    }
    let images = &c.game.content.images;
    c.game.content.effects.bursts = from_source("bursts.ron", &source, images).expect("loads");
    c
}

/// 5 × 4 tiles of grass, `clock_ms` into the clock, with `unit`.
fn scene(c: &Ctx, clock_ms: u64, unit: UnitView) -> MapScene {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.clock_ms = clock_ms;
    scene.push_unit(unit);
    scene
}

/// `scene` painted by the test skin over the whole console: its items.
fn items(c: &Ctx, scene: &MapScene) -> Vec<Item> {
    let mut buf = blank();
    let (w, h) = scene.size;
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    skin.paint(c, scene, Rect::new(0, 0, w * 2, h), &mut buf);
    buf.items().to_vec()
}

/// The sprites of the test sheet among `items`, with their place among
/// all the sprites.
fn sheet_sprites(c: &Ctx, items: &[Item]) -> Vec<(usize, Sprite)> {
    let image = c.game.content.images.id(TEST_SHEET);
    let sprites = items.iter().filter_map(|item| match item {
        Item::Sprite(s) => Some(*s),
        _ => None,
    });
    sprites
        .enumerate()
        .filter(|(_, s)| Some(s.image) == image)
        .collect()
}

/// The brigand on (1, 1), marked with `mark`.
fn marked(mark: Option<Element>) -> UnitView {
    UnitView {
        mark,
        ..brigand(p(1, 1))
    }
}

#[test]
fn a_marked_unit_has_its_mark_in_its_tiles_top_left_by_the_clock() {
    let c = marks_ctx(GraphicsTier::Full);
    let at = |clock, unit| sheet_sprites(&c, &items(&c, &scene(&c, clock, unit)));
    assert_eq!(at(0, marked(None)), []);
    let (_, mark) = at(0, marked(Some(Element::Fire)))[0];
    // Half the map's pixels: the 16 px frame on 8 × 8 of the tile (1, 1)'s
    // 16, at its top-left.
    assert_eq!(mark.dest, Rect::new(16, 16, 8, 8));
    assert_eq!((mark.src.x, mark.src.w), (0, 16));
    assert_eq!((mark.layer, mark.paint), (Layer::Over, Paint::Image));
    // By the clock: 80 ms a frame, looping after the eighth.
    let src_x = |clock| at(clock, marked(Some(Element::Ice)))[0].1.src.x;
    assert_eq!(src_x(80), 16);
    assert_eq!(src_x(7 * 80), 7 * 16);
    assert_eq!(src_x(8 * 80 + 80), 16);
    // Dimmed once the unit has acted, as its arrow is.
    let acted = UnitView {
        acted: true,
        ..marked(Some(Element::Water))
    };
    assert_eq!(at(0, acted)[0].1.paint, Paint::Dimmed);
}

#[test]
fn a_mark_holds_its_first_frame_below_full_and_with_idle_motion_off() {
    let mut c = marks_ctx(GraphicsTier::Reduced);
    let drawn = |c: &Ctx| sheet_sprites(c, &items(c, &scene(c, 80, marked(Some(Element::Oil)))));
    assert_eq!(drawn(&c)[0].1.src.x, 0);
    c = marks_ctx(GraphicsTier::Full);
    c.idle_motion = IdleMotion::Off;
    assert_eq!(drawn(&c)[0].1.src.x, 0);
}

/// The brigand on (1, 1), reaction `id` playing on it `ms` in.
fn reacting(id: &str, ms: u64) -> UnitView {
    UnitView {
        reaction: Some(ReactionView {
            id: id.into(),
            name: id.to_uppercase(),
            element: Element::Fire,
            ms,
        }),
        ..brigand(p(1, 1))
    }
}

#[test]
fn a_melt_thaws_under_its_unit_and_a_brittle_shatters_over_it() {
    let c = marks_ctx(GraphicsTier::Full);
    let all = |unit| items(&c, &scene(&c, 0, unit));
    // The unit's picture: the first sprite of an image painted on the
    // brigand's tile but the bursts' (its outline's are solid).
    let picture = |items: &[Item]| {
        let mut sprites = items.iter().filter_map(|i| match i {
            Item::Sprite(s) => Some(*s),
            _ => None,
        });
        let (tile, sheet) = (
            Rect::new(16, 16, 16, 16),
            c.game.content.images.id(TEST_SHEET),
        );
        sprites
            .position(|s| s.base == Some(tile) && s.paint == Paint::Image && Some(s.image) != sheet)
    };
    // Melt 140 ms in: its third frame of 24 px, its anchor (12, 20) on the
    // tile's feet (8, 15), before (under) the unit's picture.
    let melt = all(reacting("melt", 140));
    let thaw = sheet_sprites(&c, &melt);
    assert_eq!(thaw.len(), 1);
    let (at, s) = thaw[0];
    assert_eq!(s.dest, Rect::new(16 + 8 - 12, 16 + 15 - 20, 24, 24));
    assert_eq!(s.src.x, 2 * 24);
    assert!(
        picture(&melt).is_some_and(|unit| at < unit),
        "under the unit"
    );
    // Brittle: its anchor (8, 8) on the tile's middle, after the picture.
    let brittle = all(reacting("brittle", 0));
    let (at, s) = sheet_sprites(&c, &brittle)[0];
    assert_eq!(s.dest, Rect::new(16 + 8 - 8, 16 + 8 - 8, 16, 16));
    assert!(
        picture(&brittle).is_some_and(|unit| at > unit),
        "over the unit"
    );
    // Played once: gone after its 16 frames of 70 ms.
    assert_eq!(sheet_sprites(&c, &all(reacting("melt", 16 * 70))), []);
    // A reaction the table has no burst for throws nothing.
    assert_eq!(sheet_sprites(&c, &all(reacting("no_such", 0))), []);
}

/// Ticket 1548: a reaction on the tile of a unit that fell to it plays
/// there as on a unit, with no unit on the tile.
#[test]
fn a_reaction_on_a_fallen_units_tile_plays_there() {
    let c = marks_ctx(GraphicsTier::Full);
    let melt = ReactionView {
        id: "melt".into(),
        name: "MELT".into(),
        element: Element::Fire,
        ms: 140,
    };
    let scene = scene(&c, 0, marked(None));
    let mut buf = blank();
    let skin = MapSkin::sprite(c.game.content.tilesets["test_auto"].clone());
    let over = crate::map_view::MapOver {
        reactions: &[(p(2, 2), melt)],
        ..Default::default()
    };
    skin.paint_battle(&c, &scene, None, over, Rect::new(0, 0, 10, 4), &mut buf);
    let thaw = sheet_sprites(&c, buf.items());
    // Its third frame, its anchor (12, 20) on the feet of tile (2, 2).
    assert_eq!(thaw.len(), 1);
    assert_eq!(thaw[0].1.dest, Rect::new(32 + 8 - 12, 32 + 15 - 20, 24, 24));
    assert_eq!(thaw[0].1.src.x, 2 * 24);
}

#[test]
fn a_reactions_burst_plays_only_at_full() {
    let c = marks_ctx(GraphicsTier::Reduced);
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 0, reacting("melt", 0))));
    assert_eq!(drawn, []);
}

#[test]
fn a_burst_point_is_the_tiles_feet_or_its_middle() {
    let tile = Rect::new(0, 0, 16, 16);
    assert_eq!(point(Spot::Feet, tile), (8, 15));
    assert_eq!(point(Spot::Edge, tile), (8, 8));
}

/// Ticket 1537: a unit's own element is its mark's first frame, still,
/// in its tile's bottom-left corner on its HP bar; with a hit's mark too,
/// both show, each in its corner.
#[test]
fn a_units_own_element_is_its_marks_first_frame_in_the_bottom_left() {
    let c = marks_ctx(GraphicsTier::Full);
    let own = |element, mark| UnitView {
        own_element: element,
        ..marked(mark)
    };
    let at = |clock, unit| sheet_sprites(&c, &items(&c, &scene(&c, clock, unit)));
    assert_eq!(at(0, own(None, None)), []);
    for clock in [0, 80, 7 * 80] {
        let drawn = at(clock, own(Some(Element::Wind), None));
        assert_eq!(drawn.len(), 1);
        let (_, mark) = drawn[0];
        // Tile (1, 1) from (16, 16), 16 px: 8 × 8 over its 2 px HP bar.
        assert_eq!(mark.dest, Rect::new(16, 16 + 16 - 2 - 8, 8, 8));
        assert_eq!((mark.src.x, mark.src.w), (0, 16), "{clock}");
    }
    let both = at(80, own(Some(Element::Water), Some(Element::Fire)));
    let dests: Vec<Rect> = both.iter().map(|(_, s)| s.dest).collect();
    assert_eq!(dests, [Rect::new(16, 16, 8, 8), Rect::new(16, 22, 8, 8)]);
    // Still below full too, and dimmed once its unit has acted.
    let c = marks_ctx(GraphicsTier::Reduced);
    let acted = UnitView {
        acted: true,
        ..own(Some(Element::Oil), None)
    };
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 80, acted)));
    assert_eq!((drawn[0].1.src.x, drawn[0].1.paint), (0, Paint::Dimmed));
}
