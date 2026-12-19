//! The battle map's critters (ticket 1547), read from the herd the screen
//! keeps and the battle's view ([`CritterView`]s), never from cells: the
//! Quick Battle's lord walking past a rabbit, a herd of them through a
//! turn's walks, the tiers, and the battle left as it was.

use trpg_content::motion::GraphicsTier;
use trpg_core::{BattleState, Objective, UnitId};

use super::*;
use crate::harness::{FRAME_DT, Harness};
use crate::screen::tests::ctx;
use crate::screens::battle::mode::Mode;
use crate::screens::battle::testing::{battle_with, p, quick_units};

/// The lord's tile in the Quick Battle.
const LORD: Pos = Pos { x: 3, y: 5 };
/// The plain right of it, where it walks.
const STEP: Pos = Pos { x: 4, y: 5 };
/// The plain across a corner from that, where the rabbit sits.
const NEAR: Pos = Pos { x: 5, y: 4 };

fn field() -> BattleState {
    let c = ctx();
    let (map, units) = quick_units(&c);
    battle_with(&c, map, units, Objective::Rout { turn_limit: None })
}

/// The ground of `state`'s map.
fn ground_of(c: &Ctx, state: &BattleState) -> Ground {
    Ground::of(&state.map().tiles, &c.game.content.terrain.display)
}

/// `count` rabbits on `state`'s map, from `seed`.
fn rabbits(c: &Ctx, state: &BattleState, count: u32, seed: u64) -> Herd {
    let named = BattleCritters {
        seed,
        count: BTreeMap::from([("rabbit".to_owned(), count)]),
    };
    let units: Vec<Pos> = state.units().iter().map(|u| u.pos).collect();
    let kinds = &c.game.content.effects.critters.kinds;
    Herd::place(kinds, &named, ground_of(c, state), &units)
}

/// The Quick Battle on a harness, idle motion on, with `herd`.
fn harness_with(herd: Herd) -> Harness {
    let mut screen = BattleScreen::new(field());
    screen.effects.critters = herd;
    let mut h = Harness::with_screen(Box::new(screen));
    h.ctx_mut().idle_motion = IdleMotion::On;
    h
}

/// The Quick Battle with one rabbit settled on `NEAR`.
fn harness() -> Harness {
    let c = ctx();
    let state = field();
    let mut herd = rabbits(&c, &state, 1, 7);
    herd.wild[0].at = middle(NEAR);
    harness_with(herd)
}

fn battle(h: &Harness) -> &BattleScreen {
    h.battle().expect("a battle")
}

fn shown(h: &Harness) -> Vec<CritterView> {
    battle(h).view(h.game().ctx()).critters
}

#[test]
fn a_critter_next_to_a_units_new_tile_startles_then_stands_on_open_plain_away_from_it() {
    let mut h = harness();
    let ground = ground_of(h.game().ctx(), battle(&h).state());
    assert!(ground.is_plain(NEAR) && ground.is_plain(STEP));
    let before = shown(&h);
    assert_eq!(before.len(), 1);
    assert_eq!((before[0].pos, before[0].act), (NEAR, Act::Idle));
    // The lord walks right onto STEP, across a corner from the rabbit.
    h.keys("f Right f");
    let mut acts = Vec::new();
    for _ in 0..240 {
        h.wait(FRAME_DT);
        let wild = &battle(&h).effects.critters.wild[0];
        if acts.last() != Some(&wild.act()) {
            acts.push(wild.act());
        }
    }
    assert!(
        !matches!(battle(&h).mode(), Mode::Moving { .. }),
        "the walk ended"
    );
    // It startled, ran and settled again.
    let startled = acts
        .iter()
        .position(|&a| a == Act::Startle)
        .expect("it startles");
    assert_eq!(
        acts[startled + 1..startled + 3],
        [Act::Run, Act::Idle],
        "{acts:?}"
    );
    let wild = &battle(&h).effects.critters.wild[0];
    let tile = wild.tile();
    assert!(ground.is_plain(tile), "on open plain: {tile:?}");
    let far = |t: Pos| (t.x - STEP.x).pow(2) + (t.y - STEP.y).pow(2);
    assert!(far(tile) > far(NEAR), "away from the lord: {tile:?}");
    let units = battle(&h).unit_tiles();
    assert!(!units.contains(&tile));
}

#[test]
fn a_startled_critter_faces_the_unit_turned_away_and_runs_two_or_three_tiles() {
    let c = ctx();
    let state = field();
    let kinds = &c.game.content.effects.critters.kinds;
    let mut herd = rabbits(&c, &state, 1, 7);
    herd.wild[0].at = middle(NEAR);
    // A unit steps onto the tile left of it: it turns its back to it.
    let left = Pos::new(NEAR.x - 1, NEAR.y);
    herd.startle(kinds, left, &[]);
    let one = &herd.wild[0];
    assert_eq!((one.act(), one.facing), (Act::Startle, Facing::Right));
    let Doing::Startled(path) = one.doing.clone() else {
        panic!("startled");
    };
    assert!((2..=3).contains(&path.len()), "{path:?}");
    // Startled again while it runs: it goes on.
    herd.startle(kinds, left, &[]);
    assert_eq!(herd.wild[0].doing, Doing::Startled(path));
    // The startle row's 580 ms, then the run.
    herd.tick(0.57, kinds);
    assert_eq!(herd.wild[0].act(), Act::Startle);
    herd.tick(0.02, kinds);
    assert_eq!(herd.wild[0].act(), Act::Run);
}

#[test]
fn a_flight_ends_the_most_steps_off_the_farthest_from_the_unit() {
    let open: Vec<Pos> = (0..10)
        .flat_map(|y| (0..10).map(move |x| Pos::new(x, y)))
        .collect();
    let ground = Ground {
        plain: open,
        by_water: Vec::new(),
    };
    let path = flight(&ground, (p(5, 5), p(4, 5)), &[], (3, 0));
    assert_eq!(path, [p(6, 5), p(7, 5), p(8, 5)]);
    // A unit in the way: around it.
    let path = flight(&ground, (p(5, 5), p(4, 5)), &[p(6, 5)], (2, 0));
    assert_eq!(path.len(), 2);
    assert!(!path.contains(&p(6, 5)));
    // Hemmed in: it can't run.
    let alone = Ground {
        plain: vec![p(5, 5)],
        by_water: Vec::new(),
    };
    assert_eq!(flight(&alone, (p(5, 5), p(4, 5)), &[], (3, 0)), []);
}

#[test]
fn a_settled_critter_wanders_about_its_own_tile_at_its_frames_times() {
    let c = ctx();
    let state = field();
    let kinds = &c.game.content.effects.critters.kinds;
    let rabbit = &kinds["rabbit"];
    let mut herd = rabbits(&c, &state, 1, 7);
    let home = herd.wild[0].tile();
    let mut walked = false;
    for _ in 0..600 {
        herd.tick(FRAME_DT, kinds);
        let one = &herd.wild[0];
        assert_eq!(one.tile(), home, "it stays on its tile");
        walked |= one.act() == Act::Walk;
        // Its frame is its act's at the time it has been at it.
        let view = view_of(one, rabbit);
        assert_eq!(view.frame, rabbit.frame_at(one.act(), one.ms()));
        assert!((0..16).contains(&view.feet.0) && (0..16).contains(&view.feet.1));
    }
    assert!(walked, "it wandered in 10 s");
    // At fixed times into its idle row, of frames of 220, 200, 120, 200,
    // 240 ms: 1 s is past the fifth's end at 980 ms, so the sixth.
    let mut one = herd.wild[0].clone();
    one.start(Doing::Idle(5.0));
    for (t, frame) in [(0.0, 0), (0.979, 4), (1.0, 5)] {
        one.t = t;
        assert_eq!(view_of(&one, rabbit).frame, frame, "{t} s");
    }
}

#[test]
fn no_critter_is_ever_on_the_cursors_or_a_units_tile_nor_off_the_plain() {
    let c = ctx();
    let state = field();
    let ground = ground_of(&c, &state);
    let herd = rabbits(&c, &state, 8, 3);
    assert_eq!(herd.wild.len(), 8);
    // None starts on or next to a unit.
    for w in &herd.wild {
        assert!(ground.is_plain(w.tile()));
        assert!(state.units().iter().all(|u| !next_to(u.pos, w.tile())));
    }
    let mut h = harness_with(herd);
    // The lord, the knight and the archer walk among them, and the cursor
    // goes over the map.
    for keys in [
        "f Right Right Up f",
        "Escape Escape",
        "Down Right f Right Right Right f",
        "Escape Escape",
        "Left Left Left Up Up f Right Right Up f",
    ] {
        h.keys(keys);
        for _ in 0..120 {
            h.wait(FRAME_DT);
            let screen = battle(&h);
            for w in &screen.effects.critters.wild {
                assert!(ground.is_plain(w.tile()), "{:?} off the plain", w.tile());
            }
            let units = screen.unit_tiles();
            let cursor = h.cursor_tile();
            for v in shown(&h) {
                assert!(ground.is_plain(v.pos), "{v:?}");
                assert_ne!(Some(v.pos), cursor, "{v:?} under the cursor");
                assert!(!units.contains(&v.pos), "{v:?} on a unit");
            }
        }
    }
}

#[test]
fn the_reduced_tier_and_idle_motion_off_show_no_critters() {
    let mut h = harness();
    h.wait(FRAME_DT);
    assert_eq!(shown(&h).len(), 1);
    let c = h.ctx_mut();
    c.platform = c.platform.clone().with_graphics(GraphicsTier::Reduced);
    h.wait(FRAME_DT);
    assert_eq!(shown(&h), []);
    let mut h = harness();
    h.ctx_mut().idle_motion = IdleMotion::Off;
    h.wait(FRAME_DT);
    assert_eq!(shown(&h), []);
}

/// The tiles of a Quick Battle's critters after its first frame.
fn quick_start() -> Vec<Pos> {
    let screen = BattleScreen::new(field()).in_battle("quick");
    let mut h = Harness::with_screen(Box::new(screen));
    h.ctx_mut().idle_motion = IdleMotion::On;
    h.wait(FRAME_DT);
    battle(&h)
        .effects
        .critters
        .wild
        .iter()
        .map(Wild::tile)
        .collect()
}

#[test]
fn a_battles_critters_start_in_the_same_places_every_time() {
    // The Quick Battle names a rabbit.
    let start = quick_start();
    assert_eq!(start.len(), 1);
    assert_eq!(quick_start(), start);
    // The battle's seed places them: another seed, other places.
    let c = ctx();
    let state = field();
    let tiles = |seed| {
        let herd = rabbits(&c, &state, 5, seed);
        herd.wild.iter().map(Wild::tile).collect::<Vec<_>>()
    };
    assert_eq!(tiles(1), tiles(1));
    assert_ne!(tiles(1), tiles(2));
    // A duck keeps to plain beside water.
    let named = BattleCritters {
        seed: 4,
        count: BTreeMap::from([("duck".to_owned(), 3)]),
    };
    let kinds = &c.game.content.effects.critters.kinds;
    let ground = ground_of(&c, &state);
    let ducks = Herd::place(kinds, &named, ground.clone(), &[]);
    assert_eq!(ducks.wild.len(), 3);
    assert!(
        ducks
            .wild
            .iter()
            .all(|w| ground.by_water.contains(&w.tile()))
    );
}

#[test]
fn the_critters_change_nothing_in_the_battle() {
    // The same walk with and without them leaves the same battle and the
    // same history: the rules, the bots and play records never see them.
    let (mut on, mut off) = (harness(), harness());
    off.ctx_mut().idle_motion = IdleMotion::Off;
    for h in [&mut on, &mut off] {
        h.keys("f Right f").wait(1.0).keys("f").wait(0.5);
    }
    let startled = battle(&on).effects.critters.wild[0].tile() != NEAR;
    assert!(startled, "the rabbit ran");
    let lord = battle(&on).state().unit(UnitId(1)).unwrap().pos;
    assert_eq!(lord, STEP);
    assert_ne!(lord, LORD);
    assert_eq!(battle(&on).state(), battle(&off).state());
    assert_eq!(battle(&on).history(), battle(&off).history());
}
