//! Elements left on units and their pair reactions (`magic.md`, *An
//! element left on a unit*): one test per pair, then the marks' own rules,
//! the preview and a replay. The rules are `elements.ron`'s
//! ([`test_marks`](crate::element::tests::test_marks)); the spells and
//! units are the element tests': every spell hits and deals its might
//! (`fire` 5, `frost` 4, `splash` 2, `spark` 6, `gust` 2, `slick` 1), and
//! units have 10 HP, Mov 3 and a 1-range sword.

use super::elements::{FIELD, T, emap, field, mage, marked, tough, with};
use super::*;
use crate::element::tests::{BURNING, FOREST, sid};
use crate::element::{HitBoost, Mark, ReactionId};
use crate::skill::EffectSource;

/// `u` marked with `element` until the end of its next phase.
fn marked_with(mut u: Unit, element: Element) -> Unit {
    u.mark = Some(Mark {
        element,
        phases_left: 1,
        slow: 0,
    });
    u
}

/// Player mage 1 (the lord) at (0,2), and enemy 3 with 20 HP at `T`,
/// marked with `mark` if any.
fn duel(mark: Option<Element>) -> Vec<Unit> {
    let target = tough(unit(3, Faction::Enemy, T), 20);
    vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(0, 2))
        },
        match mark {
            Some(element) => marked_with(target, element),
            None => target,
        },
    ]
}

/// Unit `id` casts `spell` at unit `target` from where it stands: every
/// event.
fn cast_at(s: &mut BattleState, id: u32, spell: &str, target: u32) -> Vec<Event> {
    let at = s.unit(UnitId(id)).unwrap().pos;
    act(s, id, at, cast(spell, target))
}

fn cast(spell: &str, target: u32) -> UnitAction {
    UnitAction::Cast {
        spell: SpellId::new(spell),
        target: CastTarget::Unit(UnitId(target)),
        active: None,
    }
}

/// The events after the cast's combat, up to its `SpellUsesChanged`.
fn after_combat(events: &[Event]) -> Vec<Event> {
    let from = events
        .iter()
        .position(|e| matches!(e, Event::CombatResolved { .. }))
        .unwrap();
    events[from + 1..]
        .iter()
        .take_while(|e| !matches!(e, Event::SpellUsesChanged { .. }))
        .cloned()
        .collect()
}

/// The damage of the combat's first strike.
fn first_damage(events: &[Event]) -> StatValue {
    events
        .iter()
        .find_map(|e| match e {
            Event::CombatResolved { outcome, .. } => Some(outcome.strikes[0].damage),
            _ => None,
        })
        .unwrap()
}

fn reacted(unit: u32, mark: Element, hit: Element) -> Event {
    let rules = crate::element::tests::test_marks();
    Event::MarkReacted {
        unit: UnitId(unit),
        pair: (mark, hit),
        id: rules.pair(mark, hit).unwrap().id.clone(),
    }
}

fn hurt(unit: u32, pos: Pos, amount: StatValue) -> Event {
    Event::ElementDamage {
        unit: UnitId(unit),
        pos,
        amount,
    }
}

fn pushed(unit: u32, from: Pos, to: Pos) -> Event {
    Event::Pushed {
        unit: UnitId(unit),
        from,
        to,
        collided: None,
        damage: 0,
    }
}

fn tile_reacted(pos: Pos, element: Element, state: Option<&str>) -> Event {
    Event::ElementReacted {
        pos,
        element,
        state: state.map(sid),
    }
}

fn now(pos: Pos, from: Option<&str>, to: Option<&str>) -> Event {
    Event::TileStateChanged {
        pos,
        from: from.map(sid),
        to: to.map(sid),
    }
}

fn hp(s: &BattleState, id: u32) -> StatValue {
    s.unit(UnitId(id)).unwrap().hp
}

fn mark(s: &BattleState, id: u32) -> Option<Element> {
    s.unit(UnitId(id)).and_then(|u| u.mark).map(|m| m.element)
}

// ---- The pairs ---------------------------------------------------------

#[test]
fn fire_on_an_ice_marked_unit_melts_for_one_and_a_half() {
    let mut s = field(emap(&FIELD), duel(Some(Element::Ice)));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(first_damage(&events), 7, "5 × 1.5, rounded down");
    assert_eq!(
        after_combat(&events),
        [reacted(3, Element::Ice, Element::Fire)]
    );
    assert_eq!(hp(&s, 3), 13);
    assert_eq!(mark(&s, 3), None, "used up, and the Fire leaves none");
}

#[test]
fn fire_on_a_water_marked_unit_vaporizes_for_one_and_a_half() {
    let mut s = field(emap(&FIELD), duel(Some(Element::Water)));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(first_damage(&events), 7);
    assert_eq!(
        after_combat(&events),
        [reacted(3, Element::Water, Element::Fire)]
    );
    assert_eq!(mark(&s, 3), None);
}

#[test]
fn lightning_on_a_fire_marked_unit_overloads_the_four_tiles_around() {
    // Enemies 4 right of the target and 5 above it take 5 and are pushed a
    // tile away from it, right then up (`Dir` order); the target takes the
    // hit alone.
    let mut units = duel(Some(Element::Fire));
    units.push(tough(unit(4, Faction::Enemy, p(3, 2)), 20));
    units.push(tough(unit(5, Faction::Enemy, p(2, 1)), 20));
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "spark", 3);
    assert_eq!(first_damage(&events), 6, "no damage change");
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Fire, Element::Lightning),
            hurt(4, p(3, 2), 5),
            hurt(5, p(2, 1), 5),
            pushed(4, p(3, 2), p(4, 2)),
            pushed(5, p(2, 1), p(2, 0)),
        ]
    );
    assert_eq!((hp(&s, 3), hp(&s, 4), hp(&s, 5)), (14, 15, 15));
}

#[test]
fn fire_on_an_oil_marked_unit_ignites_for_five_more_and_its_forest_burns() {
    let mut s = field(emap(&OPEN), duel(Some(Element::Oil)));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(first_damage(&events), 8, "5 less the forest's 2, then + 5");
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Oil, Element::Fire),
            tile_reacted(T, Element::Fire, None),
            Event::TerrainChanged {
                pos: T,
                from: FOREST,
                to: BURNING,
            },
            now(T, None, Some("burning")),
        ],
        "the hit's own tile reaction finds the fire lit already"
    );
    // The other way round: Oil on a Fire-marked unit, 0 after the forest,
    // then + 5; the forest catches, then the Oil feeds the fire.
    let mut s = field(emap(&OPEN), duel(Some(Element::Fire)));
    let events = cast_at(&mut s, 1, "slick", 3);
    assert_eq!(first_damage(&events), 5);
    let after = after_combat(&events);
    assert_eq!(after[0], reacted(3, Element::Fire, Element::Oil));
    assert_eq!(
        after.last(),
        Some(&tile_reacted(T, Element::Oil, Some("burning")))
    );
}

#[test]
fn ice_on_a_water_marked_unit_freezes_it_in_place() {
    let mut s = field(emap(&FIELD), duel(Some(Element::Water)));
    let events = cast_at(&mut s, 1, "frost", 3);
    assert_eq!(first_damage(&events), 4);
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Water, Element::Ice),
            Event::EffectApplied {
                unit: UnitId(3),
                source: EffectSource::Element(Element::Ice),
                until: Phase::Other,
            },
        ]
    );
    end(&mut s);
    assert_eq!(s.unit(UnitId(3)).unwrap().move_points(), 0, "rooted");
}

#[test]
fn lightning_on_a_water_marked_unit_jumps_to_marked_units_within_2() {
    // Half the hit (6) to enemy 4 (Water, 2 tiles away) and enemy 5 (on a
    // wet tile, next to it); not to enemy 6 (Water, 3 away) or enemy 7
    // (unmarked, next to it).
    let mut units = duel(Some(Element::Water));
    units.push(marked_with(
        unit(4, Faction::Enemy, p(2, 4)),
        Element::Water,
    ));
    units.push(unit(5, Faction::Enemy, p(3, 2)));
    units.push(marked_with(
        unit(6, Faction::Enemy, p(5, 2)),
        Element::Water,
    ));
    units.push(unit(7, Faction::Enemy, p(2, 1)));
    let mut s = field(with(emap(&FIELD), &[(p(3, 2), "wet")]), units);
    let events = cast_at(&mut s, 1, "spark", 3);
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Water, Element::Lightning),
            hurt(4, p(2, 4), 3),
            hurt(5, p(3, 2), 3),
        ]
    );
    assert_eq!((hp(&s, 6), hp(&s, 7)), (10, 10));
    assert_eq!(mark(&s, 4), Some(Element::Water), "theirs stay");
}

#[test]
fn lightning_on_an_ice_marked_unit_makes_it_brittle() {
    let mut s = field(emap(&FIELD), duel(Some(Element::Ice)));
    let events = cast_at(&mut s, 1, "spark", 3);
    let brittle = EffectSource::Reaction(ReactionId::new("brittle"));
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Ice, Element::Lightning),
            Event::EffectApplied {
                unit: UnitId(3),
                source: brittle.clone(),
                until: Phase::Other,
            },
        ]
    );
    let effect = &s.unit(UnitId(3)).unwrap().effects[0];
    assert_eq!(effect.source, brittle);
    assert_eq!(effect.mods.stats, [(StatKind::Def, -3)]);
}

#[test]
fn water_on_an_oil_marked_unit_washes_the_oil_off() {
    let mut s = field(emap(&FIELD), duel(Some(Element::Oil)));
    let events = cast_at(&mut s, 1, "splash", 3);
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Oil, Element::Water),
            tile_reacted(T, Element::Water, None),
            now(T, None, Some("wet")),
        ],
        "no mark of Water: only the tile is wet"
    );
    assert_eq!(mark(&s, 3), None);
}

#[test]
fn wind_swirls_a_mark_to_the_four_units_around() {
    // Mage 1 above the target: enemy 4 (left of it, unmarked) takes the
    // Fire; enemy 5 (right, Ice) keeps its own. Then the Wind's tile
    // reaction pushes the target down.
    let units = vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(2, 0))
        },
        marked_with(tough(unit(3, Faction::Enemy, T), 20), Element::Fire),
        unit(4, Faction::Enemy, p(1, 2)),
        marked_with(unit(5, Faction::Enemy, p(3, 2)), Element::Ice),
    ];
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "gust", 3);
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Fire, Element::Wind),
            marked(4, Element::Fire),
            tile_reacted(T, Element::Wind, None),
            pushed(3, T, p(2, 3)),
        ]
    );
    assert_eq!(mark(&s, 5), Some(Element::Ice));
    assert_eq!(mark(&s, 3), None);
    // Fire on a Wind mark swirls the Fire too.
    let units = vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(2, 0))
        },
        marked_with(tough(unit(3, Faction::Enemy, T), 20), Element::Wind),
        unit(4, Faction::Enemy, p(1, 2)),
    ];
    let mut s = field(emap(&FIELD), units);
    cast_at(&mut s, 1, "fire", 3);
    assert_eq!(mark(&s, 4), Some(Element::Fire));
}

#[test]
fn an_oil_mark_takes_one_mov_away() {
    let mut s = field(emap(&FIELD), duel(None));
    let events = cast_at(&mut s, 1, "slick", 3);
    assert_eq!(after_combat(&events)[0], marked(3, Element::Oil));
    assert_eq!(s.unit(UnitId(3)).unwrap().move_points(), 2);
}

#[test]
fn ice_or_lightning_on_an_oil_mark_doesnt_react_and_replaces_it() {
    for (spell, element) in [("frost", Element::Ice), ("spark", Element::Lightning)] {
        let mut s = field(emap(&FIELD), duel(Some(Element::Oil)));
        let events = cast_at(&mut s, 1, spell, 3);
        assert_eq!(after_combat(&events), [marked(3, element)]);
        assert_eq!(s.unit(UnitId(3)).unwrap().move_points(), 3, "no Oil");
    }
}

// ---- The marks' own rules ----------------------------------------------

#[test]
fn a_hit_marks_its_target() {
    let mut s = field(emap(&FIELD), duel(None));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(after_combat(&events), [marked(3, Element::Fire)]);
    assert_eq!(mark(&s, 3), Some(Element::Fire));
}

#[test]
fn a_unit_on_a_wet_tile_counts_as_marked_with_water() {
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), duel(None));
    let target = s.unit(UnitId(3)).unwrap();
    assert_eq!(s.mark_on(target, T), Some(Element::Water));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(first_damage(&events), 7, "vaporize");
    // A mark of its own counts before the tile.
    let s = field(with(emap(&FIELD), &[(T, "wet")]), duel(Some(Element::Ice)));
    let target = s.unit(UnitId(3)).unwrap();
    assert_eq!(s.mark_on(target, T), Some(Element::Ice));
}

#[test]
fn the_unit_reaction_comes_before_the_tile_reaction() {
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), duel(None));
    let events = cast_at(&mut s, 1, "fire", 3);
    assert_eq!(
        after_combat(&events),
        [
            reacted(3, Element::Water, Element::Fire),
            tile_reacted(T, Element::Fire, Some("wet")),
            now(T, Some("wet"), Some("steam")),
        ]
    );
}

#[test]
fn an_absorbed_hit_leaves_no_mark() {
    // A Frost Elemental absorbs Ice: no mark, and its Fire mark doesn't
    // melt.
    let elemental = |u: Unit| Unit {
        class: ClassId("frost_elemental".into()),
        ..u
    };
    let mut units = duel(None);
    units[1] = elemental(units[1].clone());
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "frost", 3);
    assert_eq!(after_combat(&events), []);
    assert_eq!(mark(&s, 3), None);
    let mut units = duel(Some(Element::Fire));
    units[1] = elemental(units[1].clone());
    let mut s = field(emap(&FIELD), units);
    let preview = s
        .preview_attack(UnitId(1), p(0, 2), &cast("frost", 3))
        .unwrap();
    assert_eq!(preview.reactions, [], "none previewed either");
    let events = cast_at(&mut s, 1, "frost", 3);
    assert_eq!(after_combat(&events), []);
    assert_eq!(mark(&s, 3), Some(Element::Fire));
}

#[test]
fn the_same_element_renews_a_mark() {
    let mut units = duel(None);
    units.push(mage(2, Faction::Player, p(2, 0)));
    let mut s = field(emap(&FIELD), units);
    cast_at(&mut s, 1, "fire", 3);
    let events = cast_at(&mut s, 2, "fire", 3);
    assert_eq!(first_damage(&events), 5, "no reaction");
    assert_eq!(after_combat(&events), [marked(3, Element::Fire)]);
    assert_eq!(
        s.unit(UnitId(3)).unwrap().mark,
        Some(Mark {
            element: Element::Fire,
            phases_left: 1,
            slow: 0,
        })
    );
}

#[test]
fn a_mark_ends_with_the_units_next_phase() {
    let mut s = field(emap(&FIELD), duel(None));
    cast_at(&mut s, 1, "fire", 3);
    end(&mut s);
    assert_eq!(mark(&s, 3), Some(Element::Fire), "the Player phase ended");
    assert_eq!(
        end(&mut s),
        [
            Event::MarkExpired {
                unit: UnitId(3),
                element: Element::Fire,
            },
            started(2, Phase::Player),
        ]
    );
    assert_eq!(mark(&s, 3), None);
}

#[test]
fn a_counter_marks_the_attacker_until_the_end_of_its_next_phase() {
    // Unit 2 attacks mage 3, who counters with Fire, in the Player phase:
    // the mark lasts through the Enemy phase and the next Player phase.
    let units = vec![
        lord(1, p(0, 0)),
        tough(armed(unit(2, Faction::Player, T), 1), 20),
        Unit {
            learned: [SpellId::new("fire")].into(),
            loadout: Loadout::default(),
            ..tough(unit(3, Faction::Enemy, p(3, 2)), 20)
        },
    ];
    let mut s = field(emap(&FIELD), units);
    act(&mut s, 2, T, attack(3));
    assert_eq!(mark(&s, 2), Some(Element::Fire));
    end(&mut s);
    end(&mut s);
    assert_eq!(mark(&s, 2), Some(Element::Fire), "its next phase is on");
    let events = end(&mut s);
    assert_eq!(
        events[0],
        Event::MarkExpired {
            unit: UnitId(2),
            element: Element::Fire,
        }
    );
}

#[test]
fn a_double_reacts_on_its_first_hit_only() {
    let mut units = duel(Some(Element::Ice));
    units[0].stats.spd = 10;
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "fire", 3);
    let damage: Vec<StatValue> = events
        .iter()
        .find_map(|e| match e {
            Event::CombatResolved { outcome, .. } => {
                Some(outcome.strikes.iter().map(|s| s.damage).collect())
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(damage, [7, 5]);
    assert_eq!(
        after_combat(&events),
        [reacted(3, Element::Ice, Element::Fire)],
        "once per combat"
    );
}

/// Unit 2 (a sword, 20 HP) at `T` marked with `mark`, attacking mage 3
/// (20 HP) next to it, who counters with `spell`.
fn counter_on(mark: Element, spell: &str) -> BattleState {
    let units = vec![
        lord(1, p(0, 0)),
        marked_with(tough(armed(unit(2, Faction::Player, T), 1), 20), mark),
        Unit {
            learned: [SpellId::new(spell)].into(),
            loadout: Loadout::default(),
            ..tough(unit(3, Faction::Enemy, p(3, 2)), 20)
        },
    ];
    field(emap(&FIELD), units)
}

#[test]
fn a_counter_reacts_with_the_attackers_mark() {
    let mut s = counter_on(Element::Ice, "fire");
    let preview = s.preview_attack(UnitId(2), T, &attack(3)).unwrap();
    assert_eq!(
        preview.reactions,
        [ReactionPreview {
            by: UnitId(3),
            at: UnitId(2),
            pair: (Element::Ice, Element::Fire),
            id: ReactionId::new("melt"),
            damage: Some(7),
            others: vec![],
        }]
    );
    let events = act(&mut s, 2, T, attack(3));
    assert_eq!(
        after_combat(&events)[0],
        reacted(2, Element::Ice, Element::Fire)
    );
    assert_eq!(hp(&s, 2), 13);
}

#[test]
fn a_counters_brittle_isnt_put_on_the_attacker() {
    // As a root: put on in its own phase, it would end before its next.
    let mut s = counter_on(Element::Ice, "spark");
    let events = act(&mut s, 2, T, attack(3));
    let after = after_combat(&events);
    assert_eq!(after[0], reacted(2, Element::Ice, Element::Lightning));
    assert!(
        !after
            .iter()
            .any(|e| matches!(e, Event::EffectApplied { .. })),
        "{after:?}"
    );
}

#[test]
fn a_felled_unit_is_neither_marked_nor_made_brittle() {
    let mut units = duel(None);
    units[1] = tough(unit(3, Faction::Enemy, T), 5);
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "fire", 3);
    assert!(
        !events.iter().any(|e| matches!(e, Event::Marked { .. })),
        "{events:?}"
    );
    let mut units = duel(None);
    units[1] = marked_with(tough(unit(3, Faction::Enemy, T), 5), Element::Ice);
    let mut s = field(emap(&FIELD), units);
    let events = cast_at(&mut s, 1, "spark", 3);
    assert!(events.contains(&reacted(3, Element::Ice, Element::Lightning)));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::EffectApplied { .. })),
        "{events:?}"
    );
}

#[test]
fn ignite_burns_only_ground_that_fire_would_set_burning() {
    // Oil on a Fire-marked unit in a puddle: the puddle doesn't steam.
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), duel(Some(Element::Fire)));
    let events = cast_at(&mut s, 1, "slick", 3);
    assert_eq!(
        after_combat(&events),
        [reacted(3, Element::Fire, Element::Oil)]
    );
    assert_eq!(super::elements::state(&s, T), Some(sid("wet")));
}

#[test]
fn a_charged_hit_never_jumps_back_to_its_target() {
    // The target stands in a puddle, so it counts as marked with Water
    // after the reaction too: it takes the hit (6) once.
    let mut s = field(with(emap(&FIELD), &[(T, "wet")]), duel(None));
    let events = cast_at(&mut s, 1, "spark", 3);
    assert_eq!(
        after_combat(&events)[0],
        reacted(3, Element::Water, Element::Lightning)
    );
    assert_eq!(hp(&s, 3), 14);
}

// ---- The preview -------------------------------------------------------

#[test]
fn the_attack_preview_holds_the_reactions_damage() {
    let s = field(emap(&FIELD), duel(Some(Element::Ice)));
    let preview = s
        .preview_attack(UnitId(1), p(0, 2), &cast("fire", 3))
        .unwrap();
    assert_eq!(
        preview.reactions,
        [ReactionPreview {
            by: UnitId(1),
            at: UnitId(3),
            pair: (Element::Ice, Element::Fire),
            id: ReactionId::new("melt"),
            damage: Some(7),
            others: vec![],
        }]
    );
    assert_eq!(
        preview.forecast.reactions.boosts,
        [
            Some(HitBoost {
                percent: 150,
                plus: 0
            }),
            None
        ]
    );
    assert_eq!(preview.plan.defender_hp, 13, "the kill mark's numbers");
    assert_eq!(preview.forecast.attacker_all_hit(), 7, "the AI's numbers");
    // Who else a reaction reaches: overload's 5 to each unit around the
    // target, the caster too once it has moved next to it.
    let mut units = duel(Some(Element::Fire));
    units.push(unit(4, Faction::Enemy, p(3, 2)));
    let s = field(emap(&FIELD), units);
    let preview = s
        .preview_attack(UnitId(1), p(1, 2), &cast("spark", 3))
        .unwrap();
    assert_eq!(
        preview.reactions[0].others,
        [(UnitId(1), 5), (UnitId(4), 5)]
    );
    assert_eq!(preview.reactions[0].damage, None);
    // And charged's half of the hit.
    let mut units = duel(Some(Element::Water));
    units.push(marked_with(
        unit(4, Faction::Enemy, p(2, 4)),
        Element::Water,
    ));
    let s = field(emap(&FIELD), units);
    let preview = s
        .preview_attack(UnitId(1), p(0, 2), &cast("spark", 3))
        .unwrap();
    assert_eq!(preview.reactions[0].others, [(UnitId(4), 3)]);
    // And the units a swirl would mark: not one holding another mark.
    let mut units = duel(Some(Element::Fire));
    units.push(unit(4, Faction::Enemy, p(2, 1)));
    units.push(marked_with(unit(5, Faction::Enemy, p(3, 2)), Element::Ice));
    let s = field(emap(&FIELD), units);
    let preview = s
        .preview_attack(UnitId(1), p(0, 2), &cast("gust", 3))
        .unwrap();
    assert_eq!(preview.reactions[0].others, [(UnitId(4), 0)]);
}

#[test]
fn the_ais_forecast_holds_the_reaction() {
    let s = field(emap(&FIELD), duel(Some(Element::Ice)));
    let (caster, target) = (s.unit(UnitId(1)).unwrap(), s.unit(UnitId(3)).unwrap());
    let fire = Equipped::Spell(SpellId::new("fire"));
    let forecast = s.plain_forecast(caster, p(0, 2), 0, target, &fire).unwrap();
    assert_eq!(forecast.attacker_all_hit(), 7);
}

#[test]
fn an_attack_on_an_unmarked_unit_previews_no_reaction() {
    let s = field(emap(&FIELD), duel(None));
    let preview = s
        .preview_attack(UnitId(1), p(0, 2), &cast("fire", 3))
        .unwrap();
    assert_eq!(preview.reactions, []);
    assert_eq!(preview.forecast.reactions.boosts, [None, None]);
}

// ---- A replay ----------------------------------------------------------

/// Two mages a side and a bystander, close enough to hit each other,
/// casting what `choices` say at whom they say, ending the phase when the
/// cast is refused. Every event, and the state.
fn random_hits(choices: &[(u8, u8)]) -> (Vec<Event>, BattleState) {
    let units = vec![
        Unit {
            is_lord: true,
            ..tough(mage(1, Faction::Player, p(2, 2)), 99)
        },
        tough(mage(2, Faction::Player, p(3, 1)), 99),
        tough(mage(5, Faction::Enemy, p(4, 2)), 99),
        tough(mage(6, Faction::Enemy, p(3, 3)), 99),
        tough(unit(7, Faction::Enemy, p(3, 2)), 99),
    ];
    let mut s = field(with(emap(&OPEN), &[(p(2, 3), "wet")]), units);
    let names = ["fire", "frost", "splash", "spark", "gust", "slick"];
    let ids = [1, 2, 5, 6, 7];
    let mut log = Vec::new();
    for &(spell, target) in choices {
        let ready = s
            .units()
            .iter()
            .find(|u| Phase::of(u.faction) == s.phase() && !u.acted && u.id != UnitId(7))
            .map(|u| (u.id, u.pos));
        let cmd = match ready {
            Some((id, at)) => Command::act(
                id,
                at,
                cast(
                    names[usize::from(spell) % names.len()],
                    ids[usize::from(target) % ids.len()],
                ),
            ),
            None => Command::EndPhase,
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
    fn a_replay_gives_the_same_events_and_a_unit_holds_one_mark_at_most(
        choices in prop::collection::vec((any::<u8>(), any::<u8>()), 0..40),
    ) {
        let (first, a) = random_hits(&choices);
        let (second, b) = random_hits(&choices);
        prop_assert_eq!(&first, &second);
        prop_assert_eq!(&a, &b);
        for u in a.units() {
            if let Some(m) = u.mark {
                prop_assert!(m.element != Element::None);
                // At most the rules' 1, plus 1 put on in its own phase.
                prop_assert!((1..=2).contains(&m.phases_left));
                prop_assert!(u.hp > 0);
            }
        }
        // A reaction always uses the mark up: the unit's next event about
        // marks is never a second reaction of the same mark.
        for u in a.units() {
            let mut held = false;
            for e in &first {
                match e {
                    Event::Marked { unit, .. } if *unit == u.id => held = true,
                    Event::MarkReacted { unit, .. } | Event::MarkExpired { unit, .. }
                        if *unit == u.id => held = false,
                    _ => {}
                }
            }
            prop_assert_eq!(held, u.mark.is_some());
        }
    }
}
