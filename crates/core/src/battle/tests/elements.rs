//! Element states on tiles (`magic.md`, *Element states on tiles*): one
//! test per row of the tile table, then hits on units, the states' own
//! rules and their ends. The rules are `elements.ron`'s
//! ([`test_rules`]); maps add `i` (ice) to the battle tests' letters.
//!
//! Test spells all hit (hit 100) at range 1–2 and deal their might: `fire`
//! 5, `frost` 4, `splash` (Water) 2, `spark` (Lightning) 6, `gust` (Wind)
//! 2, `slick` (Oil) 1. Units have 10 HP and a 1-range sword, so a spell
//! from 2 tiles away is never countered.

use super::*;
use crate::element::tests::{ICE, sid, test_rules};
use crate::element::{StateId, TileState};
use crate::skill::EffectSource;

pub(super) fn spells() -> SpellTable {
    let mut table = super::spells();
    for (id, element, might) in [
        ("fire", Element::Fire, 5),
        ("frost", Element::Ice, 4),
        ("splash", Element::Water, 2),
        ("spark", Element::Lightning, 6),
        ("gust", Element::Wind, 2),
        ("slick", Element::Oil, 1),
    ] {
        let old = table.spells.get(&SpellId::new(id)).cloned();
        let spell = SpellDef {
            kind: SpellKind::Attack {
                might,
                hit: 100,
                crit: 0,
                effective: vec![],
            },
            element,
            max_range: 2,
            uses: 10,
            terrain_effect: old.and_then(|s| s.terrain_effect),
            ..testing::spell(id)
        };
        table.spells.insert(SpellId::new(id), spell);
    }
    table
}

pub(super) fn emap(rows: &[&str]) -> BattleMap {
    let mut m = map(rows);
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == 'i' {
                let pos = p(i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
                *m.tiles.get_mut(pos).unwrap() = ICE;
            }
        }
    }
    m
}

/// `map` with `state` on `pos` from the start, as a battle file puts it.
pub(super) fn with(mut map: BattleMap, states: &[(Pos, &str)]) -> BattleMap {
    for &(pos, state) in states {
        map.states.states.insert(
            pos,
            TileState {
                state: sid(state),
                side: Phase::Player,
                rounds_left: None,
            },
        );
    }
    map
}

pub(super) fn field(map: BattleMap, units: Vec<Unit>) -> BattleState {
    start(BattleSetup {
        map,
        terrain: Arc::new(TerrainTable {
            elements: test_rules(),
            ..terrain()
        }),
        spells: Arc::new(spells()),
        ..setup(units)
    })
}

/// A unit knowing every test spell.
pub(super) fn mage(id: u32, faction: Faction, pos: Pos) -> Unit {
    Unit {
        learned: ["fire", "frost", "splash", "spark", "gust", "slick"]
            .iter()
            .map(|s| SpellId::new(s))
            .collect(),
        ..unit(id, faction, pos)
    }
}

/// With `hp` HP (and as many max).
pub(super) fn tough(mut u: Unit, hp: StatValue) -> Unit {
    u.stats.hp = hp;
    u.hp = hp;
    u
}

/// Unit `id` casts `spell` on the tile `pos` from where it stands.
fn on_tile(s: &mut BattleState, id: u32, spell: &str, pos: Pos) -> Vec<Event> {
    let at = s.unit(UnitId(id)).unwrap().pos;
    let action = UnitAction::Cast {
        spell: SpellId::new(spell),
        target: CastTarget::Tile(pos),
        active: None,
    };
    reaction(&act(s, id, at, action))
}

/// Unit `id` casts `spell` at unit `target` from where it stands.
fn at_unit(s: &mut BattleState, id: u32, spell: &str, target: u32) -> Vec<Event> {
    let at = s.unit(UnitId(id)).unwrap().pos;
    let action = UnitAction::Cast {
        spell: SpellId::new(spell),
        target: CastTarget::Unit(UnitId(target)),
        active: None,
    };
    reaction(&act(s, id, at, action))
}

/// The events of a cast's reaction: after its `SpellCast` on a tile or
/// its combat, up to its `SpellUsesChanged`.
fn reaction(events: &[Event]) -> Vec<Event> {
    let from = events
        .iter()
        .position(|e| {
            matches!(
                e,
                Event::CombatResolved { .. }
                    | Event::SpellCast {
                        target: CastTarget::Tile(_),
                        ..
                    }
            )
        })
        .map_or(0, |i| i + 1);
    events[from..]
        .iter()
        .take_while(|e| !matches!(e, Event::SpellUsesChanged { .. }))
        .cloned()
        .collect()
}

fn reacted(pos: Pos, element: Element, state: Option<&str>) -> Event {
    Event::ElementReacted {
        pos,
        element,
        state: state.map(sid),
    }
}

pub(super) fn marked(unit: u32, element: Element) -> Event {
    Event::Marked {
        unit: UnitId(unit),
        element,
    }
}

fn now(pos: Pos, from: Option<&str>, to: Option<&str>) -> Event {
    Event::TileStateChanged {
        pos,
        from: from.map(sid),
        to: to.map(sid),
    }
}

fn changed(pos: Pos, from: TerrainId, to: TerrainId) -> Event {
    Event::TerrainChanged { pos, from, to }
}

fn hurt(unit: u32, pos: Pos, amount: StatValue) -> Event {
    Event::ElementDamage {
        unit: UnitId(unit),
        pos,
        amount,
    }
}

pub(super) fn state(s: &BattleState, pos: Pos) -> Option<StateId> {
    s.tile_state(pos).cloned()
}

pub(super) fn tile(s: &BattleState, pos: Pos) -> TerrainId {
    *s.map().tiles.get(pos).unwrap()
}

fn hp(s: &BattleState, id: u32) -> StatValue {
    s.unit(UnitId(id)).unwrap().hp
}

const PLAIN: TerrainId = TerrainId(0);

/// Five rows of plain.
pub(super) const FIELD: [&str; 5] = [
    "........", //
    "........", //
    "........", //
    "........", //
    "........", //
];

/// Player mage 1 (the lord) at (0,2), enemy 9 far away at (7,4).
fn caster() -> Vec<Unit> {
    vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(0, 2))
        },
        unit(9, Faction::Enemy, p(7, 4)),
    ]
}

pub(super) const T: Pos = Pos { x: 2, y: 2 };

// ---- Fire --------------------------------------------------------------

#[test]
fn fire_on_wet_ground_makes_steam() {
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), caster());
    assert_eq!(
        on_tile(&mut s, 1, "fire", T),
        [
            reacted(T, Element::Fire, Some("wet")),
            now(T, Some("wet"), Some("steam")),
        ]
    );
    // And on water: steam over it, which leaves the water wet again.
    let rows = ["........", "........", "..~.....", "........", "........"];
    let mut s = field(emap(&rows), caster());
    on_tile(&mut s, 1, "fire", T);
    assert_eq!(state(&s, T), Some(sid("steam")));
    end(&mut s);
    assert_eq!(
        end(&mut s),
        [
            now(T, Some("steam"), Some("wet")),
            started(2, Phase::Player)
        ]
    );
    assert_eq!(tile(&s, T), WATER);
}

#[test]
fn fire_on_a_frozen_sea_melts_it_and_bumps_a_rider_off() {
    // Frost freezes the sea at (2,2); enemy 3 walks onto the ice, and Fire
    // melts it under him: 5 + 5, and he lands on the nearest free tile he
    // can stand on, the first in `Dir` order: (3,2) holds enemy 4, (2,3)
    // is sea, so (1,2).
    let rows = ["........", "..s.....", "..s.....", "..s.....", "........"];
    let units = vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(0, 2))
        },
        tough(unit(3, Faction::Enemy, p(3, 3)), 20),
        unit(4, Faction::Enemy, p(3, 2)),
    ];
    let mut s = field(emap(&rows), units);
    on_tile(&mut s, 1, "frost", T);
    assert_eq!(tile(&s, T), ICE);
    end(&mut s);
    act(&mut s, 3, T, UnitAction::Wait);
    end(&mut s);
    assert_eq!(
        at_unit(&mut s, 1, "fire", 3),
        [
            marked(3, Element::Fire),
            reacted(T, Element::Fire, Some("frozen")),
            changed(T, ICE, SEA),
            now(T, Some("frozen"), Some("wet")),
            Event::Pushed {
                unit: UnitId(3),
                from: T,
                to: p(1, 2),
                collided: None,
                damage: 5,
            },
        ]
    );
    assert_eq!(hp(&s, 3), 10);
    assert_eq!(s.unit(UnitId(3)).unwrap().pos, p(1, 2));
}

#[test]
fn fire_on_oily_ground_blazes_every_connected_oily_tile() {
    // Oil on (2,2), (3,2), (3,3) and, apart, (5,2); units 3 and 4 on two.
    let oil = [
        (T, "oily"),
        (p(3, 2), "oily"),
        (p(3, 3), "oily"),
        (p(5, 2), "oily"),
    ];
    let mut units = caster();
    units.push(tough(unit(3, Faction::Enemy, p(3, 2)), 20));
    units.push(unit(4, Faction::Ally, p(3, 3)));
    let mut s = field(with(emap(&FIELD), &oil), units);
    let events = on_tile(&mut s, 1, "fire", T);
    assert_eq!(events[0], reacted(T, Element::Fire, Some("oily")));
    for pos in [T, p(3, 2), p(3, 3)] {
        assert!(events.contains(&changed(pos, PLAIN, BURNING)), "{events:?}");
        assert_eq!(state(&s, pos), Some(sid("burning")));
    }
    assert!(events.ends_with(&[hurt(3, p(3, 2), 5), hurt(4, p(3, 3), 5)]));
    assert_eq!(state(&s, p(5, 2)), Some(sid("oily")));
    // The fires burn out at the next Player phase, back to plain; the
    // units on them are burnt (never below 1 HP).
    walk_to_player(&mut s);
    assert_eq!(tile(&s, p(3, 2)), PLAIN);
    assert_eq!(hp(&s, 3), 10);
    assert_eq!(hp(&s, 4), 1);
}

#[test]
fn fire_at_a_unit_in_a_forest_sets_it_burning() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, p(2, 2)));
    let mut s = field(emap(&OPEN), units);
    assert_eq!(
        at_unit(&mut s, 1, "fire", 3),
        [
            marked(3, Element::Fire),
            reacted(T, Element::Fire, None),
            changed(T, FOREST, BURNING),
            now(T, None, Some("burning")),
        ]
    );
    assert_eq!(
        s.burning(),
        [Burning {
            pos: T,
            phase: Phase::Player,
            then: BURNT,
            damage: 5,
        }]
    );
    // The unit stays on the fire and is burnt when it goes out (5 of
    // Fire, less the forest's 2; then 5 more).
    assert_eq!(hp(&s, 3), 7);
    walk_to_player(&mut s);
    assert_eq!(hp(&s, 3), 2);
    assert_eq!(tile(&s, T), BURNT);
}

// ---- Ice ---------------------------------------------------------------

#[test]
fn ice_on_a_wet_tile_freezes_it_and_roots_its_unit() {
    let rows = ["........", "........", "..~~....", "........", "........"];
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(emap(&rows), units);
    let rooted = EffectSource::Element(Element::Ice);
    // Standing in water, the unit counts as marked with Water: frozen roots
    // it first; the tile's root is the same one, so it isn't put on again.
    assert_eq!(
        at_unit(&mut s, 1, "frost", 3),
        [
            Event::MarkReacted {
                unit: UnitId(3),
                pair: (Element::Water, Element::Ice),
                id: crate::element::ReactionId::new("frozen"),
            },
            Event::EffectApplied {
                unit: UnitId(3),
                source: rooted.clone(),
                until: Phase::Other,
            },
            reacted(T, Element::Ice, Some("wet")),
            changed(T, WATER, ICE),
            now(T, Some("wet"), Some("frozen")),
        ]
    );
    // It can't leave the tile in its next phase, but can act there.
    end(&mut s);
    refused_act(
        &mut s,
        3,
        p(2, 3),
        UnitAction::Wait,
        CommandError::CannotStop(p(2, 3)),
    );
    act(&mut s, 3, T, UnitAction::Wait);
    assert_eq!(
        end(&mut s)[0],
        Event::EffectExpired {
            unit: UnitId(3),
            source: rooted,
        }
    );
    // Frozen water stays ice for good.
    walk(&mut s, 6);
    assert_eq!(tile(&s, T), ICE);
}

#[test]
fn ice_on_wet_ground_freezes_it_for_two_rounds_then_it_is_wet() {
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), caster());
    on_tile(&mut s, 1, "frost", T);
    assert_eq!(state(&s, T), Some(sid("frozen")));
    assert_eq!(tile(&s, T), PLAIN);
    walk(&mut s, 3);
    assert_eq!(state(&s, T), Some(sid("frozen")));
    assert_eq!(end(&mut s)[..1], [now(T, Some("frozen"), Some("wet"))]);
}

#[test]
fn ice_puts_a_fire_out_at_once() {
    let mut units = caster();
    units.push(Unit {
        learned: [SpellId::new("frost")].into(),
        ..unit(2, Faction::Player, p(1, 3))
    });
    let mut s = field(emap(&OPEN), units);
    on_tile(&mut s, 1, "fire", T);
    assert_eq!(
        on_tile(&mut s, 2, "frost", T),
        [
            reacted(T, Element::Ice, Some("burning")),
            changed(T, BURNING, BURNT),
            now(T, Some("burning"), None),
        ]
    );
    assert_eq!(s.burning(), []);
}

#[test]
fn ice_clears_steam() {
    let mut s = field(with(emap(&FIELD), &[(T, "steam")]), caster());
    assert_eq!(
        on_tile(&mut s, 1, "frost", T),
        [
            reacted(T, Element::Ice, Some("steam")),
            now(T, Some("steam"), None),
        ]
    );
}

#[test]
fn ice_on_a_charged_tile_freezes_it() {
    let mut s = field(with(emap(&FIELD), &[(T, "charged")]), caster());
    assert_eq!(
        on_tile(&mut s, 1, "frost", T),
        [
            reacted(T, Element::Ice, Some("charged")),
            now(T, Some("charged"), Some("frozen")),
        ]
    );
}

// ---- Water -------------------------------------------------------------

#[test]
fn water_puts_a_fire_out_and_wets_the_tile() {
    let mut units = caster();
    units.push(Unit {
        learned: [SpellId::new("splash")].into(),
        ..unit(2, Faction::Player, p(1, 3))
    });
    let mut s = field(emap(&OPEN), units);
    on_tile(&mut s, 1, "fire", T);
    assert_eq!(
        on_tile(&mut s, 2, "splash", T),
        [
            reacted(T, Element::Water, Some("burning")),
            changed(T, BURNING, BURNT),
            now(T, Some("burning"), None),
            now(T, None, Some("wet")),
        ]
    );
}

#[test]
fn water_washes_oil_off() {
    let mut s = field(with(emap(&FIELD), &[(T, "oily")]), caster());
    assert_eq!(
        on_tile(&mut s, 1, "splash", T),
        [
            reacted(T, Element::Water, Some("oily")),
            now(T, Some("oily"), Some("wet")),
        ]
    );
}

#[test]
fn water_wets_open_ground_but_not_a_wall() {
    let rows = ["........", "........", "..f#....", "........", "........"];
    let mut s = field(emap(&rows), caster());
    let wall = Command::act(
        UnitId(1),
        p(1, 2),
        UnitAction::Cast {
            spell: SpellId::new("splash"),
            target: CastTarget::Tile(p(3, 2)),
            active: None,
        },
    );
    refused(&mut s, &wall, CommandError::WrongTerrain(p(3, 2)));
    assert_eq!(
        on_tile(&mut s, 1, "splash", T),
        [reacted(T, Element::Water, None), now(T, None, Some("wet"))]
    );
}

// ---- Lightning ---------------------------------------------------------

#[test]
fn lightning_on_wet_shocks_units_on_connected_wet_tiles_within_3() {
    // A river from (2,2) east: unit 3 on the struck tile, 4 one tile on,
    // 5 three on, 6 four on (too far); 7 in a pool apart, 8 on the bank.
    let rows = ["..~.....", "........", "..~~~~~~", "........", "........"];
    let mut units = caster();
    units.extend([
        unit(3, Faction::Enemy, T),
        unit(4, Faction::Enemy, p(3, 2)),
        unit(5, Faction::Player, p(5, 2)),
        unit(6, Faction::Enemy, p(6, 2)),
        unit(7, Faction::Enemy, p(2, 0)),
        unit(8, Faction::Enemy, p(2, 3)),
    ]);
    let mut s = field(emap(&rows), units);
    assert_eq!(
        on_tile(&mut s, 1, "spark", T),
        [
            reacted(T, Element::Lightning, Some("wet")),
            now(T, Some("wet"), Some("charged")),
            hurt(4, p(3, 2), 3),
            hurt(5, p(5, 2), 3),
        ]
    );
    // A tile cast hurts nobody on its own tile.
    for id in [3, 6, 7, 8] {
        assert_eq!(hp(&s, id), 10, "unit {id}");
    }
}

#[test]
fn lightning_cracks_ice_and_bumps_who_cant_stand_on_water() {
    let rows = ["........", "........", "..i.....", "........", "........"];
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(emap(&rows), units);
    let events = on_tile(&mut s, 1, "spark", T);
    // The map's own ice was over water (its first `over`): a foot unit can
    // wade water, so nobody is bumped.
    assert_eq!(
        events,
        [
            reacted(T, Element::Lightning, Some("frozen")),
            changed(T, ICE, WATER),
            now(T, Some("frozen"), Some("wet")),
        ]
    );
}

#[test]
fn lightning_hurts_units_in_steam() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(with(emap(&FIELD), &[(T, "steam")]), units);
    // Steam stops the attack from 2 tiles away, not a cast on the tile.
    assert_eq!(
        on_tile(&mut s, 1, "spark", T),
        [reacted(T, Element::Lightning, Some("steam")), hurt(3, T, 3)]
    );
}

// ---- Wind --------------------------------------------------------------

#[test]
fn wind_swirls_water_onto_the_open_ground_around() {
    let rows = ["........", "..#.....", "........", "........", "........"];
    let mut s = field(
        with(emap(&rows), &[(T, "wet"), (p(3, 2), "oily")]),
        caster(),
    );
    let events = on_tile(&mut s, 1, "gust", T);
    assert_eq!(events[0], reacted(T, Element::Wind, Some("wet")));
    assert_eq!(state(&s, p(2, 3)), Some(sid("wet")));
    assert_eq!(state(&s, p(1, 2)), Some(sid("wet")));
    assert_eq!(state(&s, p(3, 2)), Some(sid("oily")), "a state stays");
    assert_eq!(state(&s, p(2, 1)), None, "a wall isn't ground");
}

#[test]
fn wind_on_burning_jumps_one_tile_onward_onto_forest_only() {
    // Mage 1 sets (2,2) burning; unit 2 fans it from (1,3): onward is east
    // (a tie, broken in `Dir` order), onto (3,2).
    let fan = |rows: &[&str]| {
        let mut units = caster();
        units.push(Unit {
            learned: [SpellId::new("gust")].into(),
            ..unit(2, Faction::Player, p(1, 3))
        });
        let mut s = field(emap(rows), units);
        on_tile(&mut s, 1, "fire", T);
        on_tile(&mut s, 2, "gust", T)
    };
    assert_eq!(
        fan(&["........", "........", "..ff....", "........", "........"]),
        [
            reacted(T, Element::Wind, Some("burning")),
            reacted(p(3, 2), Element::Fire, None),
            changed(p(3, 2), FOREST, BURNING),
            now(p(3, 2), None, Some("burning")),
        ]
    );
    // Onto plain it goes nowhere, nor onto water (no steam).
    assert_eq!(
        fan(&["........", "........", "..f.....", "........", "........"]),
        [reacted(T, Element::Wind, Some("burning"))]
    );
    assert_eq!(
        fan(&["........", "........", "..f~....", "........", "........"]),
        [reacted(T, Element::Wind, Some("burning"))]
    );
}

#[test]
fn wind_swirls_oil_around() {
    let mut s = field(with(emap(&FIELD), &[(T, "oily")]), caster());
    on_tile(&mut s, 1, "gust", T);
    for pos in [p(3, 2), p(2, 3), p(1, 2), p(2, 1)] {
        assert_eq!(state(&s, pos), Some(sid("oily")), "{pos:?}");
    }
}

#[test]
fn wind_clears_steam() {
    let mut s = field(with(emap(&FIELD), &[(T, "steam")]), caster());
    assert_eq!(
        on_tile(&mut s, 1, "gust", T),
        [
            reacted(T, Element::Wind, Some("steam")),
            now(T, Some("steam"), None),
        ]
    );
}

#[test]
fn wind_carries_a_charge_to_the_units_around() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, p(3, 2)));
    units.push(unit(4, Faction::Enemy, T));
    let mut s = field(with(emap(&FIELD), &[(T, "charged")]), units);
    assert_eq!(
        on_tile(&mut s, 1, "gust", T),
        [
            reacted(T, Element::Wind, Some("charged")),
            hurt(3, p(3, 2), 3),
        ]
    );
    assert_eq!(hp(&s, 4), 10, "not the unit on the charged tile");
}

#[test]
fn wind_pushes_the_unit_on_open_ground_onward() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(emap(&FIELD), units);
    assert_eq!(
        at_unit(&mut s, 1, "gust", 3),
        [
            marked(3, Element::Wind),
            reacted(T, Element::Wind, None),
            Event::Pushed {
                unit: UnitId(3),
                from: T,
                to: p(3, 2),
                collided: None,
                damage: 0,
            },
        ]
    );
    // Into a wall: it stays and takes 5.
    let rows = ["........", "........", "...#....", "........", "........"];
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(emap(&rows), units);
    let events = at_unit(&mut s, 1, "gust", 3);
    assert_eq!(
        events,
        [
            marked(3, Element::Wind),
            reacted(T, Element::Wind, None),
            Event::Pushed {
                unit: UnitId(3),
                from: T,
                to: T,
                collided: Some(p(3, 2)),
                damage: 5,
            },
        ]
    );
    assert_eq!(hp(&s, 3), 3);
    // Into a unit: both take 5.
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    units.push(unit(4, Faction::Enemy, p(3, 2)));
    let mut s = field(emap(&FIELD), units);
    let events = at_unit(&mut s, 1, "gust", 3);
    assert_eq!(
        events[3],
        Event::CollisionDamage {
            unit: UnitId(4),
            by: UnitId(3),
            damage: 5,
        }
    );
    assert_eq!(events.len(), 4, "{events:?}");
}

// ---- Oil ---------------------------------------------------------------

#[test]
fn oil_makes_a_fire_burn_a_round_longer() {
    let mut units = caster();
    units.push(Unit {
        learned: [SpellId::new("slick")].into(),
        ..unit(2, Faction::Player, p(1, 3))
    });
    let mut s = field(emap(&OPEN), units);
    on_tile(&mut s, 1, "fire", T);
    assert_eq!(
        on_tile(&mut s, 2, "slick", T),
        [reacted(T, Element::Oil, Some("burning"))]
    );
    assert_eq!(end(&mut s), [started(1, Phase::Enemy)]);
    // It would have burnt out now: it burns on.
    assert_eq!(end(&mut s), [started(2, Phase::Player)]);
    assert_eq!(tile(&s, T), BURNING);
    assert_eq!(end(&mut s), [started(2, Phase::Enemy)]);
    assert_eq!(
        end(&mut s),
        [changed(T, BURNING, BURNT), started(3, Phase::Player)]
    );
}

#[test]
fn oil_twice_makes_a_fire_burn_two_rounds_longer() {
    let mut units = caster();
    for (id, y) in [(2, 3), (3, 1)] {
        units.push(Unit {
            learned: [SpellId::new("slick")].into(),
            ..unit(id, Faction::Player, p(1, y))
        });
    }
    let mut s = field(emap(&OPEN), units);
    on_tile(&mut s, 1, "fire", T);
    on_tile(&mut s, 2, "slick", T);
    on_tile(&mut s, 3, "slick", T);
    // Turns 2 and 3 it burns on; turn 4's Player phase it burns out.
    walk(&mut s, 5);
    assert_eq!(tile(&s, T), BURNING);
    assert_eq!(
        end(&mut s),
        [changed(T, BURNING, BURNT), started(4, Phase::Player)]
    );
}

#[test]
fn a_fire_elsewhere_doesnt_stop_a_puddle_drying() {
    let mut s = field(with(emap(&OPEN), &[]), caster());
    on_tile(&mut s, 1, "fire", T);
    s.map.states.states.insert(
        p(5, 0),
        TileState {
            state: sid("wet"),
            side: Phase::Player,
            rounds_left: Some(1),
        },
    );
    end(&mut s);
    assert_eq!(
        end(&mut s),
        [
            changed(T, BURNING, BURNT),
            now(p(5, 0), Some("wet"), None),
            started(2, Phase::Player),
        ]
    );
}

#[test]
fn oil_makes_the_ground_oily_for_three_rounds() {
    let mut s = field(emap(&FIELD), caster());
    assert_eq!(
        on_tile(&mut s, 1, "slick", T),
        [reacted(T, Element::Oil, None), now(T, None, Some("oily"))]
    );
    walk(&mut s, 5);
    assert_eq!(state(&s, T), Some(sid("oily")));
    assert_eq!(end(&mut s)[..1], [now(T, Some("oily"), None)]);
}

// ---- Hits on units -----------------------------------------------------

#[test]
fn a_hit_reacts_with_the_tile_under_its_target_once_per_combat() {
    // A fast caster strikes more than once; the ground is oiled once.
    let mut units = caster();
    units[0].stats.spd = 10;
    units.push(tough(unit(3, Faction::Enemy, T), 20));
    let mut s = field(emap(&FIELD), units);
    let events = at_unit(&mut s, 1, "slick", 3);
    assert_eq!(
        events,
        [
            marked(3, Element::Oil),
            reacted(T, Element::Oil, None),
            now(T, None, Some("oily"))
        ]
    );
    assert!(hp(&s, 3) <= 18, "struck more than once");
}

#[test]
fn a_counter_reacts_with_the_attackers_tile() {
    // Unit 2 attacks from a forest with a sword; mage 3 counters with Fire.
    let units = vec![
        lord(1, p(0, 0)),
        armed(unit(2, Faction::Player, T), 1),
        Unit {
            learned: [SpellId::new("fire")].into(),
            loadout: Loadout::default(),
            ..unit(3, Faction::Enemy, p(3, 2))
        },
    ];
    let mut s = field(emap(&OPEN), units);
    let events = act(&mut s, 2, T, attack(3));
    let resolved = events
        .iter()
        .position(|e| matches!(e, Event::CombatResolved { .. }))
        .unwrap();
    assert_eq!(events[resolved + 1], marked(2, Element::Fire));
    assert_eq!(events[resolved + 2], reacted(T, Element::Fire, None));
    assert_eq!(tile(&s, T), BURNING);
    // The enemy's fire: it burns out at the Enemy phase's start.
    assert_eq!(s.burning()[0].phase, Phase::Enemy);
}

#[test]
fn a_hit_that_misses_doesnt_react() {
    // The target dodges everything (Spd 100): the forest stays.
    let mut units = caster();
    let mut dodger = unit(3, Faction::Enemy, T);
    dodger.stats.spd = 100;
    units.push(dodger);
    let mut s = field(emap(&OPEN), units);
    assert_eq!(at_unit(&mut s, 1, "fire", 3), [] as [Event; 0]);
    assert_eq!(tile(&s, T), FOREST);
}

#[test]
fn a_unit_a_hit_fells_isnt_pushed() {
    let mut units = caster();
    let mut weak = unit(3, Faction::Enemy, T);
    weak.hp = 2;
    units.push(weak);
    let mut s = field(emap(&FIELD), units);
    let events = act(
        &mut s,
        1,
        p(0, 2),
        UnitAction::Cast {
            spell: SpellId::new("gust"),
            target: CastTarget::Unit(UnitId(3)),
            active: None,
        },
    );
    assert!(
        !events.iter().any(|e| matches!(e, Event::Pushed { .. })),
        "{events:?}"
    );
    assert!(events.contains(&Event::UnitFell { unit: UnitId(3) }));
}

#[test]
fn a_physical_hit_never_reacts() {
    let units = vec![
        lord(1, p(0, 0)),
        armed(unit(2, Faction::Player, p(1, 2)), 1),
        unit(3, Faction::Enemy, T),
    ];
    let mut s = field(emap(&OPEN), units);
    let events = act(&mut s, 2, p(1, 2), attack(3));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ElementReacted { .. })),
        "{events:?}"
    );
    assert_eq!(tile(&s, T), FOREST);
}

#[test]
fn a_reaction_can_fell_a_unit_beside_the_fight() {
    // The shock fells unit 4 (2 HP) in the river beside the target.
    let rows = ["........", "........", "..~~....", "........", "........"];
    let mut units = caster();
    units.push(tough(unit(3, Faction::Enemy, T), 20));
    let mut weak = unit(4, Faction::Enemy, p(3, 2));
    weak.hp = 2;
    units.push(weak);
    let mut s = field(emap(&rows), units);
    let events = act(
        &mut s,
        1,
        p(0, 2),
        UnitAction::Cast {
            spell: SpellId::new("spark"),
            target: CastTarget::Unit(UnitId(3)),
            active: None,
        },
    );
    assert!(events.contains(&hurt(4, p(3, 2), 2)), "{events:?}");
    assert!(events.contains(&Event::UnitFell { unit: UnitId(4) }));
    assert!(s.unit(UnitId(4)).is_none());
}

// ---- Tile casts --------------------------------------------------------

#[test]
fn a_tile_cast_on_a_unit_reacts_with_its_tile_and_does_no_damage() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(emap(&OPEN), units);
    assert_eq!(
        on_tile(&mut s, 1, "fire", T),
        [
            reacted(T, Element::Fire, None),
            changed(T, FOREST, BURNING),
            now(T, None, Some("burning")),
        ]
    );
    assert_eq!(hp(&s, 3), 10);
}

#[test]
fn a_tile_cast_needs_a_reaction_or_the_spells_terrain() {
    let mut s = field(emap(&FIELD), caster());
    let fire = Command::act(
        UnitId(1),
        p(0, 2),
        UnitAction::Cast {
            spell: SpellId::new("fire"),
            target: CastTarget::Tile(T),
            active: None,
        },
    );
    // Fire on plain: no row for it, and not the spell's forest.
    refused(&mut s, &fire, CommandError::WrongTerrain(T));
}

// ---- The states' own rules ----------------------------------------------

#[test]
fn steam_blocks_attacks_from_two_tiles_or_more() {
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, T));
    let mut s = field(with(emap(&FIELD), &[(T, "steam")]), units);
    let fire = UnitAction::Cast {
        spell: SpellId::new("fire"),
        target: CastTarget::Unit(UnitId(3)),
        active: None,
    };
    refused_act(
        &mut s,
        1,
        p(0, 2),
        fire.clone(),
        CommandError::AttackBlocked { target: UnitId(3) },
    );
    // Out of the steam too: the attacker in it, the target 2 away.
    let mut units = caster();
    units.push(unit(3, Faction::Enemy, p(2, 4)));
    let mut s2 = field(with(emap(&FIELD), &[(T, "steam")]), units);
    refused_act(
        &mut s2,
        1,
        T,
        fire.clone(),
        CommandError::AttackBlocked { target: UnitId(3) },
    );
    // From the next tile it works.
    act(&mut s, 1, p(1, 2), fire);
    assert_eq!(hp(&s, 3), 5);
}

#[test]
fn oily_ground_costs_one_more_to_move_onto() {
    let units = caster();
    let s = field(with(emap(&FIELD), &[(p(1, 2), "oily")]), units.clone());
    let reach = reachable(s.map(), s.terrain(), s.classes(), s.units(), UnitId(1)).unwrap();
    assert_eq!(reach.cost(p(1, 2)), Some(2));
    assert_eq!(reach.cost(p(0, 1)), Some(1));
    assert!(!reach.is_passable(p(3, 2)), "3 Mov: 2 + 1 gets to (2,2)");
    assert!(reach.is_passable(p(2, 2)));
}

#[test]
fn a_charged_tile_hurts_a_unit_that_ends_its_move_on_it() {
    let mut s = field(with(emap(&FIELD), &[(p(1, 2), "charged")]), caster());
    let events = act(&mut s, 1, p(1, 2), UnitAction::Wait);
    assert_eq!(events[1], hurt(1, p(1, 2), 3), "{events:?}");
    assert_eq!(hp(&s, 1), 7);
    // Hurt, not felled: it still acts.
    assert_eq!(events.last(), Some(&Event::UnitActed { unit: UnitId(1) }));
}

#[test]
fn a_charged_tile_can_fell_a_unit_that_moves_onto_it() {
    let mut units = caster();
    units.push(unit(2, Faction::Player, p(0, 3)));
    units[2].hp = 3;
    let mut s = field(with(emap(&FIELD), &[(p(1, 3), "charged")]), units);
    let events = act(&mut s, 2, p(1, 3), UnitAction::Wait);
    assert!(
        events.contains(&Event::UnitFell { unit: UnitId(2) }),
        "{events:?}"
    );
    assert!(!events.iter().any(|e| matches!(e, Event::UnitActed { .. })));
}

// ---- Ends -------------------------------------------------------------

#[test]
fn states_end_at_phase_start_before_reinforcements_arrive() {
    // Water at turn 1 lasts 2 rounds: (2,2) and (4,1) dry at the start of
    // turn 3's Player phase, in `(y, x)` order, before unit 7 arrives.
    let mut s = start(BattleSetup {
        map: emap(&FIELD),
        terrain: Arc::new(TerrainTable {
            elements: test_rules(),
            ..terrain()
        }),
        spells: Arc::new(spells()),
        reinforcements: vec![Reinforcement {
            turn: 3,
            unit: unit(7, Faction::Player, p(7, 0)),
        }],
        ..setup(caster())
    });
    on_tile(&mut s, 1, "splash", T);
    s.map.states.states.insert(
        p(4, 1),
        TileState {
            state: sid("wet"),
            side: Phase::Player,
            rounds_left: Some(2),
        },
    );
    walk(&mut s, 3);
    assert_eq!(
        end(&mut s),
        [
            now(p(4, 1), Some("wet"), None),
            now(T, Some("wet"), None),
            Event::UnitsArrived {
                units: vec![UnitId(7)],
            },
            started(3, Phase::Player),
        ]
    );
}

#[test]
fn a_battle_files_states_last_for_good() {
    let mut s = field(with(emap(&FIELD), &[(T, "oily")]), caster());
    walk(&mut s, 12);
    assert_eq!(state(&s, T), Some(sid("oily")));
}

// ---- Properties ---------------------------------------------------------

/// A random cast of a test spell on a tile, by player mage 1 or enemy
/// mage 2, or the end of the phase.
fn random_casts(choices: &[(u8, u8, u8)]) -> (Vec<Event>, BattleState) {
    let rows = ["..f~~...", ".ff~s...", "..i~s...", "..f.....", "........"];
    let units = vec![
        Unit {
            is_lord: true,
            ..tough(mage(1, Faction::Player, p(0, 2)), 99)
        },
        tough(mage(2, Faction::Enemy, p(7, 2)), 99),
        unit(3, Faction::Enemy, p(2, 1)),
        unit(4, Faction::Ally, p(3, 3)),
    ];
    let mut s = field(with(emap(&rows), &[(p(1, 3), "oily")]), units);
    let mut log = Vec::new();
    let names = ["fire", "frost", "splash", "spark", "gust", "slick"];
    for &(spell, x, y) in choices {
        let id = if s.phase() == Phase::Player { 1 } else { 2 };
        let pos = p(i32::from(x % 8), i32::from(y % 5));
        let me = s.unit(UnitId(id)).map(|u| u.pos);
        let cmd = match me {
            Some(at) if s.unit(UnitId(id)).is_some_and(|u| !u.acted) => Command::act(
                UnitId(id),
                at,
                UnitAction::Cast {
                    spell: SpellId::new(names[usize::from(spell) % names.len()]),
                    target: CastTarget::Tile(pos),
                    active: None,
                },
            ),
            _ => Command::EndPhase,
        };
        match s.apply(&cmd) {
            Ok(events) => log.extend(events),
            Err(_) => log.extend(s.apply(&Command::EndPhase).unwrap_or_default()),
        }
    }
    (log, s)
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 32,
        ..ProptestConfig::with_cases(64)
    })]

    #[test]
    fn a_replay_gives_the_same_events_and_states_stay_on_the_map(
        choices in prop::collection::vec((any::<u8>(), any::<u8>(), any::<u8>()), 0..40),
    ) {
        let (first, a) = random_casts(&choices);
        let (second, b) = random_casts(&choices);
        prop_assert_eq!(first, second);
        prop_assert_eq!(&a, &b);
        let rules = test_rules();
        for (pos, stored) in &a.map().states.states {
            prop_assert!(a.map().tiles.in_bounds(*pos));
            // A stored state is never what the terrain holds anyway.
            let terrain = *a.map().tiles.get(*pos).unwrap();
            prop_assert!(
                rules.own_state(terrain) != Some(&stored.state)
                    || a.burning().iter().any(|b| b.pos == *pos)
            );
        }
        for b in a.burning() {
            prop_assert_eq!(tile(&a, b.pos), BURNING);
        }
    }
}

/// Ends phases until the next Player phase has started.
fn walk_to_player(s: &mut BattleState) {
    loop {
        let events = end(s);
        if events.iter().any(|e| {
            matches!(
                e,
                Event::PhaseStarted {
                    phase: Phase::Player,
                    ..
                }
            )
        }) {
            return;
        }
    }
}

#[test]
fn a_counter_that_freezes_the_attackers_tile_doesnt_root_it() {
    // Unit 2 attacks from a river; mage 3 counters with Frost: the river
    // freezes, but a root put on in its own phase would end before its
    // next one, so there is none.
    let rows = ["........", "........", "..~.....", "........", "........"];
    let units = vec![
        lord(1, p(0, 0)),
        armed(unit(2, Faction::Player, T), 1),
        Unit {
            learned: [SpellId::new("frost")].into(),
            loadout: Loadout::default(),
            ..unit(3, Faction::Enemy, p(3, 2))
        },
    ];
    let mut s = field(emap(&rows), units);
    let events = act(&mut s, 2, T, attack(3));
    assert_eq!(tile(&s, T), ICE);
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::EffectApplied { .. })),
        "{events:?}"
    );
}

// ---- Previews (1440) -----------------------------------------------------

#[test]
fn a_tile_casts_preview_is_what_casting_it_leaves_and_changes_nothing() {
    let s = field(with(emap(&FIELD), &[(T, "wet")]), caster());
    let at = s.unit(UnitId(1)).unwrap().pos;
    let frost = UnitAction::Cast {
        spell: SpellId::new("frost"),
        target: CastTarget::Tile(T),
        active: None,
    };
    let cmd = Command::act(UnitId(1), at, frost);
    let preview = s.preview_tiles(&cmd);
    assert_eq!(
        preview,
        [TileAfter {
            pos: T,
            terrain: PLAIN,
            state: Some(sid("frozen")),
        }]
    );
    // Nothing changed.
    assert_eq!(state(&s, T), Some(sid("wet")));
    // Cast for real: the map is what the preview said.
    let mut real = s.clone();
    real.apply(&cmd).unwrap();
    assert_eq!(
        (tile(&real, T), state(&real, T)),
        (PLAIN, Some(sid("frozen")))
    );
    // A command it would refuse (out of range), or no `Act`: no tiles.
    let far = UnitAction::Cast {
        spell: SpellId::new("frost"),
        target: CastTarget::Tile(p(7, 0)),
        active: None,
    };
    assert_eq!(s.preview_tiles(&Command::act(UnitId(1), at, far)), []);
    assert_eq!(s.preview_tiles(&Command::EndPhase), []);
}

#[test]
fn a_blaze_previews_every_oily_tile_it_would_set_burning() {
    let oil = [(T, "oily"), (p(3, 2), "oily"), (p(4, 2), "oily")];
    let s = field(with(emap(&FIELD), &oil), caster());
    let at = s.unit(UnitId(1)).unwrap().pos;
    let fire = UnitAction::Cast {
        spell: SpellId::new("fire"),
        target: CastTarget::Tile(T),
        active: None,
    };
    let tiles: Vec<Pos> = s
        .preview_tiles(&Command::act(UnitId(1), at, fire))
        .into_iter()
        .map(|t| t.pos)
        .collect();
    assert_eq!(tiles, [T, p(3, 2), p(4, 2)]);
}

#[test]
fn an_attacks_preview_names_the_tile_its_hit_would_react_with() {
    let units = vec![
        mage(1, Faction::Player, p(0, 2)),
        unit(2, Faction::Enemy, T),
    ];
    let s = field(with(emap(&FIELD), &[(T, "wet")]), units);
    let fire = UnitAction::Cast {
        spell: SpellId::new("fire"),
        target: CastTarget::Unit(UnitId(2)),
        active: None,
    };
    let preview = super::art::preview(&s, 1, p(0, 2), &fire);
    assert_eq!(
        preview.tiles,
        [TileReactionPreview {
            by: UnitId(1),
            pos: T,
            element: Element::Fire,
            state: Some(sid("wet")),
            terrain: PLAIN,
            effects: vec![crate::element::ReactionEffect::Set(sid("steam"))],
        }]
    );
    // A plain sword hit has no element: no tile reacts.
    let sword = UnitAction::Attack {
        target: UnitId(2),
        slot: 0,
        active: None,
        art: None,
    };
    let units = vec![
        unit(1, Faction::Player, p(1, 2)),
        unit(2, Faction::Enemy, T),
    ];
    let s = field(with(emap(&FIELD), &[(T, "wet")]), units);
    assert_eq!(super::art::preview(&s, 1, p(1, 2), &sword).tiles, []);
}
