//! Powder kegs on the battle screen (ticket 1443): the kegs and a lit
//! one's blast in the map scene, the glyph look's `()`, and `Kick` in the
//! action menu picking which keg to kick.

use insta::assert_snapshot;
use trpg_core::{BattleState, Keg, Pos};

use super::BattleScreen;
use super::layout::{MAP_VIEW, snap};
use super::mode::{MenuEntry, Mode};
use super::testing::{self, Values as _, battle, p, quick_units, render};
use crate::input::Action;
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

/// The action menu's focused entry.
fn focused(screen: &BattleScreen) -> MenuEntry {
    match screen.mode() {
        Mode::ActionMenu { menu, .. } => menu.values()[menu.focus()],
        other => panic!("{other:?}"),
    }
}

#[test]
fn kick_in_the_action_menu_picks_a_keg_and_kicks_it() {
    let mut c = ctx();
    let mut screen = BattleScreen::new(kegged(&c));
    // The lord stays: the menu offers Kick.
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_snapshot!(
        "action_menu_with_kick",
        snap(&render(&screen, &c), &c, MAP_VIEW)
    );
    while focused(&screen) != MenuEntry::Kick {
        testing::step(&mut screen, &mut c, &[Action::CursorDown]);
    }
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    let Mode::KickTarget(t) = screen.mode() else {
        panic!("{:?}", screen.mode());
    };
    assert_eq!(t.kegs, [EAST, NORTH]);
    assert_eq!(screen.cursor().pos, EAST);
    // The next one, then Cancel goes back to the menu, on Kick.
    testing::step(&mut screen, &mut c, &[Action::CursorRight]);
    assert_eq!(screen.cursor().pos, NORTH);
    testing::step(&mut screen, &mut c, &[Action::Cancel]);
    assert_eq!(focused(&screen), MenuEntry::Kick);
    // Kicked north: it slides up the road and over the bridge, and stops
    // before the river at (3, 1).
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::CursorRight]);
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    let kegs: Vec<(Pos, Option<u8>)> = screen
        .state()
        .kegs()
        .iter()
        .map(|k| (k.pos, k.fuse))
        .collect();
    assert_eq!(kegs, [(EAST, None), (p(3, 2), Some(2))]);
}
