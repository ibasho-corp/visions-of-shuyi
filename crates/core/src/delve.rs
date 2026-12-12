//! Dungeon delves (ticket 1277): a world-map place whose small party goes
//! down generated floors, each a battle with a hole down and a count, and
//! comes home by a Way Out.
//!
//! # Rules
//!
//! Source: `docs/design/delves.md` (0088). Where a rule here and that
//! document differ, the document wins.
//!
//! - **A delve** ([`DelveDef`], from `delves/`) has 6 or 9 floors (a test
//!   one fewer), every [`way_out_every`](DelveDef::way_out_every)th of them
//!   (3) a **Way Out floor**, the last one included. Its place on the world
//!   map is a [`NodeKind::Delve`](crate::NodeKind::Delve).
//! - **The party** ([`Campaign::start_delve`]): between the delve's
//!   [`party`](DelveDef::party) sizes (3–6), every member in the army once,
//!   a lord among them. A visit starts at the top or at a Way Out floor
//!   reached before ([`Campaign::delves_reached`]). Its seed comes from the
//!   campaign's RNG once, at the start, and is saved: the floors are new on
//!   every visit and the same on a reload.
//! - **Stops** ([`DelveState::stop`]): the entrance and each Way Out floor,
//!   on arrival. There the pack can be changed ([`Campaign::set_delve_pack`]),
//!   units swapped ([`Campaign::swap_units`]: the party stays in its size
//!   range, its lord in it), and the party goes home with the haul
//!   ([`Campaign::leave_delve`]) or goes on to play the floor
//!   ([`Campaign::go_on`]).
//! - **Arriving at a Way Out floor** (also when a visit starts there): each
//!   party member gets the unused-charge bonus for the rewinds left
//!   ([`UNUSED_CHARGE_PERCENT`] of a level each; none on starting a
//!   visit), every party member's HP is restored, the Casual units that fell
//!   since the last stop come back ([`DelveState::waiting`]), the rewinds
//!   refill to [`rewinds`](DelveDef::rewinds), and the **retry point** is
//!   saved: the army, stock, gold, supports and delve as they are now. The
//!   entrance saves one too.
//! - **A floor** is a battle ([`crate::Objective::WayDown`] with the
//!   delve's [`count`](DelveDef::count); the last floor a rout with no hole,
//!   or the delve's authored [`last`](DelveDef::last) battle). Its rewinds
//!   are the delve's ([`Campaign::battle_setup`]). Its pack is the delve's
//!   [`pack`](DelveState::pack), carried from floor to floor.
//! - **A won floor** ([`Campaign::finish_floor`]):
//!   - The party's units take the battle's, **HP included** (it carries
//!     down); they are made ready (not acted, no timed effects). A unit that
//!     fell dies in Classic (it leaves the army, its gear to the stock) and
//!     waits for the next stop in Casual. The supports become the battle's.
//!   - **The haul** ([`Haul`]): the gold the floor gave, and each item from
//!     a chest opened on it that is still in the pack or the stock, moves
//!     there. The rest of the pack is carried down; the stock and gold stay
//!     the army's.
//!   - **The cave-in** ([`crate::BattleState::caved_in`]): each player unit
//!     and enemy still on the floor is carried down with its distance
//!     (Manhattan) from the hole: the units are placed on the next floor
//!     about that far from the group, the enemies follow, placed the same
//!     way ([`floor::plan_floor`]). No enemy follows a floor won otherwise.
//!   - The next floor follows, a stop if it is a Way Out floor. Winning the
//!     **last** floor ends the visit with the haul, as leaving does.
//! - **Leaving** ([`Campaign::leave_delve`], at a stop): the haul's gold and
//!   items join the army's, the pack goes back to the stock, every unit is
//!   rested as after any battle.
//! - **Retry** ([`Campaign::retry_delve`], after a defeat): everything goes
//!   back to the retry point; nothing found since is kept.
//!
//! State changes only through these commands, which return what happened
//! as [`DelveEvent`]s (ADR-0004).

use crate::prelude::*;

use alloc::boxed::Box;

use serde::{Deserialize, Serialize};

use crate::battle::{BattleState, GameMode, Outcome, Turn};
use crate::campaign::{Campaign, UNUSED_CHARGE_PERCENT, rest};
use crate::class::ClassTable;
use crate::geom::Pos;
use crate::item::{ItemId, ItemTable, Stock};
use crate::progression::{EXP_PER_LEVEL, grant_exp};
use crate::rng::SimRng;
use crate::shop::{self, Gold, Loot};
use crate::support::SupportBook;
use crate::terrain::TerrainId;
use crate::unit::{CharacterId, Faction, Level, Unit};

pub mod floor;

pub use floor::{Carried, FloorPlan, PlannedEnemy, plan_floor};

/// The terrains a delve's floors are carved from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DelveTiles {
    /// Open floor.
    pub floor: TerrainId,
    /// Solid rock.
    pub wall: TerrainId,
    /// A closed door, set in a room's wall.
    pub door: TerrainId,
}

/// One delve, as its file describes it (validated by `content`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DelveDef {
    /// Its id (the file stem).
    pub id: String,
    /// How many floors (6 or 9; a multiple of `way_out_every`).
    pub floors: u32,
    /// The party's smallest and largest size.
    pub party: (usize, usize),
    /// Every this many floors is a Way Out floor (3).
    pub way_out_every: u32,
    /// Each floor's width and height in tiles (about 14 × 10).
    pub size: (u16, u16),
    /// The enemies' level.
    pub level: Level,
    /// Enemies on each floor.
    pub enemies: u32,
    /// The generic templates enemies are drawn from, equally likely.
    pub templates: Vec<String>,
    /// Chests on each generated floor.
    pub chests: u32,
    /// What a chest holds, equally likely.
    pub loot: Vec<Loot>,
    /// The turn whose end caves the hole in (7).
    pub count: Turn,
    /// Rewinds for each stretch of floors up to a Way Out floor (3).
    pub rewinds: u8,
    /// An authored battle for the last floor (a beast's lair), by id.
    pub last: Option<String>,
    /// The floors' music cue.
    pub music: String,
    /// What the floors are carved from.
    pub tiles: DelveTiles,
}

impl DelveDef {
    /// Whether `floor` (from 1) is a Way Out floor.
    pub fn is_way_out(&self, floor: u32) -> bool {
        floor > 0 && floor.is_multiple_of(self.way_out_every)
    }

    /// Whether `floor` is the last.
    pub fn is_last(&self, floor: u32) -> bool {
        floor == self.floors
    }
}

/// What a delve has found since the party went in: it comes home only
/// through a Way Out.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Haul {
    /// Gold.
    pub gold: Gold,
    /// Items, in the order found.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<ItemId>,
}

/// The delve in progress; saved with the campaign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DelveState {
    /// The delve, by id.
    pub delve: String,
    /// Its place on the world map.
    pub node: String,
    /// The floor being played, or whose stop the party is at, from 1.
    pub floor: u32,
    /// The visit's seed: each floor's comes from it.
    pub seed: u64,
    /// The party, in the order picked.
    pub party: Vec<CharacterId>,
    /// The party's units left on the last floor when its hole caved in,
    /// with how far from the hole each was.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_behind: Vec<(CharacterId, u32)>,
    /// The enemies that followed the party down, with how far from the
    /// hole each was.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub followers: Vec<(Unit, u32)>,
    /// What was found.
    pub haul: Haul,
    /// The consumables the party carries from floor to floor.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pack: Vec<ItemId>,
    /// Rewinds left for this stretch.
    pub rewinds: u8,
    /// Casual units that fell, back at the next stop.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub waiting: Vec<CharacterId>,
    /// Whether the party is at a stop (the entrance or a Way Out floor),
    /// before its floor is played.
    pub stop: bool,
    /// Where a retry goes back to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry: Option<Box<RetryPoint>>,
}

impl DelveState {
    /// What the last floor's cave-in carries to the next.
    pub fn carried(&self) -> Carried {
        Carried {
            players: self.left_behind.clone(),
            enemies: self.followers.iter().map(|(_, d)| *d).collect(),
        }
    }

    /// The party members on the next floor with the group: not left behind.
    pub fn with_group(&self) -> impl Iterator<Item = &CharacterId> {
        self.party
            .iter()
            .filter(|c| !self.left_behind.iter().any(|(l, _)| l == *c))
    }
}

/// The delve as it was at its last stop, for a retry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RetryPoint {
    /// The delve then (with no retry point of its own).
    pub delve: DelveState,
    /// The army then.
    pub roster: Vec<Unit>,
    /// The stock then.
    pub stock: Stock,
    /// The gold then.
    pub gold: Gold,
    /// The supports then.
    pub supports: SupportBook,
}

/// What happened in a delve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DelveEvent {
    /// A visit began at this floor.
    Started {
        /// The delve.
        delve: String,
        /// Where: 1, or a Way Out floor.
        floor: u32,
    },
    /// A floor's chests and gold went into the haul.
    Found(Haul),
    /// This unit died (Classic).
    Died(CharacterId),
    /// This unit fell (Casual): back at the next stop.
    Waits(CharacterId),
    /// The hole caved in: these units were left behind, this far from it.
    LeftBehind(Vec<(CharacterId, u32)>),
    /// The hole caved in: this many enemies follow.
    Followed(usize),
    /// The party went down to this floor.
    WentDown(u32),
    /// The party arrived at this Way Out floor: rested, the rewinds
    /// refilled, each member given `bonus` EXP for the leftovers.
    WayOut {
        /// The floor.
        floor: u32,
        /// The unused-charge EXP each member was offered.
        bonus: u32,
    },
    /// These went home and these came down.
    Swapped {
        /// Sent home.
        out: Option<CharacterId>,
        /// Brought down.
        into: Option<CharacterId>,
    },
    /// The delve went back to its retry point, at this floor.
    Retried(u32),
    /// The party came home with the haul.
    Home(Haul),
}

/// Why a delve command can't be done; nothing changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DelveError {
    /// A delve is in progress already.
    InDelve,
    /// No delve is in progress, or another one than named.
    NoDelve,
    /// The party is too small or too big.
    PartySize,
    /// The party has no lord, or a swap would send it home.
    NoLord,
    /// This character isn't in the army, or is named twice.
    BadMember(CharacterId),
    /// A visit can't start on this floor.
    NotReached(u32),
    /// The battle wasn't won.
    NotWon,
    /// Only at a stop.
    NotAtStop,
    /// Not at a stop.
    AtStop,
    /// The stock hasn't these items, or the pack can't hold them.
    BadPack,
}

impl Campaign {
    /// Starts a visit of delve `def` at place `node` with `party`, at floor
    /// `from`: 1, or a Way Out floor reached before (see the module docs).
    pub fn start_delve(
        &mut self,
        def: &DelveDef,
        node: &str,
        party: &[CharacterId],
        from: u32,
    ) -> Result<Vec<DelveEvent>, DelveError> {
        if self.delve.is_some() {
            return Err(DelveError::InDelve);
        }
        self.check_party(def, party)?;
        let reached = self.delves_reached.get(&def.id).copied().unwrap_or(0);
        if from != 1 && !(def.is_way_out(from) && from <= reached) {
            return Err(DelveError::NotReached(from));
        }
        let rng = self.rng.get_or_insert_with(|| SimRng::new(0));
        let seed = (u64::from(rng.next_u32()) << 32) + u64::from(rng.next_u32());
        self.delve = Some(DelveState {
            delve: def.id.clone(),
            node: node.to_owned(),
            floor: from,
            seed,
            party: party.to_vec(),
            left_behind: Vec::new(),
            followers: Vec::new(),
            haul: Haul::default(),
            pack: Vec::new(),
            rewinds: def.rewinds,
            waiting: Vec::new(),
            stop: true,
            retry: None,
        });
        let mut events = vec![DelveEvent::Started {
            delve: def.id.clone(),
            floor: from,
        }];
        if def.is_way_out(from) {
            events.extend(self.arrive(def, 0, None));
        } else {
            self.save_retry_point();
        }
        Ok(events)
    }

    /// Goes on from a stop to play its floor.
    pub fn go_on(&mut self) -> Result<(), DelveError> {
        let delve = self.delve.as_mut().ok_or(DelveError::NoDelve)?;
        if !delve.stop {
            return Err(DelveError::NotAtStop);
        }
        delve.stop = false;
        Ok(())
    }

    /// The won floor `state` of delve `def`, with `unused` rewinds left
    /// (see the module docs): the party moves on to the next floor, or home
    /// after the last.
    pub fn finish_floor(
        &mut self,
        def: &DelveDef,
        state: &BattleState,
        unused: u8,
        items: &ItemTable,
    ) -> Result<Vec<DelveEvent>, DelveError> {
        let delve = self.delve.as_ref().ok_or(DelveError::NoDelve)?;
        if delve.delve != def.id {
            return Err(DelveError::NoDelve);
        }
        if delve.stop {
            return Err(DelveError::AtStop);
        }
        if state.outcome() != Some(Outcome::Victory) {
            return Err(DelveError::NotWon);
        }
        let mut events = Vec::new();
        let found = self.take_haul(state);
        let is_player = |u: &&Unit| u.faction == Faction::Player;
        for u in state
            .units()
            .iter()
            .chain(state.escaped())
            .filter(is_player)
        {
            let mut unit = u.clone();
            unit.acted = false;
            unit.effects.clear();
            unit.mark = None;
            self.replace(unit);
        }
        self.supports = state.supports().clone();
        let casual = self.mode == GameMode::Casual;
        let mut fallen = Vec::new();
        for u in state.fallen().iter().filter(is_player) {
            let Some(who) = u.character.clone() else {
                continue;
            };
            if casual {
                self.replace(u.clone());
                events.push(DelveEvent::Waits(who.clone()));
            } else {
                let mut stock = core::mem::take(&mut self.stock);
                self.lose(u, &mut stock);
                self.stock = stock;
                self.supports.end_for(&who, state.support_table());
                events.push(DelveEvent::Died(who.clone()));
            }
            fallen.push(who);
        }
        let hole = state.objective().exit_area();
        let distance = |pos: Pos| {
            hole.map_or(0, |a| {
                let (x, y) = (
                    pos.x.clamp(a.x, a.x + a.w - 1),
                    pos.y.clamp(a.y, a.y + a.h - 1),
                );
                Pos::manhattan(pos, Pos::new(x, y))
            })
        };
        let (left, followers) = if state.caved_in() {
            let on_map = |f: Faction| state.units().iter().filter(move |u| u.faction == f);
            let left: Vec<(CharacterId, u32)> = on_map(Faction::Player)
                .filter_map(|u| Some((u.character.clone()?, distance(u.pos))))
                .collect();
            let followers: Vec<(Unit, u32)> = on_map(Faction::Enemy)
                .map(|u| (u.clone(), distance(u.pos)))
                .collect();
            (left, followers)
        } else {
            (Vec::new(), Vec::new())
        };
        let Some(delve) = self.delve.as_mut() else {
            return Err(DelveError::NoDelve);
        };
        if found.gold > 0 || !found.items.is_empty() {
            delve.haul.gold = delve.haul.gold.saturating_add(found.gold);
            delve.haul.items.extend(found.items.iter().cloned());
            events.push(DelveEvent::Found(found));
        }
        delve.party.retain(|c| !fallen.contains(c));
        if casual {
            delve.waiting.extend(fallen);
        }
        delve.rewinds = unused;
        if !left.is_empty() {
            events.push(DelveEvent::LeftBehind(left.clone()));
        }
        if !followers.is_empty() {
            events.push(DelveEvent::Followed(followers.len()));
        }
        delve.left_behind = left;
        delve.followers = followers;
        if def.is_last(delve.floor) {
            events.extend(self.go_home(items));
            return Ok(events);
        }
        delve.floor += 1;
        let floor = delve.floor;
        events.push(DelveEvent::WentDown(floor));
        if def.is_way_out(floor) {
            let mut rng = state.rng().clone();
            events.extend(self.arrive(def, unused, Some((state.classes(), &mut rng))));
        }
        Ok(events)
    }

    /// Moves what floor `state` gave into a haul: the gold above the army's,
    /// and each item of an opened chest still in the pack or the stock
    /// (taken out of them; see the module docs). Returns it.
    fn take_haul(&mut self, state: &BattleState) -> Haul {
        let mut haul = Haul {
            gold: state.gold().saturating_sub(self.gold),
            items: Vec::new(),
        };
        let mut stock = state.stock().clone();
        let mut pack = state.pack().items.clone();
        let chests = state.map().features.keys().filter(|&&p| state.is_opened(p));
        for pos in chests {
            let Some(Loot::Item(item)) = state.map().chest(*pos) else {
                continue;
            };
            let found = if let Some(i) = pack.iter().position(|p| p == item) {
                pack.remove(i);
                true
            } else if let Some(i) = stock.weapons.iter().rposition(|w| w.def == *item) {
                stock.weapons.remove(i);
                true
            } else {
                stock.take(item)
            };
            if found {
                haul.items.push(item.clone());
            }
        }
        self.stock = stock;
        if let Some(delve) = &mut self.delve {
            delve.pack = pack;
        }
        haul
    }

    /// Arrives at the Way Out floor the delve is on (see the module docs),
    /// giving each member the bonus for `unused` rewinds when `rolls` (the
    /// classes and an RNG for level ups) are given.
    fn arrive(
        &mut self,
        def: &DelveDef,
        unused: u8,
        rolls: Option<(&ClassTable, &mut SimRng)>,
    ) -> Option<DelveEvent> {
        let per_charge = EXP_PER_LEVEL * UNUSED_CHARGE_PERCENT / 100;
        let bonus = if rolls.is_some() {
            per_charge * u32::from(unused)
        } else {
            0
        };
        let delve = self.delve.as_mut()?;
        let waiting = core::mem::take(&mut delve.waiting);
        delve.party.extend(waiting);
        delve.rewinds = def.rewinds;
        delve.stop = true;
        let (floor, party) = (delve.floor, delve.party.clone());
        let reached = self.delves_reached.entry(def.id.clone()).or_insert(0);
        *reached = (*reached).max(floor);
        if let Some((classes, rng)) = rolls {
            for who in &party {
                if let Some(mut unit) = self.member(who).cloned() {
                    grant_exp(&mut unit, bonus, classes, rng);
                    self.replace(unit);
                }
            }
        }
        for unit in &mut self.roster {
            if unit.character.as_ref().is_some_and(|c| party.contains(c)) {
                rest(unit);
            }
        }
        self.save_retry_point();
        Some(DelveEvent::WayOut { floor, bonus })
    }

    /// Saves the retry point: the army, stock, gold, supports and delve now.
    fn save_retry_point(&mut self) {
        let Some(delve) = &self.delve else {
            return;
        };
        let mut then = delve.clone();
        then.retry = None;
        let point = RetryPoint {
            delve: then,
            roster: self.roster.clone(),
            stock: self.stock.clone(),
            gold: self.gold,
            supports: self.supports.clone(),
        };
        if let Some(delve) = &mut self.delve {
            delve.retry = Some(Box::new(point));
        }
    }

    /// Goes back to the retry point: nothing found since is kept.
    pub fn retry_delve(&mut self) -> Result<Vec<DelveEvent>, DelveError> {
        let point = self
            .delve
            .as_ref()
            .and_then(|d| d.retry.clone())
            .ok_or(DelveError::NoDelve)?;
        let RetryPoint {
            mut delve,
            roster,
            stock,
            gold,
            supports,
        } = *point.clone();
        let floor = delve.floor;
        delve.retry = Some(point);
        self.delve = Some(delve);
        self.roster = roster;
        self.stock = stock;
        self.gold = gold;
        self.supports = supports;
        Ok(vec![DelveEvent::Retried(floor)])
    }

    /// At a stop, sends `out` home and brings `into` down (either may be
    /// left out). The party stays in its size range with its lord.
    pub fn swap_units(
        &mut self,
        def: &DelveDef,
        out: Option<&CharacterId>,
        into: Option<&CharacterId>,
    ) -> Result<Vec<DelveEvent>, DelveError> {
        let delve = self.delve.as_ref().ok_or(DelveError::NoDelve)?;
        if !delve.stop {
            return Err(DelveError::NotAtStop);
        }
        let mut party = delve.party.clone();
        if let Some(out) = out {
            let at = party.iter().position(|c| c == out);
            party.remove(at.ok_or_else(|| DelveError::BadMember(out.clone()))?);
        }
        party.extend(into.cloned());
        self.check_party(def, &party)?;
        if let Some(delve) = &mut self.delve {
            delve.left_behind.retain(|(c, _)| Some(c) != out);
            delve.party = party;
        }
        Ok(vec![DelveEvent::Swapped {
            out: out.cloned(),
            into: into.cloned(),
        }])
    }

    /// At a stop, makes `pack` the delve's pack, from the stock (the old
    /// pack goes back to it first). Nothing changes if the stock hasn't
    /// them or they pass `cap`.
    pub fn set_delve_pack(&mut self, pack: Vec<ItemId>, cap: usize) -> Result<(), DelveError> {
        let delve = self.delve.as_ref().ok_or(DelveError::NoDelve)?;
        if !delve.stop {
            return Err(DelveError::NotAtStop);
        }
        let mut stock = self.stock.clone();
        for item in &delve.pack {
            stock.add(item.clone());
        }
        let pack = stock.pack(pack, cap).ok_or(DelveError::BadPack)?;
        self.stock = stock;
        if let Some(delve) = &mut self.delve {
            delve.pack = pack.items;
        }
        Ok(())
    }

    /// At a stop, goes home with the haul (see the module docs).
    pub fn leave_delve(&mut self, items: &ItemTable) -> Result<Vec<DelveEvent>, DelveError> {
        let delve = self.delve.as_ref().ok_or(DelveError::NoDelve)?;
        if !delve.stop {
            return Err(DelveError::NotAtStop);
        }
        Ok(self.go_home(items).into_iter().collect())
    }

    /// Ends the delve: the haul and the pack join the army's, every unit
    /// rests.
    fn go_home(&mut self, items: &ItemTable) -> Option<DelveEvent> {
        let delve = self.delve.take()?;
        self.gold = self.gold.saturating_add(delve.haul.gold);
        for item in delve.haul.items.iter().chain(&delve.pack) {
            let _ = shop::add_to_stock(&mut self.stock, items, item);
        }
        for unit in &mut self.roster {
            rest(unit);
        }
        Some(DelveEvent::Home(delve.haul))
    }

    /// Whether `party` may go down delve `def`: in its size range, each a
    /// different member of the army, a lord among them.
    fn check_party(&self, def: &DelveDef, party: &[CharacterId]) -> Result<(), DelveError> {
        if !(def.party.0..=def.party.1).contains(&party.len()) {
            return Err(DelveError::PartySize);
        }
        for (i, who) in party.iter().enumerate() {
            if self.member(who).is_none() || party[..i].contains(who) {
                return Err(DelveError::BadMember(who.clone()));
            }
        }
        if party
            .iter()
            .any(|c| self.member(c).is_some_and(|u| u.is_lord))
        {
            Ok(())
        } else {
            Err(DelveError::NoLord)
        }
    }
}

#[cfg(test)]
mod tests;
