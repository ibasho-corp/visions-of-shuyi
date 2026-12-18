//! Innate elements (`magic.md`, *Who carries which element*, ticket
//! 1441): a named character's Combat Arts strike with its element, its
//! plain attacks stay neutral, a hit of its own element does half and
//! leaves no mark, and the lead picks its element before battle.
//!
//! The units are the art tests' (10 HP, 0 in every other stat): `blade`
//! deals 3 a hit, the element tests' `fire` 5; the rules are
//! `elements.ron`'s ([`test_rules`]).

use super::art::{art_attack, art_setup, artist};
use super::elements::{T, field, mage, marked, state, tough, with};
use super::*;
use crate::element::LeadSwitch;
use crate::element::tests::{sid, test_rules};

/// `u` carrying `element`.
fn of(mut u: Unit, element: Element) -> Unit {
    u.element = Some(element);
    u
}

/// A battle of the art tests with the element rules.
fn arena(units: Vec<Unit>) -> BattleState {
    start(BattleSetup {
        terrain: Arc::new(TerrainTable {
            elements: test_rules(),
            ..terrain()
        }),
        spells: Arc::new(super::elements::spells()),
        ..art_setup(units)
    })
}

/// Player 1 with a blade, carrying Fire, next to enemy 2 with 20 HP.
fn fire_artist() -> Vec<Unit> {
    vec![
        of(artist(1, p(0, 2), "blade"), Element::Fire),
        tough(unit(2, Faction::Enemy, p(1, 2)), 20),
    ]
}

fn marks(events: &[Event]) -> Vec<&Event> {
    events
        .iter()
        .filter(|e| matches!(e, Event::Marked { .. } | Event::MarkReacted { .. }))
        .collect()
}

#[test]
fn an_art_strikes_with_the_units_element() {
    let mut s = arena(fire_artist());
    let shown = s
        .preview_attack(UnitId(1), p(0, 2), &art_attack(2, "flowing_cut"))
        .unwrap();
    assert_eq!(shown.forecast.attacker.damage, 3);
    let events = act(&mut s, 1, p(0, 2), art_attack(2, "flowing_cut"));
    assert_eq!(marks(&events), [&marked(2, Element::Fire)]);
    let target = s.unit(UnitId(2)).unwrap();
    assert_eq!(target.mark.map(|m| m.element), Some(Element::Fire));
}

#[test]
fn a_plain_attack_stays_neutral() {
    let mut s = arena(fire_artist());
    let plain = UnitAction::Attack {
        target: UnitId(2),
        slot: 0,
        active: None,
        art: None,
    };
    let events = act(&mut s, 1, p(0, 2), plain);
    assert!(marks(&events).is_empty(), "{events:?}");
    assert_eq!(s.unit(UnitId(2)).unwrap().mark, None);
}

#[test]
fn a_units_own_element_does_half_and_leaves_no_mark() {
    // Fire on a Fire unit standing on wet ground: 5 halved to 2, no mark
    // and no vaporize with the wet tile's Water; the tile still makes steam.
    let units = vec![
        mage(1, Faction::Player, p(0, 2)),
        of(tough(unit(3, Faction::Enemy, T), 20), Element::Fire),
    ];
    let mut s = field(with(map(&super::elements::FIELD), &[(T, "wet")]), units);
    let fire = UnitAction::Cast {
        spell: SpellId::new("fire"),
        target: CastTarget::Unit(UnitId(3)),
        active: None,
    };
    let events = act(&mut s, 1, p(0, 2), fire);
    let combat = super::art::combats(&events);
    assert_eq!(combat[0].1.attacker.affinity, Some(Affinity::Resist));
    assert_eq!(combat[0].2.strikes[0].damage, 2);
    assert!(marks(&events).is_empty(), "{events:?}");
    assert_eq!(s.unit(UnitId(3)).unwrap().mark, None);
    assert_eq!(state(&s, T), Some(sid("steam")));
}

/// The lead (character `lead`) as player 1, next to enemy 2.
fn lead_and_friend() -> Vec<Unit> {
    vec![
        Unit {
            character: Some(CharacterId(crate::LEAD_ID.into())),
            is_lord: true,
            ..unit(1, Faction::Player, p(0, 0))
        },
        unit(2, Faction::Player, p(0, 1)),
        unit(3, Faction::Enemy, p(5, 4)),
    ]
}

fn pick(unit: u32, element: Element) -> Command {
    Command::PickElement {
        unit: UnitId(unit),
        element,
    }
}

#[test]
fn the_lead_picks_its_element_before_the_first_action() {
    let mut s = start(setup(lead_and_friend()));
    let refused = |s: &BattleState, unit, element| {
        assert_eq!(
            s.check(&pick(unit, element)),
            Err(CommandError::CannotPickElement(UnitId(unit)))
        );
    };
    refused(&s, 2, Element::Fire);
    refused(&s, 1, Element::None);
    assert_eq!(
        s.apply(&pick(1, Element::Oil)),
        Ok(vec![Event::ElementPicked {
            unit: UnitId(1),
            element: Element::Oil,
        }])
    );
    assert_eq!(s.unit(UnitId(1)).unwrap().element, Some(Element::Oil));
    // Free: it may pick again, until a unit of its side acts.
    assert!(s.apply(&pick(1, Element::Water)).is_ok());
    act(&mut s, 2, p(0, 1), UnitAction::Wait);
    refused(&s, 1, Element::Fire);
    assert_eq!(s.unit(UnitId(1)).unwrap().element, Some(Element::Water));
    // Nor in a later turn, before anyone acts.
    let mut s = start(setup(lead_and_friend()));
    s.apply(&Command::EndPhase).unwrap();
    while s.phase() != Phase::Player {
        s.apply(&Command::EndPhase).unwrap();
    }
    assert_eq!(s.turn(), 2);
    refused(&s, 1, Element::Fire);
}

#[test]
fn a_switch_during_battle_is_one_setting() {
    let mut rules = test_rules();
    rules.lead_switch = LeadSwitch::DuringBattle;
    let mut s = start(BattleSetup {
        terrain: Arc::new(TerrainTable {
            elements: rules,
            ..terrain()
        }),
        ..setup(lead_and_friend())
    });
    act(&mut s, 2, p(0, 1), UnitAction::Wait);
    assert!(s.apply(&pick(1, Element::Wind)).is_ok());
    // Not once the lead has acted.
    act(&mut s, 1, p(0, 0), UnitAction::Wait);
    assert_eq!(
        s.check(&pick(1, Element::Fire)),
        Err(CommandError::AlreadyActed(UnitId(1)))
    );
}
