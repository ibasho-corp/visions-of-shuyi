//! Powder kegs (ticket 1443, `magic.md`, *Powder kegs*): the cross blast,
//! the chain, what the blast does to tiles, the fuse, Fire, and the kick.
//! The rules and spells are the element tests' ([`super::elements`]):
//! `fire` and `frost` from 2 tiles away, never countered. The kegs' numbers
//! are the design's: 2 tiles each way, 10 damage, 3 enemy actions, sliding
//! over frozen tiles.

use super::elements::{FIELD, T, emap, field, mage, state, tile, tough, with};
use super::*;
use crate::element::tests::{BURNING, sid};
use crate::map::Keg;

/// `map` with kegs on `tiles`, in that order, unlit.
fn kegged(mut map: BattleMap, tiles: &[Pos]) -> BattleMap {
    map.kegs = (tiles.iter().zip(0..))
        .map(|(&pos, id)| Keg {
            id,
            pos,
            fuse: None,
        })
        .collect();
    map
}

/// Player mage 1 (the lord) at `at`, an enemy far away at (7,4).
fn mage_at(at: Pos) -> Vec<Unit> {
    vec![
        Unit {
            is_lord: true,
            ..tough(mage(1, Faction::Player, at), 30)
        },
        unit(9, Faction::Enemy, p(7, 4)),
    ]
}

/// Unit `id` casts `spell` on tile `pos` from where it stands: every event.
fn cast_at(s: &mut BattleState, id: u32, spell: &str, pos: Pos) -> Vec<Event> {
    let at = s.unit(UnitId(id)).unwrap().pos;
    let action = UnitAction::Cast {
        spell: SpellId::new(spell),
        target: CastTarget::Tile(pos),
        active: None,
    };
    act(s, id, at, action)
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

fn kegs_at(s: &BattleState) -> Vec<Pos> {
    s.kegs().iter().map(|k| k.pos).collect()
}

fn kick(keg: Pos) -> UnitAction {
    UnitAction::Kick { keg }
}

// ---- The blast ---------------------------------------------------------------

#[test]
fn a_kegs_blast_is_a_cross_that_stops_at_walls() {
    // The keg at (2,2) under a wall: its arms reach 2 tiles right, down and
    // left, none up. Enemy 3 at (4,2) is in it, enemy 4 at (3,3) isn't.
    let rows = ["........", "..#.....", "........", "........", "........"];
    let mut units = mage_at(p(1, 3));
    units.push(tough(unit(3, Faction::Enemy, p(4, 2)), 30));
    units.push(unit(4, Faction::Enemy, p(3, 3)));
    let mut s = field(kegged(emap(&rows), &[T]), units);
    let events = cast_at(&mut s, 1, "fire", T);
    let cross = vec![T, p(3, 2), p(4, 2), p(2, 3), p(2, 4), p(1, 2), p(0, 2)];
    assert_eq!(blew(&events), [(T, cross)]);
    assert!(events.contains(&Event::ElementDamage {
        unit: UnitId(3),
        pos: p(4, 2),
        amount: 10,
    }));
    assert_eq!(s.unit(UnitId(3)).unwrap().hp, 20);
    assert_eq!(s.unit(UnitId(4)).unwrap().hp, 10);
    assert_eq!(s.kegs(), []);
    // The blast ends at the map's edge, and on a wall even past an open
    // tile; the mage's tile wasn't in it.
    assert_eq!(s.unit(UnitId(1)).unwrap().hp, 30);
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
fn a_blast_sets_off_kegs_in_it() {
    // (2,2) reaches (4,2) and stops there; (4,2) reaches (6,2); (6,2)
    // reaches enemy 3 at (7,2), out of the first two's reach.
    let units = {
        let mut u = mage_at(p(1, 1));
        u.push(unit(3, Faction::Enemy, p(7, 2)));
        u
    };
    let mut s = field(kegged(emap(&FIELD), &[T, p(4, 2), p(6, 2)]), units);
    let events = cast_at(&mut s, 1, "fire", T);
    let blasts: Vec<Pos> = blew(&events).into_iter().map(|(at, _)| at).collect();
    assert_eq!(blasts, [T, p(4, 2), p(6, 2)]);
    assert_eq!(blew(&events)[0].1[..3], [T, p(3, 2), p(4, 2)]);
    assert_eq!(s.kegs(), []);
    // Enemy 3 fell to the third blast: it left the map.
    assert!(s.unit(UnitId(3)).is_none());
    assert!(events.contains(&Event::UnitFell { unit: UnitId(3) }));
}

#[test]
fn a_blast_spills_oil_and_burns_forest() {
    // Forest at (3,2) burns (and the oil feeds it a round longer), the
    // open ground gets oil, the ice at (2,3) cracks back into water.
    let rows = ["........", "........", "...f....", "..i.....", "........"];
    let mut s = field(kegged(emap(&rows), &[T]), mage_at(p(1, 1)));
    cast_at(&mut s, 1, "fire", T);
    assert_eq!(tile(&s, p(3, 2)), BURNING);
    assert!(s.burning().iter().any(|b| b.pos == p(3, 2)));
    for oiled in [T, p(4, 2), p(1, 2), p(0, 2), p(2, 1), p(2, 0), p(2, 4)] {
        assert_eq!(state(&s, oiled), Some(sid("oily")), "{oiled:?}");
    }
    assert_eq!(tile(&s, p(2, 3)), WATER);
    // Out of the cross, nothing changed.
    assert_eq!(state(&s, p(3, 3)), None);
}

// ---- The fuse ----------------------------------------------------------------

#[test]
fn a_fuse_counts_enemy_actions() {
    // Frost lights the keg at (4,2) (the second of the map's: an unlit
    // one waits at (0,4)); the player's own actions don't count, each
    // enemy action after does: the third blows it, in that action.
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
    let mut s = field(kegged(emap(&FIELD), &[p(0, 4), p(4, 2)]), units);
    let lit = cast_at(&mut s, 1, "frost", p(4, 2));
    assert!(lit.contains(&Event::KegLit {
        pos: p(4, 2),
        fuse: 3,
    }));
    let waited = act(&mut s, 2, p(0, 0), UnitAction::Wait);
    assert!(!waited.iter().any(|e| matches!(e, Event::KegFuse { .. })));
    end(&mut s);
    let fuse = |events: &[Event]| -> Vec<u8> {
        events
            .iter()
            .filter_map(|e| match e {
                Event::KegFuse { left, .. } => Some(*left),
                _ => None,
            })
            .collect()
    };
    assert_eq!(fuse(&act(&mut s, 5, p(7, 0), UnitAction::Wait)), [2]);
    assert_eq!(fuse(&act(&mut s, 6, p(7, 1), UnitAction::Wait)), [1]);
    assert_eq!(s.kegs()[1].fuse, Some(1));
    let third = act(&mut s, 7, p(4, 4), UnitAction::Wait);
    assert_eq!(fuse(&third), [0]);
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
fn an_enemy_action_that_lights_or_sets_off_a_keg_burns_no_fuse_for_it() {
    // Enemy mage 2 lights the keg at (4,2): its own action doesn't count.
    let units = vec![
        lord(1, p(0, 0)),
        tough(mage(2, Faction::Enemy, p(6, 2)), 30),
        tough(mage(3, Faction::Enemy, p(4, 4)), 30),
    ];
    let mut s = field(kegged(emap(&FIELD), &[p(4, 2), p(0, 4)]), units);
    end(&mut s);
    let lit = cast_at(&mut s, 2, "frost", p(4, 2));
    assert!(!lit.iter().any(|e| matches!(e, Event::KegFuse { .. })));
    assert_eq!(s.kegs()[0].fuse, Some(3));
    // Lit already: Frost again doesn't light it anew.
    let again = cast_at(&mut s, 3, "frost", p(4, 2));
    assert!(!again.iter().any(|e| matches!(e, Event::KegLit { .. })));
    assert_eq!(s.kegs()[0].fuse, Some(2));
    assert_eq!(s.kegs()[1].fuse, None);
    // Fire from an enemy on a lit keg: it goes off in that action.
    end(&mut s);
    end(&mut s);
    end(&mut s);
    end(&mut s);
    let fire = cast_at(&mut s, 2, "fire", p(4, 2));
    assert_eq!(blew(&fire).len(), 1, "{fire:?}");
}

#[test]
fn a_command_errors_message_names_the_keg() {
    assert_eq!(CommandError::NoKeg(p(3, 4)).to_string(), "no keg at (3, 4)");
    assert_eq!(
        CommandError::KegTooFar(p(3, 4)).to_string(),
        "the keg at (3, 4) isn't next"
    );
}

#[test]
fn fire_on_a_keg_sets_it_off_at_once() {
    // A Fire tile cast at it.
    let mut s = field(kegged(emap(&FIELD), &[p(4, 2)]), mage_at(T));
    let events = cast_at(&mut s, 1, "fire", p(4, 2));
    assert!(!events.iter().any(|e| matches!(e, Event::KegLit { .. })));
    assert_eq!(blew(&events).len(), 1);
    // Fire reaching its tile: a blaze through the oil it stands on.
    let oil = [(p(4, 2), "oily"), (p(5, 2), "oily"), (p(6, 2), "oily")];
    let mut s = field(
        kegged(with(emap(&FIELD), &oil), &[p(6, 2)]),
        mage_at(p(3, 3)),
    );
    let events = cast_at(&mut s, 1, "fire", p(4, 2));
    assert_eq!(
        blew(&events).iter().map(|b| b.0).collect::<Vec<_>>(),
        [p(6, 2)]
    );
    // Any other element only lights it.
    let mut s = field(kegged(emap(&FIELD), &[p(4, 2)]), mage_at(T));
    let events = cast_at(&mut s, 1, "frost", p(4, 2));
    assert_eq!(blew(&events), []);
    assert_eq!(s.kegs()[0].fuse, Some(3));
}

// ---- The kick ----------------------------------------------------------------

#[test]
fn a_kicked_keg_slides_the_whole_frozen_lane() {
    // A frozen river: the keg on its ice at (1,2) slides east over the
    // ice and stops before the water at (6,2).
    let rows = ["........", "........", ".iiiii~.", "........", "........"];
    let mut s = field(kegged(emap(&rows), &[p(1, 2)]), mage_at(p(0, 2)));
    let events = act(&mut s, 1, p(0, 2), kick(p(1, 2)));
    assert!(events.contains(&Event::KegKicked {
        unit: UnitId(1),
        from: p(1, 2),
        to: p(5, 2),
    }));
    assert!(events.contains(&Event::KegLit {
        pos: p(5, 2),
        fuse: 3,
    }));
    assert_eq!(kegs_at(&s), [p(5, 2)]);
    // A frozen forest lets it slide on; a forest stops it on its first
    // tile.
    let rows = ["........", "........", "..fffff#", "........", "........"];
    let frozen: Vec<(Pos, &str)> = (2..7).map(|x| (p(x, 2), "frozen")).collect();
    let mut s = field(
        kegged(with(emap(&rows), &frozen), &[p(1, 2)]),
        mage_at(p(0, 2)),
    );
    act(&mut s, 1, p(0, 2), kick(p(1, 2)));
    assert_eq!(kegs_at(&s), [p(6, 2)]);
    let mut s = field(kegged(emap(&rows), &[p(1, 2)]), mage_at(p(0, 2)));
    act(&mut s, 1, p(0, 2), kick(p(1, 2)));
    assert_eq!(kegs_at(&s), [p(2, 2)]);
}

#[test]
fn a_kicked_keg_stops_before_a_unit_a_keg_or_the_edge() {
    let mut units = mage_at(p(0, 2));
    units.push(unit(3, Faction::Enemy, p(5, 2)));
    let s = field(kegged(emap(&FIELD), &[p(1, 2), p(2, 4)]), units);
    // Each way: before a unit, at the map's edge.
    assert_eq!(s.kick_end(p(0, 2), p(1, 2)), p(4, 2));
    assert_eq!(s.kick_end(p(2, 3), p(2, 4)), p(2, 4));
    assert_eq!(s.kick_end(p(1, 3), p(1, 2)), p(1, 0));
    assert_eq!(s.kick_end(p(1, 4), p(2, 4)), p(6, 4));
    // Kicking is offered next to a keg only, and needs one there.
    assert!(s.actions_at(UnitId(1), p(0, 2)).contains(&ActionKind::Kick));
    assert!(!s.actions_at(UnitId(1), p(0, 0)).contains(&ActionKind::Kick));
    let refused = |s: &BattleState, dest, keg| {
        s.check(&Command::Act {
            unit: UnitId(1),
            dest,
            action: kick(keg),
            mount: None,
        })
    };
    assert_eq!(
        refused(&s, p(0, 2), p(0, 3)),
        Err(CommandError::NoKeg(p(0, 3)))
    );
    assert_eq!(
        refused(&s, p(0, 0), p(1, 2)),
        Err(CommandError::KegTooFar(p(1, 2)))
    );
    // And a keg blocks its tile.
    assert_eq!(
        refused(&s, p(1, 2), p(2, 4)),
        Err(CommandError::CannotStop(p(1, 2)))
    );
}

// ---- The AI ------------------------------------------------------------------

#[test]
fn the_ai_keeps_out_of_a_lit_kegs_blast() {
    // Enemy 3 would attack mage 1 from the forest at (4,1), in the lit
    // keg's cross; it can reach no other tile next to it, so it waits out
    // of the cross.
    let rows = ["........", "....f...", "........", "........", "........"];
    let units = vec![lord(1, p(3, 1)), armed(unit(3, Faction::Enemy, p(6, 1)), 1)];
    let mut map = kegged(emap(&rows), &[p(4, 2)]);
    map.kegs[0].fuse = Some(2);
    let mut s = field(map, units);
    end(&mut s);
    let next = crate::next_command(&s, &crate::AiWeights::default());
    let Some(Command::Act { dest, .. }) = next else {
        panic!("enemy 3 acts: {next:?}");
    };
    assert!(!s.blast_area().contains(&dest), "{dest:?}");
    let cross = [
        p(4, 2),
        p(5, 2),
        p(6, 2),
        p(4, 3),
        p(4, 4),
        p(3, 2),
        p(2, 2),
    ];
    let up = [p(4, 1), p(4, 0)];
    assert_eq!(s.blast_area(), cross.into_iter().chain(up).collect());
}

// ---- Properties ---------------------------------------------------------

/// Random legal commands on a map with three kegs, oil and ice, by index.
fn random_play(choices: &[u16]) -> (Vec<Event>, BattleState) {
    let rows = ["..f~~...", ".ff~s...", "..i~s...", "..f.....", "........"];
    let units = vec![
        Unit {
            is_lord: true,
            ..tough(mage(1, Faction::Player, p(0, 2)), 99)
        },
        tough(mage(2, Faction::Enemy, p(7, 2)), 60),
        unit(3, Faction::Enemy, p(6, 4)),
        unit(4, Faction::Player, p(1, 4)),
    ];
    let map = with(emap(&rows), &[(p(1, 3), "oily")]);
    let mut s = field(kegged(map, &[p(2, 2), p(1, 0), p(5, 3)]), units);
    let mut log = Vec::new();
    for &choice in choices {
        let legal = crate::legal_commands(&s);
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
