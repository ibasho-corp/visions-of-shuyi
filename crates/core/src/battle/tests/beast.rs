//! Tests of the beast, a third army with its own Beast Phase (ticket 1095):
//! the turn's order, who fights whom, and the starting rules for EXP, arts,
//! the rout and the leftovers' flight.

use super::*;

/// [`cast`] (lord 1, player 2, enemies 3 and 4) and beast 5 at (4, 4), out
/// of everyone's reach.
fn with_beast() -> Vec<Unit> {
    let mut units = cast();
    units.push(unit(5, Faction::Beast, p(4, 4)));
    units
}

/// The fights `events` hold, as (attacker, defender).
fn fights(events: &[Event]) -> Vec<(u32, u32)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::CombatResolved {
                attacker, defender, ..
            } => Some((attacker.0, defender.0)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_turn_runs_player_enemy_beast_other() {
    use Phase::{Beast, Enemy, Other, Player};
    let mut units = with_beast();
    units.push(unit(6, Faction::Ally, p(0, 4)));
    let mut s = start(setup(units));
    assert_eq!(
        walk(&mut s, 8),
        [
            (1, Enemy),
            (1, Beast),
            (1, Other),
            (2, Player),
            (2, Enemy),
            (2, Beast),
            (2, Other),
            (3, Player),
        ]
    );
    // Without green units the Beast phase ends the turn.
    let mut s = start(setup(with_beast()));
    assert_eq!(
        walk(&mut s, 4),
        [(1, Enemy), (1, Beast), (2, Player), (2, Enemy)]
    );
}

#[test]
fn a_turn_with_no_beast_left_skips_the_beast_phase() {
    let mut units = with_beast();
    units[0] = armed(lord(1, p(0, 0)), 12);
    units[4].pos = p(2, 0);
    let mut s = start(setup(units));
    let events = act(&mut s, 1, p(1, 0), attack(5));
    assert!(events.contains(&Event::UnitFell { unit: UnitId(5) }));
    assert_eq!(
        walk(&mut s, 3),
        [(1, Phase::Enemy), (2, Phase::Player), (2, Phase::Enemy)]
    );
}

#[test]
fn a_beast_arriving_starts_its_phase() {
    let mut s = start(BattleSetup {
        reinforcements: vec![reinforcement(2, unit(5, Faction::Beast, p(4, 4)))],
        ..setup(cast())
    });
    assert_eq!(walk(&mut s, 2), [(1, Phase::Enemy), (2, Phase::Player)]);
    end(&mut s);
    let events = end(&mut s);
    assert_eq!(
        events,
        [
            Event::UnitsArrived {
                units: vec![UnitId(5)]
            },
            started(2, Phase::Beast)
        ]
    );
}

#[test]
fn a_beast_acts_only_in_the_beast_phase() {
    let mut s = start(setup(with_beast()));
    let not_now = |phase| CommandError::NotItsPhase {
        unit: UnitId(5),
        phase,
    };
    refused_act(&mut s, 5, p(4, 4), UnitAction::Wait, not_now(Phase::Player));
    end(&mut s);
    refused_act(&mut s, 5, p(4, 4), UnitAction::Wait, not_now(Phase::Enemy));
    refused_act(
        &mut s,
        1,
        p(0, 0),
        UnitAction::Wait,
        CommandError::NotItsPhase {
            unit: UnitId(1),
            phase: Phase::Enemy,
        },
    );
    end(&mut s);
    assert_eq!(s.phase(), Phase::Beast);
    // Enemies keep their acted flag through the Beast phase.
    act(&mut s, 5, p(4, 3), UnitAction::Wait);
    refused_act(
        &mut s,
        3,
        p(7, 0),
        UnitAction::Wait,
        CommandError::NotItsPhase {
            unit: UnitId(3),
            phase: Phase::Beast,
        },
    );
}

#[test]
fn the_beast_and_every_other_side_fight_each_other() {
    // Lord 1 at (0, 0), beast 5 at (2, 0), enemy 3 at (4, 0): might 3
    // each, 10 HP, every strike hits once.
    let units = vec![
        lord(1, p(0, 0)),
        unit(3, Faction::Enemy, p(4, 0)),
        unit(5, Faction::Beast, p(2, 0)),
        unit(6, Faction::Neutral, p(2, 2)),
    ];
    let mut s = with_objective(units, Objective::Survive { turns: 9 });
    // The player attacks the beast.
    let events = act(&mut s, 1, p(1, 0), attack(5));
    assert_eq!(fights(&events), [(1, 5)]);
    end(&mut s);
    // The enemy attacks the beast.
    let events = act(&mut s, 3, p(3, 0), attack(5));
    assert_eq!(fights(&events), [(3, 5)]);
    end(&mut s);
    // The beast may attack the enemy and the player from its tile, and the
    // neutral unit from below it.
    for (target, at) in [(3, p(2, 0)), (1, p(2, 0)), (6, p(2, 1))] {
        let cmd = Command::act(UnitId(5), at, attack(target));
        assert_eq!(s.check(&cmd), Ok(()), "{target}");
    }
    let events = act(&mut s, 5, p(2, 0), attack(3));
    assert_eq!(fights(&events), [(5, 3)]);
    end(&mut s);
    // The neutral unit fights the beast too, and nobody else.
    assert_eq!(s.phase(), Phase::Other);
    refused_act(
        &mut s,
        6,
        p(1, 1),
        attack(1),
        CommandError::NotHostile(UnitId(1)),
    );
    assert_eq!(fights(&act(&mut s, 6, p(2, 1), attack(5))), [(6, 5)]);
}

#[test]
fn a_beast_never_attacks_a_beast() {
    let mut units = with_beast();
    units.push(unit(7, Faction::Beast, p(4, 3)));
    let mut s = start(setup(units));
    walk(&mut s, 2);
    assert_eq!(s.phase(), Phase::Beast);
    refused_act(
        &mut s,
        5,
        p(4, 4),
        attack(7),
        CommandError::NotHostile(UnitId(7)),
    );
}

#[test]
fn a_beast_gains_no_exp() {
    // Beast 5, might 12, kills player 2 in one blow.
    let mut units = with_beast();
    units[4] = armed(unit(5, Faction::Beast, p(1, 2)), 12);
    let mut s = start(setup(units));
    walk(&mut s, 2);
    let events = act(&mut s, 5, p(1, 2), attack(2));
    assert!(events.contains(&Event::UnitFell { unit: UnitId(2) }));
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::ExpGained { .. } | Event::ClassPointsGained { .. })),
        "{events:?}"
    );
    let beast = s.unit(UnitId(5)).unwrap();
    assert_eq!((beast.level, beast.exp), (1, 0));
    assert_eq!(s.exp_pool(), 0);
}

#[test]
fn a_beast_may_use_arts_like_a_boss() {
    let beast = unit(5, Faction::Beast, p(0, 0));
    assert_eq!(beast.role, Role::Regular);
    assert!(beast.may_use_arts());
    assert!(!unit(3, Faction::Enemy, p(0, 0)).may_use_arts());
}

#[test]
fn a_rout_counts_only_the_enemy_army() {
    // The last enemy falls with the beast still standing: won.
    let mut units = skirmish();
    units.push(unit(5, Faction::Beast, p(6, 4)));
    let mut s = with_objective(units, Objective::Rout { turn_limit: None });
    act(&mut s, 1, p(1, 0), attack(3));
    let events = act(&mut s, 2, p(1, 2), attack(4));
    assert_eq!(events.last(), Some(&ended(Outcome::Victory)));
    assert!(s.unit(UnitId(5)).is_some());
}

#[test]
fn a_beast_fight_is_won_by_defeating_the_beast() {
    let objective = Objective::DefeatUnit {
        unit: UnitId(5),
        turn_limit: None,
        leftovers: Leftovers::Flee,
    };
    let mut units = skirmish();
    units.push(unit(5, Faction::Beast, p(1, 1)));
    let mut s = with_objective(units, objective);
    let events = act(&mut s, 1, p(0, 1), attack(5));
    assert!(events.contains(&Event::UnitFell { unit: UnitId(5) }));
    // The enemies flee; they were not the battle's point.
    assert_eq!(s.outcome(), Some(Outcome::Victory));
    let fled: Vec<UnitId> = s.fled().iter().map(|u| u.id).collect();
    assert_eq!(fled, [UnitId(3), UnitId(4)]);
}

#[test]
fn a_beast_never_flees() {
    // Enemy 4 is the unit to defeat; enemy 3 flees, the beast stays.
    let objective = Objective::DefeatUnit {
        unit: UnitId(4),
        turn_limit: None,
        leftovers: Leftovers::Flee,
    };
    let mut units = skirmish();
    units.push(unit(5, Faction::Beast, p(6, 4)));
    let mut s = with_objective(units, objective);
    let events = act(&mut s, 2, p(1, 2), attack(4));
    assert_eq!(events.last(), Some(&ended(Outcome::Victory)));
    assert_eq!(
        s.fled().iter().map(|u| u.id).collect::<Vec<_>>(),
        [UnitId(3)]
    );
    assert!(s.unit(UnitId(5)).is_some());
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 32,
        max_shrink_time: 5_000,
        ..ProptestConfig::with_cases(128)
    })]

    /// In random battles (a beast in about half of them): ending a phase
    /// always starts one (or ends the battle), and no command makes a unit
    /// fight a unit of its own faction, or one it isn't hostile to.
    #[test]
    fn phases_always_start_and_no_one_fights_its_own(
        setup in arb_setup(),
        choices in prop::collection::vec(any::<u16>(), 0..200),
    ) {
        let (mut s, _) = BattleState::new(setup);
        for &choice in &choices {
            if s.outcome().is_some() {
                break;
            }
            let faction: BTreeMap<UnitId, Faction> =
                s.units().iter().map(|u| (u.id, u.faction)).collect();
            let foes = |a: UnitId, b: UnitId| {
                let (a, b) = (faction[&a], faction[&b]);
                a != b && a.is_hostile_to(b)
            };
            let legal = legal_commands(&s);
            for cmd in &legal {
                if let Command::Act { unit, action: UnitAction::Attack { target, .. }, .. } = cmd {
                    prop_assert!(foes(*unit, *target), "{:?}", cmd);
                }
            }
            let cmd = &legal[usize::from(choice) % legal.len()];
            let events = s.apply(cmd).unwrap();
            for (attacker, defender) in fights(&events) {
                prop_assert!(foes(UnitId(attacker), UnitId(defender)), "{:?}", cmd);
            }
            if *cmd == Command::EndPhase && s.outcome().is_none() {
                prop_assert!(
                    events.iter().any(|e| matches!(e, Event::PhaseStarted { .. })),
                    "{:?}",
                    events
                );
            }
        }
    }
}
