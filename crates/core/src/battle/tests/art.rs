//! Combat Arts in battle (ticket 0312): one test per art of
//! [`test_arts`] (the Chapter 1 arts of `combat-arts.md`), costs, breaking,
//! debuff and stance expiry, Line Pierce, bosses, weapon EXP and the
//! preview.
//!
//! Weapons here have their kind's trait ([`art_setup`]); units are the test
//! units (10 HP, 0 in every other stat, Mov 3) at rank E unless
//! [`ranked`].

use super::*;
use crate::art::{ArtNote, Debuff};
use crate::combat::{CombatHp, SideForecast, if_all_hit};
use crate::skill::{CostError, TimedEffect};
use crate::testing;

fn aid(id: &str) -> ArtId {
    ArtId::new(id)
}

/// The first of a preview's strikes at units (Line Pierce's): the unit
/// struck and the strike's numbers.
fn pierce(shown: &AttackPreview) -> Option<(UnitId, SideForecast)> {
    shown.strikes.first().map(|s| (s.at, s.numbers))
}

/// A test weapon of `kind`: might `might`, hit 100, crit 0, weight 0,
/// range `min..=max`, durability 20.
fn typed(kind: WeaponKind, min: u32, max: u32, might: StatValue) -> WeaponDef {
    WeaponDef {
        kind,
        might,
        min_range: min,
        max_range: max,
        ..sword("typed")
    }
}

/// `blade` (sword 3), `big_blade` (sword 10), `moon_blade` (sword 3 with
/// the `riposte` weapon art), `pike` (spear 3), `long_pike` (spear 3, range
/// 1–2), `far_pike` (spear 3, range 1–3), `hatchet` (axe 1), `heavy_axe` (axe 3), `longbow` (bow 3, range
/// 2), `knuckles` (gauntlet 3).
fn art_weapons() -> Vec<(&'static str, WeaponDef)> {
    use WeaponKind::{Axe, Bow, Gauntlet, Spear, Sword};
    vec![
        ("blade", typed(Sword, 1, 1, 3)),
        ("big_blade", typed(Sword, 1, 1, 10)),
        (
            "moon_blade",
            WeaponDef {
                arts: vec![aid("riposte")],
                ..typed(Sword, 1, 1, 3)
            },
        ),
        ("pike", typed(Spear, 1, 1, 3)),
        ("long_pike", typed(Spear, 1, 2, 3)),
        ("far_pike", typed(Spear, 1, 3, 3)),
        ("hatchet", typed(Axe, 1, 1, 1)),
        ("heavy_axe", typed(Axe, 1, 1, 3)),
        ("longbow", typed(Bow, 2, 2, 3)),
        ("knuckles", typed(Gauntlet, 1, 1, 3)),
    ]
}

/// The test classes plus `cavalier` (Mounted) and `knight` (Armored).
fn art_classes() -> ClassTable {
    let mut table = classes();
    for (id, tag) in [("cavalier", UnitTag::Mounted), ("knight", UnitTag::Armored)] {
        let c = class(id, UnitTags::from_tags(&[tag]));
        table.classes.insert(c.id.clone(), c);
    }
    table
}

/// [`setup`] with [`art_weapons`], every kind's trait and [`art_classes`].
pub(super) fn art_setup(units: Vec<Unit>) -> BattleSetup {
    let mut items = items_for(&units);
    for (id, def) in art_weapons() {
        items.items.insert(item(id), ItemDef::Weapon(def));
    }
    let rules = crate::combat::CombatRules::default();
    items.traits = [
        WeaponKind::Sword,
        WeaponKind::Spear,
        WeaponKind::Axe,
        WeaponKind::Bow,
        WeaponKind::Gauntlet,
    ]
    .into_iter()
    .map(|k| (k, rules.type_trait(k)))
    .collect();
    BattleSetup {
        items: Arc::new(items),
        classes: Arc::new(art_classes()),
        ..setup(units)
    }
}

fn battle(units: Vec<Unit>) -> BattleState {
    start(art_setup(units))
}

/// `u` carrying only weapon `id`, equipped, at full durability.
fn with(u: Unit, id: &str) -> Unit {
    carrying(u, &[item(id)])
}

/// `u` at `rank` in every weapon kind.
fn ranked(mut u: Unit, rank: WeaponRank) -> Unit {
    for kind in [
        WeaponKind::Sword,
        WeaponKind::Spear,
        WeaponKind::Axe,
        WeaponKind::Bow,
        WeaponKind::Gauntlet,
    ] {
        u.weapon_ranks.insert(kind, rank);
    }
    u
}

/// A rank-D player unit `id` at `pos` with weapon `weapon`.
pub(super) fn artist(id: u32, pos: Pos, weapon: &str) -> Unit {
    ranked(with(unit(id, Faction::Player, pos), weapon), WeaponRank::D)
}

/// `u` with these stats (HP, Str, Mag, Dex, Spd, Def, Res; Mov 3).
pub(super) fn stats(u: Unit, v: [StatValue; 7]) -> Unit {
    Unit {
        stats: Stats::from_growable(v, 3),
        hp: v[0],
        ..u
    }
}

fn in_class(u: Unit, class: &str) -> Unit {
    Unit {
        class: ClassId(class.into()),
        ..u
    }
}

fn set_durability(mut u: Unit, left: u32) -> Unit {
    if let Some(Some(w)) = u.loadout.weapons.first_mut() {
        w.durability_left = left;
    }
    u
}

pub(super) fn art_attack(target: u32, art: &str) -> UnitAction {
    UnitAction::Attack {
        target: UnitId(target),
        slot: 0,
        active: None,
        art: Some(aid(art)),
    }
}

fn names(events: &[Event]) -> Vec<String> {
    events
        .iter()
        .map(|e| {
            let text = format!("{e:?}");
            text.split([' ', '{', '(']).next().unwrap_or("").to_owned()
        })
        .collect()
}

/// Every combat in `events`: `(defender, forecast, outcome)`.
pub(super) fn combats(events: &[Event]) -> Vec<(UnitId, Forecast, CombatOutcome)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::CombatResolved {
                defender,
                forecast,
                outcome,
                ..
            } => Some((*defender, *forecast, outcome.clone())),
            _ => None,
        })
        .collect()
}

pub(super) fn preview(s: &BattleState, id: u32, dest: Pos, action: &UnitAction) -> AttackPreview {
    s.preview_attack(UnitId(id), dest, action)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn hp(s: &BattleState, id: u32) -> StatValue {
    s.unit(UnitId(id)).map_or(0, |u| u.hp)
}

fn left(s: &BattleState, id: u32) -> u32 {
    s.unit(UnitId(id))
        .and_then(|u| u.loadout.weapon(0))
        .map_or(0, |w| w.durability_left)
}

fn art_applied(unit: u32, art: &str, until: Phase) -> Event {
    Event::EffectApplied {
        unit: UnitId(unit),
        source: EffectSource::Art(aid(art)),
        until,
    }
}

fn weapon_exp(events: &[Event], unit: u32) -> Option<u32> {
    events.iter().find_map(|e| match e {
        Event::WeaponExpGained {
            unit: u, amount, ..
        } if *u == UnitId(unit) => Some(*amount),
        _ => None,
    })
}

// ---- Sword -----------------------------------------------------------------

#[test]
fn flowing_cut_raises_the_sword_follow_up_to_three_halves() {
    // Spd 4 against 0: two strikes. Might 10 against Def 0: 10, then 12
    // normally (×6/5) and 15 with the art (×3/2).
    let s = battle(vec![
        stats(artist(1, p(0, 0), "big_blade"), [30, 0, 0, 0, 4, 0, 0]),
        stats(unit(3, Faction::Enemy, p(1, 0)), [40, 0, 0, 0, 0, 0, 0]),
    ]);
    let plain = preview(&s, 1, p(0, 0), &attack(3));
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "flowing_cut"));
    assert_eq!(
        (
            plain.forecast.attacker.damage,
            plain.forecast.attacker.followup_damage
        ),
        (10, 12)
    );
    assert_eq!(
        art.forecast.attacker,
        SideForecast {
            followup_damage: 15,
            ..plain.forecast.attacker
        }
    );
    assert_eq!(art.forecast.defender, plain.forecast.defender);
    assert_eq!(art.durability, Some((20, 18)));
    assert_eq!(art.notes, []);
}

#[test]
fn guard_break_adds_hit_and_stops_the_counter() {
    // Enemy Spd 10: avoid 20, so hit 80 without the art.
    let mut s = battle(vec![
        artist(1, p(0, 0), "blade"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [20, 0, 0, 0, 10, 0, 0]),
    ]);
    let plain = preview(&s, 1, p(0, 0), &attack(3));
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "guard_break"));
    assert_eq!(
        (plain.forecast.attacker.hit, art.forecast.attacker.hit),
        (80, 90)
    );
    assert!(plain.forecast.defender.is_some());
    assert_eq!(art.forecast.defender, None);
    assert_eq!(art.art, Some(aid("guard_break")));
    assert_eq!(art.durability, Some((20, 16)));
    assert_eq!(art.notes, [ArtNote::NoCounter]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "guard_break"));
    assert_eq!(
        events[..2],
        [
            Event::ArtUsed {
                unit: UnitId(1),
                art: aid("guard_break"),
                weapon: item("blade"),
                durability_before: 20,
                durability_after: 16,
            },
            Event::DurabilitySpent {
                unit: UnitId(1),
                slot: 0,
                item: item("blade"),
                amount: 4,
                left: 16,
            },
        ]
    );
    assert_eq!(names(&events)[2], "CombatResolved");
    let (_, forecast, outcome) = &combats(&events)[0];
    assert_eq!(*forecast, art.forecast);
    assert!(outcome.strikes.iter().all(|s| s.by == Side::Attacker));
    assert_eq!((left(&s, 1), hp(&s, 1)), (16, 10));
}

// ---- Spear -----------------------------------------------------------------

#[test]
fn unhorse_is_times_three_against_mounted_and_plain_against_others() {
    let s = battle(vec![
        with(unit(1, Faction::Player, p(0, 0)), "pike"),
        stats(
            in_class(unit(3, Faction::Enemy, p(1, 0)), "cavalier"),
            [20, 0, 0, 0, 10, 0, 0],
        ),
        stats(unit(4, Faction::Enemy, p(0, 1)), [20, 0, 0, 0, 10, 0, 0]),
    ]);
    let numbers = |target, art: bool| {
        let action = if art {
            art_attack(target, "unhorse")
        } else {
            attack(target)
        };
        let a = preview(&s, 1, p(0, 0), &action).forecast.attacker;
        (a.damage, a.hit, a.effective)
    };
    // Might 3: ×2 against Mounted (the spear's trait), ×3 with the art.
    assert_eq!(numbers(3, false), (6, 80, true));
    assert_eq!(numbers(3, true), (9, 90, true));
    assert_eq!(numbers(4, false), (3, 80, false));
    assert_eq!(numbers(4, true), (3, 90, false));
}

#[test]
fn line_pierce_strikes_the_unit_behind_the_target() {
    // Str 2: 5 damage a strike.
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "pike"), [10, 2, 0, 0, 0, 0, 0]),
        unit(3, Faction::Enemy, p(2, 0)),
        unit(4, Faction::Enemy, p(3, 0)),
    ]);
    let action = art_attack(3, "line_pierce");
    let shown = preview(&s, 1, p(1, 0), &action);
    assert_eq!(shown.notes, [ArtNote::Pierces]);
    assert_eq!(
        pierce(&shown).map(|(id, f)| (id, f.damage, f.strikes)),
        Some((UnitId(4), 5, 1))
    );
    let events = act(&mut s, 1, p(1, 0), action);
    let fights = combats(&events);
    assert_eq!(fights.len(), 2);
    let (victim, forecast, outcome) = &fights[1];
    assert_eq!(*victim, UnitId(4));
    assert_eq!(forecast.defender, None);
    assert_eq!(forecast.attacker.strikes, 1);
    assert_eq!(outcome.strikes.len(), 1);
    // The target took a strike and countered; the unit behind took one.
    assert_eq!((hp(&s, 3), hp(&s, 4), hp(&s, 1)), (5, 5, 7));
    // One weapon EXP award: base 4, dealt 5 + 5 = 10 → +2.
    assert_eq!(weapon_exp(&events, 1), Some(6));
    // The pierce comes after the combat, before weapon EXP.
    let n = names(&events);
    let at = |name: &str| n.iter().position(|x| x == name).unwrap();
    assert!(at("CombatResolved") < at("WeaponExpGained"));
    assert_eq!(
        n.iter().rposition(|x| x == "CombatResolved"),
        Some(at("WeaponExpGained") - 1)
    );
}

#[test]
fn a_pierce_is_a_second_combat_for_unit_exp_and_class_points() {
    let units = vec![
        stats(artist(1, p(0, 0), "pike"), [10, 2, 0, 0, 0, 0, 0]),
        unit(3, Faction::Enemy, p(2, 0)),
        unit(4, Faction::Enemy, p(3, 0)),
    ];
    let mut s = start(BattleSetup {
        classes: Arc::new(leveling(art_classes())),
        ..art_setup(units)
    });
    let events = act(&mut s, 1, p(1, 0), art_attack(3, "line_pierce"));
    let awards: Vec<(u32, bool)> = events
        .iter()
        .filter_map(|e| match e {
            Event::ExpGained { amount, .. } => Some((*amount, true)),
            Event::ClassPointsGained { amount, .. } => Some((*amount, false)),
            _ => None,
        })
        .collect();
    // Both units took damage and stand: a damage award for each combat.
    assert_eq!(awards, [(20, true), (2, false), (20, true), (2, false)]);
}

#[test]
fn a_pierce_that_hits_counts_as_a_hit_for_weapon_exp() {
    // The target dodges everything (avoid 120) and strikes 4 times; the
    // attacker survives and the pierce hits.
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "pike"), [30, 0, 0, 0, 0, 0, 0]),
        stats(unit(3, Faction::Enemy, p(1, 0)), [10, 0, 0, 0, 60, 0, 0]),
        unit(4, Faction::Enemy, p(2, 0)),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "line_pierce"));
    assert_eq!((hp(&s, 3), hp(&s, 4)), (10, 7));
    // Base 4 (a strike hit), dealt 3 → +0.
    assert_eq!(weapon_exp(&events, 1), Some(4));
}

#[test]
fn only_line_pierce_pierces() {
    let mut s = battle(vec![
        artist(1, p(0, 0), "blade"),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(2, 0)),
    ]);
    let action = art_attack(3, "guard_break");
    assert_eq!(preview(&s, 1, p(0, 0), &action).strikes, []);
    let events = act(&mut s, 1, p(0, 0), action);
    assert_eq!(combats(&events).len(), 1);
    assert_eq!(hp(&s, 4), 10);
}

/// The unit Line Pierce would strike: unit 1 with `weapon` at `(0,0)`
/// attacking unit 3 at `target`, with enemies 4.. at `others`.
fn pierced(weapon: &str, target: Pos, others: &[Pos]) -> Option<UnitId> {
    let mut units = vec![artist(1, p(0, 0), weapon), unit(3, Faction::Enemy, target)];
    units.extend(
        (4..)
            .zip(others)
            .map(|(id, &pos)| unit(id, Faction::Enemy, pos)),
    );
    pierce(&preview(
        &battle(units),
        1,
        p(0, 0),
        &art_attack(3, "line_pierce"),
    ))
    .map(|(id, _)| id)
}

#[test]
fn line_pierce_follows_straight_and_diagonal_lines() {
    // Straight at distance 2: the next tile on, not 2 further.
    assert_eq!(
        pierced("long_pike", p(0, 2), &[p(0, 3), p(0, 4)]),
        Some(UnitId(4))
    );
    assert_eq!(pierced("long_pike", p(0, 2), &[p(0, 4)]), None);
    // Diagonal (a range-2 attack, Nick): the next diagonal tile.
    assert_eq!(
        pierced("long_pike", p(1, 1), &[p(2, 2), p(2, 1), p(1, 2)]),
        Some(UnitId(4))
    );
    // Any other angle (range 3) has no tile behind.
    assert_eq!(
        pierced("far_pike", p(1, 2), &[p(2, 3), p(2, 4), p(1, 3)]),
        None
    );
    // Towards the map's top-left too.
    let mut s = battle(vec![
        artist(1, p(3, 3), "long_pike"),
        unit(3, Faction::Enemy, p(2, 2)),
        unit(4, Faction::Enemy, p(1, 1)),
    ]);
    let events = act(&mut s, 1, p(3, 3), art_attack(3, "line_pierce"));
    let fights = combats(&events);
    assert_eq!(fights.len(), 2);
    assert_eq!(fights[1].0, UnitId(4));
}

#[test]
fn line_pierce_needs_a_hostile_unit_behind() {
    // An ally behind is never struck; nor is an empty tile.
    let ally = battle(vec![
        artist(1, p(0, 0), "pike"),
        unit(2, Faction::Player, p(2, 0)),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    assert_eq!(
        pierce(&preview(&ally, 1, p(0, 0), &art_attack(3, "line_pierce"))),
        None
    );
    let empty = battle(vec![
        artist(1, p(0, 0), "pike"),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    let mut copy = empty.clone();
    let events = act(&mut copy, 1, p(0, 0), art_attack(3, "line_pierce"));
    assert_eq!(combats(&events).len(), 1);
    // The attacker's own old tile is behind the target once it has moved.
    let mut runner = artist(1, p(2, 0), "pike");
    runner.stats.mov = 5;
    let moved = battle(vec![runner, unit(3, Faction::Enemy, p(1, 0))]);
    assert_eq!(
        pierce(&preview(&moved, 1, p(0, 0), &art_attack(3, "line_pierce"))),
        None
    );
}

#[test]
fn line_pierce_still_strikes_after_the_target_falls() {
    let mut s = battle(vec![
        artist(1, p(0, 0), "pike"),
        Unit {
            hp: 3,
            ..unit(3, Faction::Enemy, p(1, 0))
        },
        Unit {
            hp: 3,
            ..unit(4, Faction::Enemy, p(2, 0))
        },
        unit(5, Faction::Enemy, p(7, 4)),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "line_pierce"));
    assert_eq!(combats(&events).len(), 2);
    let fell: Vec<&Event> = events
        .iter()
        .filter(|e| matches!(e, Event::UnitFell { .. }))
        .collect();
    assert_eq!(
        fell,
        [
            &Event::UnitFell { unit: UnitId(3) },
            &Event::UnitFell { unit: UnitId(4) },
        ]
    );
}

#[test]
fn line_pierce_needs_the_attacker_standing() {
    // The target's counter fells the attacker: no pierce.
    let mut s = battle(vec![
        Unit {
            hp: 3,
            ..artist(1, p(0, 0), "pike")
        },
        unit(2, Faction::Player, p(7, 4)),
        stats(unit(3, Faction::Enemy, p(1, 0)), [20, 0, 0, 0, 0, 0, 0]),
        unit(4, Faction::Enemy, p(2, 0)),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "line_pierce"));
    assert_eq!(combats(&events).len(), 1);
    assert_eq!(hp(&s, 4), 10);
    assert!(events.contains(&Event::UnitFell { unit: UnitId(1) }));
}

// ---- Axe -------------------------------------------------------------------

#[test]
fn crushing_swing_adds_hit_and_raises_the_axe_minimum() {
    // Might 1 against Def 5: 0, raised to the axe minimum.
    let s = battle(vec![
        with(unit(1, Faction::Player, p(0, 0)), "hatchet"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [20, 0, 0, 0, 10, 5, 0]),
    ]);
    let plain = preview(&s, 1, p(0, 0), &attack(3)).forecast.attacker;
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "crushing_swing"))
        .forecast
        .attacker;
    assert_eq!((plain.damage, plain.hit), (5, 80));
    assert_eq!((art.damage, art.hit), (8, 100));
}

#[test]
fn armor_cleave_is_effective_against_armored() {
    let s = battle(vec![
        artist(1, p(0, 0), "heavy_axe"),
        in_class(unit(3, Faction::Enemy, p(1, 0)), "knight"),
        unit(4, Faction::Enemy, p(0, 1)),
    ]);
    let numbers = |action: UnitAction| {
        let a = preview(&s, 1, p(0, 0), &action).forecast.attacker;
        (a.damage, a.effective)
    };
    // Might 3, but never below the axe minimum 5; ×2 against Armored.
    assert_eq!(numbers(attack(3)), (5, false));
    assert_eq!(numbers(art_attack(3, "armor_cleave")), (6, true));
    assert_eq!(numbers(art_attack(4, "armor_cleave")), (5, false));
}

// ---- Bow -------------------------------------------------------------------

#[test]
fn close_shot_lets_a_bow_shoot_an_adjacent_enemy() {
    let mut s = battle(vec![
        with(unit(1, Faction::Player, p(0, 0)), "longbow"),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    refused_act(
        &mut s,
        1,
        p(0, 0),
        attack(3),
        CommandError::OutOfRange {
            target: UnitId(3),
            distance: 1,
        },
    );
    let near = preview(&s, 1, p(0, 0), &art_attack(3, "close_shot")).forecast;
    assert_eq!((near.attacker.hit, near.attacker.damage), (90, 3));
    // The enemy's sword counters the adjacent archer.
    assert!(near.defender.is_some());
    // From 2 tiles it just costs hit.
    let far = preview(&s, 1, p(0, 1), &art_attack(3, "close_shot")).forecast;
    assert_eq!((far.attacker.hit, far.defender), (90, None));
    act(&mut s, 1, p(0, 0), art_attack(3, "close_shot"));
    assert_eq!(left(&s, 1), 18);
}

/// With a beast in the battle (1095), on the map or still to come, the
/// Beast phase follows the Enemy phase: an enemy's debuff ends as it starts.
#[test]
fn with_a_beast_an_enemys_debuff_ends_as_the_beast_phase_starts() {
    let archer_and_enemy = || {
        vec![
            artist(1, p(0, 0), "longbow"),
            unit(3, Faction::Enemy, p(2, 0)),
        ]
    };
    let mut units = archer_and_enemy();
    units.push(unit(5, Faction::Beast, p(4, 4)));
    let mut s = battle(units);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pinning_shot"));
    assert!(events.contains(&art_applied(3, "pinning_shot", Phase::Beast)));
    assert_eq!(end(&mut s), [started(1, Phase::Enemy)]);
    let expired = Event::EffectExpired {
        unit: UnitId(3),
        source: EffectSource::Art(aid("pinning_shot")),
    };
    assert_eq!(end(&mut s), [expired, started(1, Phase::Beast)]);
    // A beast arriving on turn 3 counts already.
    let mut s = start(BattleSetup {
        reinforcements: vec![reinforcement(3, unit(5, Faction::Beast, p(4, 4)))],
        ..art_setup(archer_and_enemy())
    });
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pinning_shot"));
    assert!(events.contains(&art_applied(3, "pinning_shot", Phase::Beast)));
}

#[test]
fn pinning_shot_lowers_mov_until_the_end_of_the_targets_next_phase() {
    let mut s = battle(vec![
        artist(1, p(0, 0), "longbow"),
        unit(3, Faction::Enemy, p(2, 0)),
    ]);
    let shown = preview(&s, 1, p(0, 0), &art_attack(3, "pinning_shot"));
    let pin = Debuff {
        stat: StatKind::Mov,
        amount: 3,
    };
    assert_eq!(shown.notes, [ArtNote::Debuff(pin)]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pinning_shot"));
    let n = names(&events);
    let applied = n.iter().position(|x| x == "EffectApplied").unwrap();
    assert!(n.iter().position(|x| x == "CombatResolved").unwrap() < applied);
    assert_eq!(
        events[applied],
        art_applied(3, "pinning_shot", Phase::Other)
    );
    let target = s.unit(UnitId(3)).unwrap();
    assert_eq!((target.move_points(), target.stats.mov), (0, 3));
    let reach = reachable(s.map(), s.terrain(), s.classes(), s.units(), UnitId(3)).unwrap();
    assert_eq!(reach.stoppable().len(), 1);
    // Still pinned through the enemy phase…
    let events = end(&mut s);
    assert_eq!(events, [started(1, Phase::Enemy)]);
    assert_eq!(s.unit(UnitId(3)).unwrap().move_points(), 0);
    // …and free once it ends.
    let events = end(&mut s);
    assert_eq!(
        events,
        [
            Event::EffectExpired {
                unit: UnitId(3),
                source: EffectSource::Art(aid("pinning_shot")),
            },
            started(2, Phase::Player),
        ]
    );
    assert_eq!(s.unit(UnitId(3)).unwrap().move_points(), 3);
}

#[test]
fn a_debuff_needs_a_hit_and_a_standing_target_and_refreshes() {
    // Every strike misses (avoid 120): no debuff, the cost is still paid.
    let mut s = battle(vec![
        artist(1, p(0, 0), "longbow"),
        stats(unit(3, Faction::Enemy, p(2, 0)), [10, 0, 0, 0, 60, 0, 0]),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pinning_shot"));
    assert!(!names(&events).contains(&"EffectApplied".to_owned()));
    assert_eq!((left(&s, 1), hp(&s, 3)), (17, 10));
    // A target that falls gets nothing.
    let mut s = battle(vec![
        artist(1, p(0, 0), "longbow"),
        Unit {
            hp: 3,
            ..unit(3, Faction::Enemy, p(2, 0))
        },
        unit(4, Faction::Enemy, p(7, 4)),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pinning_shot"));
    assert!(!names(&events).contains(&"EffectApplied".to_owned()));
    // A second pin refreshes the first.
    let mut s = battle(vec![
        artist(1, p(0, 0), "longbow"),
        artist(2, p(0, 4), "longbow"),
        unit(3, Faction::Enemy, p(2, 2)),
    ]);
    act(&mut s, 1, p(0, 2), art_attack(3, "pinning_shot"));
    act(&mut s, 2, p(2, 4), art_attack(3, "pinning_shot"));
    let target = s.unit(UnitId(3)).unwrap();
    assert_eq!((target.effects.len(), target.move_points()), (1, 0));
}

#[test]
fn a_boss_debuff_on_a_player_unit_lasts_through_the_next_player_phase() {
    let mut s = battle(vec![
        lord(1, p(0, 0)),
        Unit {
            role: Role::Boss,
            ..ranked(
                with(unit(3, Faction::Enemy, p(2, 0)), "longbow"),
                WeaponRank::D,
            )
        },
    ]);
    end(&mut s);
    let events = act(&mut s, 3, p(2, 0), art_attack(1, "pinning_shot"));
    assert!(events.contains(&art_applied(1, "pinning_shot", Phase::Enemy)));
    // Through the enemy phase's end and the whole player phase.
    end(&mut s);
    assert_eq!(s.unit(UnitId(1)).unwrap().move_points(), 0);
    let events = end(&mut s);
    assert_eq!(
        events.first(),
        Some(&Event::EffectExpired {
            unit: UnitId(1),
            source: EffectSource::Art(aid("pinning_shot")),
        })
    );
}

// ---- Gauntlet --------------------------------------------------------------

#[test]
fn pressure_point_lowers_spd_for_later_combats_not_below_zero() {
    // Unit 2 has Spd 6 against the target's 5: one strike, two once the
    // target is slowed to 2.
    let mut s = battle(vec![
        artist(1, p(0, 0), "knuckles"),
        stats(
            with(unit(2, Faction::Player, p(0, 2)), "blade"),
            [10, 0, 0, 0, 6, 0, 0],
        ),
        stats(unit(3, Faction::Enemy, p(1, 1)), [30, 0, 0, 0, 5, 0, 0]),
    ]);
    assert_eq!(
        preview(&s, 2, p(1, 2), &attack(3))
            .forecast
            .attacker
            .strikes,
        1
    );
    let shown = preview(&s, 1, p(1, 0), &art_attack(3, "pressure_point"));
    assert_eq!(
        shown.notes,
        [ArtNote::Debuff(Debuff {
            stat: StatKind::Spd,
            amount: 3,
        })]
    );
    let events = act(&mut s, 1, p(1, 0), art_attack(3, "pressure_point"));
    assert!(events.contains(&art_applied(3, "pressure_point", Phase::Other)));
    assert_eq!(
        preview(&s, 2, p(1, 2), &attack(3))
            .forecast
            .attacker
            .strikes,
        2
    );
    // Slowed through the enemy phase, back to Spd 5 once it ends.
    end(&mut s);
    assert_eq!(s.unit(UnitId(3)).map(|u| u.effects.len()), Some(1));
    let events = end(&mut s);
    assert!(events.contains(&Event::EffectExpired {
        unit: UnitId(3),
        source: EffectSource::Art(aid("pressure_point")),
    }));
    assert_eq!(
        preview(&s, 2, p(1, 2), &attack(3))
            .forecast
            .attacker
            .strikes,
        1
    );
    // Spd 2 − 3 stops at 0.
    let mut s = battle(vec![
        artist(1, p(0, 0), "knuckles"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [30, 0, 0, 0, 2, 0, 0]),
    ]);
    act(&mut s, 1, p(0, 0), art_attack(3, "pressure_point"));
    let target = s.unit(UnitId(3)).unwrap();
    let slowed = crate::skill::effect_bonuses(&target.effects).apply(target.stats);
    assert_eq!(slowed.spd, 0);
}

#[test]
fn sidestep_is_a_stance_from_this_combat_until_the_next_own_phase() {
    let mut s = battle(vec![
        artist(1, p(0, 0), "knuckles"),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(2, 1)),
    ]);
    // Gauntlet avoid 15; +20 in this combat already.
    let plain = preview(&s, 1, p(0, 0), &attack(3)).forecast;
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "sidestep"));
    assert_eq!(plain.defender.map(|d| d.hit), Some(85));
    assert_eq!(art.forecast.defender.map(|d| d.hit), Some(65));
    assert!(matches!(art.notes[..], [ArtNote::Stance(_)]));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "sidestep"));
    assert_eq!(
        names(&events)[..4],
        [
            "ArtUsed",
            "DurabilitySpent",
            "EffectApplied",
            "CombatResolved"
        ]
    );
    assert_eq!(events[2], art_applied(1, "sidestep", Phase::Player));
    // It helps on the enemy's turn too, once (no double count).
    end(&mut s);
    let counter = preview(&s, 4, p(0, 1), &attack(1)).forecast;
    assert_eq!(counter.attacker.hit, 65);
    let events = end(&mut s);
    assert!(events.contains(&Event::EffectExpired {
        unit: UnitId(1),
        source: EffectSource::Art(aid("sidestep")),
    }));
    assert_eq!(s.phase(), Phase::Player);
    assert_eq!(
        s.unit(UnitId(1)).unwrap().effects,
        [] as [crate::skill::TimedEffect; 0]
    );
}

#[test]
fn a_stance_counts_once_when_already_on_the_user() {
    let mut s = battle(vec![
        artist(1, p(0, 0), "knuckles"),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    if let Some(u) = s.units.iter_mut().find(|u| u.id == UnitId(1)) {
        u.add_effect(TimedEffect {
            source: EffectSource::Art(aid("sidestep")),
            mods: crate::skill::TimedMods {
                stats: vec![],
                combat: CombatMods {
                    avoid: 20,
                    ..CombatMods::default()
                },
                ..Default::default()
            },
            until: Phase::Player,
        });
    }
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "sidestep"));
    assert_eq!(art.forecast.defender.map(|d| d.hit), Some(65));
}

// ---- Costs and rules -------------------------------------------------------

#[test]
fn an_art_is_refused_when_it_cant_be_used_or_paid() {
    let mut s = battle(vec![
        lord(1, p(0, 0)),
        artist(2, p(0, 2), "blade"),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(1, 2)),
    ]);
    let not_usable = |unit, art: &str| CommandError::ArtNotUsable {
        unit: UnitId(unit),
        art: aid(art),
    };
    refused_act(
        &mut s,
        2,
        p(0, 2),
        art_attack(4, "nope"),
        CommandError::UnknownArt(aid("nope")),
    );
    // Rank E doesn't know Guard Break (D).
    refused_act(
        &mut s,
        1,
        p(0, 0),
        art_attack(3, "guard_break"),
        not_usable(1, "guard_break"),
    );
    // A spear art with a sword.
    refused_act(
        &mut s,
        2,
        p(0, 2),
        art_attack(4, "unhorse"),
        not_usable(2, "unhorse"),
    );
    // A weapon art of another weapon.
    refused_act(
        &mut s,
        2,
        p(0, 2),
        art_attack(4, "riposte"),
        not_usable(2, "riposte"),
    );
    // One art or one active, not both.
    refused_act(
        &mut s,
        2,
        p(0, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: Some(SkillId::new("keen")),
            art: Some(aid("flowing_cut")),
        },
        CommandError::ArtWithActive,
    );
    let cannot_pay = |art: &str, error| CommandError::CannotPayArt {
        art: aid(art),
        error,
    };
    let mut worn = battle(vec![
        set_durability(artist(1, p(0, 0), "blade"), 3),
        set_durability(artist(2, p(0, 2), "blade"), 0),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(1, 2)),
    ]);
    refused_act(
        &mut worn,
        2,
        p(0, 2),
        art_attack(4, "flowing_cut"),
        cannot_pay("flowing_cut", CostError::WeaponBroken),
    );
    // Unit 1 has 3 left: Flowing Cut (2) is paid in full.
    act(&mut worn, 1, p(0, 0), art_attack(3, "flowing_cut"));
    assert_eq!(left(&worn, 1), 1);
}

#[test]
fn a_weapon_art_comes_with_its_weapon() {
    let mut s = battle(vec![
        with(unit(1, Faction::Player, p(0, 0)), "moon_blade"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [20, 0, 0, 0, 10, 0, 0]),
    ]);
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "riposte"));
    assert_eq!(
        (art.forecast.attacker.hit, art.durability),
        (85, Some((20, 19)))
    );
    act(&mut s, 1, p(0, 0), art_attack(3, "riposte"));
    assert_eq!(left(&s, 1), 19);
}

#[test]
fn a_weapon_brought_to_zero_by_an_art_breaks_after_the_combat() {
    let mut s = battle(vec![
        set_durability(artist(1, p(0, 0), "blade"), 4),
        Unit {
            hp: 3,
            ..unit(3, Faction::Enemy, p(1, 0))
        },
        unit(4, Faction::Enemy, p(7, 4)),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "guard_break"));
    let (_, forecast, outcome) = &combats(&events)[0];
    // Fought unbroken: full might.
    assert!(!forecast.attacker.broken);
    assert_eq!(outcome.strikes[0].damage, 3);
    let n = names(&events);
    assert_eq!(
        n,
        [
            "ArtUsed",
            "DurabilitySpent",
            "CombatResolved",
            "WeaponExpGained",
            "ItemBroke",
            "UnitFell",
            "UnitActed",
        ]
    );
    assert_eq!(
        events[4],
        Event::ItemBroke {
            unit: UnitId(1),
            item: item("blade"),
        }
    );
    assert_eq!(left(&s, 1), 0);
}

#[test]
fn an_art_costing_more_than_is_left_spends_the_rest_and_breaks_the_weapon() {
    // Guard Break costs 4; the blade has 3 left (Nick, 0414 review).
    let mut s = battle(vec![
        set_durability(artist(1, p(0, 0), "blade"), 3),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(7, 4)),
    ]);
    let action = art_attack(3, "guard_break");
    assert_eq!(preview(&s, 1, p(0, 0), &action).durability, Some((3, 0)));
    let events = act(&mut s, 1, p(0, 0), action);
    let (_, forecast, _) = &combats(&events)[0];
    assert!(!forecast.attacker.broken);
    assert!(forecast.defender.is_none());
    assert!(events.contains(&Event::DurabilitySpent {
        unit: UnitId(1),
        slot: 0,
        item: item("blade"),
        amount: 3,
        left: 0,
    }));
    assert!(events.contains(&Event::ItemBroke {
        unit: UnitId(1),
        item: item("blade"),
    }));
    assert_eq!(left(&s, 1), 0);
}

#[test]
fn a_counter_never_uses_an_art() {
    // The defender knows Flowing Cut and Guard Break; its counter is a
    // plain one (6/5 follow-up) and costs nothing.
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "big_blade"), [30, 0, 0, 0, 4, 0, 0]),
        stats(
            Unit {
                role: Role::Boss,
                ..unit(3, Faction::Enemy, p(1, 0))
            },
            [40, 0, 0, 0, 0, 0, 0],
        ),
    ]);
    end(&mut s);
    let events = act(&mut s, 3, p(1, 0), attack(1));
    let (_, forecast, _) = &combats(&events)[0];
    assert_eq!(
        forecast
            .defender
            .map(|d| (d.damage, d.followup_damage, d.strikes)),
        Some((10, 12, 2))
    );
    assert!(!names(&events).contains(&"ArtUsed".to_owned()));
    assert_eq!(left(&s, 1), 20);
}

#[test]
fn enemy_bosses_and_combat_green_units_use_arts_and_actives() {
    let grunt = |id, faction, pos| {
        in_class(
            ranked(with(unit(id, faction, pos), "blade"), WeaponRank::D),
            &skill_class("keen").0,
        )
    };
    let mut s = battle(vec![
        lord(1, p(0, 0)),
        grunt(3, Faction::Enemy, p(1, 0)),
        Unit {
            role: Role::Boss,
            ..grunt(4, Faction::Enemy, p(0, 1))
        },
        in_class(grunt(5, Faction::Enemy, p(7, 4)), &skill_class("brace").0),
    ]);
    end(&mut s);
    let not_boss = |id| CommandError::ArtsNotAllowed(UnitId(id));
    refused_act(
        &mut s,
        3,
        p(1, 0),
        art_attack(1, "flowing_cut"),
        not_boss(3),
    );
    refused_act(
        &mut s,
        3,
        p(1, 0),
        UnitAction::Attack {
            target: UnitId(1),
            slot: 0,
            active: Some(SkillId::new("keen")),
            art: None,
        },
        not_boss(3),
    );
    refused_act(
        &mut s,
        5,
        p(7, 4),
        UnitAction::UseSkill {
            skill: SkillId::new("brace"),
            target: None,
        },
        not_boss(5),
    );
    // A plain attack is fine; the boss may use an art.
    act(&mut s, 3, p(1, 0), attack(1));
    let events = act(&mut s, 4, p(0, 1), art_attack(1, "flowing_cut"));
    assert_eq!(names(&events)[0], "ArtUsed");
    // Combat green units use them; non-combat ones (villagers, beasts)
    // don't.
    let noncombatant = |u: Unit| Unit {
        role: Role::Noncombatant,
        ..u
    };
    let mut green = battle(vec![
        lord(1, p(0, 0)),
        grunt(2, Faction::Ally, p(0, 1)),
        noncombatant(grunt(6, Faction::Ally, p(2, 0))),
        in_class(grunt(7, Faction::Neutral, p(7, 4)), &skill_class("brace").0),
        noncombatant(in_class(
            grunt(8, Faction::Neutral, p(7, 2)),
            &skill_class("brace").0,
        )),
        unit(3, Faction::Enemy, p(1, 1)),
    ]);
    end(&mut green);
    end(&mut green);
    assert_eq!(green.phase(), Phase::Other);
    refused_act(
        &mut green,
        6,
        p(2, 0),
        art_attack(3, "flowing_cut"),
        not_boss(6),
    );
    let brace = UnitAction::UseSkill {
        skill: SkillId::new("brace"),
        target: None,
    };
    refused_act(&mut green, 8, p(7, 2), brace.clone(), not_boss(8));
    let events = act(&mut green, 2, p(0, 1), art_attack(3, "flowing_cut"));
    assert_eq!(names(&events)[0], "ArtUsed");
    let events = act(&mut green, 7, p(7, 4), brace);
    assert_eq!(names(&events)[0], "SkillUsed");
}

#[test]
fn an_art_doubles_the_weapon_exp_base_but_not_the_damage_bonus() {
    // Might 10 against 30 HP: dealt 10, +2.
    let fresh = || {
        battle(vec![
            artist(1, p(0, 0), "big_blade"),
            stats(unit(3, Faction::Enemy, p(1, 0)), [30, 0, 0, 0, 0, 0, 0]),
        ])
    };
    let mut s = fresh();
    let events = act(&mut s, 1, p(0, 0), attack(3));
    assert_eq!(
        (weapon_exp(&events, 1), weapon_exp(&events, 3)),
        (Some(4), Some(2))
    );
    let mut s = fresh();
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "flowing_cut"));
    // The defender's counter isn't an art: its base stays 2.
    assert_eq!(
        (weapon_exp(&events, 1), weapon_exp(&events, 3)),
        (Some(6), Some(2))
    );
}

/// A move planned once checks and previews what `check` and
/// `preview_attack` would, with the same answers (1247).
#[test]
fn a_planned_move_answers_like_the_command() {
    let s = battle(vec![
        with_skill_class(artist(1, p(0, 0), "blade"), "keen"),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    let planned = s
        .plan_move(UnitId(1), p(0, 0))
        .unwrap_or_else(|e| panic!("{e}"));
    for action in [UnitAction::Wait, UnitAction::Open, art_attack(3, "nope")] {
        let act = Command::act(UnitId(1), p(0, 0), action.clone());
        assert_eq!(
            s.check_after(&planned, &action),
            s.check(&act),
            "{action:?}"
        );
    }
    assert!(s.check_after(&planned, &UnitAction::Open).is_err());
    assert_eq!(
        s.preview_attack_after(&planned, &attack(3)),
        s.preview_attack(UnitId(1), p(0, 0), &attack(3))
    );
    assert_eq!(
        s.plan_move(UnitId(3), p(1, 0)),
        Err(CommandError::NotItsPhase {
            unit: UnitId(3),
            phase: Phase::Player,
        })
    );
}

#[test]
fn the_preview_is_validated_like_the_command() {
    let s = battle(vec![
        with_skill_class(artist(1, p(0, 0), "blade"), "keen"),
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    assert_eq!(
        s.preview_attack(UnitId(1), p(0, 0), &UnitAction::Wait),
        Err(CommandError::NotAnAttack)
    );
    assert_eq!(
        s.preview_attack(UnitId(1), p(0, 0), &art_attack(3, "nope")),
        Err(CommandError::UnknownArt(aid("nope")))
    );
    assert_eq!(
        s.preview_attack(UnitId(3), p(1, 0), &attack(1)),
        Err(CommandError::NotItsPhase {
            unit: UnitId(3),
            phase: Phase::Player,
        })
    );
    let plain = preview(&s, 1, p(0, 0), &attack(3));
    assert_eq!(
        (
            plain.art,
            plain.active,
            plain.durability,
            plain.notes,
            plain.strikes
        ),
        (None, None, None, vec![], vec![])
    );
    // A combat active's durability shows too.
    let keen = UnitAction::Attack {
        target: UnitId(3),
        slot: 0,
        active: Some(SkillId::new("keen")),
        art: None,
    };
    let shown = preview(&s, 1, p(0, 0), &keen);
    assert_eq!(
        (shown.active, shown.durability),
        (Some(SkillId::new("keen")), Some((20, 17)))
    );
    // The preview matches the combat.
    let mut copy = s.clone();
    let events = act(&mut copy, 1, p(0, 0), art_attack(3, "guard_break"));
    assert_eq!(
        combats(&events)[0].1,
        preview(&s, 1, p(0, 0), &art_attack(3, "guard_break")).forecast
    );
    // Its strike plan starts from both units' HP.
    let full = |id| {
        let u = s.unit(UnitId(id)).unwrap();
        CombatHp {
            current: u.hp,
            max: u.stats.hp,
        }
    };
    assert_eq!(plain.plan, if_all_hit(&plain.forecast, full(1), full(3)));
    let mut hurt = s.clone();
    hurt.units[1].hp = 1;
    let kill = preview(&hurt, 1, p(0, 0), &attack(3)).plan;
    assert!(kill.strikes[0].kills());
    assert_eq!(kill.defender_hp, 0);
}

#[test]
fn a_spell_active_shows_no_durability() {
    let s = battle(vec![
        Unit {
            learned: BTreeSet::from([SpellId::new("bolt")]),
            loadout: Loadout::default(),
            ..in_class(
                unit(1, Faction::Player, p(0, 0)),
                &skill_class("overcast").0,
            )
        },
        unit(3, Faction::Enemy, p(1, 0)),
    ]);
    let cast = UnitAction::Cast {
        spell: SpellId::new("bolt"),
        target: CastTarget::Unit(UnitId(3)),
        active: Some(SkillId::new("overcast")),
    };
    let shown = preview(&s, 1, p(0, 0), &cast);
    assert_eq!(shown.durability, None);
    assert_eq!(shown.active, Some(SkillId::new("overcast")));
}

/// `u` in the class whose active is `skill`.
fn with_skill_class(u: Unit, skill: &str) -> Unit {
    in_class(u, &skill_class(skill).0)
}

// ---- Ranks C-S that change the numbers (ticket 0325) --------------------------

#[test]
fn long_thrust_reaches_two_and_is_countered_only_by_a_weapon_that_reaches() {
    let s = battle(vec![
        artist(1, p(0, 0), "pike"),
        with(unit(3, Faction::Enemy, p(2, 0)), "blade"),
    ]);
    refused_act(
        &mut battle(vec![
            artist(1, p(0, 0), "pike"),
            with(unit(3, Faction::Enemy, p(2, 0)), "blade"),
        ]),
        1,
        p(0, 0),
        attack(3),
        CommandError::OutOfRange {
            target: UnitId(3),
            distance: 2,
        },
    );
    let thrust = preview(&s, 1, p(0, 0), &art_attack(3, "long_thrust")).forecast;
    assert_eq!((thrust.attacker.hit, thrust.defender), (90, None));
    // A long pike counters at 2, and an adjacent sword counters at 1.
    let s = battle(vec![
        artist(1, p(0, 0), "pike"),
        with(unit(3, Faction::Enemy, p(2, 0)), "long_pike"),
    ]);
    let far = preview(&s, 1, p(0, 0), &art_attack(3, "long_thrust")).forecast;
    assert!(far.defender.is_some());
    let s = battle(vec![
        artist(1, p(0, 0), "pike"),
        with(unit(3, Faction::Enemy, p(1, 0)), "blade"),
    ]);
    let near = preview(&s, 1, p(0, 0), &art_attack(3, "long_thrust")).forecast;
    assert!(near.defender.is_some());
}

#[test]
fn felling_blow_is_a_third_of_the_targets_max_hp_at_least_the_axe_minimum() {
    let target = |hp| stats(unit(3, Faction::Enemy, p(1, 0)), [hp, 0, 0, 0, 0, 0, 0]);
    let damage = |hp, art: Option<&str>| {
        let s = battle(vec![artist(1, p(0, 0), "heavy_axe"), target(hp)]);
        let action = art.map_or_else(|| attack(3), |a| art_attack(3, a));
        preview(&s, 1, p(0, 0), &action).forecast.attacker.damage
    };
    assert_eq!(damage(60, None), 5);
    assert_eq!(damage(60, Some("felling_blow")), 20);
    assert_eq!(damage(41, Some("felling_blow")), 13);
    // A small target keeps the axe's 5.
    assert_eq!(damage(12, Some("felling_blow")), 5);
}

#[test]
fn off_balance_lowers_avoid_for_the_next_attacker() {
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [10, 0, 0, 20, 0, 0, 0]),
        artist(2, p(1, 1), "knuckles"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [10, 0, 0, 0, 10, 0, 0]),
    ]);
    let hit = |s: &BattleState| preview(s, 2, p(1, 1), &attack(3)).forecast.attacker.hit;
    assert_eq!(hit(&s), 80);
    let shown = preview(&s, 1, p(0, 0), &art_attack(3, "off_balance"));
    assert_eq!(shown.notes, [ArtNote::AvoidDebuff(20)]);
    act(&mut s, 1, p(0, 0), art_attack(3, "off_balance"));
    assert_eq!(hit(&s), 100);
}

#[test]
fn a_debuff_list_never_takes_a_stat_below_zero() {
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [10, 0, 0, 20, 0, 0, 0]),
        stats(unit(3, Faction::Enemy, p(1, 0)), [10, 3, 0, 0, 5, 2, 0]),
    ]);
    act(&mut s, 1, p(0, 0), art_attack(3, "vital_point"));
    let target = s.unit(UnitId(3)).unwrap();
    let now = crate::skill::effect_bonuses(&target.effects).apply(target.stats);
    assert_eq!((now.str, now.def, now.spd), (0, 0, 1));
}

#[test]
fn an_avoid_debuff_stops_at_zero() {
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [10, 0, 0, 20, 0, 0, 0]),
        artist(2, p(1, 1), "knuckles"),
        stats(unit(3, Faction::Enemy, p(1, 0)), [10, 0, 0, 0, 5, 0, 0]),
    ]);
    // Avoid 10 − 20 is 0, not −10: the hit stays 100.
    act(&mut s, 1, p(0, 0), art_attack(3, "off_balance"));
    assert_eq!(
        preview(&s, 2, p(1, 1), &attack(3)).forecast.attacker.hit,
        100
    );
}

// ---- First-hit debuffs in their own combat (ticket 0330) ----------------------

/// The damage of each strike `side` made, a crit counted as a plain hit.
fn plain_damage(outcome: &CombatOutcome, side: Side) -> Vec<StatValue> {
    let rules = crate::combat::CombatRules::default();
    outcome
        .strikes
        .iter()
        .filter(|s| s.by == side)
        .map(|s| {
            if s.crit {
                s.damage / rules.crit_multiplier
            } else {
                s.damage
            }
        })
        .collect()
}

pub(super) fn landed(outcome: &CombatOutcome) -> Vec<bool> {
    outcome.strikes.iter().map(|s| s.hit).collect()
}

/// A rank-D archer with Str 20 and Spd 4 against a target of Def `def` at
/// range 2: might 3, hit 100, two strikes, no counter.
fn archer_and_target(def: StatValue) -> Vec<Unit> {
    vec![
        stats(artist(1, p(0, 0), "longbow"), [30, 20, 0, 0, 4, 0, 0]),
        stats(unit(3, Faction::Enemy, p(2, 0)), [100, 0, 0, 0, 0, def, 0]),
    ]
}

#[test]
fn rending_arrow_lowers_def_for_the_rest_of_its_own_combat() {
    let mut s = battle(archer_and_target(8));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "rending_arrow"));
    let (_, _, outcome) = &combats(&events)[0];
    // 23 against Def 8, then against Def 3.
    assert_eq!(plain_damage(outcome, Side::Attacker), [15, 20]);
    // The target keeps it, and it ends with the target's next phase.
    assert!(events.contains(&art_applied(3, "rending_arrow", Phase::Other)));
    let def = |s: &BattleState| {
        let t = s.unit(UnitId(3)).unwrap();
        crate::skill::effect_bonuses(&t.effects).apply(t.stats).def
    };
    assert_eq!(def(&s), 3);
    end(&mut s);
    assert_eq!(def(&s), 3);
    end(&mut s);
    assert_eq!(def(&s), 8);
}

#[test]
fn a_first_hit_of_no_damage_still_starts_the_debuff() {
    // 23 against Def 25 is 0, and it counts: then 23 against Def 20.
    let mut s = battle(archer_and_target(25));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "rending_arrow"));
    let (_, _, outcome) = &combats(&events)[0];
    assert!(outcome.strikes[0].hit);
    assert_eq!(plain_damage(outcome, Side::Attacker), [0, 3]);
    assert!(events.contains(&art_applied(3, "rending_arrow", Phase::Other)));
}

#[test]
fn a_debuff_refreshed_mid_combat_does_not_stack_and_stops_at_zero() {
    // Already rent (Def 8 → 3): both strikes are at Def 3, not Def −2.
    let mut units = archer_and_target(8);
    units.push(stats(
        artist(2, p(2, 2), "longbow"),
        [30, 20, 0, 0, 4, 0, 0],
    ));
    let mut s = battle(units);
    act(&mut s, 2, p(2, 2), art_attack(3, "rending_arrow"));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "rending_arrow"));
    let (_, _, outcome) = &combats(&events)[0];
    assert_eq!(plain_damage(outcome, Side::Attacker), [20, 20]);
    assert_eq!(s.unit(UnitId(3)).map(|t| t.effects.len()), Some(1));
    // Def 2 stops at 0.
    let mut s = battle(archer_and_target(2));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "rending_arrow"));
    let (_, _, outcome) = &combats(&events)[0];
    assert_eq!(plain_damage(outcome, Side::Attacker), [21, 23]);
}

#[test]
fn vital_point_lowers_the_targets_counter_in_the_same_combat() {
    // The target's Str 10 + might 3 against Def 0 is 13 before the hit and
    // 9 after it. Dex 8 makes the counter sure (the knuckles give avoid 15).
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [30, 10, 0, 0, 0, 0, 0]),
        stats(
            with(unit(3, Faction::Enemy, p(1, 0)), "blade"),
            [50, 10, 0, 8, 0, 5, 0],
        ),
    ]);
    let shown = preview(&s, 1, p(0, 0), &art_attack(3, "vital_point"));
    let planned: Vec<_> = shown.plan.strikes.iter().map(|x| x.damage).collect();
    assert_eq!(planned, [8, 9]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "vital_point"));
    let (_, _, outcome) = &combats(&events)[0];
    assert_eq!(plain_damage(outcome, Side::Defender), [9]);
}

#[test]
fn a_missed_strike_leaves_the_counter_at_full_strength() {
    // Avoid 200: the art's only strike misses, the sure counter doesn't
    // change, and nothing is put on the target.
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [30, 10, 0, 0, 0, 0, 0]),
        stats(
            with(unit(3, Faction::Enemy, p(1, 0)), "blade"),
            [50, 10, 0, 8, 100, 5, 0],
        ),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "vital_point"));
    let (_, _, outcome) = &combats(&events)[0];
    assert!(!outcome.strikes[0].hit);
    assert_eq!(plain_damage(outcome, Side::Defender)[0], 13);
    assert!(!names(&events).contains(&"EffectApplied".to_owned()));
}

/// What `seed`'s hit rolls add up to for strikes in a row with these hit
/// chances, each strike that hits also using up its crit roll.
fn hit_rolls(seed: u64, hits: &[u32]) -> Vec<u32> {
    let mut rng = SimRng::new(seed);
    hits.iter()
        .map(|&hit| {
            let total = u32::from(rng.roll_percent()) + u32::from(rng.roll_percent());
            if total < 2 * hit {
                rng.roll_percent();
            }
            total
        })
        .collect()
}

/// The first seed whose [`hit_rolls`] pass `wanted`.
pub(super) fn seed_where(hits: &[u32], wanted: impl Fn(&[u32]) -> bool) -> u64 {
    (0..100_000)
        .find(|&seed| wanted(&hit_rolls(seed, hits)))
        .unwrap()
}

/// A knuckles user with Spd `spd` on `seed` against a target with avoid 50
/// (hit 50, 70 once Off Balance lands) that can't counter.
fn off_balance_battle(spd: StatValue, seed: u64) -> BattleState {
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [30, 10, 0, 0, spd, 0, 0]),
        stats(
            Unit {
                loadout: Loadout::default(),
                ..unit(3, Faction::Enemy, p(1, 0))
            },
            [100, 0, 0, 0, 25, 0, 0],
        ),
    ]);
    s.rng = SimRng::new(seed);
    s
}

#[test]
fn off_balance_lowers_avoid_for_the_later_strikes_of_its_own_combat() {
    // The first strike hits at 50; the second's roll misses at 50, hits at 70.
    let seed = seed_where(&[50, 70], |r| r[0] < 100 && (100..140).contains(&r[1]));
    let mut s = off_balance_battle(31, seed);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "off_balance"));
    let (_, forecast, outcome) = &combats(&events)[0];
    assert_eq!((forecast.attacker.hit, forecast.attacker.strikes), (50, 2));
    assert_eq!(landed(outcome), [true, true]);
}

#[test]
fn off_balance_starts_on_the_first_strike_that_hits_not_the_first_strike() {
    // Miss, then a roll that needs 70: still a miss, as nothing has hit yet.
    let seed = seed_where(&[50, 50], |r| r[0] >= 100 && (100..140).contains(&r[1]));
    let mut s = off_balance_battle(31, seed);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "off_balance"));
    let (_, _, outcome) = &combats(&events)[0];
    assert_eq!(landed(outcome), [false, false]);
    assert!(!names(&events).contains(&"EffectApplied".to_owned()));
    // Miss, hit, then a roll that needs 70: a hit.
    let seed = seed_where(&[50, 50, 70], |r| {
        r[0] >= 100 && r[1] < 100 && (100..140).contains(&r[2])
    });
    let mut s = off_balance_battle(43, seed);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "off_balance"));
    let (_, _, outcome) = &combats(&events)[0];
    assert_eq!(landed(outcome), [false, true, true]);
}

#[test]
fn a_slowed_target_gives_no_extra_strike_in_the_combat_that_slowed_it() {
    // Spd 6 against 5: one strike, though Spd 2 would allow two. The design
    // gives those to "the next attacker".
    let mut s = battle(vec![
        stats(artist(1, p(0, 0), "knuckles"), [30, 10, 0, 0, 6, 0, 0]),
        stats(
            Unit {
                loadout: Loadout::default(),
                ..unit(3, Faction::Enemy, p(1, 0))
            },
            [100, 0, 0, 0, 5, 0, 0],
        ),
    ]);
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "pressure_point"));
    let (_, forecast, outcome) = &combats(&events)[0];
    assert_eq!(forecast.attacker.strikes, 1);
    assert_eq!(outcome.strikes.len(), 1);
}

#[test]
fn pinning_shot_changes_no_number_of_its_own_combat() {
    let s = battle(archer_and_target(8));
    let pinned = preview(&s, 1, p(0, 0), &art_attack(3, "pinning_shot"));
    let plain = preview(&s, 1, p(0, 0), &attack(3));
    assert_eq!(pinned.plan, plain.plan);
}

#[test]
fn the_preview_matches_a_sure_combat_with_a_first_hit_debuff() {
    for (art, def) in [
        ("rending_arrow", 8),
        ("rending_arrow", 2),
        ("pinning_shot", 8),
    ] {
        let mut s = battle(archer_and_target(def));
        let shown = preview(&s, 1, p(0, 0), &art_attack(3, art));
        let events = act(&mut s, 1, p(0, 0), art_attack(3, art));
        let (_, forecast, outcome) = &combats(&events)[0];
        assert_eq!(*forecast, shown.forecast);
        let planned: Vec<_> = shown.plan.strikes.iter().map(|x| x.damage).collect();
        assert_eq!(planned, plain_damage(outcome, Side::Attacker));
        assert_eq!(shown.plan.defender_hp, outcome.defender_hp);
    }
}

#[test]
fn a_threat_counts_a_first_hit_debuff() {
    // A boss's Rending Arrow: 23 against Def 8, then against Def 3.
    let s = battle(vec![
        stats(unit(1, Faction::Player, p(0, 0)), [100, 0, 0, 0, 0, 8, 0]),
        Unit {
            role: Role::Boss,
            ..stats(
                ranked(
                    with(unit(3, Faction::Enemy, p(2, 0)), "longbow"),
                    WeaponRank::D,
                ),
                [30, 20, 0, 0, 4, 0, 0],
            )
        },
    ]);
    let threat = s.threat_forecast(UnitId(3), UnitId(1)).unwrap();
    assert_eq!(threat.attacker_all_hit(), 35);
}

// ---- Special weapons (0329) --------------------------------------------------

/// [`art_setup`] plus the special weapons of `combat-arts.md` on the test
/// weapons: `hound_axe` (axe 3, Pack Hunt), `ford_spear` (spear 3, range
/// 1–2, Hold the Ford) and `moon_sword` (sword 3, Moonwave, Moonlit).
fn special_battle(units: Vec<Unit>) -> BattleState {
    use crate::combat::{MitigationStat, PowerStat};
    use crate::item::{SpecialWeapon, WeaponPassive};
    use crate::skill::TimedMods;
    use WeaponKind::{Axe, Spear, Sword};
    let mut setup = art_setup(units);
    let mut arts = (*setup.arts).clone();
    let art = |id: &str, kind, cost, effect| ArtDef {
        kind,
        cost,
        effect,
        ..testing::art(id)
    };
    let e = ArtEffect::default;
    for a in [
        art(
            "pack_hunt",
            Axe,
            3,
            ArtEffect {
                pack_might: Some((2, 6)),
                ..e()
            },
        ),
        art(
            "hold_the_ford",
            Spear,
            3,
            ArtEffect {
                stance: Some(TimedMods {
                    stops_enemies: true,
                    ..TimedMods::default()
                }),
                ..e()
            },
        ),
        art(
            "moonwave",
            Sword,
            4,
            ArtEffect {
                max_range: Some(2),
                power: Some(PowerStat::Higher),
                mitigation: Some(MitigationStat::Res),
                ..e()
            },
        ),
    ] {
        arts.arts.insert(a.id.clone(), a);
    }
    setup.arts = Arc::new(arts);
    let mut items = (*setup.items).clone();
    let special = |w: WeaponDef, art: &str, passive| WeaponDef {
        arts: vec![aid(art)],
        special: Some(SpecialWeapon {
            wielder: None,
            passive,
        }),
        ..w
    };
    let moonlit = WeaponPassive {
        name: "Moonlit".into(),
        mitigation: Some(MitigationStat::Res),
    };
    for (id, def) in [
        ("hound_axe", special(typed(Axe, 1, 1, 3), "pack_hunt", None)),
        (
            "ford_spear",
            special(typed(Spear, 1, 2, 3), "hold_the_ford", None),
        ),
        (
            "moon_sword",
            special(typed(Sword, 1, 1, 3), "moonwave", Some(moonlit)),
        ),
    ] {
        items.items.insert(item(id), ItemDef::Weapon(def));
    }
    setup.items = Arc::new(items);
    start(setup)
}

#[test]
fn pack_hunt_counts_the_users_side_next_to_the_target() {
    let attacker = stats(artist(1, p(0, 1), "hound_axe"), [30, 10, 0, 0, 0, 0, 0]);
    let s = special_battle(vec![
        attacker,
        unit(3, Faction::Enemy, p(1, 1)),
        // Next to the target: a player unit and a green unit count…
        unit(2, Faction::Player, p(2, 1)),
        unit(4, Faction::Ally, p(1, 2)),
        // …an enemy doesn't, nor a player unit further off.
        unit(5, Faction::Enemy, p(1, 0)),
        unit(6, Faction::Player, p(3, 1)),
    ]);
    // Str 10 + might 3 against Def 0.
    let plain = preview(&s, 1, p(0, 1), &attack(3)).forecast.attacker;
    let art = preview(&s, 1, p(0, 1), &art_attack(3, "pack_hunt"));
    assert_eq!(plain.damage, 13);
    assert_eq!(art.forecast.attacker.damage, 13 + 4);
    assert_eq!(art.durability, Some((20, 17)));
}

#[test]
fn pack_hunt_counts_no_fallen_unit() {
    let attacker = stats(artist(1, p(0, 1), "hound_axe"), [30, 10, 0, 0, 0, 0, 0]);
    let mut fallen = unit(2, Faction::Player, p(2, 1));
    fallen.hp = 0;
    let s = special_battle(vec![attacker, unit(3, Faction::Enemy, p(1, 1)), fallen]);
    let art = preview(&s, 1, p(0, 1), &art_attack(3, "pack_hunt"));
    assert_eq!(art.forecast.attacker.damage, 13);
}

#[test]
fn pack_hunt_stops_at_plus_6() {
    let attacker = stats(artist(1, p(0, 1), "hound_axe"), [30, 10, 0, 0, 0, 0, 0]);
    let s = special_battle(vec![
        attacker,
        unit(3, Faction::Enemy, p(1, 1)),
        unit(2, Faction::Player, p(2, 1)),
        unit(4, Faction::Player, p(1, 2)),
        unit(5, Faction::Player, p(1, 0)),
    ]);
    let art = preview(&s, 1, p(0, 1), &art_attack(3, "pack_hunt"));
    assert_eq!(art.forecast.attacker.damage, 13 + 6);
}

#[test]
fn moonlit_hits_res_on_every_strike_attacks_and_counters() {
    // Str 5, Mag 8; the enemy has Def 6, Res 2.
    let holder = stats(artist(1, p(0, 0), "moon_sword"), [30, 5, 8, 0, 0, 0, 0]);
    let enemy = stats(
        with(unit(3, Faction::Enemy, p(1, 0)), "blade"),
        [30, 0, 0, 0, 0, 6, 2],
    );
    let mut s = special_battle(vec![holder, enemy]);
    // Str 5 + might 3 against Res 2, not Def 6.
    let f = preview(&s, 1, p(0, 0), &attack(3)).forecast;
    assert_eq!(f.attacker.damage, 6);
    // Its counter too, on the enemy's phase.
    end(&mut s);
    let f = preview(&s, 3, p(1, 0), &attack(1)).forecast;
    assert_eq!(f.defender.map(|d| d.damage), Some(6));
}

#[test]
fn moonwave_reaches_2_with_the_higher_of_str_and_mag_against_res() {
    let holder = stats(artist(1, p(0, 0), "moon_sword"), [30, 5, 8, 0, 0, 0, 0]);
    let enemy = stats(
        with(unit(3, Faction::Enemy, p(2, 0)), "blade"),
        [30, 0, 0, 0, 0, 6, 2],
    );
    let s = special_battle(vec![holder, enemy]);
    // A plain attack doesn't reach 2.
    assert!(s.preview_attack(UnitId(1), p(0, 0), &attack(3)).is_err());
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "moonwave"));
    // Mag 8 + might 3 against Res 2; the blade can't strike back at 2.
    assert_eq!(art.forecast.attacker.damage, 9);
    assert_eq!(art.forecast.defender, None);
    assert_eq!(art.durability, Some((20, 16)));
    // With Str higher, Str is used.
    let strong = stats(artist(1, p(0, 0), "moon_sword"), [30, 9, 8, 0, 0, 0, 0]);
    let enemy = stats(
        with(unit(3, Faction::Enemy, p(2, 0)), "blade"),
        [30, 0, 0, 0, 0, 6, 2],
    );
    let s = special_battle(vec![strong, enemy]);
    let art = preview(&s, 1, p(0, 0), &art_attack(3, "moonwave"));
    assert_eq!(art.forecast.attacker.damage, 10);
}

#[test]
fn hold_the_ford_stops_enemies_next_to_the_user_until_its_next_phase() {
    let mut s = special_battle(vec![
        artist(1, p(0, 0), "ford_spear"),
        unit(3, Faction::Enemy, p(1, 0)),
        unit(4, Faction::Enemy, p(0, 2)),
    ]);
    let enemy_reach = |s: &BattleState| {
        crate::movement::reachable(
            &s.map,
            &s.tables.terrain,
            &s.tables.classes,
            &s.units,
            UnitId(4),
        )
        .unwrap()
    };
    // The enemy can pass its friend at (1, 0) until the ford is held.
    assert!(enemy_reach(&s).is_passable(p(1, 0)));
    let events = act(&mut s, 1, p(0, 0), art_attack(3, "hold_the_ford"));
    assert_eq!(events[2], art_applied(1, "hold_the_ford", Phase::Player));
    let reach = enemy_reach(&s);
    // (1, 0) is next to the user and taken: it can't be stopped on, so
    // it can't be passed; (0, 1) ends the move.
    assert!(!reach.is_passable(p(1, 0)));
    assert!(reach.is_stoppable(p(0, 1)));
    assert_eq!(reach.path_to(p(0, 1)), Some(vec![p(0, 2), p(0, 1)]));
    // It ends at the start of the user's next phase.
    end(&mut s);
    assert!(
        !enemy_reach(&s).is_passable(p(1, 0)),
        "on the enemy's phase"
    );
    while s.phase() != Phase::Player {
        end(&mut s);
    }
    assert!(enemy_reach(&s).is_passable(p(1, 0)));
}
