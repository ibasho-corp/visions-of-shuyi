//! Powder kegs in a battle (`magic.md`, *Powder kegs*; the rules are in
//! *Rules* below): the fuse, the cross blast and
//! the kick.
//!
//! # Rules
//!
//! **Powder kegs** (`magic.md`, *Powder kegs*, ticket 1443; the numbers
//! are `elements.ron`'s, [`KegRules`]): a keg
//! ([`BattleMap::kegs`](crate::map::BattleMap::kegs), placed by the battle file) blocks its tile as a
//! downed unit does ([`BattleMap::blocks`](crate::map::BattleMap::blocks)). It isn't a unit: nobody
//! attacks it. *The agent's starting rules* where `magic.md` is silent
//! are marked (agent).
//! - **The fuse** is lit ([`Event::KegLit`], `fuse` actions) by a tile
//!   cast at the keg's tile of any element but Fire, or a kick, and
//!   stays lit. Each `Act` of an **Enemy**-phase unit burns one of every
//!   fuse lit before it began ([`Event::KegFuse`]), after its action;
//!   the player's, beasts' and green units' don't (agent), nor one whose
//!   unit fell before acting (an Overwatch shot, a charged tile).
//! - **Fire sets it off at once**: a Fire tile cast at its tile, its
//!   tile set burning (a forest, a blaze through oil), another keg's
//!   blast reaching it.
//! - **The blast** comes at the end of the action that set it off or
//!   burnt its fuse to 0, before the unit's [`Event::UnitActed`] and the
//!   outcome check: [`Event::KegBlew`] with its tiles
//!   ([`BattleState::blast_tiles`]): its own, then up to `reach` each
//!   way in [`Dir::ALL`] order, an arm ending before a wall (a tile no
//!   movement type can enter, but a fire; agent) or the map's edge, and
//!   on another keg, which goes off next. Every living unit there takes
//!   `damage` ([`Event::ElementDamage`]), then Fire reacts with each
//!   tile, then Oil does, by the table (forests burn, ice cracks, water
//!   steams, oil spills on open ground, a fire burns longer), made by
//!   the acting side. Units it felled leave the map; an acting unit that
//!   fell has no `UnitActed`.
//! - **Kicking** ([`UnitAction::Kick`](super::UnitAction::Kick), [`ActionKind::Kick`](super::ActionKind::Kick)): any unit
//!   next to a keg after its move; refused with no keg there
//!   ([`CommandError::NoKeg`]) or none next to `dest`
//!   ([`CommandError::KegTooFar`]). The keg slides straight away from
//!   the kicker ([`BattleState::kick_end`]) until the next tile is off
//!   the map, holds a unit or a keg, is blocked, or is no keg ground (a
//!   ground unit can stand there and its terrain holds no state but the
//!   slick one: not water); rough ground (a ground unit's move cost of
//!   2 or more) stops it on it unless it is frozen (agent), so on ice it
//!   slides the whole lane ([`Event::KegKicked`]). Then its fuse is lit.
//!   The AI never kicks, and keeps out of a lit keg's blast
//!   ([`crate::ai`]).

use alloc::collections::BTreeSet;

use super::elements::{Hit, onward};
use super::{BattleState, CommandError, Event, Phase, Step};
use crate::element::KegRules;
use crate::geom::{Dir, Pos};
use crate::magic::Element;
use crate::map::Keg;
use crate::prelude::*;
use crate::terrain::MovementTypeId;
use crate::unit::UnitId;

impl BattleState {
    /// The powder kegs still on the map.
    pub fn kegs(&self) -> &[Keg] {
        &self.map.kegs
    }

    fn keg_rules(&self) -> &KegRules {
        &self.tables.terrain.elements.keg
    }

    /// The tiles a keg on `pos` would blast: its own, then each way in
    /// [`Dir::ALL`] order up to the rules' reach, an arm ending before a
    /// wall (a tile nothing can enter, but a fire) or the map's edge, and
    /// on a keg.
    pub fn blast_tiles(&self, pos: Pos) -> Vec<Pos> {
        let reach = self.keg_rules().reach;
        let mut tiles = vec![pos];
        for dir in Dir::ALL {
            let mut at = pos;
            for _ in 0..reach {
                at = at.step(dir);
                if self.stops_blast(at) {
                    break;
                }
                tiles.push(at);
                if self.map.keg_at(at).is_some() {
                    break;
                }
            }
        }
        tiles
    }

    /// The tiles the lit kegs would blast: where no one should stand.
    pub fn blast_area(&self) -> BTreeSet<Pos> {
        (self.map.kegs.iter())
            .filter(|k| k.fuse.is_some())
            .flat_map(|k| self.blast_tiles(k.pos))
            .collect()
    }

    /// Whether a blast stops before `pos`: off the map, or a wall (a tile
    /// no movement type can enter, but a burning one).
    fn stops_blast(&self, pos: Pos) -> bool {
        let table = &self.tables.terrain;
        let Some(&terrain) = self.map.tiles.get(pos) else {
            return true;
        };
        let fire = (table.elements.burning.as_ref()).is_some_and(|b| b.terrain == terrain);
        let types = u8::try_from(table.movement_types.len()).unwrap_or(u8::MAX);
        !fire && (0..types).all(|mt| table.move_cost(terrain, MovementTypeId(mt)).is_none())
    }

    /// The kegs next to `dest`, in [`Dir::ALL`] order: those a unit there
    /// may kick.
    pub fn kegs_next_to(&self, dest: Pos) -> Vec<Pos> {
        Dir::ALL
            .into_iter()
            .map(|d| dest.step(d))
            .filter(|&p| self.map.keg_at(p).is_some())
            .collect()
    }

    /// Validates a kick of the keg on `keg` from `dest`.
    pub(super) fn plan_kick(&self, dest: Pos, keg: Pos) -> Result<Step, CommandError> {
        if self.map.keg_at(keg).is_none() {
            return Err(CommandError::NoKeg(keg));
        }
        if Pos::manhattan(dest, keg) != 1 {
            return Err(CommandError::KegTooFar(keg));
        }
        Ok(Step::Kick(keg))
    }

    /// Where the keg on `pos`, kicked from `from` next to it, stops: it
    /// slides straight away until the next tile is off the map or no keg
    /// ground (water), holds a unit or a keg or is blocked; rough
    /// ground (a ground unit's move cost of 2 or more) stops it on it,
    /// unless it holds the slick state (frozen).
    pub fn kick_end(&self, from: Pos, pos: Pos) -> Pos {
        let Some(dir) = onward(from, pos) else {
            return pos;
        };
        let mut at = pos;
        loop {
            let next = at.step(dir);
            let taken = self.map.blocks(next) || self.units.iter().any(|u| u.pos == next);
            if taken || !self.keg_ground(next) {
                return at;
            }
            at = next;
            let slick = self.keg_rules().slick.as_ref();
            let rough = self.ground_cost(at).is_some_and(|c| c > 1);
            if rough && (slick.is_none() || self.tile_state(at) != slick) {
                return at;
            }
        }
    }

    /// Whether a keg can stand on `pos`
    /// ([`ElementRules::keg_ground`](crate::element::ElementRules::keg_ground)).
    fn keg_ground(&self, pos: Pos) -> bool {
        let table = &self.tables.terrain;
        (self.map.tiles.get(pos)).is_some_and(|&t| table.elements.keg_ground(table, t))
    }

    /// What it costs a ground unit to enter `pos`, if it can.
    fn ground_cost(&self, pos: Pos) -> Option<u8> {
        let mt = self.tables.terrain.elements.ground?;
        self.map.move_cost(&self.tables.terrain, pos, mt)
    }

    /// Unit `id` kicks the keg on `pos` ([`Event::KegKicked`]): it slides
    /// away from the unit ([`Self::kick_end`]) and its fuse is lit.
    pub(super) fn kick(&mut self, id: UnitId, pos: Pos, events: &mut Vec<Event>) {
        let Some(from) = self.unit(id).map(|u| u.pos) else {
            return;
        };
        let to = self.kick_end(from, pos);
        if let Some(keg) = self.map.kegs.iter_mut().find(|k| k.pos == pos) {
            keg.pos = to;
        }
        events.push(Event::KegKicked {
            unit: id,
            from: pos,
            to,
        });
        self.light_keg(to, events);
    }

    /// Lights the fuse of the keg on `pos` if it isn't lit yet
    /// ([`Event::KegLit`]).
    pub(super) fn light_keg(&mut self, pos: Pos, events: &mut Vec<Event>) {
        let fuse = self.keg_rules().fuse;
        let unlit = self
            .map
            .kegs
            .iter_mut()
            .find(|k| k.pos == pos && k.fuse.is_none());
        if let Some(keg) = unlit {
            keg.fuse = Some(fuse);
            events.push(Event::KegLit { pos, fuse });
        }
    }

    /// Sets off the keg on `pos`: it goes off with the next blasts
    /// ([`Self::blow_kegs`]).
    pub(super) fn set_off_keg(&mut self, pos: Pos) {
        if let Some(keg) = self.map.kegs.iter_mut().find(|k| k.pos == pos) {
            keg.fuse = Some(0);
        }
    }

    /// `element` met the keg on `pos` (a tile cast at it): Fire sets it
    /// off, anything else lights its fuse.
    pub(super) fn hit_keg(&mut self, pos: Pos, element: Element, events: &mut Vec<Event>) {
        if element == Element::Fire {
            self.set_off_keg(pos);
        } else {
            self.light_keg(pos, events);
        }
    }

    /// The ids of the lit kegs: the fuses the action about to start burns,
    /// if it is an enemy's.
    pub(super) fn lit_kegs(&self) -> Vec<u8> {
        (self.map.kegs.iter())
            .filter(|k| k.fuse.is_some())
            .map(|k| k.id)
            .collect()
    }

    /// After an action: an enemy's burns one of each fuse lit before it
    /// (the kegs of `lit`, [`Event::KegFuse`]); then every keg at 0 goes
    /// off ([`Self::blow_kegs`]).
    pub(super) fn after_action(&mut self, lit: &[u8], events: &mut Vec<Event>) {
        if self.phase == Phase::Enemy {
            for keg in self.map.kegs.iter_mut().filter(|k| lit.contains(&k.id)) {
                if let Some(left) = keg.fuse.filter(|&f| f > 0).map(|f| f - 1) {
                    keg.fuse = Some(left);
                    events.push(Event::KegFuse { pos: keg.pos, left });
                }
            }
        }
        self.blow_kegs(events);
    }

    /// Each keg at 0 goes off, first in the map's list first, then those
    /// its blast set off ([`Event::KegBlew`]): every unit in the blast
    /// takes its damage ([`Event::ElementDamage`]), Fire reacts with each
    /// tile, then Oil does (forests burn, ice cracks, oil spills). Units it
    /// felled leave the map at the end.
    pub(super) fn blow_kegs(&mut self, events: &mut Vec<Event>) {
        let mut hurt = Vec::new();
        while let Some(i) = self.map.kegs.iter().position(|k| k.fuse == Some(0)) {
            let keg = self.map.kegs.remove(i);
            let tiles = self.blast_tiles(keg.pos);
            events.push(Event::KegBlew {
                pos: keg.pos,
                tiles: tiles.clone(),
            });
            for &pos in &tiles {
                self.set_off_keg(pos);
            }
            let damage = self.keg_rules().damage;
            self.hurt_on(&tiles, damage, &mut hurt, events);
            for element in [Element::Fire, Element::Oil] {
                let hit = Hit {
                    element,
                    side: self.phase,
                    from: keg.pos,
                    power: damage,
                };
                for &pos in &tiles {
                    hurt.extend(self.react(pos, hit, events));
                }
            }
        }
        self.remove_fallen(&hurt, events);
    }
}
