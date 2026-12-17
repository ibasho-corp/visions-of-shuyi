//! Getting off and back on a horse (`terrain.md`, ticket 0083; built by
//! 0334). The test terrain has three movement types here: `foot` (0),
//! `mounted` (1) and `armored` (2); water (`~`) costs foot 5 and is closed
//! to the other two, a forest costs mounted 3.
//!
//! Tamsin is player unit 1, a Rider with Mov 7 and Spd 5; a Hound is enemy
//! unit 3, with a spear ×2 against `Mounted`.

use super::*;
use crate::movement::{ai_danger_zone, danger_zone};
use crate::terrain::MovementTypeId;

const FOOT: MovementTypeId = MovementTypeId(0);
const MOUNTED: MovementTypeId = MovementTypeId(1);
const ARMORED: MovementTypeId = MovementTypeId(2);

const TAMSIN: UnitId = UnitId(1);
const HOUND: UnitId = UnitId(3);

/// Plain and ice cost 1 for all; forest costs foot 2, mounted 3, armored
/// 2; water costs foot 5; the rest as [`terrain`].
fn riders_terrain() -> TerrainTable {
    let mut table = terrain();
    table.movement_types = vec!["foot".into(), "mounted".into(), "armored".into()];
    for rules in &mut table.terrains {
        let foot = rules.move_cost[0];
        rules.move_cost = match rules.name.as_str() {
            "Forest" => vec![Some(2), Some(3), Some(2)],
            "Water" => vec![foot, None, None],
            _ => vec![foot; 3],
        };
    }
    table
}

/// [`classes`] plus `rider` (Mov 7, `Mounted`, on foot as `foot`) and
/// `iron_rider` (Mov 6, `Mounted` and `Armored`, on foot as `armored`).
fn riders_classes() -> ClassTable {
    let rider = ClassDef {
        movement_type: MOUNTED,
        on_foot: Some(FOOT),
        move_points: 7,
        ..class("rider", UnitTags::from_tags(&[UnitTag::Mounted]))
    };
    let iron_rider = ClassDef {
        on_foot: Some(ARMORED),
        move_points: 6,
        tags: UnitTags::from_tags(&[UnitTag::Mounted, UnitTag::Armored]),
        ..class("iron_rider", UnitTags::default())
    };
    let iron_rider = ClassDef {
        movement_type: MOUNTED,
        ..iron_rider
    };
    let mut table = classes();
    for c in [rider, iron_rider] {
        table.classes.insert(c.id.clone(), c);
    }
    table
}

/// A spear that is ×2 against `Mounted`, as the Hounds' Iron Spear.
fn hound_spear() -> ItemId {
    item("hound_spear")
}

fn rider(id: u32, class: &str, faction: Faction, pos: Pos, mov: StatValue) -> Unit {
    let mut u = unit(id, faction, pos);
    u.class = ClassId(class.into());
    u.stats.mov = mov;
    u.stats.spd = 5;
    u
}

/// Tamsin (lord, a Rider) at (0,0), a fighter at (0,4); a Hound with the
/// spear at (7,4), far away; water at (0,1).
fn tamsin_cast() -> Vec<Unit> {
    vec![
        Unit {
            is_lord: true,
            ..rider(1, "rider", Faction::Player, p(0, 0), 7)
        },
        unit(2, Faction::Player, p(0, 4)),
        carrying(unit(3, Faction::Enemy, p(7, 4)), &[hound_spear()]),
    ]
}

const RIVER: [&str; 5] = [
    "........", //
    "~.......", //
    "........", //
    "........", //
    "........", //
];

fn riders_setup(units: Vec<Unit>) -> BattleSetup {
    let mut items = items_for(&units);
    items.items.insert(
        hound_spear(),
        ItemDef::Weapon(WeaponDef {
            kind: WeaponKind::Spear,
            might: 3,
            effective: vec![(UnitTag::Mounted, 2)],
            ..sword("Hound Spear")
        }),
    );
    BattleSetup {
        map: map(&RIVER),
        terrain: Arc::new(riders_terrain()),
        classes: Arc::new(riders_classes()),
        items: Arc::new(items),
        ..setup(units)
    }
}

fn riders(units: Vec<Unit>) -> BattleState {
    start(riders_setup(units))
}

fn set_mount(id: UnitId, on_foot: bool) -> Command {
    Command::SetMount { unit: id, on_foot }
}

fn act_mount(id: UnitId, dest: Pos, action: UnitAction, on_foot: bool) -> Command {
    Command::act(id, dest, action).mount(Some(on_foot))
}

fn the(s: &BattleState, id: UnitId) -> &Unit {
    s.unit(id).unwrap()
}

/// Whether `id` could stop on `pos` now.
fn stops(s: &BattleState, id: UnitId, pos: Pos) -> bool {
    reachable(s.map(), s.terrain(), s.classes(), s.units(), id)
        .unwrap()
        .is_stoppable(pos)
}

/// Ends phases until it is the player's again.
fn next_player_phase(s: &mut BattleState) {
    end(s);
    while s.phase() != Phase::Player {
        end(s);
    }
}

/// The Hound's attack on Tamsin, standing next to her: the forecast.
fn hound_strikes(s: &mut BattleState) -> Forecast {
    let at = the(s, TAMSIN).pos;
    let dest = Pos::new(at.x + 1, at.y);
    end(s);
    let events = act(s, HOUND.0, dest, attack(TAMSIN.0));
    let combat = events.iter().find_map(|e| match e {
        Event::CombatResolved { forecast, .. } => Some(*forecast),
        _ => None,
    });
    combat.unwrap_or_else(|| panic!("{events:?}"))
}

#[test]
fn tamsin_gets_off_before_moving_as_a_foot_soldier_with_mov_5_and_spd_7() {
    let mut s = riders(tamsin_cast());
    let cmd = set_mount(TAMSIN, true);
    assert_eq!(s.check(&cmd), Ok(()));
    let events = s.apply(&cmd).unwrap();
    assert_eq!(
        events,
        [Event::MountChanged {
            unit: TAMSIN,
            on_foot: true
        }]
    );
    let tamsin = the(&s, TAMSIN);
    assert!(tamsin.mount.on_foot && !tamsin.acted, "free: still ready");
    let class = s.classes().get(&tamsin.class).unwrap();
    assert_eq!(tamsin.movement_type(class), FOOT);
    assert_eq!(tamsin.move_points(), 5);
    let card = s.stat_card(tamsin).unwrap();
    assert_eq!((card.stats.mov, card.stats.spd), (5, 7));
    // A foot unit's range with Mov 5: into the water, 5 tiles and no more.
    assert!(stops(&s, TAMSIN, p(5, 0)));
    assert!(!stops(&s, TAMSIN, p(6, 0)));
    assert!(stops(&s, TAMSIN, p(0, 1)), "water, on foot");
    // The Hound's spear isn't ×2 against her any more.
    s.units.iter_mut().find(|u| u.id == HOUND).unwrap().pos = p(3, 0);
    let forecast = hound_strikes(&mut s);
    assert!(!forecast.attacker.effective);
    assert_eq!(forecast.attacker.damage, 3);
}

#[test]
fn on_her_horse_the_spear_is_effective_and_she_moves_as_mounted() {
    let mut s = riders(tamsin_cast());
    assert!(stops(&s, TAMSIN, p(7, 0)), "Mov 7");
    assert!(!stops(&s, TAMSIN, p(0, 1)), "no water on a horse");
    s.units.iter_mut().find(|u| u.id == HOUND).unwrap().pos = p(3, 0);
    let forecast = hound_strikes(&mut s);
    assert!(forecast.attacker.effective);
    assert_eq!(forecast.attacker.damage, 6);
}

#[test]
fn she_rides_then_gets_off_in_her_act_and_still_attacks() {
    let mut units = tamsin_cast();
    units[2].pos = p(7, 0);
    let mut s = riders(units);
    // (6,0) is 6 tiles away: only a horse gets there.
    let cmd = act_mount(TAMSIN, p(6, 0), attack(HOUND.0), true);
    assert_eq!(s.check(&cmd), Ok(()));
    let events = s.apply(&cmd).unwrap();
    let moved = events
        .iter()
        .position(|e| matches!(e, Event::UnitMoved { .. }));
    let changed = events.iter().position(|e| {
        *e == Event::MountChanged {
            unit: TAMSIN,
            on_foot: true,
        }
    });
    let fought = events
        .iter()
        .position(|e| matches!(e, Event::CombatResolved { .. }));
    assert!(moved < changed && changed < fought, "{events:?}");
    assert!(the(&s, TAMSIN).mount.on_foot && the(&s, TAMSIN).acted);
    // The Hound's counter came at a rider on foot: not effective.
    let Some(Event::CombatResolved { forecast, .. }) = fought.map(|i| &events[i]) else {
        panic!("{events:?}");
    };
    assert!(forecast.defender.as_ref().is_some_and(|d| !d.effective));
}

#[test]
fn the_move_is_checked_as_she_started_and_the_action_as_she_ends() {
    let mut units = tamsin_cast();
    units[2].pos = p(7, 0);
    let mut s = riders(units);
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    // On foot she can't reach (6,0), even to get back on there.
    refused(
        &mut s,
        &Command::act(TAMSIN, p(6, 0), UnitAction::Wait),
        CommandError::CannotStop(p(6, 0)),
    );
}

#[test]
fn not_both_before_and_after_moving_in_one_turn() {
    let mut s = riders(tamsin_cast());
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    refused(
        &mut s,
        &act_mount(TAMSIN, p(2, 0), UnitAction::Wait, false),
        CommandError::MountLocked(TAMSIN),
    );
    refused(
        &mut s,
        &set_mount(TAMSIN, false),
        CommandError::MountLocked(TAMSIN),
    );
    // Next turn she may again.
    next_player_phase(&mut s);
    assert_eq!(s.check(&set_mount(TAMSIN, false)), Ok(()));
}

#[test]
fn getting_back_on_follows_the_same_rules_and_never_after_acting() {
    let mut s = riders(tamsin_cast());
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    next_player_phase(&mut s);
    assert!(the(&s, TAMSIN).mount.on_foot, "it lasts");
    assert!(!the(&s, TAMSIN).mount.locked);
    let mut back_on = s.clone();
    let events = back_on.apply(&set_mount(TAMSIN, false)).unwrap();
    assert_eq!(
        events,
        [Event::MountChanged {
            unit: TAMSIN,
            on_foot: false
        }]
    );
    assert_eq!(the(&back_on, TAMSIN).move_points(), 7);
    // After acting: neither.
    act(&mut s, TAMSIN.0, p(1, 0), UnitAction::Wait);
    assert!(the(&s, TAMSIN).mount.locked);
    refused(
        &mut s,
        &set_mount(TAMSIN, false),
        CommandError::AlreadyActed(TAMSIN),
    );
}

#[test]
fn an_act_locks_the_mount_even_if_the_unit_is_ready_again() {
    // Unbroken Stride makes a unit ready again after it acted: it still
    // can't get off. Its rule is `Mount::locked`, set by every `Act`.
    let mut s = riders(tamsin_cast());
    act(&mut s, TAMSIN.0, p(1, 0), UnitAction::Wait);
    s.units.iter_mut().find(|u| u.id == TAMSIN).unwrap().acted = false;
    refused(
        &mut s,
        &set_mount(TAMSIN, true),
        CommandError::MountLocked(TAMSIN),
    );
}

#[test]
fn acting_locks_only_a_riders_mount() {
    let mut s = riders(tamsin_cast());
    act(&mut s, TAMSIN.0, p(1, 0), UnitAction::Wait);
    act(&mut s, 2, p(1, 4), UnitAction::Wait);
    assert!(the(&s, TAMSIN).mount.locked);
    assert!(the(&s, UnitId(2)).mount.is_default(), "no horse: as before");
}

#[test]
fn no_getting_on_in_a_river() {
    let mut s = riders(tamsin_cast());
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    next_player_phase(&mut s);
    // Walking into the water and getting on there: no.
    refused(
        &mut s,
        &act_mount(TAMSIN, p(0, 1), UnitAction::Wait, false),
        CommandError::NoHorseHere(p(0, 1)),
    );
    act(&mut s, TAMSIN.0, p(0, 1), UnitAction::Wait);
    next_player_phase(&mut s);
    // Standing in it, before moving: no.
    refused(
        &mut s,
        &set_mount(TAMSIN, false),
        CommandError::NoHorseHere(p(0, 1)),
    );
    // Getting on next to it: yes.
    assert_eq!(
        s.check(&act_mount(TAMSIN, p(1, 0), UnitAction::Wait, false)),
        Ok(())
    );
}

#[test]
fn a_rider_put_in_a_river_may_get_off_there() {
    // Only getting on looks at the tile: a rider standing where a horse
    // can't (put there by the map) may still get off.
    let mut units = tamsin_cast();
    units[0].pos = p(0, 1);
    let s = riders(units);
    assert_eq!(s.check(&set_mount(TAMSIN, true)), Ok(()));
    assert_eq!(
        s.check(&act_mount(TAMSIN, p(0, 1), UnitAction::Wait, true)),
        Ok(())
    );
}

#[test]
fn the_refusals_say_why() {
    let said = |e: CommandError| e.to_string();
    assert_eq!(said(CommandError::NotARider(TAMSIN)), "unit 1 has no horse");
    assert_eq!(
        said(CommandError::MountLocked(TAMSIN)),
        "unit 1 can't get off or on again this turn"
    );
    assert_eq!(
        said(CommandError::NoMountChange(TAMSIN)),
        "unit 1 is already so"
    );
    assert_eq!(
        said(CommandError::NoHorseHere(p(0, 1))),
        "a horse can't stand at (0, 1)"
    );
}

#[test]
fn other_refusals() {
    let mut s = riders(tamsin_cast());
    refused(
        &mut s,
        &set_mount(TAMSIN, false),
        CommandError::NoMountChange(TAMSIN),
    );
    refused(
        &mut s,
        &set_mount(UnitId(2), true),
        CommandError::NotARider(UnitId(2)),
    );
    refused(
        &mut s,
        &act_mount(UnitId(2), p(1, 4), UnitAction::Wait, true),
        CommandError::NotARider(UnitId(2)),
    );
    refused(
        &mut s,
        &set_mount(HOUND, true),
        CommandError::NotItsPhase {
            unit: HOUND,
            phase: Phase::Player,
        },
    );
}

#[test]
fn an_iron_rider_on_foot_moves_as_armored_with_mov_4_keeping_armored() {
    let mut units = tamsin_cast();
    units[0] = Unit {
        is_lord: true,
        ..rider(1, "iron_rider", Faction::Player, p(0, 0), 6)
    };
    let mut s = riders(units);
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    let iron = the(&s, TAMSIN);
    let class = s.classes().get(&iron.class).unwrap();
    assert_eq!(iron.movement_type(class), ARMORED);
    assert_eq!(iron.move_points(), 4);
    assert_eq!(iron.tags(class), UnitTags::from_tags(&[UnitTag::Armored]));
    assert!(stops(&s, TAMSIN, p(4, 0)) && !stops(&s, TAMSIN, p(5, 0)));
    assert!(!stops(&s, TAMSIN, p(0, 1)), "armored: no water");
}

#[test]
fn enemy_riders_never_change_and_the_ai_never_asks() {
    let mut units = tamsin_cast();
    units[2] = carrying(
        rider(3, "rider", Faction::Enemy, p(7, 4), 7),
        &[hound_spear()],
    );
    let mut s = riders(units);
    end(&mut s);
    refused(
        &mut s,
        &set_mount(HOUND, true),
        CommandError::PlayerOnly(HOUND),
    );
    refused(
        &mut s,
        &act_mount(HOUND, p(6, 4), UnitAction::Wait, true),
        CommandError::PlayerOnly(HOUND),
    );
    while s.phase() == Phase::Enemy {
        let cmd = crate::next_command(&s, &crate::AiWeights::STARTING).unwrap_or(Command::EndPhase);
        assert!(
            !matches!(
                cmd,
                Command::SetMount { .. } | Command::Act { mount: Some(_), .. }
            ),
            "{cmd:?}"
        );
        s.apply(&cmd).unwrap();
    }
    assert!(!the(&s, HOUND).mount.on_foot);
}

#[test]
fn every_battle_starts_mounted() {
    let mut units = tamsin_cast();
    units[0].mount.on_foot = true;
    units[0].mount.locked = true;
    let s = riders(units);
    assert!(!the(&s, TAMSIN).mount.on_foot && !the(&s, TAMSIN).mount.locked);
}

#[test]
fn the_ai_and_the_danger_zone_see_a_rider_on_foot_as_a_foot_unit() {
    let mut s = riders(tamsin_cast());
    // As the player sees it, and as the AI does.
    let zones = |s: &BattleState| {
        let ranges = |u: &Unit| s.threat_ranges(u);
        let (map, terrain, classes, units) = (s.map(), s.terrain(), s.classes(), s.units());
        [
            danger_zone(map, terrain, classes, units, Faction::Enemy, ranges).unwrap(),
            ai_danger_zone(map, terrain, classes, units, Faction::Enemy, ranges).unwrap(),
        ]
    };
    for mounted in zones(&s) {
        assert!(mounted.contains(p(7, 1)));
    }
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    for walking in zones(&s) {
        assert!(!walking.contains(p(7, 1)) && walking.contains(p(5, 1)));
    }
}

#[test]
fn actions_at_offers_dismount_and_mount_exactly_when_accepted() {
    use ActionKind::{Dismount, Mount};
    let mut s = riders(tamsin_cast());
    let mut states = vec![s.clone()];
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    states.push(s.clone());
    next_player_phase(&mut s);
    states.push(s.clone());
    act(&mut s, TAMSIN.0, p(0, 1), UnitAction::Wait);
    next_player_phase(&mut s);
    states.push(s.clone());
    end(&mut s);
    states.push(s);
    for s in &states {
        for u in s.units() {
            let reach = reachable(s.map(), s.terrain(), s.classes(), s.units(), u.id).unwrap();
            for dest in reach.stoppable().iter() {
                let kinds = s.actions_at(u.id, dest);
                for (kind, on_foot) in [(Dismount, true), (Mount, false)] {
                    let cmd = if dest == u.pos {
                        set_mount(u.id, on_foot)
                    } else {
                        act_mount(u.id, dest, UnitAction::Wait, on_foot)
                    };
                    assert_eq!(
                        kinds.contains(&kind),
                        s.check(&cmd).is_ok(),
                        "unit {} at {dest:?}, {kind:?}",
                        u.id.0
                    );
                }
            }
        }
    }
}

#[test]
fn the_bots_never_change() {
    let s = riders(tamsin_cast());
    let commands = legal_commands(&s);
    assert!(s.check(&set_mount(TAMSIN, true)).is_ok());
    assert!(!commands.iter().any(|c| matches!(
        c,
        Command::SetMount { .. } | Command::Act { mount: Some(_), .. }
    )));
}

#[test]
fn a_mount_kind_needs_a_command_not_an_action() {
    assert_eq!(ActionKind::Dismount.action(), None);
    assert_eq!(ActionKind::Mount.action(), None);
}

#[test]
fn a_rider_on_foot_survives_a_save() {
    let mut s = riders(tamsin_cast());
    s.apply(&set_mount(TAMSIN, true)).unwrap();
    let text = ron::to_string(&s).unwrap();
    let mut loaded: BattleState = ron::from_str(&text).unwrap();
    loaded.restore_tables(&crate::GameTables {
        terrain: Arc::new(riders_terrain()),
        classes: Arc::new(riders_classes()),
        items: Arc::clone(&s.tables.items),
        spells: Arc::new(spells()),
        skills: Arc::new(skills()),
        arts: Arc::new(test_arts()),
        supports: Arc::default(),
    });
    assert_eq!(loaded, s);
    assert!(the(&loaded, TAMSIN).mount.on_foot && the(&loaded, TAMSIN).mount.locked);
    refused(
        &mut loaded,
        &set_mount(TAMSIN, false),
        CommandError::MountLocked(TAMSIN),
    );
}

#[test]
fn the_commands_and_event_round_trip_and_older_acts_still_load() {
    for cmd in [
        set_mount(TAMSIN, true),
        act_mount(TAMSIN, p(1, 0), UnitAction::Wait, false),
    ] {
        let text = ron::to_string(&cmd).unwrap();
        assert_eq!(ron::from_str::<Command>(&text).unwrap(), cmd);
    }
    let event = Event::MountChanged {
        unit: TAMSIN,
        on_foot: true,
    };
    let text = ron::to_string(&event).unwrap();
    assert_eq!(ron::from_str::<Event>(&text).unwrap(), event);
    // A play record written before 0334 has no `mount`.
    let old = "Act(unit:(1),dest:(x:1,y:0),action:Wait)";
    assert_eq!(
        ron::from_str::<Command>(old).unwrap(),
        Command::act(TAMSIN, p(1, 0), UnitAction::Wait)
    );
    let plain = Command::act(TAMSIN, p(1, 0), UnitAction::Wait);
    assert!(!ron::to_string(&plain).unwrap().contains("mount"));
}

#[test]
fn a_rewind_past_the_change_puts_her_back_on() {
    let (s, _) = BattleState::new(riders_setup(tamsin_cast()));
    let mut history = crate::history::BattleHistory::new(s.clone());
    let mut now = s.clone();
    let cmd = set_mount(TAMSIN, true);
    now.apply(&cmd).unwrap();
    history.push(cmd);
    assert!(history.state_at(1).unit(TAMSIN).unwrap().mount.on_foot);
    let back = history.rewind_to(0).unwrap();
    assert_eq!(back, s);
    assert!(!back.unit(TAMSIN).unwrap().mount.on_foot);
}

proptest! {
    /// Getting off on one turn and back on the next leaves the unit as it
    /// was, whatever its Mov and Spd.
    #[test]
    fn off_then_back_on_leaves_her_as_she_was(mov in 0..15i32, spd in 0..30i32) {
        let mut units = tamsin_cast();
        units[0].stats.mov = mov;
        units[0].stats.spd = spd;
        let mut s = riders(units);
        let before = the(&s, TAMSIN).clone();
        s.apply(&set_mount(TAMSIN, true)).unwrap();
        let walking = the(&s, TAMSIN).mount_stats();
        prop_assert_eq!(walking.mov, (mov - 2).max(0));
        prop_assert_eq!(walking.spd, spd + 2);
        next_player_phase(&mut s);
        s.apply(&set_mount(TAMSIN, false)).unwrap();
        next_player_phase(&mut s);
        prop_assert_eq!(the(&s, TAMSIN), &before);
    }

    /// A refused change, of any unit at any time, changes nothing.
    #[test]
    fn a_refused_change_changes_nothing(
        id in 1..5u32,
        on_foot in any::<bool>(),
        ends in 0..4usize,
        x in 0..8i32,
        y in 0..5i32,
    ) {
        let mut s = riders(tamsin_cast());
        for _ in 0..ends {
            end(&mut s);
        }
        for cmd in [
            set_mount(UnitId(id), on_foot),
            act_mount(UnitId(id), p(x, y), UnitAction::Wait, on_foot),
        ] {
            let before = s.clone();
            let mut tried = s.clone();
            if let Err(e) = tried.apply(&cmd) {
                prop_assert_eq!(tried, before.clone());
                prop_assert_eq!(s.check(&cmd), Err(e));
            }
        }
    }
}
