//! Powder kegs in a battle (`magic.md`, *Powder kegs*; the rules are in
//! *Rules* below): the fuse and the cross blast.
//!
//! # Rules
//!
//! **Powder kegs** (`magic.md`, *Powder kegs*, ticket 1443; the numbers
//! are [`KegRules`]): a keg ([`BattleMap::kegs`](crate::map::BattleMap::kegs),
//! placed by the battle file) blocks its tile as a downed unit does
//! ([`BattleMap::blocks`](crate::map::BattleMap::blocks)). It isn't a unit:
//! nobody attacks it. *The agent's starting rules* where `magic.md` is silent
//! are marked (agent).
//! - **The fuse** is lit ([`Event::KegLit`], `fuse` actions) by any attack
//!   spell cast at the keg ([`CastTarget::Keg`]), never set off at once,
//!   and stays lit: a cast at a lit keg changes nothing. Each `Act` of an
//!   **Enemy**-phase unit burns one of every fuse lit before it began
//!   ([`Event::KegFuse`]), after its action; the player's, beasts' and
//!   green units' don't (agent), nor one whose unit fell before acting (an
//!   Overwatch shot).
//! - **The blast** comes at the end of the action that burnt the fuse to
//!   0, before the unit's [`Event::UnitActed`] and the outcome check:
//!   [`Event::KegBlew`] with its tiles ([`BattleState::blast_tiles`]): its
//!   own, then up to `reach` each way in [`Dir::ALL`] order, an arm ending
//!   before a wall (a tile no movement type can enter; agent) or the map's
//!   edge, and on another keg, which goes off next. Every living unit
//!   there takes `damage` ([`Event::KegDamage`]); the tiles stay as they
//!   are. Units it felled leave the map; an acting unit that fell has no
//!   `UnitActed`.
//! - The AI never casts at a keg, and keeps out of a lit one's blast
//!   ([`crate::ai`]).

use alloc::collections::BTreeSet;

use super::{BattleState, CastTarget, CommandError, Event, Phase, Step};
use crate::geom::{Dir, Pos};
use crate::item::Equipped;
use crate::keg::{Keg, KegRules};
use crate::prelude::*;
use crate::spell::SpellId;
use crate::terrain::MovementTypeId;
use crate::unit::{Unit, UnitId};

impl BattleState {
    /// The powder kegs still on the map.
    pub fn kegs(&self) -> &[Keg] {
        &self.map.kegs
    }

    fn keg_rules(&self) -> &KegRules {
        &self.tables.terrain.kegs
    }

    /// The tiles a keg on `pos` would blast: its own, then each way in
    /// [`Dir::ALL`] order up to the rules' reach, an arm ending before a
    /// wall (a tile nothing can enter) or the map's edge, and on a keg.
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
    /// no movement type can enter).
    fn stops_blast(&self, pos: Pos) -> bool {
        let table = &self.tables.terrain;
        let Some(&terrain) = self.map.tiles.get(pos) else {
            return true;
        };
        let types = u8::try_from(table.movement_types.len()).unwrap_or(u8::MAX);
        (0..types).all(|mt| table.move_cost(terrain, MovementTypeId(mt)).is_none())
    }

    /// Validates `unit` casting `spell` at the keg on `pos` from `dest`.
    pub(super) fn plan_keg_cast(
        &self,
        unit: &Unit,
        dest: Pos,
        spell: &SpellId,
        pos: Pos,
    ) -> Result<Step, CommandError> {
        let def = self.castable(unit, spell)?;
        if !def.is_attack() {
            return Err(CommandError::NotAttackSpell(spell.clone()));
        }
        if self.map.keg_at(pos).is_none() {
            return Err(CommandError::NoKeg(pos));
        }
        let distance = Pos::manhattan(dest, pos);
        if !def.in_range(distance) {
            return Err(CommandError::KegOutOfRange { pos, distance });
        }
        Ok(Step::LightKeg {
            spell: spell.clone(),
            pos,
        })
    }

    /// Carries out unit `id`'s validated cast of `spell` at the keg on
    /// `pos`: the spell is equipped ([`Event::Equipped`] if that changed)
    /// and cast ([`Event::SpellCast`]), the fuse lit, a use spent.
    pub(super) fn cast_at_keg(
        &mut self,
        id: UnitId,
        spell: &SpellId,
        pos: Pos,
        events: &mut Vec<Event>,
    ) {
        let with = Equipped::Spell(spell.clone());
        let held = |u: &Unit| u.loadout.equipped.as_ref() == Some(&with);
        if !self.unit(id).is_some_and(held) {
            self.equip(id, with, events);
        }
        events.push(Event::SpellCast {
            unit: id,
            spell: spell.clone(),
            target: CastTarget::Keg(pos),
        });
        self.light_keg(pos, events);
        self.spend_spell(id, spell, events);
    }

    /// Lights the fuse of the keg on `pos` if it isn't lit yet
    /// ([`Event::KegLit`]).
    fn light_keg(&mut self, pos: Pos, events: &mut Vec<Event>) {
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

    /// Sets off the keg on `pos`, if any: it goes off with the next blasts
    /// ([`Self::blow_kegs`]).
    fn set_off_keg(&mut self, pos: Pos) {
        if let Some(keg) = self.map.kegs.iter_mut().find(|k| k.pos == pos) {
            keg.fuse = Some(0);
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
    /// its blast set off ([`Event::KegBlew`]): every living unit in the
    /// blast takes its damage ([`Event::KegDamage`]), in the order of its
    /// tiles. Units it felled leave the map at the end.
    fn blow_kegs(&mut self, events: &mut Vec<Event>) {
        let damage = self.keg_rules().damage;
        let mut hurt = Vec::new();
        while let Some(i) = self.map.kegs.iter().position(|k| k.fuse == Some(0)) {
            let keg = self.map.kegs.remove(i);
            let tiles = self.blast_tiles(keg.pos);
            events.push(Event::KegBlew {
                pos: keg.pos,
                tiles: tiles.clone(),
            });
            for pos in tiles {
                self.set_off_keg(pos);
                let standing = |u: &&mut Unit| u.pos == pos && u.hp > 0;
                if let Some(u) = self.units.iter_mut().find(standing) {
                    let amount = damage.clamp(0, u.hp);
                    u.hp -= amount;
                    hurt.push(u.id);
                    events.push(Event::KegDamage {
                        unit: u.id,
                        pos,
                        amount,
                    });
                }
            }
        }
        self.remove_fallen(&hurt, events);
    }
}
