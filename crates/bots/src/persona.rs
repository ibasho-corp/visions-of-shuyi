//! The persona bots (ticket 0506, `docs/design/playtest-bots.md`): Casual,
//! Normal and Hardcore, each the engine's turn planner ([`TurnPlan`],
//! engine#2128) with settings and weights of its own, read from
//! `crates/bots/personas.ron` (the engine's [`shuyi_core::Persona`]).
//!
//! Skill is the thinking budget and the mistakes
//! ([`PlanSettings`](shuyi_core::PlanSettings): how
//! many commands it weighs at each step, how many partial turns it keeps,
//! how many of its own commands a plan holds, on how many copies, how far
//! its pick may stray from the best); the player type is what it scores
//! ([`Weights`] over the game's [`FEATURES`]). The search is the engine's:
//! it plans only the persona's own turn and never plays the enemy's out
//! (Nick, 2026-10-21: a bot knows the danger zone and the forecasts, not
//! the enemy's mind). So are the score ([`Weighted`]), the danger zone
//! ([`Threats`]), the walk to the goals ([`GoalDistance`]) and the order
//! the commands are tried in ([`TacticsOrder`]). The game's parts are
//! here: what is counted ([`Tally`], with the danger the units stand in),
//! what each command is to the order ([`PersonaHooks`]) and the talk rule
//! ([`PersonaBot`]).

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde::Deserialize;
use shuyi_core::bots::playtest::bot_seed;
use shuyi_core::prelude::Bot;
use shuyi_core::threat::Kind;
use shuyi_core::{
    GoalDistance, Order, OrderHooks, Strike, TacticsOrder, Threat, Threats, TurnPlan, Weighted,
};
use trpg_core::{
    AiBehavior, AiWeights, BattleState, CastTarget, Command, Faction, GameMode, ItemId,
    MovementTypeId, Objective, Outcome, Phase, Pos, SideForecast, SpellId, Unit, UnitAction,
    UnitId, legal_commands, next_command, threat_area,
};

use memo::Memo;

mod memo;

/// The things a playout changed that a persona weighs, by the names
/// `personas.ron` gives them weights with, in the order of
/// [`Tally::counts`]. What each counts is [`Tally`]'s.
pub const FEATURES: [&str; 17] = [
    "won",
    "lost",
    "lord_fell",
    "unit_fell",
    "hp_lost",
    "lord_hp_lost",
    "enemy_fell",
    "progress",
    "approach",
    "exposed",
    "lord_exposed",
    "at_risk",
    "lord_at_risk",
    "counter",
    "turns",
    "items",
    "houses",
];

/// What a persona cares about each of the [`FEATURES`]: points for each
/// thing counted, added up into a playout's score (higher is better); a
/// cost is a negative weight.
pub type Weights = shuyi_core::Weights<17>;

/// The game's side of a persona: the mode it plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonaGame {
    /// The game mode it plays in.
    pub mode: GameMode,
}

/// One player type: how it thinks ([`PlanSettings`](shuyi_core::PlanSettings)),
/// what it cares about
/// (weights by the names of [`FEATURES`]) and the mode it plays.
pub type Persona = shuyi_core::Persona<PersonaGame>;

/// The personas by name, as `personas.ron` lists them.
pub type Personas = BTreeMap<String, Persona>;

/// Reads `personas.ron`, refusing a weight that names none of the
/// [`FEATURES`].
pub fn personas_from_ron(text: &str) -> Result<Personas, String> {
    let personas: Personas = ron::from_str(text).map_err(|e| format!("personas: {e}"))?;
    for (name, persona) in &personas {
        persona
            .weights(&FEATURES)
            .map_err(|e| format!("personas: {name}: {e}"))?;
    }
    Ok(personas)
}

/// `persona`'s weights; a weight naming none of the [`FEATURES`] (which
/// [`personas_from_ron`] refuses) weighs nothing.
pub fn weights_of(persona: &Persona) -> Weights {
    persona
        .weights(&FEATURES)
        .unwrap_or(shuyi_core::Weights([0; 17]))
}

/// What changed for the player between the state a decision began in and
/// the end of a playout, one count for each of the [`FEATURES`]
/// ([`Tally::counts`]), which a persona's [`Weights`] weigh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Tally {
    /// 1 if the battle was won.
    pub won: i64,
    /// 1 if the battle was lost.
    pub lost: i64,
    /// Lords that fell.
    pub lord_fell: i64,
    /// Other player units that fell.
    pub unit_fell: i64,
    /// HP the standing non-lord player units lost (less what they healed).
    pub hp_lost: i64,
    /// HP the standing lords lost (less what they healed).
    pub lord_hp_lost: i64,
    /// Enemies that fell, or went down (a boss who can't be killed).
    pub enemy_fell: i64,
    /// Progress towards the objective: in a rout, the enemies' HP taken; in
    /// a boss fight, the boss's; in a seize, how many tiles closer the
    /// nearest unit that may seize got, walking; in an escape (0319), how many units
    /// got out; nothing in a survive.
    pub progress: i64,
    /// Tiles the standing player units came closer to their goal, all
    /// added up: the nearest enemy in a rout, the boss, the tile to seize,
    /// the exit area (a unit that escaped reached it); nothing in a
    /// survive. Without it a search that looks one reply
    /// ahead has no reason to walk towards enemies that hold their ground.
    pub approach: i64,
    /// Where the playout ends, the HP the non-lord player units stand to
    /// lose in the enemies' next phase: for each, the expected damage of
    /// every enemy that can reach it (the danger zone; one that never moves
    /// only from its own tile), by the forecast a player reads off, at most
    /// its HP. Whom the enemies will choose isn't known, so every threat
    /// counts. It is the same at the start for every candidate, so it is
    /// counted at the end only.
    pub exposed: i64,
    /// The same for the lords, unless a lord is the last player unit
    /// standing where only the enemies' fall wins (a rout, a boss): then
    /// waiting can't win, and its danger isn't counted.
    pub lord_exposed: i64,
    /// Where the playout ends, the non-lord player units that would fall if
    /// every enemy that can reach them struck and hit.
    pub at_risk: i64,
    /// The same for the lords.
    pub lord_at_risk: i64,
    /// Where the playout ends, the HP the player units are expected to take
    /// back from the enemies that can reach them, by the same forecasts
    /// (the counter side), at most each enemy's HP: a sturdy unit in a
    /// guard's reach is bait as well as a target.
    pub counter: i64,
    /// Turns that began.
    pub turns: i64,
    /// Battle-pack items used.
    pub items: i64,
    /// Houses saved less houses burned, in a battle with a village goal
    /// (0313).
    pub houses: i64,
}

impl Tally {
    /// What changed from `start` to `end`, a later state of the same battle.
    pub fn between(start: &BattleState, end: &BattleState) -> Tally {
        Tally::with_memo(start, end, &Memo::default())
    }

    /// [`Tally::between`], with the walks and threat areas `memo` keeps
    /// (0537).
    fn with_memo(start: &BattleState, end: &BattleState, memo: &Memo) -> Tally {
        let danger = danger(end, memo);
        let fell = end.fallen().get(start.fallen().len()..).unwrap_or_default();
        let fell_count = |keep: &dyn Fn(&Unit) -> bool| count(fell.iter().filter(|u| keep(u)));
        let went_down = end.down().get(start.down().len()..).unwrap_or_default();
        // A beast's fall counts too: it is hostile to the player (1095).
        let enemy = |u: &&Unit| u.faction.is_hostile_to(Faction::Player);
        let hp_lost = |lord: bool| -> i64 {
            start
                .units()
                .iter()
                .filter(|u| u.faction == Faction::Player && u.is_lord == lord)
                .filter_map(|u| Some(i64::from(u.hp - end.unit(u.id)?.hp)))
                .sum()
        };
        Tally {
            won: i64::from(end.outcome() == Some(Outcome::Victory)),
            lost: i64::from(end.outcome() == Some(Outcome::Defeat)),
            lord_fell: fell_count(&|u| u.faction == Faction::Player && u.is_lord),
            unit_fell: fell_count(&|u| u.faction == Faction::Player && !u.is_lord),
            hp_lost: hp_lost(false),
            lord_hp_lost: hp_lost(true),
            enemy_fell: count(fell.iter().chain(went_down).filter(enemy)),
            progress: progress(start, end, memo),
            approach: approach(start, end, memo),
            exposed: danger.exposed,
            lord_exposed: danger.lord_exposed,
            at_risk: danger.at_risk,
            lord_at_risk: danger.lord_at_risk,
            counter: danger.counter,
            turns: i64::from(end.turn()) - i64::from(start.turn()),
            items: count(start.pack().items.iter()) - count(end.pack().items.iter()),
            houses: houses(end) - houses(start),
        }
    }

    /// The counts in the order of [`FEATURES`], for [`Weights::score`].
    pub fn counts(&self) -> [i64; 17] {
        [
            self.won,
            self.lost,
            self.lord_fell,
            self.unit_fell,
            self.hp_lost,
            self.lord_hp_lost,
            self.enemy_fell,
            self.progress,
            self.approach,
            self.exposed,
            self.lord_exposed,
            self.at_risk,
            self.lord_at_risk,
            self.counter,
            self.turns,
            self.items,
            self.houses,
        ]
    }
}

/// Houses saved less houses burned so far.
fn houses(state: &BattleState) -> i64 {
    state
        .village()
        .map_or(0, |v| i64::from(v.saved()) - i64::from(v.lost()))
}

fn count<T>(items: impl Iterator<Item = T>) -> i64 {
    i64::try_from(items.count()).unwrap_or(i64::MAX)
}

/// [`Tally::progress`].
fn progress(start: &BattleState, end: &BattleState, memo: &Memo) -> i64 {
    match start.objective() {
        Objective::Rout { .. } => enemy_hp(start) - enemy_hp(end),
        Objective::DefeatUnit { unit, .. } => hp_of(start, unit) - hp_of(end, unit),
        Objective::Seize { pos, by_lord, .. } => {
            seize_distance(start, pos, by_lord, memo) - seize_distance(end, pos, by_lord, memo)
        }
        Objective::Escape { .. } | Objective::WayDown { .. } => {
            count(end.escaped().iter()) - count(start.escaped().iter())
        }
        Objective::Survive { .. } => 0,
    }
}

/// [`Tally::approach`].
fn approach(start: &BattleState, end: &BattleState, memo: &Memo) -> i64 {
    let (Some(before), Some(after)) = (Goals::of(start, memo), Goals::of(end, memo)) else {
        return 0;
    };
    let player = start
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player);
    player
        .filter_map(|u| {
            let from = i64::from(before.distance(start, u, u.pos)?);
            if end.escaped().iter().any(|e| e.id == u.id) {
                return Some(from);
            }
            let now = end.unit(u.id)?;
            Some(from - i64::from(after.distance(end, now, now.pos)?))
        })
        .sum()
}

/// How far, walking, each tile is from the objective's goals (an enemy in
/// a rout, the boss, the tile to seize, the exit area's tiles; and a
/// village's standing houses): the engine's [`GoalDistance`], as the enemy
/// AI walks ([`next_command`]), kept in a [`Memo`] for the next state with
/// the same goals.
struct Goals {
    walk: Rc<RefCell<GoalDistance<MovementTypeId>>>,
}

impl Goals {
    /// The goals of `state`'s objective; `None` in a survive, or with none
    /// left.
    fn of(state: &BattleState, memo: &Memo) -> Option<Goals> {
        let goals: Vec<Pos> = match state.objective() {
            Objective::Rout { .. } => {
                let enemies = state.units().iter().filter(|u| u.faction == Faction::Enemy);
                enemies.map(|u| u.pos).collect()
            }
            Objective::DefeatUnit { unit, .. } => {
                state.unit(unit).map(|u| u.pos).into_iter().collect()
            }
            Objective::Seize { pos, .. } => vec![pos],
            Objective::Escape { area } | Objective::WayDown { area, .. } => {
                let tiles = state.map().tiles.positions();
                tiles.filter(|&p| area.contains(p)).collect()
            }
            Objective::Survive { .. } => Vec::new(),
        };
        // The houses still standing are goals too: a race to them (0313).
        let houses = state
            .village()
            .into_iter()
            .flat_map(trpg_core::Village::standing);
        let goals: Vec<Pos> = goals.into_iter().chain(houses).collect();
        (!goals.is_empty()).then(|| Goals::to(state, goals, memo))
    }

    /// The walk to `goals` in `state`.
    fn to(state: &BattleState, goals: Vec<Pos>, memo: &Memo) -> Goals {
        Goals {
            walk: memo.goals(state, goals),
        }
    }

    /// How far `unit` would walk from `pos` to the nearest goal in `state`
    /// (stepping onto a goal's tile is free); `None` if it can't get there.
    fn distance(&self, state: &BattleState, unit: &Unit, pos: Pos) -> Option<u32> {
        let movement = unit.movement_type(state.classes().get(&unit.class)?);
        let tiles = &state.map().tiles;
        let cost = |tile: Pos| {
            let terrain = tiles.get(tile)?;
            state.terrain().move_cost(*terrain, movement).map(u32::from)
        };
        self.walk.borrow_mut().distance(movement, pos, cost)
    }
}

/// [`Tally::exposed`] and the rest, apart and for the lords.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Danger {
    exposed: i64,
    lord_exposed: i64,
    at_risk: i64,
    lord_at_risk: i64,
    counter: i64,
}

/// The danger the player's units stand in, in `state` ([`Tally::exposed`]):
/// [`Threats::danger`] on each, by the forecasts a player reads, each
/// enemy's struck-back HP at most its own.
fn danger(state: &BattleState, memo: &Memo) -> Danger {
    let threats = threats(state, memo);
    let mut out = Danger::default();
    // A lord left alone has nobody to wait for: where only the enemies'
    // fall wins, waiting can't, so its danger doesn't hold it back. Where
    // walking wins (an escape, a seize) or waiting does (a survive), it
    // still does (0518).
    let must_fight = matches!(
        state.objective(),
        Objective::Rout { .. } | Objective::DefeatUnit { .. }
    );
    let alone = must_fight
        && !state
            .units()
            .iter()
            .any(|u| u.faction == Faction::Player && !u.is_lord);
    for unit in state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player)
    {
        let strike = |enemy: &UnitId| {
            let forecast = state.threat_forecast(*enemy, unit.id)?;
            let back = forecast.defender.as_ref().map_or(0, expected_damage) / 100;
            let enemy_hp = state.unit(*enemy).map_or(0, |e| i64::from(e.hp));
            Some(
                Strike::DEFAULT
                    .with_expected(expected_damage(&forecast.attacker))
                    .with_all_hit(i64::from(forecast.attacker_all_hit()))
                    .with_struck_back(back.min(enemy_hp) * 100),
            )
        };
        let danger = threats.danger(unit.pos, strike);
        out.counter += danger.struck_back / 100;
        let hp = i64::from(unit.hp);
        let exposed = (danger.expected / 100).min(hp);
        // A standing unit has at least 1 HP.
        let at_risk = i64::from(danger.worst >= hp);
        if unit.is_lord && alone {
        } else if unit.is_lord {
            out.lord_exposed += exposed;
            out.lord_at_risk += at_risk;
        } else {
            out.exposed += exposed;
            out.at_risk += at_risk;
        }
    }
    out
}

/// Each enemy of the player and the tiles it can strike in its next
/// phase: the danger zone, one enemy at a time, as the player sees it (one
/// that never moves only from its own tile), as `memo` keeps them.
fn threats(state: &BattleState, memo: &Memo) -> Threats<UnitId> {
    let areas = memo.threats(state).into_iter();
    areas
        .map(|(id, area)| Threat::new(id, (*area).clone()))
        .collect()
}

/// The damage of `side`'s strikes if every one hits.
fn all_hit(side: &SideForecast) -> i64 {
    i64::from(side.all_hit())
}

/// The HP of the enemies on the map.
fn enemy_hp(state: &BattleState) -> i64 {
    let enemies = state.units().iter().filter(|u| u.faction == Faction::Enemy);
    enemies.map(|u| i64::from(u.hp)).sum()
}

/// Unit `id`'s HP, 0 once it has fallen.
fn hp_of(state: &BattleState, id: UnitId) -> i64 {
    state.unit(id).map_or(0, |u| i64::from(u.hp))
}

/// How far the nearest player unit that may seize stands from `pos`,
/// walking (the engine's [`GoalDistance`], as [`Tally::approach`]
/// measures): as the crow flies, a lord on `ch03`'s shore came "closer" to
/// the scriptorium by walking away from the causeway, and stayed there
/// (0849). As the crow flies only when none can walk there; 0 if there is
/// none.
fn seize_distance(state: &BattleState, pos: Pos, by_lord: bool, memo: &Memo) -> i64 {
    let may_seize = |u: &&Unit| u.faction == Faction::Player && (u.is_lord || !by_lord);
    let goals = Goals::to(state, vec![pos], memo);
    let units = || state.units().iter().filter(may_seize);
    let walking = units()
        .filter_map(|u| goals.distance(state, u, u.pos))
        .min();
    i64::from(
        walking
            .or_else(|| units().map(|u| Pos::manhattan(u.pos, pos)).min())
            .unwrap_or(0),
    )
}

/// The game's counts of its [`FEATURES`] between the state a decision
/// began in and where a playout got to ([`Tally::counts`]).
pub type Counts = Box<dyn Fn(&BattleState, &BattleState, Phase) -> [i64; 17]>;

/// A persona's scoring of a playout: the engine's [`Weighted`], its
/// [`Weights`] over the [`Tally`] from the decision's start. Personas play
/// the Player phase, so the side is always the player's.
///
/// It keeps the walks and threat areas it works out (`persona::memo`,
/// 0537), so one scoring is for one battle.
pub type Scoring = Weighted<Counts, 17>;

/// Scoring by `weights`, with a memo of its own.
pub fn scoring(weights: Weights) -> Scoring {
    scoring_with(weights, Rc::default())
}

/// Scoring by `weights`, with the walks and threat areas `memo` keeps.
fn scoring_with(weights: Weights, memo: Rc<Memo>) -> Scoring {
    Weighted {
        weights,
        counts: Box::new(move |start, end, _| Tally::with_memo(start, end, &memo).counts()),
    }
}

/// The candidates a persona weighs, best-looking first: the engine's
/// [`TacticsOrder`] with the game's [`PersonaHooks`] (engine#2132,
/// engine#2148), as [`order`] lists them. Like [`Scoring`], it keeps what
/// it works out, for one battle.
#[derive(Debug, Clone)]
pub struct PersonaOrder {
    tactics: TacticsOrder<PersonaHooks>,
}

impl PersonaOrder {
    /// The order with `ai`'s pick, trying `cap` candidates, with a memo of
    /// its own.
    pub fn new(ai: AiWeights, cap: usize) -> Self {
        PersonaOrder::with_memo(ai, cap, Rc::default())
    }

    /// [`PersonaOrder::new`], with the walks and threat areas `memo` keeps.
    fn with_memo(ai: AiWeights, cap: usize, memo: Rc<Memo>) -> Self {
        let hooks = PersonaHooks {
            ai,
            memo,
            waits: Vec::new(),
            threats: Threats::default(),
            goals: None,
            covers: Vec::new(),
            foes: true,
            ways: Vec::new(),
        };
        PersonaOrder {
            tactics: TacticsOrder::new(hooks, cap).with_targets_after_steps(true),
        }
    }
}

impl Order<BattleState> for PersonaOrder {
    fn order(&mut self, state: &BattleState, commands: Vec<Command>) -> Vec<Command> {
        // A cover is each unit's best wait of all: [`covers`] weighs them
        // all before any is classified.
        let waits = commands.iter().filter_map(|command| match command {
            Command::Act {
                unit,
                dest,
                action: UnitAction::Wait,
                ..
            } => Some((*unit, *dest, command.clone())),
            _ => None,
        });
        self.tactics.hooks.waits = waits.collect();
        self.tactics.order(state, commands)
    }
}

/// `commands` (the legal commands of `state`) as a persona tries them, the
/// engine's [`TacticsOrder`] (its module docs give the steps) with what
/// [`PersonaHooks`] makes of each command:
///
/// 1. each unit's best attack (the most expected damage dealt, then the
///    least taken back, of every target, weapon, art and active and every
///    tile), the best first, so that every unit that can strike has a say
///    before any unit's second way of striking;
/// 2. the baseline's own pick ([`next_command`] with `ai`), so a persona
///    can always do what the enemy AI would, moves towards the enemy
///    included;
/// 3. the heals (an item used on, or a heal cast at, a wounded unit), the
///    most wounded first, one for each wounded unit and remedy (the same
///    Potion in two pack slots, or used by any unit in reach, is one heal),
///    from a healer's own tile if one can: else a wounded lord's heals fill
///    every place tried and no advance is ever weighed (0519);
/// 4. each ready unit's escape, once, on an escape map (0517), and its
///    seize on a seize map: in the rest the cap cut it, and a lord
///    standing on the tile never took it (0849);
/// 5. in a survive, each ready unit's cover, while an enemy can reach a
///    lord: waiting on the tile that keeps the most of those enemies off
///    the lord, the most first (0526);
/// 6. each ready unit's advance: waiting on the tile it can reach that is
///    nearest the objective's goals, walking (the engine's
///    [`GoalDistance`]), if that is nearer than where it stands;
/// 7. each ready unit's hold: waiting on the tile it can reach that no
///    enemy can strike next phase (the danger zone), nearest the
///    objective's goals, if it isn't its advance; in a survive, which has
///    no goals, only for a unit in an enemy's reach, nearest where it
///    stands (ADR-0115, 0529);
/// 8. each unit's best attack on each of its other targets, the best
///    first: after every unit's move, so that units with several targets
///    each don't fill the places tried with blows and leave a sturdier
///    unit's advance out (0523);
/// 9. the other attacks: each other way of striking (weapon, art or
///    active) once, from its best tile, the best first;
/// 10. the rest in the legal order, but for its unit actions when no
///     enemy of the player is left on the map: a player with nothing left
///     to fear doesn't wander, it walks to the goal (0517);
/// 11. ending the phase last, in place of the last of the first `cap`, so
///     the cap never cuts it.
///
/// `Equip` is dropped (an attack equips its weapon) and so is `Talk` (the
/// persona talks before it plans, [`PersonaBot`]).
pub fn order(
    state: &BattleState,
    commands: Vec<Command>,
    ai: &AiWeights,
    cap: usize,
) -> Vec<Command> {
    PersonaOrder::new(*ai, cap).order(state, commands)
}

/// The game's side of a persona's [`TacticsOrder`]: what each command is
/// ([`OrderHooks::classify`]), the enemy AI's own pick, the walk to the
/// goals and the danger zone, built for each state in
/// [`OrderHooks::prepare`].
#[derive(Debug, Clone)]
pub struct PersonaHooks {
    /// The enemy AI's weights, for the baseline's own pick.
    ai: AiWeights,
    memo: Rc<Memo>,
    /// Each unit waiting on each tile it can reach, of the commands given.
    waits: Vec<(UnitId, Pos, Command)>,
    threats: Threats<UnitId>,
    goals: Option<Goals>,
    /// Each unit's cover ([`covers`]), with how good it is.
    covers: Vec<(Command, (i64, i64))>,
    /// Whether an enemy of the player is left on the map.
    foes: bool,
    /// The ways of striking, heals and escapes seen, by number.
    ways: Vec<Way>,
}

impl std::fmt::Debug for Goals {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Goals")
    }
}

impl Clone for Goals {
    fn clone(&self) -> Self {
        Goals {
            walk: Rc::clone(&self.walk),
        }
    }
}

/// What a strike, a heal or an escape is one of, numbered for the
/// engine's [`Kind`]: an action with its target left out, or a heal.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Way {
    Action(UnitAction),
    Heal(Heal),
}

impl PersonaHooks {
    /// `way`'s number, numbered when first seen.
    fn number(&mut self, way: Way) -> u32 {
        let index = self.ways.iter().position(|w| *w == way).unwrap_or_else(|| {
            self.ways.push(way);
            self.ways.len() - 1
        });
        u32::try_from(index).unwrap_or(u32::MAX)
    }
}

impl OrderHooks<BattleState> for PersonaHooks {
    type Piece = UnitId;

    fn prepare(&mut self, state: &BattleState) {
        self.threats = threats(state, &self.memo);
        self.goals = Goals::of(state, &self.memo);
        self.foes = state
            .units()
            .iter()
            .any(|u| u.faction.is_hostile_to(Faction::Player));
        self.covers = covers(state, &self.threats, std::mem::take(&mut self.waits));
        self.ways.clear();
    }

    fn classify(&mut self, state: &BattleState, command: &Command) -> Kind<UnitId> {
        let (unit, dest, action) = match command {
            Command::Equip { .. } | Command::Talk { .. } => return Kind::Drop,
            // Tried only as the baseline's pick.
            Command::SetMount { .. } => return Kind::Spare { step: None },
            Command::EndPhase => return Kind::End,
            Command::MoveAfter { .. } => return Kind::Other,
            Command::Act {
                unit, dest, action, ..
            } => (*unit, *dest, action),
        };
        if let Ok(preview) = state.preview_attack(unit, dest, action) {
            let forecast = preview.forecast;
            let taken = forecast.defender.as_ref().map_or(0, expected_damage);
            let (piece, target) = attack_key(command);
            return Kind::Strike {
                piece,
                target,
                way: self.number(Way::Action(without_target(action))),
                value: (expected_damage(&forecast.attacker), -taken),
            };
        }
        if let Some((missing, heal)) = heal_need(state, unit, dest, action) {
            let stays = state.unit(unit).is_some_and(|u| u.pos == dest);
            let (Heal::Item(target, _) | Heal::Spell(target, _)) = heal;
            return Kind::Extra {
                group: 0,
                value: (missing, i64::from(stays)),
                once: Some((target, None, self.number(Way::Heal(heal)))),
            };
        }
        if matches!(action, UnitAction::Escape | UnitAction::Seize) {
            return Kind::Extra {
                group: 1,
                value: (0, 0),
                once: Some((unit, None, self.number(Way::Action(action.clone())))),
            };
        }
        if let Some((_, value)) = self.covers.iter().find(|(c, _)| c == command) {
            return Kind::Extra {
                group: 2,
                value: *value,
                once: None,
            };
        }
        let step = (*action == UnitAction::Wait).then_some((unit, dest));
        match step {
            _ if !self.foes => Kind::Spare { step },
            Some((piece, dest)) => Kind::Step { piece, dest },
            None => Kind::Other,
        }
    }

    fn pick(&mut self, state: &BattleState) -> Option<Command> {
        next_command(state, &self.ai)
    }

    fn at(&self, state: &BattleState, piece: UnitId) -> Option<Pos> {
        state.unit(piece).map(|u| u.pos)
    }

    /// The walk to the goals; with no goals (a survive), how far from
    /// where the unit stands, and only for a unit an enemy can strike: a
    /// hold is its way out of reach (0529, ADR-0115). Without that a
    /// wounded unit in a survive had no way out to try but a potion, a
    /// cover, or the enemy AI's own charge: Hardcore left units in reach
    /// that its scoring knew could fall (Chapter 5, 35 of its 58 deaths
    /// over 100 tries) and drank every potion it had.
    fn distance(&mut self, state: &BattleState, piece: UnitId, from: Pos) -> Option<u32> {
        let unit = state.unit(piece)?;
        match &self.goals {
            Some(goals) => goals.distance(state, unit, from),
            None => (!self.threats.safe(unit.pos)).then(|| Pos::manhattan(unit.pos, from)),
        }
    }

    fn safe(&self, _: &BattleState, at: Pos) -> bool {
        self.threats.safe(at)
    }
}

/// `action` with the unit it strikes left out: its way of striking.
fn without_target(action: &UnitAction) -> UnitAction {
    let mut way = action.clone();
    match &mut way {
        UnitAction::Attack { target, .. }
        | UnitAction::Cast {
            target: CastTarget::Unit(target),
            ..
        } => *target = UnitId(0),
        _ => {}
    }
    way
}

/// Each ready unit's cover, the most covering first, with how good it is
/// (the enemies kept off, less the distance to the nearest lord): of
/// `waits` (each unit waiting on each tile it can reach), the one that
/// keeps the most enemies off the lords they can strike now, their reach
/// worked out again with the unit standing there, if it keeps any off: a
/// unit in the doorway they must come through. Of two alike, the one
/// nearer the lord: in the doorway, not on the quay in front of it, where
/// more can strike it. A lord isn't its own cover, and an enemy that never
/// moves can't be kept off.
///
/// Only in a survive: without it a hold, which has no goals to advance on,
/// weighed only attacks, and no unit ever stood in the door between the
/// lead and the enemy that killed it (0526). Where there are goals, the
/// advances and holds are the units' moves, and covers before them filled
/// the places tried: Normal won `ch02` with nobody dying 13 to 18
/// times in 100 less.
fn covers(
    state: &BattleState,
    threats: &Threats<UnitId>,
    waits: Vec<(UnitId, Pos, Command)>,
) -> Vec<(Command, (i64, i64))> {
    if !matches!(state.objective(), Objective::Survive { .. }) {
        return Vec::new();
    }
    let moves = |id: &UnitId| {
        state
            .unit(*id)
            .is_some_and(|e| e.ai != AiBehavior::Stationary)
    };
    // Each lord in reach, and the enemies that move and can strike it.
    let lords: Vec<(Pos, Vec<UnitId>)> = state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player && u.is_lord)
        .map(|lord| {
            let foes = threats.reaches(lord.pos).filter(|id| moves(id));
            (lord.pos, foes.copied().collect::<Vec<_>>())
        })
        .filter(|(_, foes)| !foes.is_empty())
        .collect();
    let reaching = |at: Pos| -> Vec<UnitId> { threats.reaches(at).copied().collect() };
    let mut units = state.units().to_vec();
    // Each unit's best yet: the enemies kept off, the tile's distance to
    // the nearest lord, the command.
    let mut best: Vec<(usize, u32, UnitId, Command)> = Vec::new();
    for (id, dest, command) in waits {
        let Some(at) = units.iter().position(|u| u.id == id && !u.is_lord) else {
            continue;
        };
        // A tile none of them can step on can't keep them off.
        let there = reaching(dest);
        let in_way = |(_, foes): &(Pos, Vec<UnitId>)| foes.iter().any(|e| there.contains(e));
        if !lords.iter().any(in_way) {
            continue;
        }
        let from = std::mem::replace(&mut units[at].pos, dest);
        let reaches = |enemy: UnitId, lord: Pos| {
            let Some(e) = state.unit(enemy) else {
                return false;
            };
            let ranges = state.threat_ranges(e);
            let (map, terrain, classes) = (state.map(), state.terrain(), state.classes());
            threat_area(map, terrain, classes, &units, enemy, &ranges)
                .is_ok_and(|area| area.contains(lord))
        };
        let kept_off: usize = lords
            .iter()
            .map(|(lord, foes)| foes.iter().filter(|&&e| !reaches(e, *lord)).count())
            .sum();
        units[at].pos = from;
        let near = lords
            .iter()
            .map(|(lord, _)| Pos::manhattan(*lord, dest))
            .min();
        let near = near.unwrap_or(u32::MAX);
        match best.iter_mut().find(|b| b.2 == id) {
            Some(b) if (kept_off, Reverse(near)) > (b.0, Reverse(b.1)) => {
                *b = (kept_off, near, id, command);
            }
            None if kept_off > 0 => best.push((kept_off, near, id, command)),
            _ => {}
        }
    }
    best.sort_by_key(|b| (Reverse(b.0), b.1));
    let value = |kept_off: usize, near: u32| {
        let kept_off = i64::try_from(kept_off).unwrap_or(i64::MAX);
        (kept_off, -i64::from(near))
    };
    best.into_iter()
        .map(|(kept_off, near, _, c)| (c, value(kept_off, near)))
        .collect()
}

/// The unit acting and the unit it strikes, of an attack.
fn attack_key(command: &Command) -> (UnitId, Option<UnitId>) {
    match command {
        Command::Act {
            unit,
            action: UnitAction::Attack { target, .. },
            ..
        }
        | Command::Act {
            unit,
            action:
                UnitAction::Cast {
                    target: CastTarget::Unit(target),
                    ..
                },
            ..
        } => (*unit, Some(*target)),
        Command::Act { unit, .. } => (*unit, None),
        _ => (UnitId(0), None),
    }
}

/// The expected damage of `side`'s strikes, in hundredths of an HP.
fn expected_damage(side: &SideForecast) -> i64 {
    all_hit(side) * i64::from(side.hit)
}

/// Who a heal is for and what it uses: the pack's item or the spell. Two
/// heals alike but for the healer (or the pack slot) are one to a persona.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Heal {
    Item(UnitId, ItemId),
    Spell(UnitId, SpellId),
}

/// The HP its target is missing, and the [`Heal`], if `action` is a heal:
/// an item used on, or a heal spell cast at, a wounded unit.
fn heal_need(
    state: &BattleState,
    unit: UnitId,
    dest: Pos,
    action: &UnitAction,
) -> Option<(i64, Heal)> {
    let heal = match action {
        UnitAction::UseItem { pack_index, target } => {
            Heal::Item(*target, state.pack().items.get(*pack_index)?.clone())
        }
        UnitAction::Cast {
            spell,
            target: CastTarget::Unit(target),
            ..
        } if state.preview_heal(unit, dest, action).is_some() => {
            Heal::Spell(*target, spell.clone())
        }
        _ => return None,
    };
    let (Heal::Item(target, _) | Heal::Spell(target, _)) = &heal;
    let target = state.unit(*target)?;
    let missing = i64::from(target.stats.hp - target.hp);
    (missing > 0).then_some((missing, heal))
}

/// A persona playing the Player phase: the engine's [`TurnPlan`] with the
/// persona's order and scoring.
///
/// Talking costs nothing (the unit can still act), so before planning it
/// issues each talk it can, once per battle (each pair of units once,
/// whichever starts it).
pub struct PersonaBot {
    plan: TurnPlan<PersonaOrder, Scoring>,
    talked: Vec<(UnitId, UnitId)>,
}

impl PersonaBot {
    /// `persona` for the try of `seed`, its order taking the enemy AI's
    /// own pick with `ai`'s weights.
    pub fn new(persona: &Persona, ai: AiWeights, seed: u64) -> Self {
        let cap = usize::try_from(persona.settings.candidates).unwrap_or(usize::MAX);
        // The order and the scoring ask for the same walks and areas.
        let memo = Rc::new(Memo::default());
        let order = PersonaOrder::with_memo(ai, cap, Rc::clone(&memo));
        let scoring = scoring_with(weights_of(persona), memo);
        PersonaBot {
            plan: TurnPlan::new(order, scoring, persona.settings, bot_seed(seed)),
            talked: Vec::new(),
        }
    }

    /// A talk between two units that haven't talked yet (either way
    /// round), if one is legal now.
    fn talk(&mut self, state: &BattleState) -> Option<Command> {
        let talked = |a: UnitId, b: UnitId| self.talked.iter().any(|&p| p == (a, b) || p == (b, a));
        let talk = legal_commands(state)
            .into_iter()
            .find(|c| matches!(c, Command::Talk { unit, target, .. } if !talked(*unit, *target)))?;
        if let Command::Talk { unit, target, .. } = talk {
            self.talked.push((unit, target));
        }
        Some(talk)
    }
}

impl Bot<BattleState> for PersonaBot {
    fn choose(&mut self, state: &BattleState) -> Command {
        match self.talk(state) {
            Some(talk) => talk,
            None => self.plan.choose(state),
        }
    }
}

#[cfg(test)]
mod tests;
