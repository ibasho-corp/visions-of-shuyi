//! Tests of the delve rules (ticket 1277), on the battle tests' fixtures:
//! the lord, `ann`, `ben` and `dan` in the army; floors fought on the
//! fixtures' open 8 × 5 map.

use std::collections::BTreeSet;
use std::sync::Arc;

use proptest::prelude::*;

use super::*;
use crate::battle::tests::{
    armed, attack, classes, item, items_for, leveling, lord, p, setup, unit,
};
use crate::battle::{BattleSetup, Command, Event, Objective, TileRect, UnitAction};
use crate::campaign::{BattleDef, GameTables, PlayerSlot};
use crate::geom::Grid;
use crate::lead::{LeadGender, LeadProfile};
use crate::map::TileFeature;
use crate::testing;
use crate::testing::act;

fn c(id: &str) -> CharacterId {
    CharacterId(id.into())
}

fn named(u: Unit, id: &str) -> Unit {
    Unit {
        character: Some(c(id)),
        name: id.into(),
        ..u
    }
}

fn party(ids: &[&str]) -> Vec<CharacterId> {
    ids.iter().map(|id| c(id)).collect()
}

/// A 6-floor delve of 14 × 10 floors carved from the fixtures' plain
/// (floor), wall and sea (door).
fn def() -> DelveDef {
    DelveDef {
        id: "mine".into(),
        floors: 6,
        party: (3, 4),
        way_out_every: 3,
        size: (14, 10),
        level: 2,
        enemies: 3,
        templates: vec!["brigand".into(), "archer".into()],
        chests: 2,
        loot: vec![Loot::Gold(50), Loot::Item(item("tonic"))],
        count: 7,
        rewinds: 3,
        last: None,
        music: "test".into(),
        tiles: DelveTiles {
            floor: TerrainId(0),
            wall: TerrainId(2),
            door: TerrainId(6),
        },
    }
}

fn roster() -> Vec<Unit> {
    vec![
        named(armed(lord(91, p(0, 0)), 10), "lord"),
        named(unit(92, Faction::Player, p(0, 0)), "ann"),
        named(unit(93, Faction::Player, p(0, 0)), "ben"),
        named(unit(94, Faction::Player, p(0, 0)), "dan"),
    ]
}

fn campaign(mode: GameMode) -> Campaign {
    let lead = LeadProfile::new("Mara", LeadGender::Female);
    Campaign::new_game(mode, lead, "ch01", roster(), 100, Stock::default())
}

/// A campaign at the entrance of [`def`] with the lord, `ann` and `ben`,
/// gone on to floor 1.
fn delving(mode: GameMode) -> Campaign {
    let mut game = campaign(mode);
    game.start_delve(&def(), "cave", &party(&["lord", "ann", "ben"]), 1)
        .unwrap();
    game.go_on().unwrap();
    game
}

fn tables() -> GameTables {
    let s = setup(vec![]);
    let enemies = [armed(unit(5, Faction::Enemy, p(0, 0)), 20)];
    GameTables {
        terrain: s.terrain,
        classes: Arc::new(leveling(classes())),
        items: Arc::new(items_for(roster().iter().chain(&enemies))),
        spells: s.spells,
        skills: s.skills,
        arts: s.arts,
        supports: Arc::default(),
    }
}

/// A floor on the open map: the lord at (0,0), `ann` at (0,2), `ben` at
/// (2,3); `enemies` numbered from 4; its hole at (1,1) with a count of
/// `count`.
fn floor(enemies: Vec<Unit>, count: Turn) -> BattleDef {
    let slot = |id: &str, pos, n| PlayerSlot {
        character: c(id),
        pos,
        id: BattleDef::slot_id(n),
    };
    BattleDef {
        map: setup(vec![]).map,
        player_slots: vec![
            slot("lord", p(0, 0), 0),
            slot("ann", p(0, 2), 1),
            slot("ben", p(2, 3), 2),
        ],
        enemies,
        pack_cap: 3,
        objective: Objective::WayDown {
            area: TileRect {
                x: 1,
                y: 1,
                w: 1,
                h: 1,
            },
            count,
        },
        elements: Vec::new(),
        seed: 3,
        ..testing::battle("floor")
    }
}

/// Two enemies far off, at (7,0) and (7,4).
fn far() -> Vec<Unit> {
    vec![
        unit(4, Faction::Enemy, p(7, 0)),
        unit(5, Faction::Enemy, p(7, 4)),
    ]
}

fn start(game: &Campaign, def: &BattleDef) -> BattleState {
    BattleState::new(game.battle_setup(def, &tables())).0
}

fn end(s: &mut BattleState) -> Vec<Event> {
    s.apply(&Command::EndPhase)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// The lord walks into the hole; with `count` 1 the others wait, and the
/// hole caves in at the end of turn 1.
fn caved_in(game: &Campaign, def: &BattleDef) -> (BattleState, Vec<Event>) {
    let mut s = start(game, def);
    act(&mut s, 1, p(1, 1), UnitAction::Escape);
    let mut events = end(&mut s);
    events.extend(end(&mut s));
    (s, events)
}

/// Floor 2 won: the lord kills enemy 4, enemy 5 (might 20) fells `ann` in
/// the enemy phase, the lord kills it on turn 2.
fn ann_falls(game: &Campaign) -> BattleState {
    let enemies = vec![
        unit(4, Faction::Enemy, p(1, 0)),
        armed(unit(5, Faction::Enemy, p(1, 2)), 20),
    ];
    let mut s = start(game, &floor(enemies, 9));
    act(&mut s, 1, p(0, 0), attack(4));
    end(&mut s);
    act(&mut s, 5, p(1, 2), attack(2));
    end(&mut s);
    act(&mut s, 1, p(1, 1), attack(5));
    assert_eq!(s.outcome(), Some(Outcome::Victory));
    s
}

fn steps_between(plan: &FloorPlan, def: &DelveDef, from: Pos, to: Pos) -> Option<u32> {
    floor::walk(&plan.tiles, def.tiles.floor, from)
        .get(to)
        .copied()
        .flatten()
}

#[test]
fn the_same_delve_floor_and_seed_give_the_same_plan() {
    let carried = Carried {
        players: vec![(c("ann"), 4)],
        enemies: vec![6],
    };
    let a = plan_floor(&def(), 2, 99, &carried);
    assert_eq!(a, plan_floor(&def(), 2, 99, &carried));
    assert_ne!(a, plan_floor(&def(), 2, 100, &carried));
    assert_ne!(a, plan_floor(&def(), 1, 99, &carried));
}

#[test]
fn every_third_floor_is_a_way_out_floor_the_last_included() {
    let def = def();
    let way_outs: Vec<u32> = (0..=7).filter(|&f| def.is_way_out(f)).collect();
    assert_eq!(way_outs, [3, 6]);
    assert!(def.is_last(6) && !def.is_last(5));
}

/// The plan of floor 1 for the first seed with a door, drawn: `#` wall,
/// `.` floor, `+` door, `P` the group, `H` the hole, `E` an enemy, `C` a
/// chest.
#[test]
fn a_plan_is_carved_and_placed_as_drawn() {
    let def = def();
    let plans = (0..100).map(|seed| (seed, plan_floor(&def, 1, seed, &Carried::default())));
    let mut doors = plans.filter(|(_, plan)| plan.tiles.cells().contains(&def.tiles.door));
    let (seed, plan) = doors.next().unwrap();
    assert_eq!(seed, 2);
    let mut rows: Vec<Vec<char>> = (0..def.size.1)
        .map(|y| {
            (0..def.size.0)
                .map(|x| {
                    let t = plan.tiles.get(p(i32::from(x), i32::from(y)));
                    match t {
                        Some(&t) if t == def.tiles.floor => '.',
                        Some(&t) if t == def.tiles.door => '+',
                        _ => '#',
                    }
                })
                .collect()
        })
        .collect();
    let mut mark = |pos: Pos, c: char| {
        let at = |v: i32| usize::try_from(v).unwrap();
        rows[at(pos.y)][at(pos.x)] = c;
    };
    plan.party.iter().for_each(|&q| mark(q, 'P'));
    plan.enemies.iter().for_each(|e| mark(e.pos, 'E'));
    plan.chests.iter().for_each(|(q, _)| mark(*q, 'C'));
    mark(plan.hole.unwrap(), 'H');
    let drawn: Vec<String> = rows.into_iter().map(String::from_iter).collect();
    assert_eq!(drawn, PLAN, "{drawn:#?}");
}

const PLAN: [&str; 10] = [
    "##############",
    "###..#########",
    "###C.#########",
    "###.######..##",
    "#.....####E.##",
    "#..P..###+#H##",
    "#.PPP.......##",
    "#C....#...EE##",
    "##############",
    "##############",
];

/// A part exactly twice the smallest is split in two; one a tile short
/// of that is a single room.
#[test]
fn carving_splits_a_part_twice_the_smallest() {
    let rooms_in = |w, h| {
        let def = def();
        let mut tiles = Grid::filled(10, 10, def.tiles.wall);
        let mut rooms = Vec::new();
        let area = TileRect { x: 0, y: 0, w, h };
        floor::carve(
            area,
            &mut SimRng::new(1),
            &mut tiles,
            def.tiles.floor,
            &mut rooms,
        );
        rooms.len()
    };
    let (w, h) = floor::MIN_PART;
    assert_eq!((rooms_in(2 * w, h), rooms_in(2 * w - 1, h)), (2, 1));
    assert_eq!((rooms_in(w, 2 * h), rooms_in(w, 2 * h - 1)), (2, 1));
}

#[test]
fn the_last_floor_has_no_hole() {
    let def = def();
    assert!(plan_floor(&def, 5, 1, &Carried::default()).hole.is_some());
    assert!(plan_floor(&def, 6, 1, &Carried::default()).hole.is_none());
}

proptest! {
    /// Every floor is walled in, every party tile walks to the hole, and
    /// everything stands on its own open tile.
    #[test]
    fn generated_floors_are_valid_and_connected(seed in any::<u64>(), floor in 1u32..6) {
        let def = def();
        let carried = Carried { players: vec![(c("ben"), 3)], enemies: vec![2, 9] };
        let plan = plan_floor(&def, floor, seed, &carried);
        prop_assert_eq!(plan.party.len(), def.party.1);
        prop_assert_eq!(plan.enemies.len(), def.enemies as usize);
        prop_assert_eq!(plan.chests.len(), def.chests as usize);
        prop_assert_eq!((plan.left_behind.len(), plan.followers.len()), (1, 2));
        let hole = plan.hole.unwrap();
        let mut seen = BTreeSet::new();
        let placed = plan.party.iter().chain([&hole])
            .chain(plan.enemies.iter().map(|e| &e.pos))
            .chain(plan.chests.iter().map(|(p, _)| p))
            .chain(plan.left_behind.iter().map(|(_, p)| p))
            .chain(&plan.followers);
        for &pos in placed {
            prop_assert!(seen.insert(pos), "two things on {:?}", pos);
            prop_assert_eq!(plan.tiles.get(pos), Some(&def.tiles.floor));
            prop_assert!(steps_between(&plan, &def, hole, pos).is_some());
        }
        let (w, h) = (i32::from(def.size.0), i32::from(def.size.1));
        let anchor = plan.party[0];
        let walks = floor::walk(&plan.tiles, def.tiles.floor, anchor);
        let farthest = walks.cells().iter().flatten().max().copied().unwrap_or(0);
        let to = |pos: Pos| walks.get(pos).copied().flatten().unwrap_or(0);
        prop_assert!(to(hole) * 5 >= farthest * 3, "hole at {} of {}", to(hole), farthest);
        for e in &plan.enemies {
            prop_assert!(to(e.pos) >= floor::ENEMY_GAP);
        }
        for pos in plan.tiles.positions() {
            let tile = plan.tiles.get(pos);
            if pos.x == 0 || pos.y == 0 || pos.x == w - 1 || pos.y == h - 1 {
                prop_assert_ne!(tile, Some(&def.tiles.floor));
                prop_assert_ne!(tile, Some(&def.tiles.door));
            }
            if tile == Some(&def.tiles.floor) {
                prop_assert!(walks.get(pos).copied().flatten().is_some(), "{:?} cut off", pos);
            }
            if tile == Some(&def.tiles.door) {
                let below = plan.tiles.get(Pos::new(pos.x, pos.y + 1));
                prop_assert_eq!(below, Some(&def.tiles.floor), "a door over {:?}", pos);
                let open = plan.tiles.neighbors4(pos)
                    .filter(|&n| plan.tiles.get(n) == Some(&def.tiles.floor))
                    .count();
                prop_assert_eq!(open, 1, "the door at {:?} blocks a way", pos);
            }
        }
    }
}

#[test]
fn carried_units_land_about_as_far_from_the_party_as_from_the_hole() {
    let carried = Carried {
        players: vec![(c("ann"), 5)],
        enemies: vec![3],
    };
    for seed in 0..20 {
        let plan = plan_floor(&def(), 2, seed, &carried);
        let from_party = |pos: Pos| plan.party.iter().map(|&q| Pos::manhattan(pos, q)).min();
        assert_eq!(from_party(plan.left_behind[0].1), Some(5), "seed {seed}");
        assert_eq!(from_party(plan.followers[0]), Some(3), "seed {seed}");
    }
}

#[test]
fn start_delve_refuses_a_party_outside_the_size_range_or_without_the_lord() {
    let mut game = campaign(GameMode::Classic);
    let def = def();
    let mut try_with = |ids: &[&str]| game.start_delve(&def, "cave", &party(ids), 1);
    assert_eq!(try_with(&["lord", "ann"]), Err(DelveError::PartySize));
    assert_eq!(try_with(&["ann", "ben", "dan"]), Err(DelveError::NoLord));
    assert_eq!(
        try_with(&["lord", "ann", "ann"]),
        Err(DelveError::BadMember(c("ann")))
    );
    assert_eq!(
        try_with(&["lord", "ann", "eve"]),
        Err(DelveError::BadMember(c("eve")))
    );
    assert_eq!(
        try_with(&["lord", "ann", "ben", "dan"]).map(|e| e.len()),
        Ok(1)
    );
    assert_eq!(try_with(&["lord", "ann", "ben"]), Err(DelveError::InDelve));
}

#[test]
fn a_visits_seed_is_drawn_once_from_the_campaign_rng() {
    let mut game = delving(GameMode::Classic);
    let mut rng = SimRng::new(0);
    let (high, low) = (rng.next_u32(), rng.next_u32());
    let seed = (u64::from(high) << 32) + u64::from(low);
    assert_eq!(game.delve.as_ref().unwrap().seed, seed);
    assert_eq!(
        game.rng.as_mut().map(SimRng::next_u32),
        Some(rng.next_u32())
    );
}

#[test]
fn a_visit_starts_at_the_top_or_a_way_out_floor_reached_before() {
    let mut game = campaign(GameMode::Classic);
    let def = def();
    let who = party(&["lord", "ann", "ben"]);
    assert_eq!(
        game.start_delve(&def, "cave", &who, 3),
        Err(DelveError::NotReached(3))
    );
    game.delves_reached.insert("mine".into(), 3);
    assert_eq!(
        game.start_delve(&def, "cave", &who, 2),
        Err(DelveError::NotReached(2))
    );
    let events = game.start_delve(&def, "cave", &who, 3).unwrap();
    assert_eq!(events[1], DelveEvent::WayOut { floor: 3, bonus: 0 });
    let delve = game.delve.as_ref().unwrap();
    assert!(delve.stop && delve.retry.is_some());
    assert_eq!((delve.floor, delve.rewinds), (3, 3));
}

#[test]
fn a_floor_is_won_when_everyone_standing_walks_in_and_no_enemy_follows() {
    let mut game = delving(GameMode::Classic);
    let ann = game.roster.iter_mut().find(|u| u.name == "ann").unwrap();
    ann.hp = 4;
    game.delve.as_mut().unwrap().rewinds = 1;
    let mut s = start(&game, &floor(far(), 7));
    assert_eq!(s.rewind_charges(), 1);
    act(&mut s, 1, p(1, 1), UnitAction::Escape);
    act(&mut s, 2, p(1, 1), UnitAction::Escape);
    let events = act(&mut s, 3, p(1, 1), UnitAction::Escape);
    assert_eq!(s.outcome(), Some(Outcome::Victory));
    assert!(!s.caved_in() && !events.contains(&Event::CaveIn));
    let events = game.finish_floor(&def(), &s, 2, s.items()).unwrap();
    assert_eq!(events, [DelveEvent::WentDown(2)]);
    let delve = game.delve.as_ref().unwrap();
    assert!(delve.left_behind.is_empty() && delve.followers.is_empty());
    assert_eq!((delve.floor, delve.rewinds, delve.stop), (2, 2, false));
    // HP carries down: no rest between floors.
    assert_eq!(game.member(&c("ann")).map(|u| u.hp), Some(4));
}

#[test]
fn a_floor_is_won_when_every_enemy_is_dead_and_nobody_is_left_behind() {
    let mut game = delving(GameMode::Classic);
    let mut s = start(&game, &floor(vec![unit(4, Faction::Enemy, p(1, 0))], 7));
    act(&mut s, 1, p(0, 0), attack(4));
    assert_eq!(s.outcome(), Some(Outcome::Victory));
    assert!(!s.caved_in());
    let events = game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    assert_eq!(events, [DelveEvent::WentDown(2)]);
    assert_eq!(game.delve.as_ref().unwrap().left_behind, []);
}

#[test]
fn the_cave_in_carries_the_units_and_enemies_still_on_the_floor_down() {
    let mut game = delving(GameMode::Classic);
    let (s, events) = caved_in(&game, &floor(far(), 1));
    assert!(s.caved_in());
    let n = events.len();
    assert_eq!(events[n - 2], Event::CaveIn);
    assert!(matches!(events[n - 1], Event::BattleEnded { .. }));
    let events = game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    let left = vec![(c("ann"), 2), (c("ben"), 3)];
    assert_eq!(
        events,
        [
            DelveEvent::LeftBehind(left.clone()),
            DelveEvent::Followed(2),
            DelveEvent::WentDown(2)
        ]
    );
    let delve = game.delve.as_ref().unwrap();
    assert_eq!(delve.left_behind, left);
    let followers: Vec<(u32, u32)> = delve.followers.iter().map(|(u, d)| (u.id.0, *d)).collect();
    assert_eq!(followers, [(4, 7), (5, 9)]);
    assert_eq!(delve.with_group().collect::<Vec<_>>(), [&c("lord")]);
    // The next floor places them about as far from the group, alive.
    let plan = plan_floor(&def(), delve.floor, delve.seed, &delve.carried());
    let from_party = |pos: Pos| plan.party.iter().map(|&q| Pos::manhattan(pos, q)).min();
    assert_eq!(from_party(plan.left_behind[1].1), Some(3));
    assert_eq!(from_party(plan.followers[1]), Some(9));
}

#[test]
fn a_floors_chests_go_into_the_haul_not_the_army() {
    let mut game = delving(GameMode::Classic);
    let mut def_ = floor(far(), 1);
    def_.map
        .features
        .insert(p(0, 1), TileFeature::Chest(Loot::Gold(30)));
    def_.map
        .features
        .insert(p(0, 3), TileFeature::Chest(Loot::Item(item("tonic"))));
    let mut s = start(&game, &def_);
    act(&mut s, 1, p(0, 1), UnitAction::Open);
    act(&mut s, 2, p(0, 3), UnitAction::Open);
    end(&mut s);
    end(&mut s);
    assert!(s.caved_in());
    let events = game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    let found = Haul {
        gold: 30,
        items: vec![item("tonic")],
    };
    assert_eq!(events[0], DelveEvent::Found(found.clone()));
    let delve = game.delve.as_ref().unwrap();
    assert_eq!(delve.haul, found);
    assert_eq!(delve.pack, [] as [ItemId; 0]);
    assert_eq!((game.gold, game.stock.count(&item("tonic"))), (100, 0));
}

#[test]
fn a_way_out_floor_rests_the_party_refills_the_rewinds_and_brings_back_casual_units() {
    let mut game = delving(GameMode::Casual);
    game.delve.as_mut().unwrap().floor = 2;
    let s = ann_falls(&game);
    let events = game.finish_floor(&def(), &s, 2, s.items()).unwrap();
    assert_eq!(
        events,
        [
            DelveEvent::Waits(c("ann")),
            DelveEvent::WentDown(3),
            DelveEvent::WayOut {
                floor: 3,
                bonus: 14
            }
        ]
    );
    // `ben` did nothing on the floor: the bonus is all it got.
    assert_eq!(game.member(&c("ben")).map(|u| u.exp), Some(14));
    let delve = game.delve.as_ref().unwrap();
    assert_eq!(delve.party, party(&["lord", "ben", "ann"]));
    assert!(delve.waiting.is_empty() && delve.stop);
    assert_eq!(
        (delve.rewinds, game.delves_reached.get("mine")),
        (3, Some(&3))
    );
    for u in &game.roster {
        assert_eq!(u.hp, u.stats.hp, "{} rested", u.name);
    }
    let retry = delve.retry.as_ref().unwrap();
    assert_eq!((retry.delve.floor, &retry.roster), (3, &game.roster));
}

#[test]
fn a_unit_that_falls_in_classic_dies() {
    let mut game = delving(GameMode::Classic);
    game.delve.as_mut().unwrap().floor = 2;
    let s = ann_falls(&game);
    let events = game.finish_floor(&def(), &s, 0, s.items()).unwrap();
    assert_eq!(events[0], DelveEvent::Died(c("ann")));
    assert!(game.member(&c("ann")).is_none());
    assert_eq!(game.delve.as_ref().unwrap().party, party(&["lord", "ben"]));
}

#[test]
fn a_floor_not_won_or_at_a_stop_changes_nothing() {
    let mut game = delving(GameMode::Classic);
    let s = start(&game, &floor(far(), 7));
    // Still being played, with units of both sides on it: no cave-in yet.
    assert!(!s.caved_in());
    let before = game.clone();
    assert_eq!(
        game.finish_floor(&def(), &s, 3, s.items()),
        Err(DelveError::NotWon)
    );
    game.delve.as_mut().unwrap().stop = true;
    assert_eq!(
        game.finish_floor(&def(), &s, 3, s.items()),
        Err(DelveError::AtStop)
    );
    game.delve.as_mut().unwrap().stop = false;
    assert_eq!(game, before);
}

#[test]
fn leaving_from_a_stop_puts_the_haul_into_the_stock_and_gold() {
    let mut game = delving(GameMode::Classic);
    let items = tables().items;
    assert_eq!(game.leave_delve(&items), Err(DelveError::NotAtStop));
    let delve = game.delve.as_mut().unwrap();
    delve.stop = true;
    delve.haul = Haul {
        gold: 80,
        items: vec![item("tonic")],
    };
    delve.pack = vec![item("potion")];
    game.roster[1].hp = 1;
    let events = game.leave_delve(&items).unwrap();
    assert!(matches!(&events[..], [DelveEvent::Home(h)] if h.gold == 80));
    assert!(game.delve.is_none());
    assert_eq!(game.gold, 180);
    assert_eq!(game.stock.count(&item("tonic")), 1);
    assert_eq!(game.stock.count(&item("potion")), 1);
    assert_eq!(game.roster[1].hp, game.roster[1].stats.hp);
}

#[test]
fn winning_the_last_floor_ends_the_visit_with_the_haul() {
    let mut game = delving(GameMode::Classic);
    let delve = game.delve.as_mut().unwrap();
    delve.floor = 6;
    delve.haul.gold = 40;
    let mut s = start(&game, &floor(vec![unit(4, Faction::Enemy, p(1, 0))], 7));
    act(&mut s, 1, p(0, 0), attack(4));
    let events = game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    assert!(matches!(events.last(), Some(DelveEvent::Home(h)) if h.gold == 40));
    assert_eq!((game.delve.is_none(), game.gold), (true, 140));
}

#[test]
fn a_retry_goes_back_to_the_last_stop_and_keeps_nothing() {
    let mut game = campaign(GameMode::Classic);
    game.start_delve(&def(), "cave", &party(&["lord", "ann", "ben"]), 1)
        .unwrap();
    let at_entrance = game.clone();
    game.go_on().unwrap();
    let mut def_ = floor(far(), 1);
    def_.map
        .features
        .insert(p(0, 1), TileFeature::Chest(Loot::Gold(30)));
    let mut s = start(&game, &def_);
    act(&mut s, 1, p(0, 1), UnitAction::Open);
    end(&mut s);
    end(&mut s);
    let events = game.finish_floor(&def(), &s, 1, s.items()).unwrap();
    let gold = Haul {
        gold: 30,
        items: vec![],
    };
    assert_eq!(events[0], DelveEvent::Found(gold));
    assert_eq!(game.retry_delve(), Ok(vec![DelveEvent::Retried(1)]));
    assert_eq!(game, at_entrance);
}

#[test]
fn swaps_at_a_stop_keep_the_party_in_its_range_with_its_lord() {
    let mut game = campaign(GameMode::Classic);
    let def = def();
    game.start_delve(&def, "cave", &party(&["lord", "ann", "ben"]), 1)
        .unwrap();
    let (lord, ann, dan) = (c("lord"), c("ann"), c("dan"));
    assert_eq!(
        game.swap_units(&def, Some(&lord), Some(&dan)),
        Err(DelveError::NoLord)
    );
    assert_eq!(
        game.swap_units(&def, Some(&ann), None),
        Err(DelveError::PartySize)
    );
    assert_eq!(
        game.swap_units(&def, None, Some(&ann)),
        Err(DelveError::BadMember(ann.clone()))
    );
    game.delve.as_mut().unwrap().left_behind = vec![(ann.clone(), 2), (c("ben"), 3)];
    game.swap_units(&def, Some(&ann), Some(&dan)).unwrap();
    assert_eq!(game.delve.as_ref().unwrap().left_behind, [(c("ben"), 3)]);
    assert_eq!(
        game.delve.as_ref().unwrap().party,
        party(&["lord", "ben", "dan"])
    );
    game.go_on().unwrap();
    assert_eq!(
        game.swap_units(&def, None, Some(&ann)),
        Err(DelveError::NotAtStop)
    );
}

#[test]
fn the_pack_is_set_from_the_stock_at_a_stop() {
    let mut game = campaign(GameMode::Classic);
    game.stock.add(item("potion"));
    game.start_delve(&def(), "cave", &party(&["lord", "ann", "ben"]), 1)
        .unwrap();
    assert_eq!(
        game.set_delve_pack(vec![item("tonic")], 3),
        Err(DelveError::BadPack)
    );
    game.set_delve_pack(vec![item("potion")], 3).unwrap();
    assert_eq!(game.stock.count(&item("potion")), 0);
    let def_ = BattleDef {
        default_pack: game.delve.as_ref().unwrap().pack.clone(),
        ..floor(far(), 7)
    };
    game.go_on().unwrap();
    let setup: BattleSetup = game.battle_setup(&def_, &tables());
    assert_eq!(setup.pack.items, [item("potion")]);
}

#[test]
fn a_save_in_a_delve_loads_to_the_same_delve_and_the_same_next_floor() {
    let mut game = delving(GameMode::Classic);
    let (s, _) = caved_in(&game, &floor(far(), 1));
    game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    let text = ron::to_string(&game).unwrap();
    let loaded: Campaign = ron::from_str(&text).unwrap();
    assert_eq!(loaded, game);
    let plan = |g: &Campaign| {
        let d = g.delve.as_ref().unwrap();
        plan_floor(&def(), d.floor, d.seed, &d.carried())
    };
    assert_eq!(plan(&loaded), plan(&game));
    // A campaign outside a delve saves no delve fields.
    let text = ron::to_string(&campaign(GameMode::Classic)).unwrap();
    assert!(!text.contains("delve"));
}

#[test]
fn a_weapon_from_a_chest_goes_into_the_haul_not_the_stock() {
    let mut game = delving(GameMode::Classic);
    let sword = roster()[0]
        .loadout
        .weapons
        .iter()
        .flatten()
        .next()
        .unwrap()
        .def
        .clone();
    let mut def_ = floor(far(), 1);
    def_.map
        .features
        .insert(p(0, 1), TileFeature::Chest(Loot::Item(sword.clone())));
    let mut s = start(&game, &def_);
    act(&mut s, 1, p(0, 1), UnitAction::Open);
    assert_eq!(s.stock().weapons.len(), 1);
    end(&mut s);
    end(&mut s);
    game.finish_floor(&def(), &s, 3, s.items()).unwrap();
    assert_eq!(game.delve.as_ref().unwrap().haul.items, [sword]);
    assert_eq!(game.stock.weapons, []);
}

#[test]
fn only_a_hole_down_caves_in() {
    let mut def_ = floor(far(), 1);
    def_.objective = Objective::Survive { turns: 1 };
    let game = delving(GameMode::Classic);
    let mut s = start(&game, &def_);
    end(&mut s);
    let events = end(&mut s);
    assert_eq!(s.outcome(), Some(Outcome::Victory));
    assert!(!s.caved_in() && !events.contains(&Event::CaveIn));
}
