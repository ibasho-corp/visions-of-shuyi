//! Powder kegs (ticket 1443, `magic.md`, *Powder kegs*): lighting the fuse
//! with an attack spell, the fuse's count, the cross blast and the chain.
//! The kegs' numbers are the design's: 2 tiles each way, 10 damage, 3 enemy
//! actions.

use super::*;
use crate::keg::Keg;

/// Five rows of plain.
const FIELD: [&str; 5] = [
    "........", //
    "........", //
    "........", //
    "........", //
    "........", //
];

/// The keg most tests use.
const K: Pos = Pos { x: 4, y: 2 };

/// `rows` with kegs on `tiles`, in that order, each with `fuse`.
fn kegged(rows: &[&str], tiles: &[Pos], fuse: Option<u8>) -> BattleMap {
    let mut map = map(rows);
    map.kegs = (tiles.iter().zip(0..))
        .map(|(&pos, id)| Keg { id, pos, fuse })
        .collect();
    map
}

fn field(map: BattleMap, units: Vec<Unit>) -> BattleState {
    start(BattleSetup {
        map,
        ..setup(units)
    })
}

/// A unit knowing `fire`, `frost`, `force`, `bolt` and `heal`.
fn mage(id: u32, faction: Faction, pos: Pos) -> Unit {
    Unit {
        learned: ["fire", "frost", "force", "bolt", "heal"]
            .iter()
            .map(|s| SpellId::new(s))
            .collect(),
        ..unit(id, faction, pos)
    }
}

/// With `hp` HP (and as many max).
fn tough(mut u: Unit, hp: StatValue) -> Unit {
    u.stats.hp = hp;
    u.hp = hp;
    u
}

/// Player lord 1, a mage at (0,0), and enemy 3 at (7,4), out of every
/// blast here.
fn far_apart() -> Vec<Unit> {
    vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(0, 0))
        },
        unit(3, Faction::Enemy, p(7, 4)),
    ]
}

fn at_keg(spell: &str, pos: Pos, active: Option<&str>) -> UnitAction {
    UnitAction::Cast {
        spell: SpellId::new(spell),
        target: CastTarget::Keg(pos),
        active: active.map(SkillId::new),
    }
}

/// Unit `id` casts `spell` at the keg on `pos` from where it stands: every
/// event.
fn cast_at(s: &mut BattleState, id: u32, spell: &str, pos: Pos) -> Vec<Event> {
    let at = s.unit(UnitId(id)).unwrap().pos;
    act(s, id, at, at_keg(spell, pos, None))
}

/// Ends the Player phase, then enemy 3 waits where it stands: with one
/// action left on a fuse, the keg goes off. Every event of the wait.
fn enemy_waits(s: &mut BattleState) -> Vec<Event> {
    end(s);
    let at = s.unit(UnitId(3)).unwrap().pos;
    act(s, 3, at, UnitAction::Wait)
}

fn blew(events: &[Event]) -> Vec<(Pos, Vec<Pos>)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::KegBlew { pos, tiles } => Some((*pos, tiles.clone())),
            _ => None,
        })
        .collect()
}

fn fuses(events: &[Event]) -> Vec<u8> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::KegFuse { left, .. } => Some(*left),
            _ => None,
        })
        .collect()
}

fn kegs_at(s: &BattleState) -> Vec<Pos> {
    s.kegs().iter().map(|k| k.pos).collect()
}

fn hurt(unit: u32, pos: Pos, amount: StatValue) -> Event {
    Event::KegDamage {
        unit: UnitId(unit),
        pos,
        amount,
    }
}

// ---- Lighting it -------------------------------------------------------------

#[test]
fn an_attack_spell_cast_at_a_keg_lights_its_fuse() {
    let mut units = far_apart();
    units[0].pos = p(1, 0);
    units[0].loadout.equipped = Some(Equipped::Spell(SpellId::new("force")));
    let mut s = field(kegged(&FIELD, &[K], None), units);
    let events = act(&mut s, 1, p(3, 1), at_keg("frost", K, None));
    assert_eq!(
        events[1..],
        [
            Event::Equipped {
                unit: UnitId(1),
                equipped: Equipped::Spell(SpellId::new("frost")),
            },
            Event::SpellCast {
                unit: UnitId(1),
                spell: SpellId::new("frost"),
                target: CastTarget::Keg(K),
            },
            Event::KegLit { pos: K, fuse: 3 },
            Event::SpellUsesChanged {
                unit: UnitId(1),
                spell: SpellId::new("frost"),
                uses_left: 9,
            },
            Event::UnitActed { unit: UnitId(1) },
        ]
    );
    assert!(matches!(events[0], Event::UnitMoved { .. }), "{events:?}");
    assert_eq!(s.kegs()[0].fuse, Some(3));
    assert_eq!(
        s.unit(UnitId(1)).unwrap().loadout.equipped,
        Some(Equipped::Spell(SpellId::new("frost")))
    );
}

#[test]
fn no_attack_spell_sets_a_keg_off_at_once() {
    for spell in ["fire", "frost", "force", "bolt"] {
        let mut units = far_apart();
        units[0].pos = p(2, 2);
        let mut s = field(kegged(&FIELD, &[K], None), units);
        let events = cast_at(&mut s, 1, spell, K);
        assert!(events.contains(&Event::KegLit { pos: K, fuse: 3 }));
        assert_eq!(blew(&events), [], "{spell}");
        assert_eq!(s.kegs()[0].fuse, Some(3), "{spell}");
        assert_eq!(s.unit(UnitId(1)).unwrap().hp, 10, "{spell}");
        // Nor when it is lit already: the cast changes nothing on it.
        next_turn_for(&mut s);
        let events = cast_at(&mut s, 1, spell, K);
        assert!(!events.iter().any(|e| matches!(e, Event::KegLit { .. })));
        assert_eq!(blew(&events), [], "{spell}");
        assert_eq!(s.kegs()[0].fuse, Some(3), "{spell}");
    }
}

/// Ends phases until the Player phase of the next turn, nobody acting.
fn next_turn_for(s: &mut BattleState) {
    end(s);
    while s.phase() != Phase::Player {
        end(s);
    }
}

#[test]
fn lighting_a_keg_gives_no_experience() {
    let mut units = far_apart();
    units[0].pos = p(2, 2);
    let mut s = start(BattleSetup {
        map: kegged(&FIELD, &[K], None),
        classes: Arc::new(leveling(classes())),
        ..setup(units)
    });
    let events = cast_at(&mut s, 1, "fire", K);
    assert!(!events.iter().any(|e| matches!(
        e,
        Event::ExpGained { .. } | Event::ClassPointsGained { .. } | Event::WeaponExpGained { .. }
    )));
}

#[test]
fn casts_at_a_keg_are_refused_as_a_whole() {
    let mut units = far_apart();
    units[0].pos = p(1, 0);
    units[0].class = skill_class("overcast");
    let mut s = field(kegged(&FIELD, &[K], None), units);
    let at = p(3, 1);
    let mut bad = |dest, action, err| refused_act(&mut s, 1, dest, action, err);
    bad(
        at,
        at_keg("fire", p(3, 2), None),
        CommandError::NoKeg(p(3, 2)),
    );
    bad(
        at,
        at_keg("heal", K, None),
        CommandError::NotAttackSpell(SpellId::new("heal")),
    );
    bad(
        p(1, 1),
        at_keg("fire", K, None),
        CommandError::KegOutOfRange {
            pos: K,
            distance: 4,
        },
    );
    bad(
        at,
        at_keg("oath", K, None),
        CommandError::SpellNotKnown {
            unit: UnitId(1),
            spell: SpellId::new("oath"),
        },
    );
    // No active rides on it.
    bad(
        at,
        at_keg("fire", K, Some("overcast")),
        CommandError::WrongSkillKind(SkillId::new("overcast")),
    );
    s.units[0].spells.uses_left.insert(SpellId::new("fire"), 0);
    refused_act(
        &mut s,
        1,
        at,
        at_keg("fire", K, None),
        CommandError::NoUsesLeft {
            unit: UnitId(1),
            spell: SpellId::new("fire"),
        },
    );
}

#[test]
fn a_command_errors_message_names_the_keg() {
    assert_eq!(CommandError::NoKeg(p(3, 4)).to_string(), "no keg at (3, 4)");
    assert_eq!(
        CommandError::KegOutOfRange {
            pos: p(3, 4),
            distance: 3
        }
        .to_string(),
        "the keg at (3, 4) is out of range (3 tiles)"
    );
}

#[test]
fn legal_commands_lists_the_casts_at_kegs_in_range() {
    let mut units = far_apart();
    units[0].pos = p(2, 2);
    let s = field(kegged(&FIELD, &[p(0, 4), K], None), units);
    let mut spells = BTreeSet::new();
    for command in legal_commands(&s) {
        let Command::Act {
            dest,
            action:
                UnitAction::Cast {
                    spell,
                    target: CastTarget::Keg(pos),
                    ..
                },
            ..
        } = command
        else {
            continue;
        };
        assert!((1..=2).contains(&Pos::manhattan(dest, pos)), "{dest:?}");
        spells.insert((pos, spell.0));
    }
    let casts = |pos| ["bolt", "fire", "force", "frost"].map(|s| (pos, s.to_owned()));
    assert_eq!(spells, casts(K).into_iter().chain(casts(p(0, 4))).collect());
}

// ---- The fuse ----------------------------------------------------------------

#[test]
fn a_fuse_counts_enemy_actions() {
    // The keg at (4,2) is the second of the map's: an unlit one waits at
    // (0,4). The player's own actions don't count, each enemy action after
    // does: the third blows it, in that action.
    let units = vec![
        Unit {
            is_lord: true,
            ..mage(1, Faction::Player, p(3, 1))
        },
        unit(2, Faction::Player, p(0, 0)),
        unit(5, Faction::Enemy, p(7, 0)),
        unit(6, Faction::Enemy, p(7, 1)),
        tough(unit(7, Faction::Enemy, p(4, 4)), 30),
    ];
    let mut s = field(kegged(&FIELD, &[p(0, 4), K], None), units);
    cast_at(&mut s, 1, "fire", K);
    let waited = act(&mut s, 2, p(0, 0), UnitAction::Wait);
    assert_eq!(fuses(&waited), [0u8; 0]);
    end(&mut s);
    assert_eq!(fuses(&act(&mut s, 5, p(7, 0), UnitAction::Wait)), [2]);
    assert_eq!(fuses(&act(&mut s, 6, p(7, 1), UnitAction::Wait)), [1]);
    assert_eq!(s.kegs()[1].fuse, Some(1));
    let third = act(&mut s, 7, p(4, 4), UnitAction::Wait);
    assert_eq!(fuses(&third), [0]);
    assert_eq!(blew(&third).len(), 1);
    // In the action, before it ends: enemy 7 stood in it.
    let blast = third
        .iter()
        .position(|e| matches!(e, Event::KegBlew { .. }));
    let acted = third
        .iter()
        .position(|e| *e == Event::UnitActed { unit: UnitId(7) });
    assert!(blast < acted, "{third:?}");
    assert_eq!(s.unit(UnitId(7)).unwrap().hp, 20);
    assert_eq!(kegs_at(&s), [p(0, 4)]);
    assert_eq!(s.kegs()[0].fuse, None);
}

#[test]
fn the_enemy_action_that_lights_a_keg_burns_no_fuse_for_it() {
    let units = vec![
        lord(1, p(0, 0)),
        tough(mage(2, Faction::Enemy, p(6, 2)), 30),
        tough(mage(3, Faction::Enemy, p(4, 4)), 30),
    ];
    let mut s = field(kegged(&FIELD, &[K, p(0, 4)], None), units);
    end(&mut s);
    assert_eq!(fuses(&cast_at(&mut s, 2, "frost", K)), [0u8; 0]);
    assert_eq!(s.kegs()[0].fuse, Some(3));
    // Lit already: another cast doesn't light it anew, and burns it as any
    // enemy action does.
    let again = cast_at(&mut s, 3, "fire", K);
    assert!(!again.iter().any(|e| matches!(e, Event::KegLit { .. })));
    assert_eq!(fuses(&again), [2]);
    assert_eq!(s.kegs()[1].fuse, None);
}

// ---- The blast ---------------------------------------------------------------

#[test]
fn a_kegs_blast_is_a_cross_that_stops_at_walls() {
    // The keg at (2,2) under a wall: its arms reach 2 tiles right, down and
    // left, none up. Player 2 at (4,2) and enemy 5 at (2,3) are in it,
    // player 4 at (3,3) isn't.
    let rows = ["........", "..#.....", "........", "........", "........"];
    let at = p(2, 2);
    let mut units = far_apart();
    units.push(tough(unit(2, Faction::Player, p(4, 2)), 30));
    units.push(tough(unit(5, Faction::Enemy, p(2, 3)), 12));
    units.push(unit(4, Faction::Player, p(3, 3)));
    let mut s = field(kegged(&rows, &[at], Some(1)), units);
    let events = enemy_waits(&mut s);
    let cross = vec![at, p(3, 2), p(4, 2), p(2, 3), p(2, 4), p(1, 2), p(0, 2)];
    assert_eq!(blew(&events), [(at, cross)]);
    assert!(events.contains(&hurt(2, p(4, 2), 10)));
    assert!(events.contains(&hurt(5, p(2, 3), 10)));
    let hp = |id| s.unit(UnitId(id)).unwrap().hp;
    assert_eq!([hp(1), hp(2), hp(3), hp(4), hp(5)], [10, 20, 10, 10, 2]);
    assert_eq!(s.kegs(), []);
    // An arm ends at the map's edge, and before a wall even with open
    // tiles past it.
    assert_eq!(
        s.blast_tiles(p(0, 0)),
        [p(0, 0), p(1, 0), p(2, 0), p(0, 1), p(0, 2)]
    );
    assert_eq!(
        s.blast_tiles(p(2, 0)),
        [p(2, 0), p(3, 0), p(4, 0), p(1, 0), p(0, 0)]
    );
}

#[test]
fn a_kegs_numbers_are_the_terrain_tables() {
    let mut units = far_apart();
    units.push(unit(2, Faction::Player, p(3, 2)));
    let mut terrain = terrain();
    terrain.kegs = crate::keg::KegRules {
        reach: 1,
        damage: 4,
        fuse: 1,
    };
    units[0].pos = p(4, 0);
    let mut s = start(BattleSetup {
        map: kegged(&FIELD, &[K], None),
        terrain: Arc::new(terrain),
        ..setup(units)
    });
    let lit = cast_at(&mut s, 1, "fire", K);
    assert!(lit.contains(&Event::KegLit { pos: K, fuse: 1 }));
    let events = enemy_waits(&mut s);
    let cross = vec![K, p(5, 2), p(4, 3), p(3, 2), p(4, 1)];
    assert_eq!(blew(&events), [(K, cross)]);
    assert!(events.contains(&hurt(2, p(3, 2), 4)));
}

#[test]
fn a_blast_leaves_the_ground_as_it_was() {
    // Forest, water and plain in the cross: all stay.
    let rows = ["........", "....~...", "..ff.f..", "....f...", "........"];
    let mut s = field(kegged(&rows, &[K], Some(1)), far_apart());
    let before = s.map().tiles.clone();
    assert_eq!(before.get(p(3, 2)), Some(&FOREST));
    let events = enemy_waits(&mut s);
    assert_eq!(blew(&events)[0].1.len(), 9, "water stops no arm");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, Event::TerrainChanged { .. }))
    );
    assert_eq!(s.map().tiles, before);
}

#[test]
fn a_blast_sets_off_kegs_in_it() {
    // (2,2) reaches (4,2) and stops there; (4,2) reaches (6,2); (6,2)
    // reaches player 2 at (7,2), out of the first two's reach. Only the
    // first was lit.
    let mut units = far_apart();
    units.push(unit(2, Faction::Player, p(7, 2)));
    let mut map = kegged(&FIELD, &[p(2, 2), K, p(6, 2)], None);
    map.kegs[0].fuse = Some(1);
    let mut s = field(map, units);
    let events = enemy_waits(&mut s);
    let blasts: Vec<Pos> = blew(&events).into_iter().map(|(at, _)| at).collect();
    assert_eq!(blasts, [p(2, 2), K, p(6, 2)]);
    assert_eq!(blew(&events)[0].1[..3], [p(2, 2), p(3, 2), K]);
    assert_eq!(s.kegs(), []);
    // Player 2 fell to the third blast: it left the map.
    assert!(events.contains(&hurt(2, p(7, 2), 10)));
    assert!(events.contains(&Event::UnitFell { unit: UnitId(2) }));
    assert!(s.unit(UnitId(2)).is_none());
}

#[test]
fn a_unit_one_blast_felled_takes_nothing_from_the_next() {
    // Player 2 at (3,2) is in the blasts of both (4,2) and (5,2).
    let mut units = far_apart();
    units.push(tough(unit(2, Faction::Player, p(3, 2)), 10));
    let mut s = field(kegged(&FIELD, &[K, p(5, 2)], Some(1)), units);
    let events = enemy_waits(&mut s);
    assert!(blew(&events).iter().all(|(_, t)| t.contains(&p(3, 2))));
    let hits = events
        .iter()
        .filter(|e| matches!(e, Event::KegDamage { unit, .. } if *unit == UnitId(2)));
    assert_eq!(hits.collect::<Vec<_>>(), [&hurt(2, p(3, 2), 10)]);
}

#[test]
fn a_blast_can_fell_the_unit_whose_action_set_it_off() {
    let mut units = far_apart();
    units[1].pos = p(4, 3);
    units.push(unit(5, Faction::Enemy, p(7, 0)));
    let mut s = field(kegged(&FIELD, &[K], Some(1)), units);
    let events = enemy_waits(&mut s);
    assert!(events.contains(&Event::UnitFell { unit: UnitId(3) }));
    assert!(!events.contains(&Event::UnitActed { unit: UnitId(3) }));
}

// ---- The AI ------------------------------------------------------------------

#[test]
fn the_ai_keeps_out_of_a_lit_kegs_blast() {
    // Enemy 3 would attack the lord from the forest at (4,1), in the lit
    // keg's cross; it can reach no other tile next to it, so it waits out
    // of the cross.
    let rows = ["........", "....f...", "........", "........", "........"];
    let units = vec![lord(1, p(3, 1)), armed(unit(3, Faction::Enemy, p(6, 1)), 1)];
    let mut s = field(kegged(&rows, &[K], Some(2)), units);
    end(&mut s);
    let next = crate::next_command(&s, &crate::AiWeights::default());
    let Some(Command::Act { dest, .. }) = next else {
        panic!("enemy 3 acts: {next:?}");
    };
    assert!(!s.blast_area().contains(&dest), "{dest:?}");
    let cross = [
        K,
        p(5, 2),
        p(6, 2),
        p(4, 3),
        p(4, 4),
        p(3, 2),
        p(2, 2),
        p(4, 1),
        p(4, 0),
    ];
    assert_eq!(s.blast_area(), cross.into_iter().collect());
}

// ---- Properties ---------------------------------------------------------

/// Random legal commands on a map with three kegs, by index.
fn random_play(choices: &[u16]) -> (Vec<Event>, BattleState) {
    let rows = ["..f~~...", ".ff~s...", "...~s...", "..f.....", "........"];
    let units = vec![
        Unit {
            is_lord: true,
            ..tough(mage(1, Faction::Player, p(0, 2)), 99)
        },
        tough(mage(2, Faction::Enemy, p(7, 2)), 60),
        unit(3, Faction::Enemy, p(6, 4)),
        unit(4, Faction::Player, p(1, 4)),
    ];
    let map = kegged(&rows, &[p(2, 2), p(1, 0), p(5, 3)], None);
    let mut s = field(map, units);
    let mut log = Vec::new();
    for &choice in choices {
        let legal = legal_commands(&s);
        let Some(cmd) = legal.get(usize::from(choice) % legal.len().max(1)) else {
            break;
        };
        log.extend(s.apply(cmd).unwrap());
    }
    (log, s)
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 32,
        ..ProptestConfig::with_cases(32)
    })]

    #[test]
    fn a_replay_gives_the_same_events_and_kegs_stay_apart_on_the_map(
        choices in prop::collection::vec(any::<u16>(), 0..30),
    ) {
        let (first, a) = random_play(&choices);
        let (second, b) = random_play(&choices);
        prop_assert_eq!(first, second);
        prop_assert_eq!(&a, &b);
        let tiles: BTreeSet<Pos> = kegs_at(&a).into_iter().collect();
        prop_assert_eq!(tiles.len(), a.kegs().len());
        for keg in a.kegs() {
            prop_assert!(a.map().tiles.in_bounds(keg.pos));
            prop_assert!(!a.units().iter().any(|u| u.pos == keg.pos));
            prop_assert_ne!(keg.fuse, Some(0));
        }
    }
}
