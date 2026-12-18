//! Element states on tiles and the table of how an element reacts with a
//! tile (`docs/design/magic.md`, *Element states on tiles*). The battle
//! carries the reactions out ([`crate::battle`], *Element states*); this
//! module holds the data and the lookups.
//!
//! # Rules
//!
//! - **A tile's state** ([`BattleMap::tile_state`]) is the state stored on
//!   it ([`TileStates`], made by a reaction or the battle file), else the
//!   state its terrain always holds (`water` and `sea` are wet, `ice` is
//!   frozen, `burning` is burning: [`ElementRules::terrains`]). A tile
//!   holds at most one: a new state replaces the old one.
//! - **States that are terrain.** A state that changes what a tile *is*
//!   changes its terrain, as today's terrain magic does, so movement and
//!   combat read it with no more rules: frozen water or sea becomes `ice`
//!   (its [`TerrainState::over`]), and any other state set on `ice` puts
//!   back what was under it ([`TileStates::under`], else the first of
//!   `over`). Burning is the `burning` terrain ([`BurningRule`]), timed by
//!   the battle's burning list.
//! - **States that add rules** ([`StateDef`]): oily ground costs more to
//!   move onto ([`BattleMap::move_cost`]), steam stops attacks from 2 tiles
//!   or more into or out of it ([`StateDef::blocks_range`]), a charged tile
//!   hurts a unit that ends a move on it ([`StateDef::shock`]).
//! - **How long.** A stored state's rounds count down at the start of the
//!   phase of the side that made it; at 0 it ends, leaving its `then`
//!   state if any (charged and frozen leave wet). A battle file's states
//!   last for good.
//! - **The table** ([`ElementRules::reaction`]): the tile's stored state
//!   decides which row applies; without one, a row for its terrain, then
//!   one for the state its terrain holds, then the open-ground row (a tile
//!   a ground unit can stand on, [`ElementRules::ground`], holding no
//!   state). A row is a list of [`ReactionEffect`]s, done in order.
//! - **Marks** ([`MarkRules`], ticket 1439): an element a hit leaves on a
//!   unit ([`Mark`]) and the table of what a second element does with it
//!   ([`PairReaction`], keyed by the two elements in either order). The
//!   battle carries them out ([`crate::battle`], *Marks*).

use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::battle::Phase;
use crate::geom::Pos;
use crate::magic::Element;
use crate::map::BattleMap;
use crate::stats::{StatKind, StatValue};
use crate::terrain::{MovementTypeId, TerrainId, TerrainTable};

/// String id of a tile state, e.g. `"wet"`.
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct StateId(pub String);

impl StateId {
    /// An id from a string.
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }
}

/// One tile state's rules.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StateDef {
    /// Rounds it lasts once made; `None`: for good.
    pub rounds: Option<u8>,
    /// The state it leaves when it ends (charged and frozen leave wet).
    pub then: Option<StateId>,
    /// Added to the cost of moving onto the tile (oily).
    pub move_cost: u8,
    /// Damage to a unit that ends a move on the tile (charged).
    pub shock: StatValue,
    /// Attacks into or out of the tile from this many tiles or more are
    /// impossible (steam: 2).
    pub blocks_range: Option<u32>,
}

/// The state a terrain always holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TerrainState {
    /// The state.
    pub state: StateId,
    /// The terrains that become this one when they get its state (`ice`
    /// over `water` and `sea`); empty for most.
    pub over: Vec<TerrainId>,
}

/// How a tile burns (`magic.md`, *Terrain magic*): it becomes `terrain`
/// until its side's next phase, then the terrain `leaves` names for it
/// (`forest` leaves `burnt`), else what it was; a unit on it then takes
/// `damage` (never below 1 HP).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BurningRule {
    /// The burning terrain.
    pub terrain: TerrainId,
    /// Damage to a unit on the tile when it burns out.
    pub damage: StatValue,
    /// What a burnt tile becomes, by its terrain before.
    pub leaves: BTreeMap<TerrainId, TerrainId>,
}

/// What a reaction row is keyed on, besides the element.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum On {
    /// A tile in this state.
    State(StateId),
    /// A tile of this terrain.
    Terrain(TerrainId),
    /// Open ground holding no state.
    Ground,
}

/// One thing a reaction does. "The unit" is the one on the reacting tile.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ReactionEffect {
    /// The tile's state becomes this one.
    Set(StateId),
    /// The tile's stored state ends.
    Clear,
    /// The tile starts burning ([`BurningRule`]).
    Ignite,
    /// A burning tile goes out at once, as if burnt out, with no damage.
    PutOut,
    /// A burning tile burns this many rounds longer.
    Longer(u8),
    /// Every tile in state `through` connected to this one (oily) starts
    /// burning, and each unit on them takes `damage`.
    Blaze {
        /// The state that carries the fire.
        through: StateId,
        /// Damage to each unit on those tiles.
        damage: StatValue,
    },
    /// The unit, if it can't stand on the tile now, takes this much and
    /// goes to the nearest free tile it can stand on.
    Bump(StatValue),
    /// The unit can't move during its next phase.
    Root,
    /// Every other unit on tiles in state `through` (wet) connected to
    /// this one, within `reach` tiles, takes half the hit's damage.
    Shock {
        /// The state that carries it.
        through: StateId,
        /// How far it goes.
        reach: u32,
    },
    /// The unit takes this much.
    Hurt(StatValue),
    /// The units on the 4 tiles around take this much.
    HurtAround(StatValue),
    /// The 4 tiles around, those of open ground holding no state, get
    /// this state.
    Swirl(StateId),
    /// The fire jumps one tile onward (from the attacker through the tile),
    /// onto a tile Fire would set burning.
    Onward,
    /// The unit is pushed one tile onward, as by Shove, taking this much if
    /// it hits something.
    Push(StatValue),
}

/// Every tile state and reaction (`assets/data/elements.ron`). Empty by
/// default: then no tile has a state and nothing reacts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ElementRules {
    /// The states, by id.
    pub states: BTreeMap<StateId, StateDef>,
    /// The terrains that always hold a state.
    pub terrains: BTreeMap<TerrainId, TerrainState>,
    /// How tiles burn, if they can.
    pub burning: Option<BurningRule>,
    /// The movement type whose units say what open ground is.
    pub ground: Option<MovementTypeId>,
    /// The reaction table: what each element does to each kind of tile.
    pub reactions: BTreeMap<(Element, On), Vec<ReactionEffect>>,
    /// Powder kegs' numbers ([`KegRules`]).
    pub keg: KegRules,
    /// Elements left on units and their pair reactions ([`MarkRules`]).
    pub marks: MarkRules,
    /// When the lead may change element ([`LeadSwitch`]).
    pub lead_switch: LeadSwitch,
}

/// When the lead may pick its element (`magic.md`, *The lead picks one*;
/// [`crate::battle::Command::PickElement`]): one setting in the data, so a
/// switch during battle can be turned on later.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum LeadSwitch {
    /// Before each battle: in Preparations, or before the battle's first
    /// action (a battle without Preparations).
    #[default]
    BeforeBattle,
    /// Also during battle: in any Player Phase, before the lead acts.
    DuringBattle,
}

/// String id of a pair reaction, e.g. `"melt"` (the language files name
/// it; 1440).
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ReactionId(pub String);

impl ReactionId {
    /// An id from a string.
    pub fn new(id: &str) -> Self {
        Self(id.to_owned())
    }
}

/// One thing a pair reaction does (`magic.md`, *An element left on a
/// unit*). "The target" is the marked unit the second element hit; "the
/// hit" is the strike that reacted.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MarkEffect {
    /// The hit's damage times this percent (melt: 150), after mitigation,
    /// before a crit, rounded down.
    Multiply(StatValue),
    /// This much more damage on the hit (ignite: 5), before a crit.
    Plus(StatValue),
    /// The target's tile catches fire, if Fire would set it burning (a
    /// forest, oily ground): it reacts with Fire.
    Burn,
    /// The target can't move during its next phase.
    Root,
    /// Half the hit's damage to every other unit marked with `mark` within
    /// `reach` tiles of the target (charged: Water, 2).
    Jump {
        /// The mark that draws it.
        mark: Element,
        /// How far it goes.
        reach: u32,
    },
    /// The target's stat changes until the end of its next phase
    /// (brittle: Def −3).
    Stat(StatKind, StatValue),
    /// The units on the 4 tiles around the target take this much.
    HurtAround(StatValue),
    /// The units on the 4 tiles around the target are pushed 1 tile away
    /// from it (Shove's rule, nothing more if they hit something).
    PushAround,
    /// The units on the 4 tiles around the target are marked with this
    /// element (swirl), unless they hold another mark already.
    Spread(Element),
}

/// A pair reaction: its id and what it does, in order. No effects: the
/// mark is only used up (washed off).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PairReaction {
    /// Its id.
    pub id: ReactionId,
    /// What it does, in order.
    pub effects: Vec<MarkEffect>,
}

impl PairReaction {
    /// What it does to the hit's damage, if anything.
    pub fn boost(&self) -> Option<HitBoost> {
        let mut boost = HitBoost::default();
        for effect in &self.effects {
            match *effect {
                MarkEffect::Multiply(percent) => boost.percent = percent,
                MarkEffect::Plus(plus) => boost.plus += plus,
                _ => {}
            }
        }
        (boost != HitBoost::default()).then_some(boost)
    }
}

/// The marks' rules (`magic.md`, *An element left on a unit*;
/// `elements.ron`'s `marks`). The default has no pairs: then a mark never
/// reacts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkRules {
    /// The marked unit's own phases a mark lasts, counted at their ends
    /// (1: until the end of its next phase).
    pub phases: u8,
    /// The tile states whose units count as marked with an element, when
    /// they hold no mark of their own (wet: Water).
    pub tiles: BTreeMap<StateId, Element>,
    /// The Mov a mark of an element takes away (Oil: 1).
    pub slows: BTreeMap<Element, StatValue>,
    /// The pair reactions, by their two elements in order
    /// ([`MarkRules::pair`]).
    pub pairs: BTreeMap<(Element, Element), PairReaction>,
}

impl Default for MarkRules {
    fn default() -> Self {
        Self {
            phases: 1,
            tiles: BTreeMap::new(),
            slows: BTreeMap::new(),
            pairs: BTreeMap::new(),
        }
    }
}

impl MarkRules {
    /// The key of the pair `a` and `b`, in either order.
    pub fn key(a: Element, b: Element) -> (Element, Element) {
        if a <= b { (a, b) } else { (b, a) }
    }

    /// The reaction of a mark of `a` hit by `b`, or the other way round.
    pub fn pair(&self, a: Element, b: Element) -> Option<&PairReaction> {
        self.pairs.get(&Self::key(a, b))
    }
}

/// A pair reaction's change to the damage of the hit that sets it off:
/// times `percent` / 100, rounded down, then plus `plus`; both after
/// mitigation and before a crit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HitBoost {
    /// The percent (100: no change).
    pub percent: StatValue,
    /// Added after.
    pub plus: StatValue,
}

impl Default for HitBoost {
    fn default() -> Self {
        Self {
            percent: 100,
            plus: 0,
        }
    }
}

impl HitBoost {
    /// `damage` with the boost.
    pub fn apply(self, damage: StatValue) -> StatValue {
        damage * self.percent / 100 + self.plus
    }
}

/// An element left on a unit (`magic.md`, *An element left on a unit*):
/// battle state, on the unit ([`crate::Unit::mark`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Mark {
    /// The element.
    pub element: Element,
    /// The unit's own phase ends it still lasts through.
    pub phases_left: u8,
    /// The Mov it takes away ([`MarkRules::slows`]).
    #[serde(default)]
    pub slow: StatValue,
}

/// Powder kegs' numbers (`magic.md`, *Powder kegs*: each *tunable*). The
/// default is the design's starting values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KegRules {
    /// How far the blast reaches each way from the keg.
    pub reach: u32,
    /// Damage to each unit in the blast.
    pub damage: StatValue,
    /// The enemy actions a lit fuse burns for.
    pub fuse: u8,
    /// The state a kicked keg slides over without stopping (frozen); any
    /// other rough ground (a move cost of 2 or more for a ground unit)
    /// stops it.
    pub slick: Option<StateId>,
}

impl Default for KegRules {
    fn default() -> Self {
        Self {
            reach: 2,
            damage: 10,
            fuse: 3,
            slick: None,
        }
    }
}

impl ElementRules {
    /// The state terrain `terrain` always holds.
    pub fn own_state(&self, terrain: TerrainId) -> Option<&StateId> {
        self.terrains.get(&terrain).map(|t| &t.state)
    }

    /// Whether any row is for `element`.
    pub fn reacts(&self, element: Element) -> bool {
        self.reactions.keys().any(|(e, _)| *e == element)
    }

    /// The row `element` meets on `pos` (see the module docs), with the
    /// state it meets there (`None`: a terrain or open ground).
    pub fn reaction<'a>(
        &'a self,
        element: Element,
        map: &'a BattleMap,
        table: &TerrainTable,
        pos: Pos,
    ) -> Option<(Option<&'a StateId>, &'a [ReactionEffect])> {
        let row = |on: On| self.reactions.get(&(element, on)).map(Vec::as_slice);
        if let Some(stored) = map.states.states.get(&pos) {
            return Some((Some(&stored.state), row(On::State(stored.state.clone()))?));
        }
        let terrain = *map.tiles.get(pos)?;
        if let Some(effects) = row(On::Terrain(terrain)) {
            return Some((self.own_state(terrain), effects));
        }
        if let Some(own) = self.own_state(terrain) {
            return Some((Some(own), row(On::State(own.clone()))?));
        }
        let ground = self
            .ground
            .and_then(|mt| table.move_cost(terrain, mt))
            .is_some();
        ground.then(|| row(On::Ground)).flatten().map(|e| (None, e))
    }

    /// Whether a powder keg can stand on `terrain`: a ground unit can
    /// stand on it and it holds no state of its own, or the slick one
    /// (ice; [`KegRules::slick`]).
    pub fn keg_ground(&self, table: &TerrainTable, terrain: TerrainId) -> bool {
        let own = self.own_state(terrain);
        let stands = self.ground.and_then(|mt| table.move_cost(terrain, mt));
        stands.is_some() && (own.is_none() || own == self.keg.slick.as_ref())
    }

    /// Whether `terrain` is open ground: a ground unit can stand on it and
    /// it holds no state of its own.
    pub fn is_ground(&self, table: &TerrainTable, terrain: TerrainId) -> bool {
        self.own_state(terrain).is_none()
            && self
                .ground
                .and_then(|mt| table.move_cost(terrain, mt))
                .is_some()
    }
}

/// A state stored on a tile.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TileState {
    /// The state.
    pub state: StateId,
    /// The side whose phase starts count its rounds down.
    pub side: Phase,
    /// Rounds left; `None`: for good. On a burning tile, the extra rounds
    /// it burns ([`ReactionEffect::Longer`]).
    pub rounds_left: Option<u8>,
}

/// The states stored on a map's tiles: battle state, kept in the battle's
/// copy of the map ([`BattleMap::states`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TileStates {
    /// The stored states, by tile.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<Pos, TileState>,
    /// The terrain under a terrain a state made (`sea` under `ice`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub under: BTreeMap<Pos, TerrainId>,
}

impl TileStates {
    /// Whether nothing is stored (left out of a save then).
    pub fn is_empty(&self) -> bool {
        self.states.is_empty() && self.under.is_empty()
    }
}

/// A map's tile states, as the rules read them.
impl BattleMap {
    /// The state of tile `pos`: its stored state, else its terrain's own.
    pub fn tile_state<'a>(&'a self, table: &'a TerrainTable, pos: Pos) -> Option<&'a StateId> {
        if let Some(stored) = self.states.states.get(&pos) {
            return Some(&stored.state);
        }
        table.elements.own_state(*self.tiles.get(pos)?)
    }

    /// The rules of tile `pos`'s state, if it has one.
    pub fn state_def<'a>(&self, table: &'a TerrainTable, pos: Pos) -> Option<&'a StateDef> {
        table.elements.states.get(self.tile_state(table, pos)?)
    }

    /// The cost for movement type `mt` to enter `pos`: its terrain's, plus
    /// its state's ([`StateDef::move_cost`]); `None` if impassable or off
    /// the map. Blocked tiles are the caller's.
    pub fn move_cost(&self, table: &TerrainTable, pos: Pos, mt: MovementTypeId) -> Option<u8> {
        let base = table.move_cost(*self.tiles.get(pos)?, mt)?;
        let extra = self.state_def(table, pos).map_or(0, |s| s.move_cost);
        Some(base.saturating_add(extra))
    }

    /// Whether an attack between `a` and `b` is impossible: one of them is
    /// in a state that [blocks](StateDef::blocks_range) attacks from that
    /// far.
    pub fn blocks_attack(&self, table: &TerrainTable, a: Pos, b: Pos) -> bool {
        let distance = Pos::manhattan(a, b);
        [a, b].into_iter().any(|p| {
            self.state_def(table, p)
                .and_then(|s| s.blocks_range)
                .is_some_and(|from| distance >= from)
        })
    }
}

#[cfg(test)]
pub(crate) mod tests;
