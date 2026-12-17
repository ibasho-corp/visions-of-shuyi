//! The element states' look on the sprite skin (ticket 1535): their sprite
//! items on staged patches of the test tileset's 16 px grass, the sheets
//! of `assets/data/states.ron` laid on the test sheet
//! (`assets-test/effects/test_states.png`).

use super::*;

use trpg_content::effect::states::{SHEETS, from_source};
use trpg_content::motion::GraphicsTier;
use trpg_core::Faction;

use crate::glyph_buffer::{Item, Overlay};
use crate::map_view::MapSkin;
use crate::map_view::scene::states as state;
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::screen::tests::ctx;

/// The test sheet every sheet of the table is laid on here.
const TEST_SHEET: &str = "effects/test_states.png";

/// The context at `tier`, idle motion on, its states' sheets the test
/// sheet.
fn states_ctx(tier: GraphicsTier) -> Ctx {
    let mut c = ctx();
    c.idle_motion = IdleMotion::On;
    c.platform = c.platform.clone().with_graphics(tier);
    let mut source = include_str!("../../../../../../assets/data/states.ron").to_owned();
    for id in SHEETS {
        source = source.replace(&format!("effects/states/{id}.png"), TEST_SHEET);
    }
    let images = &c.game.content.images;
    c.game.content.effects.states = from_source("states.ron", &source, images).expect("loads");
    c
}

fn skin(c: &Ctx) -> MapSkin {
    MapSkin::sprite(c.game.content.tilesets["test_auto"].clone())
}

/// 5 × 4 tiles of grass, `clock_ms` into the clock, its tiles of each
/// state as given.
fn scene(c: &Ctx, clock_ms: u64, states: &[(RangeName, &[Pos])]) -> MapScene {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.clock_ms = clock_ms;
    for &(kind, tiles) in states {
        scene.tint(tiles.to_vec(), kind);
    }
    scene
}

use shuyi_ui::grid::scene::RangeName;

/// `scene` painted by the test skin over the whole console: its items.
fn items(c: &Ctx, scene: &MapScene) -> Vec<Item> {
    let mut buf = blank();
    let (w, h) = scene.size;
    skin(c).paint(c, scene, Rect::new(0, 0, w * 2, h), &mut buf);
    buf.items().to_vec()
}

/// The sprites of the test sheet among `items`, in order.
fn sheet_sprites(c: &Ctx, items: &[Item]) -> Vec<Sprite> {
    let image = c.game.content.images.id(TEST_SHEET);
    items
        .iter()
        .filter_map(|item| match item {
            Item::Sprite(s) if Some(s.image) == image => Some(*s),
            _ => None,
        })
        .collect()
}

fn mask(n: u8) -> MaskId {
    MaskId::new(n).unwrap()
}

/// The top-left pixel of a sprite laid with its anchor `anchor` on
/// `spot` of the 16 px test grid from the console's corner.
fn corner(spot: (i32, i32), anchor: (i32, i32)) -> (i32, i32) {
    (spot.0 - anchor.0, spot.1 - anchor.1)
}

#[test]
fn a_patch_is_laid_on_each_tile_and_between_every_two_that_touch() {
    let tiles: BTreeSet<Pos> = [p(1, 1), p(2, 1), p(1, 2)].into();
    let spots = laying(&tiles, Rect::new(0, 0, 16, 16), 11);
    let at: Vec<(Pos, (i32, i32))> = spots.iter().map(|s| (s.tile, s.at)).collect();
    assert_eq!(
        at,
        [
            // Each tile's middle.
            (p(1, 1), (8, 11)),
            (p(1, 2), (8, 11)),
            (p(2, 1), (8, 11)),
            // (1, 1) and the one right of it, and the one below it.
            (p(1, 1), (16, 11)),
            (p(1, 1), (8, 19)),
        ]
    );
}

#[test]
fn wet_ground_is_one_deep_puddle_that_makes_the_water_mask() {
    let c = states_ctx(GraphicsTier::Full);
    let wet = [p(1, 1), p(2, 1), p(1, 2)];
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 0, &[(state::WET, &wet)])));
    // Three tiles and two joins, each twice: ten puddles, and no ripple yet.
    assert_eq!(drawn.len(), 10);
    for s in &drawn {
        assert_eq!(
            (s.layer, s.masking),
            (Layer::Under, Masking::Marks(mask(0)))
        );
        assert_eq!((s.dest.w, s.dest.h), (32, 32));
    }
    // The first on (1, 1): its anchor (16, 27) on the tile's (8, 11).
    let first = corner((16 + 8, 16 + 11), (16, 27));
    assert_eq!((drawn[0].dest.x, drawn[0].dest.y), first);
    // The lower laying of the same tile, 3 px further down.
    assert_eq!((drawn[5].dest.x, drawn[5].dest.y), (first.0, first.1 + 3));
}

#[test]
fn a_ripple_is_light_inside_the_water_with_an_echo_a_bounce_and_a_lap() {
    let c = states_ctx(GraphicsTier::Full);
    let wet = [p(1, 1), p(2, 1), p(3, 1)];
    // 500 ms in: the ripple's fifth ring, and its echo's first.
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 500, &[(state::WET, &wet)])));
    let ripple: Vec<&Sprite> = drawn.iter().filter(|s| s.dest.w == 64).collect();
    // Each ring: its light and its lap, then four bounces of each.
    assert_eq!(ripple.len(), 2 * 10);
    let light = ripple[0];
    assert_eq!(light.masking, Masking::Inside(mask(0)));
    assert_eq!((light.blend, light.brightness), (Blend::Add, RIPPLE_LIGHT));
    let lap = ripple[1];
    assert_eq!(lap.masking, Masking::Edge(mask(0), 1));
    assert_eq!(lap.paint, Paint::Solid(LAP.0));
    // The ring is the sheet's fifth frame (120 ms each), the echo's its first.
    assert_eq!(light.src.x, 4 * 64);
    assert_eq!(ripple[10].src.x, 0);
    // The echo is fainter, and a bounce fainter than its ring.
    assert!(ripple[10].opacity < light.opacity);
    assert!(ripple[2].opacity < light.opacity);
}

#[test]
fn a_ring_bounces_off_a_shore_tiles_away_above_and_left() {
    let water: BTreeSet<Pos> = [p(1, 2), p(2, 2), p(2, 0), p(2, 1)].into();
    let origin = Spot {
        tile: p(2, 2),
        at: (8, 11),
    };
    let [left, _, up, _] = mirrors(&water, origin, Rect::new(0, 0, 16, 16));
    let (ix, iy) = SHORE_INSET;
    // One tile left, two above.
    assert_eq!(left.at, (2 * (-16 + ix) - 8, 11));
    assert_eq!(up.at, (8, 2 * (-32 + iy) - 11));
}

#[test]
fn a_ripple_starts_as_soon_as_the_clock_runs() {
    let c = states_ctx(GraphicsTier::Full);
    let wet = [p(1, 1), p(2, 1)];
    let at = |t| sheet_sprites(&c, &items(&c, &scene(&c, t, &[(state::WET, &wet)])));
    assert!(at(0).iter().all(|s| s.dest.w != 64));
    let first = at(1);
    let ring = first
        .iter()
        .find(|s| s.dest.w == 64)
        .expect("a ring at 1 ms");
    assert_eq!(ring.src.x, 0);
}

#[test]
fn wrapping_counts_back_into_its_span() {
    assert_eq!(wrapped(10, 3, 4), 3);
    assert_eq!(wrapped(3, 10, 4), 1);
    assert_eq!(wrapped(8, 0, 4), 0);
    assert_eq!(wrapped(5, 2, 0), 0);
}

#[test]
fn a_rows_runs_are_its_tiles_side_by_side() {
    let tiles: BTreeSet<Pos> = [p(0, 1), p(1, 1), p(3, 1), p(4, 1), p(5, 2)].into();
    let counted: Vec<u64> = runs(&tiles).into_iter().map(|(_, n)| n).collect();
    // A gap starts a run again, and so does the next row.
    assert_eq!(counted, [0, 1, 0, 1, 0]);
}

#[test]
fn the_games_content_has_every_states_sheet() {
    let states = &ctx().game.content.effects.states;
    assert_eq!(states.sheets.len(), SHEETS.len());
}

#[test]
fn a_ring_bounces_off_the_nearest_shore_each_way() {
    let water: BTreeSet<Pos> = [p(1, 1), p(2, 1), p(3, 1), p(2, 2)].into();
    let art = Rect::new(0, 0, 16, 16);
    let origin = Spot {
        tile: p(2, 1),
        at: (8, 11),
    };
    let [left, right, up, down] = mirrors(&water, origin, art);
    let (ix, iy) = SHORE_INSET;
    // One water tile each side: the shore 16 px past this tile's sides.
    assert_eq!(left.at, (2 * (-16 + ix) - 8, 11));
    assert_eq!(right.at, (2 * (32 - ix) - 8, 11));
    // None above, one below.
    assert_eq!(up.at, (8, 2 * iy - 11));
    assert_eq!(down.at, (8, 2 * (32 - iy) - 11));
}

#[test]
fn charged_ground_is_water_with_its_field_kept_to_it_and_a_little_above() {
    let c = states_ctx(GraphicsTier::Full);
    let staged = [
        (state::WET, &[p(1, 1)][..]),
        (state::CHARGED, &[p(2, 1)][..]),
    ];
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 0, &staged)));
    let marks = |n| {
        drawn
            .iter()
            .filter(|s| s.masking == Masking::Marks(mask(n)))
            .count()
    };
    // One water of two tiles and their join, twice; and the same unseen,
    // again 5 px higher, for the field.
    assert_eq!(marks(0), 6);
    assert_eq!(marks(2), 12);
    let unseen = drawn
        .iter()
        .filter(|s| s.masking == Masking::Marks(mask(2)));
    assert!(unseen.into_iter().all(|s| s.opacity == 0));
    // The field and its ring on the charged tile only, inside that mask.
    let field: Vec<&Sprite> = drawn
        .iter()
        .filter(|s| s.masking == Masking::Inside(mask(2)))
        .collect();
    assert_eq!(field.len(), 2);
    assert_eq!(field[1].opacity, CRACKLE_OPACITY);
}

#[test]
fn frozen_ground_is_a_pale_sheet_with_a_crack_and_mist_only_over_it() {
    let c = states_ctx(GraphicsTier::Full);
    let frozen = [p(1, 1), p(2, 1)];
    // 200 ms in, the mist is on its way along the row.
    let mut drawn = Vec::new();
    for t in (0..8000).step_by(200) {
        drawn = sheet_sprites(&c, &items(&c, &scene(&c, t, &[(state::FROZEN, &frozen)])));
        if drawn.iter().any(|s| s.dest.w == 24) {
            break;
        }
    }
    let sheets = drawn
        .iter()
        .filter(|s| s.masking == Masking::Marks(mask(1)));
    assert_eq!(sheets.count(), 3);
    // The crack: the ice sheet's second frame, on each tile.
    let cracks = drawn
        .iter()
        .filter(|s| s.src.x == 32 && s.masking == Masking::Free);
    assert_eq!(cracks.count(), 2);
    let mist: Vec<&Sprite> = drawn.iter().filter(|s| s.dest.w == 24).collect();
    assert!(
        !mist.is_empty(),
        "the mist crosses the row every few seconds"
    );
    for m in mist {
        assert_eq!(m.masking, Masking::Inside(mask(1)));
        assert!(m.opacity <= MIST_OPACITY);
    }
}

#[test]
fn oil_is_its_rims_then_one_flat_inside_then_its_sheen() {
    let c = states_ctx(GraphicsTier::Full);
    let oily = [p(1, 1), p(2, 1)];
    let drawn = sheet_sprites(&c, &items(&c, &scene(&c, 700, &[(state::OILY, &oily)])));
    // The sheet's rows: 0 the rims, 1 the flat inside, 2 the sheen.
    let rows: Vec<i32> = drawn.iter().map(|s| s.src.y / 32).collect();
    let (rims, flats) = (6, 6);
    assert_eq!(rows.len(), rims + flats + 2);
    assert!(rows[..rims].iter().all(|&r| r == 0));
    assert!(rows[rims..rims + flats].iter().all(|&r| r == 1));
    assert!(rows[rims + flats..].iter().all(|&r| r == 2));
    // The flat inside holds its first frame; the rims move.
    assert!(drawn[rims..rims + flats].iter().all(|s| s.src.x == 0));
    assert!(
        drawn
            .iter()
            .all(|s| s.masking == Masking::Free && s.layer == Layer::Under)
    );
}

#[test]
fn steam_is_over_a_unit_thinner_with_its_outline_and_bar_on_top() {
    let c = states_ctx(GraphicsTier::Full);
    let steam = [p(1, 1), p(2, 1)];
    let mut s = scene(&c, 300, &[(state::STEAM, &steam)]);
    let mut unit = brigand(p(2, 1));
    unit.faction = Faction::Enemy;
    unit.hp = (10, 30);
    s.push_unit(unit);
    let all = items(&c, &s);
    let image = c.game.content.images.id(TEST_SHEET);
    let is_steam = |item: &Item| matches!(item, Item::Sprite(s) if Some(s.image) == image);
    let steam_at: Vec<usize> = (0..all.len()).filter(|&i| is_steam(&all[i])).collect();
    // Three clouds a tile, over the units' pictures.
    assert_eq!(steam_at.len(), 6);
    let clouds: Vec<Sprite> = sheet_sprites(&c, &all);
    assert!(clouds.iter().all(|s| s.layer == Layer::Over));
    // Thick where no one stands, thinner over the unit.
    assert!(clouds[..3].iter().all(|s| s.opacity == 255));
    assert!(clouds[3..].iter().all(|s| s.opacity == STEAM_OVER_UNIT));
    let last = *steam_at.last().unwrap();
    // Before the steam: the unit's picture; after it: its four outlines,
    // then its HP bar.
    let before = &all[..steam_at[0]];
    assert!(before.iter().any(
        |i| matches!(i, Item::Sprite(s) if s.paint == Paint::Image && s.layer == Layer::Over)
    ));
    let after = &all[last + 1..];
    let solid = |i: &Item| matches!(i, Item::Sprite(s) if matches!(s.paint, Paint::Solid(_)));
    let outline: Vec<Sprite> = after
        .iter()
        .take_while(|i| solid(i))
        .filter_map(|i| match i {
            Item::Sprite(s) => Some(*s),
            _ => None,
        })
        .collect();
    // Its shape (outline and picture) marks a mask unseen; its outline is
    // drawn on that mask's edge alone, then comes its HP bar.
    let outline_mask = mask(IN_STEAM);
    assert_eq!(outline.len(), 5 + 4);
    assert!(
        outline[..5]
            .iter()
            .all(|s| s.opacity == 0 && s.masking == Masking::Marks(outline_mask))
    );
    assert!(
        outline[5..]
            .iter()
            .all(|s| matches!(s.masking, Masking::Edge(m, w) if m == outline_mask && w >= 1))
    );
    assert!(matches!(after[outline.len()], Item::Rect(Overlay { .. })));
}

#[test]
fn the_lesser_tiers_and_idle_motion_off_hold_the_first_frame() {
    for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
        let c = states_ctx(tier);
        let staged = [(state::WET, &[p(1, 1)][..]), (state::OILY, &[p(3, 1)][..])];
        let late = items(&c, &scene(&c, 5000, &staged));
        let first = items(&c, &scene(&c, 0, &staged));
        assert_eq!(
            sheet_sprites(&c, &late),
            sheet_sprites(&c, &first),
            "{tier:?}"
        );
        // No ripple: none has started at time 0.
        assert!(sheet_sprites(&c, &late).iter().all(|s| s.dest.w != 64));
    }
    let mut c = states_ctx(GraphicsTier::Full);
    c.idle_motion = IdleMotion::Off;
    let staged = [(state::OILY, &[p(1, 1)][..])];
    let late = items(&c, &scene(&c, 5000, &staged));
    assert_eq!(
        sheet_sprites(&c, &late),
        sheet_sprites(&c, &items(&c, &scene(&c, 0, &staged)))
    );
}

#[test]
fn without_the_sheets_no_state_is_drawn() {
    let mut c = states_ctx(GraphicsTier::Full);
    c.game.content.effects.states = StatePictures::default();
    let staged = [(state::WET, &[p(1, 1)][..]), (state::STEAM, &[p(2, 1)][..])];
    let drawn = items(&c, &scene(&c, 500, &staged));
    assert!(drawn.iter().all(
        |i| !matches!(i, Item::Sprite(s) if s.masking != Masking::Free || s.blend != Blend::Alpha)
    ));
}

/// Every state at once, a unit on a side and one on none in the steam,
/// at six moments: the states' sprites and the outline pass over the
/// steam, as the snapshot's lines (where, which frame, how strong, which
/// mask). Each moment is a step of a ripple, its echo, its bounces, the
/// mist along a row, the clouds' takes and the slick's rims.
#[test]
fn every_state_painted_over_time() {
    use core::fmt::Write as _;
    let c = states_ctx(GraphicsTier::Full);
    let wet = [p(0, 0), p(1, 0), p(2, 0), p(1, 1)];
    let staged = [
        (state::WET, &wet[..]),
        (state::CHARGED, &[p(3, 0), p(3, 1)][..]),
        (state::FROZEN, &[p(0, 3), p(1, 3), p(2, 3)][..]),
        (state::OILY, &[p(2, 2), p(3, 2)][..]),
        (state::STEAM, &[p(0, 2), p(1, 2), p(4, 2)][..]),
    ];
    let mut text = String::new();
    for clock_ms in [0, 450, 1300, 2700, 3900, 4400] {
        let mut s = scene(&c, clock_ms, &staged);
        s.push_unit(brigand(p(1, 2)));
        let mut nobody = brigand(p(4, 2));
        nobody.sided = false;
        s.push_unit(nobody);
        let mut buf = blank();
        let (w, h) = s.size;
        skin(&c).paint(&c, &s, Rect::new(0, 0, w * 2, h), &mut buf);
        let snapshot = buf.to_snapshot(&c.palette);
        let ours = snapshot
            .lines()
            .filter(|l| l.contains(TEST_SHEET) || l.contains("marks=3") || l.contains("edge=3"));
        let _ = writeln!(text, "--- {clock_ms} ms");
        for line in ours {
            text.push_str(line);
            text.push('\n');
        }
    }
    insta::assert_snapshot!(text);
}
