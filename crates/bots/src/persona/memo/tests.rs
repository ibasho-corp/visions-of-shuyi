use shuyi_core::prelude::play;
use shuyi_core::{Evaluate, Order, TurnPlan};
use trpg_core::{
    Command, GameMode, LeadGender, LeadProfile, Objective, UnitAction, legal_commands,
};

use super::*;
use crate::persona::{
    Goals, PersonaOrder, Personas, Scoring, Tally, Weights, order, personas_from_ron, scoring_with,
    weights_of,
};
use crate::testkit::{Scripted, attack, content, enemy, lord, player, rigged, setup, start, weak};
use crate::{BaselineBot, Wins, play_others, start_of};

fn personas() -> Personas {
    personas_from_ron(include_str!("../../../personas.ron")).unwrap()
}

/// Each enemy's threat area in `state`, worked out afresh.
fn fresh_threats(state: &BattleState) -> Vec<(UnitId, TileSet)> {
    let enemies = state.units().iter();
    let enemies = enemies.filter(|u| u.faction.is_hostile_to(Faction::Player));
    enemies
        .filter_map(|e| Some((e.id, work_out_threat(state, e)?)))
        .collect()
}

fn kept(threats: Vec<(UnitId, Rc<TileSet>)>) -> Vec<(UnitId, TileSet)> {
    threats
        .into_iter()
        .map(|(id, area)| (id, (*area).clone()))
        .collect()
}

/// How far each tile of `state`'s map walks to `walk`'s goals with `mt`.
fn distances(
    walk: &RefCell<GoalDistance<MovementTypeId>>,
    state: &BattleState,
    mt: MovementTypeId,
) -> Vec<Option<u32>> {
    let tiles = &state.map().tiles;
    let cost = |t: Pos| state.terrain().move_cost(*tiles.get(t)?, mt).map(u32::from);
    let mut walk = walk.borrow_mut();
    tiles
        .positions()
        .map(|p| walk.distance(mt, p, cost))
        .collect()
}

/// [`distances`] to `goals`, worked out afresh.
fn fresh_distances(state: &BattleState, mt: MovementTypeId, goals: &[Pos]) -> Vec<Option<u32>> {
    let tiles = &state.map().tiles;
    let walk = GoalDistance::new(tiles.width(), tiles.height(), goals.to_vec());
    distances(&RefCell::new(walk), state, mt)
}

fn movement(state: &BattleState, id: u32) -> MovementTypeId {
    let unit = state.unit(UnitId(id)).unwrap();
    state.classes().get(&unit.class).unwrap().movement_type
}

/// A walk or threat area asked for again is the one worked out the first
/// time, and the same as working it out again.
#[test]
fn a_hit_is_what_working_it_out_again_gives() {
    let state = start(vec![player(1, 1), player(2, 2), enemy(3, 6), enemy(4, 8)]);
    let memo = Memo::default();
    let goals = [Pos::new(6, 4), Pos::new(8, 4)];
    let mt = movement(&state, 1);
    let first = memo.goals(&state, goals.to_vec());
    let again = memo.goals(&state, goals.to_vec());
    assert!(Rc::ptr_eq(&first, &again), "a hit");
    let walked = distances(&first, &state, mt);
    assert_eq!(distances(&again, &state, mt), walked);
    assert_eq!(walked, fresh_distances(&state, mt, &goals));
    let areas = memo.threats(&state);
    let areas_again = memo.threats(&state);
    assert!(Rc::ptr_eq(&areas[0].1, &areas_again[0].1), "a hit");
    assert_eq!(kept(areas_again), fresh_threats(&state));
    assert_eq!(fresh_threats(&state).len(), 2);
}

/// The goals' walk is worked out again when the goals change (an enemy
/// fell; a house saved or burned is a goal gone the same way) or a tile's
/// terrain did.
#[test]
fn the_goals_field_misses_when_the_goals_or_the_tiles_change() {
    let mut battle = Scripted::new(start(vec![
        rigged(lord(player(1, 4))),
        weak(enemy(2, 5)),
        enemy(3, 8),
    ]));
    let memo = Memo::default();
    let before = battle.state.clone();
    let distance = |state: &BattleState, memo: &Memo| {
        let goals = Goals::of(state, memo).unwrap();
        let unit = state.unit(UnitId(1)).unwrap();
        goals.distance(state, unit, Pos::new(0, 4))
    };
    assert_eq!(distance(&before, &memo), Some(4));
    battle.act(1, 4, attack(2));
    assert!(battle.state.unit(UnitId(2)).is_none(), "the enemy fell");
    assert_eq!(distance(&battle.state, &memo), Some(7));
    assert_eq!(memo.walks.borrow().len(), 2, "a walk for each set of goals");
    assert_eq!(distance(&before, &memo), Some(4));
    assert_eq!(memo.walks.borrow().len(), 2, "the first one kept");
    // The same goals over other terrain.
    let mut changed = setup(before.units().to_vec());
    let wall = changed
        .map
        .tiles
        .positions()
        .find(|&p| changed.map.tiles.get(p) != changed.map.tiles.get(Pos::new(3, 4)))
        .and_then(|p| changed.map.tiles.get(p).copied())
        .unwrap();
    *changed.map.tiles.get_mut(Pos::new(3, 4)).unwrap() = wall;
    let changed = BattleState::new(changed).0;
    let goals = [Pos::new(5, 4), Pos::new(8, 4)];
    let mt = movement(&changed, 1);
    let over_wall = memo.goals(&changed, goals.to_vec());
    assert_eq!(
        distances(&over_wall, &changed, mt),
        fresh_distances(&changed, mt, &goals)
    );
    assert_eq!(memo.walks.borrow().len(), 3);
}

/// The threat areas are worked out again when a unit moves or an enemy
/// changes, and kept for the next copy that stands its units the same.
#[test]
fn a_threat_area_misses_when_a_unit_moves() {
    let state = start(vec![player(1, 1), enemy(3, 6)]);
    let memo = Memo::default();
    let first = memo.threats(&state);
    let mut moved = Scripted::new(state.clone());
    moved.act(1, 3, UnitAction::Wait);
    // Standing in the enemy's way, the player unit changes its area.
    assert_ne!(fresh_threats(&state), fresh_threats(&moved.state));
    assert_eq!(
        kept(memo.threats(&moved.state)),
        fresh_threats(&moved.state)
    );
    assert_eq!(memo.boards.borrow().len(), 2);
    let back = memo.threats(&state);
    assert!(Rc::ptr_eq(&first[0].1, &back[0].1), "the first board kept");
}

/// A memo holds at most [`KEPT`] of each kind, so a long try's memory
/// stays flat.
#[test]
fn a_memo_holds_at_most_kept_of_each() {
    let state = start(vec![player(1, 0), enemy(3, 8)]);
    let memo = Memo::default();
    let mt = movement(&state, 1);
    let tiles: Vec<Pos> = state.map().tiles.positions().collect();
    for (i, &goal) in tiles.iter().cycle().take(3 * KEPT).enumerate() {
        let walk = memo.goals(&state, vec![goal]);
        let walked = distances(&walk, &state, mt);
        assert_eq!(walked, fresh_distances(&state, mt, &[goal]), "{i}");
        assert!(memo.walks.borrow().len() <= KEPT);
    }
    for x in 0..8 {
        for y in [3, 4, 5] {
            let mut units = vec![player(1, 0), enemy(3, 8)];
            units[0].pos = Pos::new(x, y);
            let state = start(units);
            assert_eq!(kept(memo.threats(&state)), fresh_threats(&state));
        }
    }
    assert!(memo.boards.borrow().len() <= KEPT);
}

/// A persona's scoring and order with one memo for the try give what they
/// give fresh, at every decision and on every copy it scores.
struct Checked {
    scoring: Scoring,
    weights: Weights,
    memo: Rc<Memo>,
    order: PersonaOrder,
    cap: usize,
    calls: Rc<std::cell::Cell<u32>>,
}

impl Evaluate<BattleState> for Checked {
    fn score(&self, start: &BattleState, end: &BattleState, side: trpg_core::Phase) -> i32 {
        let kept = self.scoring.score(start, end, side);
        assert_eq!(
            Tally::with_memo(start, end, &self.memo),
            Tally::between(start, end)
        );
        assert_eq!(
            kept,
            self.weights.score(&Tally::between(start, end).counts())
        );
        self.calls.set(self.calls.get() + 1);
        kept
    }
}

impl Order<BattleState> for Checked {
    fn order(&mut self, state: &BattleState, commands: Vec<Command>) -> Vec<Command> {
        let fresh = order(state, commands.clone(), &content().ai, self.cap);
        let kept = self.order.order(state, commands);
        assert_eq!(kept, fresh);
        kept
    }
}

/// [`Checked`] as a bot: the persona's plan with both halves checked.
struct CheckedBot(TurnPlan<CheckedOrder, Checked>);

/// The order half of [`Checked`], sharing its memo.
struct CheckedOrder(Rc<std::cell::RefCell<Checked>>);

impl Order<BattleState> for CheckedOrder {
    fn order(&mut self, state: &BattleState, commands: Vec<Command>) -> Vec<Command> {
        self.0.borrow_mut().order(state, commands)
    }
}

impl shuyi_core::prelude::Bot<BattleState> for CheckedBot {
    fn choose(&mut self, state: &BattleState) -> Command {
        shuyi_core::prelude::Bot::choose(&mut self.0, state)
    }
}

/// A checked persona `name` for the try of `seed`: its order and scoring
/// share one memo, as [`PersonaBot`]'s do.
fn checked(name: &str, seed: u64, calls: &Rc<std::cell::Cell<u32>>) -> CheckedBot {
    let persona = personas()[name].clone();
    let memo = Rc::new(Memo::default());
    let cap = usize::try_from(persona.settings.candidates).unwrap_or(usize::MAX);
    let make = || Checked {
        scoring: scoring_with(weights_of(&persona), Rc::clone(&memo)),
        weights: weights_of(&persona),
        memo: Rc::clone(&memo),
        order: PersonaOrder::with_memo(content().ai, cap, Rc::clone(&memo)),
        cap,
        calls: Rc::clone(calls),
    };
    let order = CheckedOrder(Rc::new(std::cell::RefCell::new(make())));
    let bot_seed = shuyi_core::bots::playtest::bot_seed(seed);
    CheckedBot(TurnPlan::new(order, make(), persona.settings, bot_seed))
}

/// Plays `state` with a checked persona on the Player phase and the enemy
/// AI on the others, for `turns`.
fn play_checked(mut state: BattleState, name: &str, seed: u64, turns: u32) -> u32 {
    let calls = Rc::new(std::cell::Cell::new(0));
    let mut bot = checked(name, seed, &calls);
    let mut enemy = BaselineBot::new(content().ai);
    let mut other = enemy;
    let mut bots: [(
        trpg_core::Phase,
        &mut dyn shuyi_core::prelude::Bot<BattleState>,
    ); 3] = [
        (trpg_core::Phase::Player, &mut bot),
        (trpg_core::Phase::Enemy, &mut enemy),
        (trpg_core::Phase::Other, &mut other),
    ];
    play(&mut state, &mut bots, turns).unwrap_or_else(|e| panic!("{e}"));
    calls.get()
}

/// Property (0537): with the memo, every score and every order of many
/// generated plans is the one worked out fresh, over each persona and
/// several seeds of small battles: a rout, a seize, a survive.
#[test]
fn the_memo_changes_no_score_and_no_order() {
    let objectives = [
        Objective::Rout { turn_limit: None },
        Objective::Seize {
            pos: Pos::new(8, 4),
            by_lord: true,
            turn_limit: None,
        },
        Objective::Survive { turns: 3 },
    ];
    let mut scored = 0;
    for (i, objective) in objectives.into_iter().enumerate() {
        let mut s = setup(vec![
            lord(player(1, 0)),
            player(2, 1),
            enemy(3, 5),
            enemy(4, 7),
        ]);
        s.objective = objective;
        for (name, seed) in [("casual", 1), ("normal", 2), ("hardcore", 3)] {
            let seed = seed + 10 * u64::try_from(i).unwrap();
            scored += play_checked(BattleState::new(s.clone()).0, name, seed, 3);
        }
    }
    assert!(scored > 1_000, "{scored} copies scored");
}

/// Property (0537) over the game's own battle: at the start of each of
/// Chapter 1's recorded line 1's Player phases, a Normal persona's next
/// decisions score and order every copy as they would fresh.
#[test]
fn the_memo_changes_nothing_on_chapter_1s_recorded_win() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let wins = Wins::embedded().unwrap_or_else(|e| panic!("{e}"));
    let def = &content.battles["ch01"];
    let lead = LeadProfile::new("Lead", LeadGender::Male);
    let setup = start_of(&content, def, GameMode::Classic, lead, wins, 0);
    let mut state = BattleState::new(setup.unwrap().unwrap()).0;
    let mut phase_start = true;
    let mut scored = 0;
    for (i, command) in wins.line("ch01", 0).unwrap().iter().enumerate() {
        play_others(&mut state, &content).unwrap();
        if phase_start {
            let calls = Rc::new(std::cell::Cell::new(0));
            let mut bot = checked("normal", u64::try_from(i).unwrap(), &calls);
            let mut copy = state.clone();
            // Two of the persona's own decisions from here.
            for _ in 0..2 {
                if copy.outcome().is_some() || legal_commands(&copy).is_empty() {
                    break;
                }
                let chosen = shuyi_core::prelude::Bot::choose(&mut bot, &copy);
                if copy.apply(&chosen).is_err() {
                    break;
                }
            }
            scored += calls.get();
        }
        phase_start = *command == Command::EndPhase;
        state.apply(command).unwrap();
    }
    assert!(scored > 1_000, "{scored} copies scored");
}
