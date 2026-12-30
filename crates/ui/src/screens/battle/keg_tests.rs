//! Powder kegs on the battle screen (ticket 1443): the kegs and a lit
//! one's blast in the map scene, and the glyph look's `()`. Casting at one:
//! `magic_tests.rs`.

use insta::assert_snapshot;
use trpg_core::{BattleState, Keg, Pos};

use super::BattleScreen;
use super::testing::{self, battle, p, quick_units, render};
use crate::map_view::glyph::KEG_GLYPHS;
use crate::map_view::range;
use crate::map_view::scene::{TerrainLooks, keg};
use crate::screen::Ctx;
use crate::screen::tests::ctx;

/// East of the lord at (3, 5), unlit.
const EAST: Pos = p(4, 5);
/// North of the lord, on the road, lit (2 enemy actions left).
const NORTH: Pos = p(3, 4);

/// The Quick Battle with a keg on each side of the lord.
fn kegged(c: &Ctx) -> BattleState {
    let (mut map, units) = quick_units(c);
    map.kegs = vec![
        Keg {
            id: 0,
            pos: EAST,
            fuse: None,
        },
        Keg {
            id: 1,
            pos: NORTH,
            fuse: Some(2),
        },
    ];
    battle(c, map, units)
}

#[test]
fn the_scene_places_the_kegs_and_tints_a_lit_ones_blast() {
    let c = ctx();
    let state = kegged(&c);
    let blast = state.blast_area();
    let screen = &BattleScreen::new(state);
    let scene = screen.scene(&c);
    assert_eq!(keg::at(&scene, (EAST.x, EAST.y)), Some(false));
    assert_eq!(keg::at(&scene, (NORTH.x, NORTH.y)), Some(true));
    let tinted: std::collections::BTreeSet<Pos> = scene
        .ranges
        .iter()
        .filter(|l| l.kind == range::BLAST)
        .flat_map(|l| l.tiles.iter().copied())
        .collect();
    assert_eq!(tinted, blast);
    assert!(tinted.contains(&NORTH) && !tinted.contains(&EAST));
    let props = format!("props {:?}\n", scene.look.props);
    let terrains = TerrainLooks(&c.game.content.terrain.display);
    assert_snapshot!("lit_keg_scene", scene.to_text(&terrains) + &props);
    // The glyph look paints each as `()`, a lit one in the fire's ink.
    let buf = render(screen, &c);
    let (x, y) = testing::tile_cell(screen, &c, EAST).unwrap();
    let glyphs = [
        buf.get(x, y).unwrap().glyph,
        buf.get(x + 1, y).unwrap().glyph,
    ];
    assert_eq!(glyphs, KEG_GLYPHS);
    let (x, y) = testing::tile_cell(screen, &c, NORTH).unwrap();
    let fire = &c.palette.lookup("fire").unwrap();
    assert_eq!(buf.get(x, y).unwrap().fg, *fire);
}
