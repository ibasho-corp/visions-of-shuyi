//! The battle's skill rules (ticket 0311): combat actives, non-combat
//! actives, skill bonuses in combat, moves after an attack and timed-effect
//! expiry. The rules are below.
//!
//! # Rules
//!
//! **Skills** ([`crate::skill`] has the skill rules):
//! - **Passives** of both sides, the **timed effects** on them, and the
//!   **ally auras** of other allied units (green ones too) in reach feed
//!   each combat: [`CombatMods`] and stat
//!   bonuses on its [`CombatantInput`], so the forecast shows them. Stat
//!   bonuses from skills count in combat only and may pass the hard ceilings. "Moved"
//!   conditions count the tiles of the attacker's path; a unit attacked
//!   has moved 0.
//! - **Combat actives** are an option of an attack
//!   ([`UnitAction::Attack`](super::UnitAction::Attack)'s `active`, paid from the attacking weapon)
//!   or of an attack spell's cast ([`UnitAction::Cast`](super::UnitAction::Cast)'s `active`: spell
//!   actives, paid with 1 extra use). The unit must be able to
//!   [use](Unit::usable_active) it, the attack must suit it
//!   ([`WeaponReq`](crate::skill::WeaponReq)) and the cost must be payable
//!   ([`check_cost`]). Events:
//!   [`Event::SkillUsed`], then the payment ([`Event::DurabilitySpent`] or
//!   [`Event::SpellUsesChanged`]), then the combat. Its bonuses count in
//!   this combat; a stance rider counts in it too if its
//!   [`this_combat`](crate::skill::Stance::this_combat) says so (once), and
//!   is then applied ([`Event::EffectApplied`]) if the user still stands; a drain
//!   heals the user after the combat ([`Event::Healed`]). A weapon the
//!   payment brought to 0 breaks after the combat ([`Event::ItemBroke`],
//!   before anyone falls).
//! - **Other actives** ([`UnitAction::UseSkill`](super::UnitAction::UseSkill)) spend one of their own
//!   **uses per battle** ([`SkillCost::Uses`],
//!   [`Event::SkillUsesChanged`]): no weapon is needed and no durability
//!   is spent, and with no use left they are refused
//!   ([`CostError::NoUsesLeft`]). Every unit's uses are filled at battle
//!   start ([`Unit::prepare_for_battle`]). One whose data still costs
//!   durability is paid from the **equipped** weapon (so a unit with a
//!   spell or nothing equipped can't use it). They end the action: a buff
//!   on the user or on the other
//!   allied units in reach of `dest` ([`Event::EffectApplied`] each; none
//!   in reach: refused), a heal of the wounded other allied units in reach
//!   by `Mag + power` + [`heal_bonus`] (none wounded: refused), or
//!   **Shove**. Area actives
//!   never include the user (*Claude's starting rule*).
//! - **Shove** pushes a hostile unit adjacent to `dest` 1 tile straight
//!   away from it ([`Event::Pushed`]). If that tile is off the map, holds
//!   a unit or can't be entered by the target, the target **stays** and
//!   takes the skill's collision damage (Nick). Pushed into a burning tile
//!   (`magic.md`), it takes the collision damage and lands on the nearest
//!   free tile it can stand on: the first free neighbour of the burning
//!   tile in [`Dir::ALL`](crate::geom::Dir::ALL) order (its own tile is
//!   one, so it never lands further away). A unit it is pushed into takes
//!   the same damage ([`Event::CollisionDamage`]). Collisions can make
//!   either unit fall ([`Event::UnitFell`], pushed unit first; Nick).
//! - **Moving after an attack** (`turn-structure.md`): after an attack
//!   with a post-action move (Vault, Swoop), if the unit still stands
//!   and has somewhere to go, it is offered the move
//!   ([`Event::MoveAfterOffered`], instead of `UnitActed`) and chooses it
//!   after seeing the combat (Nick): [`Command::MoveAfter`](super::Command::MoveAfter) to a tile within
//!   that many steps through empty tiles it can enter
//!   ([`BattleState::move_after_tiles`]), or to stay. Until then every
//!   other command is refused ([`CommandError::MoveAfterPending`]). The
//!   move ends its action ([`Event::UnitMoved`], [`Event::UnitActed`]).
//! - **Timed effects** end at the start of their
//!   [`until`](crate::skill::TimedEffect::until) phase, right after its
//!   burn-outs, even if that phase is then skipped
//!   ([`Event::EffectExpired`]).
//! - **Heal spells** and Sanctuary restore the caster's passives'
//!   [`heal_bonus`] more (White Magic; Nick).
//! - **Who uses them**: player units, enemy [bosses](crate::unit::Role::Boss) and
//!   green units that aren't [non-combat](crate::unit::Role::Noncombatant) ones; any
//!   other unit is refused actives and arts
//!   ([`CommandError::ArtsNotAllowed`]; `combat-arts.md`).

use crate::prelude::*;

use alloc::collections::{BTreeMap, VecDeque};

use super::arts::{ArtUse, check_arts_allowed};
use super::{BattleState, CommandError, Event, PendingMove, Step};
use crate::art::ArtId;
use crate::combat::{CombatMods, CombatantInput, OneSided};
use crate::geom::Pos;
use crate::item::Equipped;
use crate::movement::{TileSet, area_tiles};
use crate::skill::{
    ActiveEffect, Area, Bonuses, CostError, CostSource, EffectSource, SkillContext, SkillCost,
    SkillDef, SkillId, SkillKind, Stance, TimedEffect, TimedMods, auras, check_cost,
    effect_bonuses, heal_bonus, passive_bonuses, pay_cost, post_move_tiles,
    standing_passive_bonuses,
};
use crate::stats::{StatValue, Stats};
use crate::terrain::MovementTypeId;
use crate::unit::{Unit, UnitId};

/// A unit's numbers as the side panel and unit info show them (ticket
/// 0484, `look-and-feel.md` *Side panel*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatCard {
    /// The stats a fight uses (Mov: the move points).
    pub stats: Stats,
    /// The same without the timed effects: a stat that differs is marked.
    pub without_effects: Stats,
    /// Its side of any fight.
    pub numbers: OneSided,
}

/// An attack or attack-spell cast to validate.
pub(super) struct AttackPlan<'a> {
    /// Where the attacker ends its move.
    pub dest: Pos,
    /// Tiles it moved this turn.
    pub moved: u32,
    /// The unit attacked.
    pub target: UnitId,
    /// The weapon or spell it attacks with.
    pub with: Equipped,
    /// The combat active chosen, if any.
    pub active: Option<&'a SkillId>,
    /// The Combat Art chosen, if any.
    pub art: Option<&'a ArtId>,
}

/// What [`BattleState::fighters`] needs about the attacker's side.
pub(super) struct Fight<'a> {
    /// Where the attacker stands.
    pub dest: Pos,
    /// Tiles it moved this turn.
    pub moved: u32,
    /// The weapon or spell it attacks with.
    pub with: &'a Equipped,
    /// The validated combat active, if any.
    pub active: Option<&'a ActiveUse>,
    /// The validated Combat Art, if any.
    pub art: Option<&'a ArtUse>,
}

/// A validated use of an active skill: what to pay and what it does in a
/// combat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ActiveUse {
    /// The skill.
    pub skill: SkillId,
    /// Its cost.
    pub cost: SkillCost,
    /// What pays it.
    pub source: CostSource,
    /// Combat bonuses (combat actives).
    pub mods: CombatMods,
    /// Max range bonus (combat actives).
    pub range: u32,
    /// Stance rider (combat actives).
    pub stance: Option<Stance>,
    /// Tiles the user may move after the attack (combat actives).
    pub post_move: u32,
    /// Heals the user by half the HP its strikes removed (combat actives).
    pub drain: bool,
}

/// What a validated non-combat active does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum SkillStep {
    /// Puts a timed effect on each target.
    Buff {
        targets: Vec<UnitId>,
        mods: TimedMods,
    },
    /// Heals each unit by its amount.
    Heal { heals: Vec<(UnitId, StatValue)> },
    /// Moves `target` from `from` to `to`; a collision hurts it (and the
    /// unit it hit, `struck`) by `damage`.
    Push {
        target: UnitId,
        from: Pos,
        to: Pos,
        collided: Option<Pos>,
        struck: Option<UnitId>,
        damage: StatValue,
    },
}

/// Adds `bonuses` to a combatant.
fn apply(input: &mut CombatantInput, bonuses: &Bonuses) {
    input.stats = bonuses.apply(input.stats);
    input.mods.add(&bonuses.combat);
}

impl BattleState {
    /// The active skill `id` if `unit` can use it now: an id in the table
    /// that is one of its [usable](Unit::usable_active) actives.
    fn usable_active(&self, unit: &Unit, id: &SkillId) -> Result<&SkillDef, CommandError> {
        if self.tables.skills.get(id).is_none() {
            return Err(CommandError::UnknownSkill(id.clone()));
        }
        unit.usable_active(id, &self.tables.classes, &self.tables.skills)
            .ok_or_else(|| CommandError::SkillNotUsable {
                unit: unit.id,
                skill: id.clone(),
            })
    }

    /// Validates `unit` using combat active `id` in an attack with `with`.
    pub(super) fn plan_active(
        &self,
        unit: &Unit,
        id: &SkillId,
        with: &Equipped,
    ) -> Result<ActiveUse, CommandError> {
        let def = self.usable_active(unit, id)?;
        let SkillKind::Active {
            cost,
            effect:
                ActiveEffect::Strike {
                    with: needs,
                    mods,
                    range,
                    stance,
                    post_move,
                    drain,
                },
        } = &def.kind
        else {
            return Err(CommandError::WrongSkillKind(id.clone()));
        };
        let (kind, spell, source) = match with {
            Equipped::Weapon(slot) => (
                unit.loadout
                    .weapon(*slot)
                    .and_then(|w| self.tables.items.weapon(&w.def))
                    .map(|d| d.kind),
                false,
                CostSource::Weapon(*slot),
            ),
            Equipped::Spell(spell) => (None, true, CostSource::Spell(spell.clone())),
        };
        if !needs.allows(kind, spell) {
            return Err(CommandError::WrongWeaponForSkill(id.clone()));
        }
        check_cost(unit, *cost, &source).map_err(|error| CommandError::CannotPay {
            skill: id.clone(),
            error,
        })?;
        Ok(ActiveUse {
            skill: id.clone(),
            cost: *cost,
            source,
            mods: *mods,
            range: *range,
            stance: stance.clone(),
            post_move: *post_move,
            drain: *drain,
        })
    }

    /// Both sides of a combat as the combat maths sees them, with every
    /// skill bonus, and how far the attacker may move after it.
    pub(super) fn fighters(
        &self,
        attacker: &Unit,
        defender: &Unit,
        fight: &Fight,
    ) -> Result<(CombatantInput<'_>, CombatantInput<'_>, u32), CommandError> {
        let mut a = self.combatant(attacker, fight.dest, Some(fight.with))?;
        let mut d = self.combatant(defender, defender.pos, None)?;
        // Disarm: a disarmed unit's weapon neither attacks nor counters.
        for (c, u) in [(&mut a, attacker), (&mut d, defender)] {
            if u.is_disarmed() && c.weapon.as_ref().is_some_and(|w| w.kind.is_some()) {
                c.weapon = None;
            }
        }
        let kind = |c: &CombatantInput| c.weapon.as_ref().and_then(|w| w.kind);
        let (a_kind, d_kind) = (kind(&a), kind(&d));
        let a_ctx = SkillContext {
            weapon: a_kind,
            spell: matches!(fight.with, Equipped::Spell(_)),
            opponent_weapon: d_kind,
            own_phase: true,
            hp: attacker.hp,
            max_hp: attacker.stats.hp,
            moved: fight.moved,
        };
        let d_ctx = SkillContext {
            weapon: d_kind,
            spell: d.weapon.is_some() && defender.loadout.equipped_spell().is_some(),
            opponent_weapon: a_kind,
            own_phase: super::Phase::of(defender.faction) == self.phase,
            hp: defender.hp,
            max_hp: defender.stats.hp,
            moved: 0,
        };
        let a_usable = attacker.usable_skills(&self.tables.classes, &self.tables.skills);
        let mut a_bonus = self.bonuses(attacker, fight.dest, passive_bonuses(&a_usable, &a_ctx));
        if let Some(active) = fight.active {
            a_bonus.combat.add(&active.mods);
            // A stance rider counts in its own combat if it says so, once.
            if let Some(stance) = &active.stance
                && stance.this_combat
                && !attacker.has_effect(&EffectSource::Skill(active.skill.clone()))
            {
                a_bonus.add_timed(&stance.mods);
            }
            if let Some(w) = a.weapon.as_mut() {
                w.max_range = w.max_range.saturating_add(active.range);
            }
        }
        if let Some(art) = fight.art {
            // An art's stance counts in its own combat, once.
            if let Some(stance) = super::arts::new_stance(attacker, fight) {
                a_bonus.add_timed(stance);
            }
            if let Some(w) = a.weapon.as_mut() {
                art.effect.apply(w, &mut a_bonus.combat, d.stats.hp);
                strike_with_own_element(w, attacker);
            }
            // Pack Hunt: the user's side next to the target, the user aside.
            let allies = self
                .units
                .iter()
                .filter(|u| u.id != attacker.id && u.hp > 0)
                .filter(|u| u.faction.is_allied_to(attacker.faction))
                .filter(|u| Pos::manhattan(u.pos, defender.pos) == 1)
                .count();
            a_bonus.combat.might += art.effect.pack_might(allies);
        }
        apply(&mut a, &a_bonus);
        a.mods.add(&self.support_mods(attacker, fight.dest));
        d.mods.add(&self.support_mods(defender, defender.pos));
        let d_usable = defender.usable_skills(&self.tables.classes, &self.tables.skills);
        apply(
            &mut d,
            &self.bonuses(defender, defender.pos, passive_bonuses(&d_usable, &d_ctx)),
        );
        // Spear Wall: an attacked unit's stance widens its weapon's reach
        // and aims its counters.
        for (reach, hit) in defender.effects.iter().filter_map(|e| e.mods.counters()) {
            if let Some(w) = d.weapon.as_mut().filter(|w| w.kind.is_some()) {
                w.min_range = w.min_range.min(1);
                w.max_range = w.max_range.max(reach);
            }
            d.mods.hit += hit;
        }
        let post_move =
            post_move_tiles(&a_usable, &a_ctx).max(fight.active.map_or(0, |x| x.post_move));
        Ok((a, d, post_move))
    }

    /// `unit`'s numbers standing where it stands, with its equipped attack
    /// (ticket 0484): gear, timed effects, the support bonus and the skill
    /// bonuses that hold in any fight. `None` if its class or tile is
    /// unknown.
    pub fn stat_card(&self, unit: &Unit) -> Option<StatCard> {
        let mut input = self.combatant(unit, unit.pos, None).ok()?;
        if unit.is_disarmed() && input.weapon.as_ref().is_some_and(|w| w.kind.is_some()) {
            input.weapon = None;
        }
        let ctx = SkillContext {
            weapon: input.weapon.as_ref().and_then(|w| w.kind),
            spell: input.weapon.is_some() && unit.loadout.equipped_spell().is_some(),
            hp: unit.hp,
            max_hp: unit.stats.hp,
            ..SkillContext::default()
        };
        let usable = unit.usable_skills(&self.tables.classes, &self.tables.skills);
        let passives = standing_passive_bonuses(&usable, &ctx);
        let mut without_effects = passives.apply(input.stats);
        apply(&mut input, &self.bonuses(unit, unit.pos, passives));
        input.mods.add(&self.support_mods(unit, unit.pos));
        let mut stats = input.stats;
        // Mov: what the unit moves with.
        stats.mov = unit.move_points();
        without_effects.mov = unit.mount_stats().mov;
        Some(StatCard {
            stats,
            without_effects,
            numbers: input.one_sided(&self.tables.items.combat_rules()),
        })
    }

    /// Every skill bonus of `unit` standing on `pos` in a combat: its
    /// `passives`, its timed effects and the ally auras reaching it (each
    /// aura skill once).
    fn bonuses(&self, unit: &Unit, pos: Pos, passives: Bonuses) -> Bonuses {
        let mut out = passives;
        out.add(&effect_bonuses(&unit.effects));
        let mut reaching: BTreeMap<&SkillId, &CombatMods> = BTreeMap::new();
        for other in &self.units {
            if other.id == unit.id || !other.faction.is_allied_to(unit.faction) {
                continue;
            }
            let theirs = other.usable_skills(&self.tables.classes, &self.tables.skills);
            for (id, radius, mods) in auras(&theirs) {
                if Pos::manhattan(other.pos, pos) <= radius {
                    reaching.entry(id).or_insert(mods);
                }
            }
        }
        for mods in reaching.values() {
            out.combat.add(mods);
        }
        out
    }

    /// Whether a unit of movement type `mt` can enter `pos` (a blocked tile
    /// or a keg's: never).
    pub(super) fn enterable(&self, pos: Pos, mt: MovementTypeId) -> bool {
        !self.map.blocks(pos)
            && self
                .map
                .tiles
                .get(pos)
                .and_then(|&t| self.tables.terrain.move_cost(t, mt))
                .is_some()
    }

    /// Where `unit` (on the map) can move after its attack with `tiles` of
    /// post-action move: every tile it reaches in `1..=tiles` steps through
    /// empty tiles it can enter, with the path there (its tile first), in
    /// the order found (breadth-first, neighbours in `Dir::ALL` order).
    pub(super) fn move_after_paths(&self, unit: &Unit, tiles: u32) -> Vec<Vec<Pos>> {
        let Ok(class) = self.class_of(unit) else {
            return Vec::new();
        };
        let mt = unit.movement_type(class);
        let free = |p: Pos| {
            self.enterable(p, mt) && !self.units.iter().any(|u| u.id != unit.id && u.pos == p)
        };
        let map = &self.map.tiles;
        let mut seen = TileSet::new(map.width(), map.height());
        seen.insert(unit.pos);
        let mut found = Vec::new();
        let mut queue = VecDeque::from([vec![unit.pos]]);
        while let Some(path) = queue.pop_front() {
            let Some(&last) = path.last() else {
                continue;
            };
            let steps = u32::try_from(path.len() - 1).unwrap_or(u32::MAX);
            if steps >= tiles {
                continue;
            }
            for next in map.neighbors4(last) {
                if free(next) && seen.insert(next) {
                    let mut longer = path.clone();
                    longer.push(next);
                    found.push(longer.clone());
                    queue.push_back(longer);
                }
            }
        }
        found
    }

    /// The tiles the unit waiting to move after its attack can move to (none
    /// if no unit is waiting).
    pub fn move_after_tiles(&self) -> Vec<Pos> {
        let Some(pending) = self.pending_move else {
            return Vec::new();
        };
        self.unit(pending.unit)
            .map_or_default(|u| self.move_after_paths(u, pending.tiles))
            .iter()
            .filter_map(|path| path.last().copied())
            .collect()
    }

    /// Offers unit `id` its move after an attack, if it still stands, has
    /// `tiles` of post-action move and somewhere to go: it waits for a
    /// [`Command::MoveAfter`](super::Command::MoveAfter).
    pub(super) fn offer_move_after(&mut self, id: UnitId, tiles: u32, events: &mut Vec<Event>) {
        // No tiles of move (an attack without one) find no paths.
        let can_move = self
            .unit(id)
            .is_some_and(|u| !self.move_after_paths(u, tiles).is_empty());
        if can_move {
            self.pending_move = Some(PendingMove { unit: id, tiles });
            events.push(Event::MoveAfterOffered { unit: id, tiles });
        }
    }

    /// Validates [`Command::MoveAfter`](super::Command::MoveAfter) for unit
    /// `id`: the path to `to` (its tile first), or `None` to stay.
    pub(super) fn plan_move_after(
        &self,
        id: UnitId,
        to: Option<Pos>,
    ) -> Result<Option<Vec<Pos>>, CommandError> {
        let pending = match self.pending_move {
            Some(p) if p.unit == id => p,
            Some(p) => return Err(CommandError::MoveAfterPending(p.unit)),
            None => return Err(CommandError::NoMoveAfter(id)),
        };
        let Some(to) = to else {
            return Ok(None);
        };
        self.unit(id)
            .map_or_default(|u| self.move_after_paths(u, pending.tiles))
            .into_iter()
            .find(|path| path.last() == Some(&to))
            .map(Some)
            .ok_or(CommandError::CannotMoveAfter(to))
    }

    /// Carries out a validated move after an attack by unit `id` along
    /// `path` (`None`: it stays). Ends its action.
    pub(super) fn move_after(
        &mut self,
        id: UnitId,
        path: Option<Vec<Pos>>,
        events: &mut Vec<Event>,
    ) {
        if let Some(path) = path {
            if let (Some(unit), Some(&to)) = (self.unit_mut(id), path.last()) {
                unit.pos = to;
            }
            events.push(Event::UnitMoved { unit: id, path });
        }
        self.pending_move = None;
        self.raid(id, events);
        events.push(Event::UnitActed { unit: id });
        if let Some(outcome) = self.judge() {
            self.finish(outcome, events);
        }
    }

    /// The tiles an area of allies within `radius` of `dest` covers (not
    /// `dest`): what a skill used there reaches, shown on the map while it
    /// is chosen (ticket 0482).
    pub fn ally_area(&self, dest: Pos, radius: u32) -> TileSet {
        let map = &self.map.tiles;
        area_tiles(map.width(), map.height(), dest, radius)
    }

    /// The other units allied to `unit` within `radius` tiles of `dest`, in
    /// unit order.
    fn allies_near(&self, unit: &Unit, dest: Pos, radius: u32) -> Vec<&Unit> {
        let area = self.ally_area(dest, radius);
        self.units
            .iter()
            .filter(|u| {
                u.id != unit.id && unit.faction.is_allied_to(u.faction) && area.contains(u.pos)
            })
            .collect()
    }

    /// Validates `unit` using non-combat active `id` from `dest` on
    /// `target`.
    pub(super) fn plan_skill(
        &self,
        unit: &Unit,
        dest: Pos,
        id: &SkillId,
        target: Option<UnitId>,
    ) -> Result<Step, CommandError> {
        check_arts_allowed(unit)?;
        let def = self.usable_active(unit, id)?;
        let SkillKind::Active { cost, effect } = &def.kind else {
            return Err(CommandError::WrongSkillKind(id.clone()));
        };
        // The cost is checked first, so a skill that can't be paid for says
        // so whoever is in reach. Its own uses need no weapon; any other
        // cost is the equipped weapon's.
        let source = match cost {
            SkillCost::Uses(_) => Ok(CostSource::Own(id.clone())),
            SkillCost::Durability(_) | SkillCost::ExtraSpellUse => unit
                .loadout
                .equipped_slot()
                .map(CostSource::Weapon)
                .ok_or(CostError::NoWeapon),
        }
        .and_then(|s| check_cost(unit, *cost, &s).map(|()| s))
        .map_err(|error| CommandError::CannotPay {
            skill: id.clone(),
            error,
        })?;
        let bad_target = || CommandError::BadSkillTarget(id.clone());
        let nobody = || CommandError::NoSkillTargets(id.clone());
        let step = match effect {
            ActiveEffect::Strike { .. } => return Err(CommandError::WrongSkillKind(id.clone())),
            ActiveEffect::Buff { area, mods } => {
                if target.is_some() {
                    return Err(bad_target());
                }
                let targets = match area {
                    Area::Own => vec![unit.id],
                    Area::Allies { radius } => self
                        .allies_near(unit, dest, *radius)
                        .iter()
                        .map(|u| u.id)
                        .collect(),
                };
                if targets.is_empty() {
                    return Err(nobody());
                }
                SkillStep::Buff {
                    targets,
                    mods: mods.clone(),
                }
            }
            ActiveEffect::Heal { radius, power } => {
                if target.is_some() {
                    return Err(bad_target());
                }
                // White Magic counts for Sanctuary too (Nick).
                let usable = unit.usable_skills(&self.tables.classes, &self.tables.skills);
                let mag = unit
                    .effective_stats(&self.tables.classes, &self.tables.items)
                    .mag
                    .saturating_add(heal_bonus(&usable));
                let heals: Vec<(UnitId, StatValue)> = self
                    .allies_near(unit, dest, *radius)
                    .iter()
                    .filter_map(|u| {
                        let missing = u.stats.hp - u.hp;
                        let amount = power.saturating_add(mag).clamp(0, missing.max(0));
                        (amount > 0).then_some((u.id, amount))
                    })
                    .collect();
                if heals.is_empty() {
                    return Err(nobody());
                }
                SkillStep::Heal { heals }
            }
            ActiveEffect::Push { collision } => {
                let target = target.ok_or_else(bad_target)?;
                self.plan_push(unit, dest, target, id, *collision)?
            }
        };
        Ok(Step::Skill {
            active: Box::new(ActiveUse {
                skill: id.clone(),
                cost: *cost,
                source,
                mods: CombatMods::default(),
                range: 0,
                stance: None,
                post_move: 0,
                drain: false,
            }),
            effect: step,
        })
    }

    /// Validates `unit` at `dest` pushing unit `target` with skill `id`,
    /// whose collisions deal `collision` damage.
    fn plan_push(
        &self,
        unit: &Unit,
        dest: Pos,
        target: UnitId,
        id: &SkillId,
        collision: StatValue,
    ) -> Result<SkillStep, CommandError> {
        let other = self.living(target)?;
        if !unit.faction.is_hostile_to(other.faction) || Pos::manhattan(dest, other.pos) != 1 {
            return Err(CommandError::BadSkillTarget(id.clone()));
        }
        let from = other.pos;
        let to = Pos::new(2 * from.x - dest.x, 2 * from.y - dest.y);
        self.push_step(target, from, to, Some(unit.id), collision)
            .ok_or_else(|| CommandError::UnknownClass(other.class.clone()))
    }

    /// Unit `target` on `from` pushed onto `to` (`magic.md`, *Push
    /// spells*), by `pusher` (who has left its tile, if any): onto `to`
    /// if free, else it stays and takes `collision` (and so does a unit
    /// on `to`); into a burning tile, it takes `collision` and lands on the
    /// tile's first free neighbour. `None` if its class is unknown.
    pub(super) fn push_step(
        &self,
        target: UnitId,
        from: Pos,
        to: Pos,
        pusher: Option<UnitId>,
        collision: StatValue,
    ) -> Option<SkillStep> {
        let other = self.unit(target)?;
        let mt = other.movement_type(self.class_of(other).ok()?);
        let mover = |id: UnitId| Some(id) == pusher || id == target;
        // The pusher has left its old tile; the pushed unit leaves `from`.
        let free = |p: Pos| {
            self.enterable(p, mt) && !self.units.iter().any(|u| !mover(u.id) && u.pos == p)
        };
        let struck = self
            .units
            .iter()
            .find(|u| Some(u.id) != pusher && u.id != target && u.pos == to)
            .map(|u| u.id);
        let landing = if self.burning.iter().any(|b| b.pos == to) {
            // `from` is next to the fire and free, so a landing is always
            // found by distance 1.
            self.map.tiles.neighbors4(to).find(|&p| free(p))
        } else if free(to) {
            None
        } else {
            // Blocked: it stays where it is.
            Some(from)
        };
        if let Some(landing) = landing {
            return Some(SkillStep::Push {
                target,
                from,
                to: landing,
                collided: Some(to),
                struck,
                damage: collision,
            });
        }
        Some(SkillStep::Push {
            target,
            from,
            to,
            collided: None,
            struck: None,
            damage: 0,
        })
    }

    /// Emits [`Event::SkillUsed`] and pays for `active` (validated) by unit
    /// `id`. Returns the [`Event::ItemBroke`] to emit after the action.
    pub(super) fn pay(
        &mut self,
        id: UnitId,
        active: &ActiveUse,
        events: &mut Vec<Event>,
    ) -> Option<Event> {
        events.push(Event::SkillUsed {
            unit: id,
            skill: active.skill.clone(),
        });
        let unit = self.unit_mut(id)?;
        let paid = pay_cost(unit, active.cost, &active.source).ok()?;
        events.extend(paid.events);
        paid.broke
    }

    /// A combat active's effects after its combat, if the user still
    /// stands: its stance rider, then its drain (`dealt`: HP removed by
    /// `[attacker, defender]`).
    pub(super) fn after_strike(
        &mut self,
        id: UnitId,
        active: &ActiveUse,
        dealt: [StatValue; 2],
        events: &mut Vec<Event>,
    ) {
        let until = self.phase;
        let Some(unit) = self.unit_mut(id).filter(|u| u.hp > 0) else {
            return;
        };
        if let Some(stance) = &active.stance {
            let source = EffectSource::Skill(active.skill.clone());
            unit.add_effect(TimedEffect {
                source: source.clone(),
                mods: stance.mods.clone(),
                until,
            });
            events.push(Event::EffectApplied {
                unit: id,
                source,
                until,
            });
        }
        if active.drain {
            let amount = (dealt[0] / 2).clamp(0, (unit.stats.hp - unit.hp).max(0));
            if amount > 0 {
                unit.hp += amount;
                events.push(Event::Healed { target: id, amount });
            }
        }
    }

    /// Carries out unit `id`'s validated non-combat active. Units a Shove
    /// felled leave the map after the payment's `ItemBroke` (a cost in
    /// durability only).
    pub(super) fn use_skill(
        &mut self,
        id: UnitId,
        active: &ActiveUse,
        effect: SkillStep,
        events: &mut Vec<Event>,
    ) {
        let broke = self.pay(id, active, events);
        let skill = &active.skill;
        // Units a collision may have felled, in order.
        let mut hurt = Vec::new();
        match effect {
            SkillStep::Buff { targets, mods } => {
                let until = self.phase;
                for target in targets {
                    if let Some(u) = self.unit_mut(target) {
                        let source = EffectSource::Skill(skill.clone());
                        u.add_effect(TimedEffect {
                            source: source.clone(),
                            mods: mods.clone(),
                            until,
                        });
                        events.push(Event::EffectApplied {
                            unit: target,
                            source,
                            until,
                        });
                    }
                }
            }
            SkillStep::Heal { heals } => {
                for (target, amount) in heals {
                    if let Some(u) = self.unit_mut(target) {
                        u.hp += amount;
                        events.push(Event::Healed { target, amount });
                    }
                }
            }
            push @ SkillStep::Push { .. } => hurt.extend(self.apply_push(&push, events)),
        }
        events.extend(broke);
        self.remove_fallen(&hurt, events);
    }

    /// Carries out a [`SkillStep::Push`] ([`Event::Pushed`], then
    /// [`Event::CollisionDamage`] for a unit it hit). Returns the units
    /// hurt or moved, which may have fallen.
    pub(super) fn apply_push(&mut self, step: &SkillStep, events: &mut Vec<Event>) -> Vec<UnitId> {
        let &SkillStep::Push {
            target,
            from,
            to,
            collided,
            struck,
            damage,
        } = step
        else {
            return Vec::new();
        };
        if let Some(u) = self.unit_mut(target) {
            let lost = damage.clamp(0, u.hp);
            u.pos = to;
            u.hp -= lost;
            events.push(Event::Pushed {
                unit: target,
                from,
                to,
                collided,
                damage: lost,
            });
        }
        if let Some(u) = struck.and_then(|id| self.unit_mut(id)) {
            let lost = damage.clamp(0, u.hp);
            u.hp -= lost;
            events.push(Event::CollisionDamage {
                unit: u.id,
                by: target,
                damage: lost,
            });
        }
        core::iter::once(target).chain(struck).collect()
    }

    /// Ends the timed effects that last until the current phase starts.
    pub(super) fn expire_effects(&mut self, events: &mut Vec<Event>) {
        let phase = self.phase;
        for u in &mut self.units {
            for source in u.expire_effects(phase) {
                events.push(Event::EffectExpired { unit: u.id, source });
            }
        }
    }
}

/// An art's strikes take the striker's innate element, if it has one
/// (`magic.md`, *Who carries which element*, 1441); its plain attacks
/// keep the weapon's.
pub(super) fn strike_with_own_element(weapon: &mut crate::combat::WeaponStats, unit: &Unit) {
    if let Some(element) = unit.element {
        weapon.element = element;
    }
}
