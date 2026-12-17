//! Element states on tiles in a battle: reactions, expiry and the charged
//! tile's shock (`magic.md`, *Element states on tiles*; the rules are in
//! *Rules* below).
//!
//! # Rules
//!
//! **Element states** (`magic.md` *Element states on tiles*; data and
//! lookups in [`crate::element`], carried out here): a tile's state is
//! the one stored on the map ([`BattleMap::states`](crate::map::BattleMap::states)) or its terrain's
//! own ([`BattleState::tile_state`]).
//! - **A reaction** happens when a tile cast's element meets a tile, or
//!   after a combat: each side whose attack has an element and hit at
//!   least once (counters too) reacts with the tile of the unit it hit,
//!   once per combat however many strikes hit, the defender's tile first
//!   (right after [`Event::CombatResolved`]); its power is its first
//!   hit's damage. Physical attacks have no element and never react. The
//!   row's events: [`Event::ElementReacted`], then in the row's order
//!   [`Event::TerrainChanged`] and [`Event::TileStateChanged`] (a state
//!   set or ended; frozen water becomes `ice`, and back), a fire started
//!   (into the burning list, made by the striker's side) or put out
//!   (its `then` terrain at once, nobody burnt), [`Event::ElementDamage`]
//!   (blaze, shock, a hurt; it may fell the unit), [`Event::Pushed`]
//!   (bumped off a tile it can't stand on: to the nearest free tile it
//!   can, breadth-first in [`Dir::ALL`] order; Wind's push, Shove's
//!   rule, onward from the attacker), [`Event::EffectApplied`] (rooted:
//!   Mov 0 until the end of its next phase). Units a reaction fells,
//!   other than the two fighters, leave the map at once
//!   ([`Event::UnitFell`]); the fighters fall with their combat.
//! - **Steam** stops an attack between two tiles 2 or more apart when
//!   either is in it ([`CommandError::AttackBlocked`](super::CommandError::AttackBlocked), and no Overwatch
//!   shot); a tile cast isn't an attack.
//! - **Oily** ground costs more to move onto ([`crate::movement`]).
//! - **Charged**: a unit that ends a move on it takes its shock
//!   ([`Event::ElementDamage`] right after [`Event::UnitMoved`]); one it
//!   fells doesn't act.

use alloc::collections::{BTreeSet, VecDeque};
use alloc::sync::Arc;

use super::{BattleState, Burning, Event, Phase};
use crate::element::{ElementRules, ReactionEffect, StateId, TileState};
use crate::geom::{Dir, Pos};
use crate::magic::Element;
use crate::prelude::*;
use crate::skill::{EffectSource, TimedEffect, TimedMods};
use crate::stats::StatValue;
use crate::terrain::{TerrainId, TerrainTable};
use crate::unit::UnitId;

/// A tile an elemental hit would react with, for the forecast (1440): who
/// strikes, the tile, what it would meet there and what the row would do,
/// if the strike hits ([`BattleState::preview_attack`]'s `tiles`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileReactionPreview {
    /// Who strikes.
    pub by: UnitId,
    /// The tile of the unit it hits.
    pub pos: Pos,
    /// The strike's element.
    pub element: Element,
    /// The state it meets there (`None`: a terrain, or open ground).
    pub state: Option<StateId>,
    /// The tile's terrain.
    pub terrain: TerrainId,
    /// What the row does, in order.
    pub effects: Vec<ReactionEffect>,
}

/// A tile's terrain and stored state after a command previewed by
/// [`BattleState::preview_tiles`] (1440).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TileAfter {
    /// The tile.
    pub pos: Pos,
    /// Its terrain after.
    pub terrain: TerrainId,
    /// Its stored state after (`None`: none of its own).
    pub state: Option<StateId>,
}

/// An element meeting a tile: what it is, whose it is and where from.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hit {
    /// The element.
    pub element: Element,
    /// The side it is of: its states count down at this side's phases.
    pub side: Phase,
    /// Where it came from (the caster's or attacker's tile), for Wind.
    pub from: Pos,
    /// The hit's damage (a tile cast: the spell's might), for a shock.
    pub power: StatValue,
}

/// The direction from `from` to `to`, along the longer side of the gap,
/// ties in [`Dir::ALL`] order (`magic.md`: Wind's push and "onward").
pub(super) fn onward(from: Pos, to: Pos) -> Option<Dir> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    // By the sign: a zero side is never the one followed.
    let along_x = match dx.signum() {
        1 => Dir::Right,
        _ => Dir::Left,
    };
    let along_y = match dy.signum() {
        1 => Dir::Down,
        _ => Dir::Up,
    };
    match dx.abs().cmp(&dy.abs()) {
        _ if dx == 0 && dy == 0 => None,
        core::cmp::Ordering::Greater => Some(along_x),
        core::cmp::Ordering::Less => Some(along_y),
        core::cmp::Ordering::Equal => Dir::ALL
            .into_iter()
            .find(|d| [along_x, along_y].contains(d)),
    }
}

impl BattleState {
    /// The element state of tile `pos` now: its stored state, else its
    /// terrain's own ([`crate::BattleMap::tile_state`]).
    pub fn tile_state(&self, pos: Pos) -> Option<&StateId> {
        self.map.tile_state(&self.tables.terrain, pos)
    }

    /// The element rules, shared so a reaction can read them while it
    /// changes the battle.
    fn terrain_rules(&self) -> Arc<TerrainTable> {
        Arc::clone(&self.tables.terrain)
    }

    fn elements(&self) -> &ElementRules {
        &self.tables.terrain.elements
    }

    /// The tiles `cmd` would change, without doing it: each tile whose
    /// terrain or stored element state it would change, in map order, with
    /// both after it; empty for a command [`Self::apply`] would refuse or
    /// that isn't an `Act`. For a tile cast being aimed (1440): a dry run
    /// on a copy of the battle, which a tile cast's rolls never reach.
    pub fn preview_tiles(&self, cmd: &super::Command) -> Vec<TileAfter> {
        if !matches!(cmd, super::Command::Act { .. }) {
            return Vec::new();
        }
        let mut copy = self.clone();
        if copy.apply(cmd).is_err() {
            return Vec::new();
        }
        let (before, after) = (&self.map, &copy.map);
        let stored = |m: &'_ crate::map::BattleMap, pos| {
            m.states
                .states
                .get(&pos)
                .map(|s: &TileState| s.state.clone())
        };
        before
            .tiles
            .positions()
            .filter_map(|pos| {
                let terrain = *after.tiles.get(pos)?;
                let state = stored(after, pos);
                let same = before.tiles.get(pos) == Some(&terrain) && stored(before, pos) == state;
                (!same).then_some(TileAfter {
                    pos,
                    terrain,
                    state,
                })
            })
            .collect()
    }

    /// What `by`'s hit of `element` on the unit standing on `pos` would do
    /// to that tile, if it hit: the row it would meet there, for the
    /// forecast (1440). `None` with no element or no row.
    pub(super) fn preview_tile_reaction(
        &self,
        by: UnitId,
        element: Element,
        pos: Pos,
    ) -> Option<TileReactionPreview> {
        if element == Element::None {
            return None;
        }
        let (state, effects) =
            self.elements()
                .reaction(element, &self.map, &self.tables.terrain, pos)?;
        Some(TileReactionPreview {
            by,
            pos,
            element,
            state: state.cloned(),
            terrain: *self.map.tiles.get(pos)?,
            effects: effects.to_vec(),
        })
    }

    /// Whether `element` has a reaction with tile `pos`.
    pub(super) fn reacts_on(&self, element: Element, pos: Pos) -> bool {
        self.elements()
            .reaction(element, &self.map, &self.tables.terrain, pos)
            .is_some()
    }

    /// Reacts `hit` with tile `pos` by the table ([`Event::ElementReacted`]
    /// first, then what the row does). Returns the units it hurt, in the
    /// order hurt (some may be at 0 HP, still on the map).
    pub(super) fn react(&mut self, pos: Pos, hit: Hit, events: &mut Vec<Event>) -> Vec<UnitId> {
        let table = self.terrain_rules();
        let Some((met, effects)) = table
            .elements
            .reaction(hit.element, &self.map, &table, pos)
            .map(|(met, effects)| (met.cloned(), effects.to_vec()))
        else {
            return Vec::new();
        };
        events.push(Event::ElementReacted {
            pos,
            element: hit.element,
            state: met,
        });
        let mut hurt = Vec::new();
        for effect in &effects {
            self.react_effect(effect, pos, hit, &mut hurt, events);
        }
        hurt
    }

    /// Does one effect of a reaction row (see [`ReactionEffect`]).
    fn react_effect(
        &mut self,
        effect: &ReactionEffect,
        pos: Pos,
        hit: Hit,
        hurt: &mut Vec<UnitId>,
        events: &mut Vec<Event>,
    ) {
        match effect {
            ReactionEffect::Set(state) => self.set_tile_state(pos, Some(state), hit.side, events),
            ReactionEffect::Clear => self.clear_tile_state(pos, events),
            ReactionEffect::Ignite => self.ignite(pos, hit.side, events),
            ReactionEffect::PutOut => self.put_out(pos, events),
            ReactionEffect::Longer(rounds) => self.burn_longer(pos, *rounds),
            ReactionEffect::Blaze { through, damage } => {
                let tiles = self.connected(pos, u32::MAX, |s, p| s.tile_state(p) == Some(through));
                for &p in &tiles {
                    self.ignite(p, hit.side, events);
                }
                self.hurt_on(&tiles, *damage, hurt, events);
            }
            ReactionEffect::Bump(damage) => self.bump(pos, *damage, hurt, events),
            ReactionEffect::Root => self.root(pos, events),
            ReactionEffect::Shock { through, reach } => {
                let mut tiles =
                    self.connected(pos, *reach, |s, p| s.tile_state(p) == Some(through));
                tiles.retain(|&p| p != pos);
                self.hurt_on(&tiles, hit.power / 2, hurt, events);
            }
            ReactionEffect::Hurt(damage) => self.hurt_on(&[pos], *damage, hurt, events),
            ReactionEffect::HurtAround(damage) => {
                let around: Vec<Pos> = self.map.tiles.neighbors4(pos).collect();
                self.hurt_on(&around, *damage, hurt, events);
            }
            ReactionEffect::Swirl(state) => {
                let table = self.terrain_rules();
                let around: Vec<Pos> = self.map.tiles.neighbors4(pos).collect();
                for p in around {
                    let bare = self.tile_state(p).is_none()
                        && self
                            .map
                            .tiles
                            .get(p)
                            .is_some_and(|&t| table.elements.is_ground(&table, t));
                    if bare {
                        self.set_tile_state(p, Some(state), hit.side, events);
                    }
                }
            }
            ReactionEffect::Onward => {
                let next = onward(hit.from, pos).map(|d| pos.step(d));
                // The same hit, as Fire (whose rows don't read `from`).
                let fire = Hit {
                    element: Element::Fire,
                    ..hit
                };
                if let Some(next) = next.filter(|&p| self.sets_burning(p)) {
                    hurt.extend(self.react(next, fire, events));
                }
            }
            ReactionEffect::Push(damage) => {
                if let Some(id) = self.standing_on(pos)
                    && let Some(dir) = onward(hit.from, pos)
                {
                    let step = self.push_step(id, pos, pos.step(dir), None, *damage);
                    if let Some(step) = step {
                        hurt.extend(self.apply_push(&step, events));
                    }
                }
            }
        }
    }

    /// Whether Fire on `pos` would set it burning (a forest, oily ground).
    pub(super) fn sets_burning(&self, pos: Pos) -> bool {
        self.elements()
            .reaction(Element::Fire, &self.map, &self.tables.terrain, pos)
            .is_some_and(|(_, effects)| {
                effects
                    .iter()
                    .any(|e| matches!(e, ReactionEffect::Ignite | ReactionEffect::Blaze { .. }))
            })
    }

    /// The living unit on `pos` (not one at 0 HP), if any.
    pub(super) fn standing_on(&self, pos: Pos) -> Option<UnitId> {
        self.units
            .iter()
            .find(|u| u.pos == pos && u.hp > 0)
            .map(|u| u.id)
    }

    /// `pos` and the tiles connected to it through tiles where `joins`
    /// holds, at most `reach` steps away, in the order found
    /// (breadth-first, neighbours in [`Dir::ALL`] order).
    fn connected(&self, pos: Pos, reach: u32, joins: impl Fn(&Self, Pos) -> bool) -> Vec<Pos> {
        let mut found = vec![pos];
        let mut seen = BTreeSet::from([pos]);
        let mut queue = VecDeque::from([(pos, 0)]);
        while let Some((at, steps)) = queue.pop_front() {
            if steps >= reach {
                continue;
            }
            for next in self.map.tiles.neighbors4(at) {
                if joins(self, next) && seen.insert(next) {
                    found.push(next);
                    queue.push_back((next, steps + 1));
                }
            }
        }
        found
    }

    /// Each living unit on `tiles` takes `damage` (it may fall), in the
    /// order of `tiles`.
    pub(super) fn hurt_on(
        &mut self,
        tiles: &[Pos],
        damage: StatValue,
        hurt: &mut Vec<UnitId>,
        events: &mut Vec<Event>,
    ) {
        if damage <= 0 {
            return;
        }
        for &pos in tiles {
            let Some(id) = self.standing_on(pos) else {
                continue;
            };
            if let Some(u) = self.unit_mut(id) {
                let amount = damage.min(u.hp);
                u.hp -= amount;
                events.push(Event::ElementDamage {
                    unit: id,
                    pos,
                    amount,
                });
                hurt.push(id);
            }
        }
    }

    /// Sets the state of `pos` to `state` (`None`: only its terrain's own),
    /// made by `side`. A frozen water tile becomes ice and any other state
    /// on ice puts back what was under it (see [`crate::element`]); every
    /// change has its event.
    fn set_tile_state(
        &mut self,
        pos: Pos,
        state: Option<&StateId>,
        side: Phase,
        events: &mut Vec<Event>,
    ) {
        let table = self.terrain_rules();
        let rules = &table.elements;
        let Some(&terrain) = self.map.tiles.get(pos) else {
            return;
        };
        let before = self.tile_state(pos).cloned();
        let formed = rules.terrains.get(&terrain).filter(|t| !t.over.is_empty());
        if let Some(formed) = formed.filter(|t| Some(&t.state) != state) {
            let under = self
                .map
                .states
                .under
                .remove(&pos)
                .or(formed.over.first().copied());
            if let Some(under) = under {
                self.set_terrain(pos, terrain, under, events);
            }
        } else if let Some(state) = state {
            let forms = rules
                .terrains
                .iter()
                .find(|(_, t)| &t.state == state && t.over.contains(&terrain));
            if let Some((&to, _)) = forms {
                self.map.states.under.insert(pos, terrain);
                self.set_terrain(pos, terrain, to, events);
            }
        }
        self.map.states.states.remove(&pos);
        let now = self.map.tiles.get(pos).copied().unwrap_or(terrain);
        if let Some(state) = state.filter(|s| rules.own_state(now) != Some(*s)) {
            let rounds_left = rules.states.get(state).and_then(|d| d.rounds);
            self.map.states.states.insert(
                pos,
                TileState {
                    state: state.clone(),
                    side,
                    rounds_left,
                },
            );
        }
        self.state_changed(pos, before, events);
    }

    /// Ends the state stored on `pos` (its terrain's own stays).
    fn clear_tile_state(&mut self, pos: Pos, events: &mut Vec<Event>) {
        let before = self.tile_state(pos).cloned();
        self.map.states.states.remove(&pos);
        self.state_changed(pos, before, events);
    }

    /// [`Event::TileStateChanged`] if `pos`'s state is no longer `before`.
    fn state_changed(&self, pos: Pos, before: Option<StateId>, events: &mut Vec<Event>) {
        let after = self.tile_state(pos).cloned();
        if after != before {
            events.push(Event::TileStateChanged {
                pos,
                from: before,
                to: after,
            });
        }
    }

    /// Sets `pos` burning, made by `side` ([`crate::element::BurningRule`]):
    /// it burns out at that side's next phase, as a tile cast's fire does.
    /// A keg there goes off.
    fn ignite(&mut self, pos: Pos, side: Phase, events: &mut Vec<Event>) {
        let table = self.terrain_rules();
        let Some(rule) = table.elements.burning.as_ref() else {
            return;
        };
        let Some(&terrain) = self.map.tiles.get(pos) else {
            return;
        };
        if terrain == rule.terrain {
            return;
        }
        let before = self.tile_state(pos).cloned();
        self.map.states.states.remove(&pos);
        self.set_terrain(pos, terrain, rule.terrain, events);
        self.burning.push(Burning {
            pos,
            phase: side,
            then: rule.leaves.get(&terrain).copied().unwrap_or(terrain),
            damage: rule.damage,
        });
        self.set_off_keg(pos);
        self.state_changed(pos, before, events);
    }

    /// Puts out the fire on `pos` at once: it becomes what it would have
    /// burnt out to, and nobody is burnt.
    fn put_out(&mut self, pos: Pos, events: &mut Vec<Event>) {
        let Some(i) = self.burning.iter().position(|b| b.pos == pos) else {
            return;
        };
        let before = self.tile_state(pos).cloned();
        let fire = self.burning.remove(i);
        self.map.states.states.remove(&pos);
        if let Some(&from) = self.map.tiles.get(pos) {
            self.set_terrain(pos, from, fire.then, events);
        }
        self.state_changed(pos, before, events);
    }

    /// The fire on `pos` burns `rounds` rounds longer: kept as a stored
    /// burning state counting the extra rounds, which
    /// [`Self::burn_out`] spends first.
    fn burn_longer(&mut self, pos: Pos, rounds: u8) {
        let Some(fire) = self.burning.iter().find(|b| b.pos == pos) else {
            return;
        };
        // Never 0 extra rounds stored: [`Self::burns_on`] counts on it.
        if rounds == 0 {
            return;
        }
        let side = fire.phase;
        let Some(state) = self.tile_state(pos).cloned() else {
            return;
        };
        let stored = self.map.states.states.entry(pos).or_insert(TileState {
            state,
            side,
            rounds_left: Some(0),
        });
        stored.rounds_left = Some(stored.rounds_left.unwrap_or(0).saturating_add(rounds));
    }

    /// Whether the fire on `pos` burns another round instead of burning
    /// out now: it spends one of its extra rounds.
    pub(super) fn burns_on(&mut self, pos: Pos) -> bool {
        let Some(stored) = self.map.states.states.get_mut(&pos) else {
            return false;
        };
        // At least 1 extra round is stored ([`Self::burn_longer`]).
        match stored.rounds_left {
            Some(1) => {
                self.map.states.states.remove(&pos);
                true
            }
            Some(n) => {
                stored.rounds_left = Some(n - 1);
                true
            }
            None => false,
        }
    }

    /// The unit on `pos`, if it can't stand there now, takes `damage` and
    /// goes to the nearest free tile it can stand on (the push rule's
    /// distance and ties: breadth-first, neighbours in [`Dir::ALL`] order).
    fn bump(
        &mut self,
        pos: Pos,
        damage: StatValue,
        hurt: &mut Vec<UnitId>,
        events: &mut Vec<Event>,
    ) {
        let Some(id) = self.standing_on(pos) else {
            return;
        };
        let Some(mt) = self
            .unit(id)
            .and_then(|u| Some(u.movement_type(self.class_of(u).ok()?)))
        else {
            return;
        };
        if self.enterable(pos, mt) {
            return;
        }
        let free = |s: &Self, p: Pos| s.enterable(p, mt) && !s.units.iter().any(|u| u.pos == p);
        let all = self.connected(pos, u32::MAX, |_, _| true);
        let to = all.into_iter().find(|&p| free(self, p)).unwrap_or(pos);
        if let Some(u) = self.unit_mut(id) {
            let lost = damage.clamp(0, u.hp);
            u.hp -= lost;
            u.pos = to;
            events.push(Event::Pushed {
                unit: id,
                from: pos,
                to,
                collided: None,
                damage: lost,
            });
            hurt.push(id);
        }
    }

    /// Roots the unit on `pos`: it can't move during its next phase
    /// ([`TimedMods::rooted`]). Not a unit of the phase being played (one
    /// a counter froze): its effect would end before its next phase. A
    /// unit rooted already until then has no second one.
    pub(super) fn root(&mut self, pos: Pos, events: &mut Vec<Event>) {
        let Some(id) = self.standing_on(pos) else {
            return;
        };
        let source = EffectSource::Element(Element::Ice);
        let (phase, beasts) = (self.phase, self.has_beasts());
        let Some(u) = self.unit_mut(id).filter(|u| Phase::of(u.faction) != phase) else {
            return;
        };
        let until = TimedEffect::debuff_until(Phase::of(u.faction), beasts);
        let effect = TimedEffect {
            source: source.clone(),
            mods: TimedMods {
                rooted: true,
                ..TimedMods::default()
            },
            until,
        };
        // Rooted already, by the same hit's pair reaction (frozen).
        if u.effects.contains(&effect) {
            return;
        }
        u.add_effect(effect);
        events.push(Event::EffectApplied {
            unit: id,
            source,
            until,
        });
    }

    /// Ends the stored states the current phase's side made whose rounds
    /// are up, in `(y, x)` order ([`Event::TileStateChanged`]), leaving
    /// their `then` state. Burning tiles are [`Self::burn_out`]'s.
    pub(super) fn expire_states(&mut self, events: &mut Vec<Event>) {
        let table = self.terrain_rules();
        let rules = &table.elements;
        let phase = self.phase;
        let mut due: Vec<Pos> = self
            .map
            .states
            .states
            .iter()
            .filter(|(pos, s)| s.side == phase && !self.burning.iter().any(|b| b.pos == **pos))
            .filter_map(|(&pos, s)| s.rounds_left.map(|_| pos))
            .collect();
        due.sort_by_key(|p| (p.y, p.x));
        for pos in due {
            let Some(stored) = self.map.states.states.get_mut(&pos) else {
                continue;
            };
            let left = stored.rounds_left.unwrap_or(0).saturating_sub(1);
            stored.rounds_left = Some(left);
            if left > 0 {
                continue;
            }
            let before = Some(stored.state.clone());
            let then = rules.states.get(&stored.state).and_then(|d| d.then.clone());
            self.map.states.states.remove(&pos);
            let own = self.map.tiles.get(pos).and_then(|&t| rules.own_state(t));
            if let Some(then) = then.filter(|t| own != Some(t)) {
                let rounds_left = rules.states.get(&then).and_then(|d| d.rounds);
                self.map.states.states.insert(
                    pos,
                    TileState {
                        state: then,
                        side: phase,
                        rounds_left,
                    },
                );
            }
            self.state_changed(pos, before, events);
        }
    }

    /// After unit `id` ended a move on `pos`: a charged tile's shock
    /// ([`crate::StateDef::shock`]). Returns whether it was hurt.
    pub(super) fn shock_on_arrival(
        &mut self,
        id: UnitId,
        pos: Pos,
        events: &mut Vec<Event>,
    ) -> bool {
        let damage = self
            .map
            .state_def(&self.tables.terrain, pos)
            .map_or(0, |s| s.shock);
        let Some(u) = self.unit_mut(id).filter(|_| damage > 0) else {
            return false;
        };
        let amount = damage.min(u.hp);
        u.hp -= amount;
        events.push(Event::ElementDamage {
            unit: id,
            pos,
            amount,
        });
        true
    }

    /// Reacts the hits of a combat that just ended with the marks and then
    /// the tiles of the units they hit, once each (`magic.md`: once per
    /// combat, counters included): the defender's, then the attacker's.
    /// Each side's element is that of the attack it fought with; its first
    /// hit's damage is the hit's. An absorbed hit only reacts with the
    /// tile. Units the reactions felled, other than the two
    /// fighting, leave the map; the two are their combat's to remove.
    pub(super) fn react_to_hits(
        &mut self,
        fighters: [UnitId; 2],
        elements: [Element; 2],
        outcome: &crate::combat::CombatOutcome,
        events: &mut Vec<Event>,
    ) {
        use crate::combat::Side;
        let mut hurt = Vec::new();
        for (i, side) in [Side::Attacker, Side::Defender].into_iter().enumerate() {
            let first = outcome.strikes.iter().find(|s| s.by == side && s.hit);
            let (by, at) = (fighters[i], fighters[1 - i]);
            let (Some(first), Some(striker), Some(target)) = (first, self.unit(by), self.unit(at))
            else {
                continue;
            };
            if elements[i] == Element::None {
                continue;
            }
            let hit = Hit {
                element: elements[i],
                side: Phase::of(striker.faction),
                from: striker.pos,
                power: first.damage,
            };
            let pos = target.pos;
            // The unit reaction first (none for an absorbed hit), then the
            // tile's (`magic.md`).
            hurt.extend(self.mark_hit(at, hit, events));
            hurt.extend(self.react(pos, hit, events));
        }
        hurt.retain(|id| !fighters.contains(id));
        self.remove_fallen(&hurt, events);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onward_follows_the_longer_side_ties_in_dir_order() {
        let p = Pos::new;
        assert_eq!(onward(p(0, 0), p(2, 1)), Some(Dir::Right));
        assert_eq!(onward(p(0, 0), p(1, 2)), Some(Dir::Down));
        assert_eq!(onward(p(2, 2), p(1, 1)), Some(Dir::Left));
        assert_eq!(onward(p(0, 2), p(1, 1)), Some(Dir::Right));
        assert_eq!(onward(p(3, 3), p(3, 1)), Some(Dir::Up));
        assert_eq!(onward(p(1, 1), p(1, 1)), None);
    }
}
