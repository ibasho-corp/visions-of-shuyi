//! The Characters' elements key (ticket 1537, `docs/design/look-and-feel.md`,
//! *A character's own element*): a new game shows the enemies' own
//! elements on the map, and `2` cycles off, enemies only, all units, off,
//! read from the scene's units and kept with the settings.

use trpg_core::{BattleState, Element, GameMode, Pos};
use trpg_ui::OwnElements;
use trpg_ui::harness::Harness;
use trpg_ui::screens::battle::BattleScreen;

/// The Quick Battle's test mage, on the player's side.
const MAGE: Pos = Pos::new(3, 6);
/// The Quick Battle's brigand in reach on turn 1, an enemy.
const BRIGAND: Pos = Pos::new(7, 4);
/// The Quick Battle's archer, who has no element.
const ARCHER: Pos = Pos::new(2, 4);

/// The Quick Battle with the mage given Water and the brigand at
/// [`BRIGAND`] Fire, past its start panels.
fn battle() -> Harness {
    let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let def = &content.battles["quick"];
    let lead = trpg_core::lead::LeadProfile::new("Lead", trpg_core::lead::LeadGender::Male);
    let campaign = trpg_content::battle_campaign(&content, def, GameMode::Classic, lead);
    let mut setup = campaign.battle_setup(def, &content.tables());
    for u in &mut setup.units {
        match u.pos {
            MAGE => u.element = Some(Element::Water),
            BRIGAND => u.element = Some(Element::Fire),
            _ => {}
        }
    }
    let state = BattleState::new(setup).0;
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    h.dismiss_battle_start();
    h
}

/// The own element the scene shows on the units at the mage's, the
/// brigand's and the archer's tiles.
fn shown(h: &Harness) -> [Option<Element>; 3] {
    [MAGE, BRIGAND, ARCHER].map(|pos| {
        let unit = h
            .unit_at(pos)
            .unwrap_or_else(|| panic!("no unit at {pos:?}"));
        unit.own_element
    })
}

/// The setting the player has.
fn setting(h: &Harness) -> OwnElements {
    h.game().ctx().settings().game.own_elements
}

#[test]
fn a_new_game_shows_the_enemies_own_elements_and_2_cycles_them() {
    let mut h = battle();
    assert_eq!(setting(&h), OwnElements::Enemies);
    let (water, fire) = (Some(Element::Water), Some(Element::Fire));
    assert_eq!(shown(&h), [None, fire, None]);
    h.keys("2");
    assert_eq!(setting(&h), OwnElements::All);
    assert_eq!(shown(&h), [water, fire, None]);
    h.keys("2");
    assert_eq!(setting(&h), OwnElements::Off);
    assert_eq!(shown(&h), [None, None, None]);
    h.keys("2");
    assert_eq!(setting(&h), OwnElements::Enemies);
    assert_eq!(shown(&h), [None, fire, None]);
}

#[test]
fn the_toggles_line_names_the_setting_and_its_key() {
    let mut h = battle();
    let says = |h: &Harness, text: &str| h.battle_shows(text);
    assert!(says(&h, "2 elements: ENEMIES"));
    h.keys("2");
    assert!(says(&h, "2 elements: ALL"));
    h.keys("2");
    assert!(says(&h, "2 elements: OFF"));
}
