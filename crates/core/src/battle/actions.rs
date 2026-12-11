//! What a unit can do on a tile (ticket 0335): the actions whose offer at
//! a tile is a yes or no rule of the battle, decided by the same checks
//! [`BattleState::apply`] runs. The action menu, the playtest bots'
//! candidates ([`legal_commands`](crate::legal_commands)) and the AI read
//! this one list instead of restating the rules.

use crate::prelude::*;

use super::{BattleState, CommandError, UnitAction};
use crate::geom::Pos;
use crate::shop::Shop;
use crate::unit::{Faction, Unit, UnitId};

/// An action a unit is offered on a tile by a yes or no rule, in the
/// action menu's order.
///
/// The actions that pick a target from a list (attack, Combat Arts,
/// magic, skills, items, equip) keep their own queries and are not here:
/// their menus work out their targets once per menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ActionKind {
    /// [`UnitAction::Seize`]: a player unit (the lord, if only the lord
    /// may) on the seize tile.
    Seize,
    /// [`UnitAction::Escape`]: a player unit in the exit area.
    Escape,
    /// [`UnitAction::Shop`]: a player unit on a shop.
    Shop,
    /// [`UnitAction::Open`]: a player unit on an unopened chest.
    Open,
    /// [`UnitAction::Evacuate`]: a player unit on a standing house.
    Evacuate,
    /// [`Command::Talk`](super::Command::Talk): someone next to the tile
    /// with a talk not yet held ([`BattleState::talk_targets`]).
    Talk,
    /// A rider gets off its horse: by [`Command::SetMount`] on its own
    /// tile (before moving), by an `Act`'s `mount` anywhere else (after
    /// moving). Offered exactly when that is accepted.
    ///
    /// [`Command::SetMount`]: super::Command::SetMount
    Dismount,
    /// A rider on foot gets back on, as [`ActionKind::Dismount`].
    Mount,
    /// [`UnitAction::Kick`]: a powder keg next to the tile
    /// ([`BattleState::kegs_next_to`]).
    Kick,
    /// [`UnitAction::Wait`]: always.
    Wait,
}

impl ActionKind {
    /// The action of a kind that needs nothing more; `None` for `Shop`
    /// (which takes its transactions), `Talk` (a command of its own, with
    /// a target), `Dismount` and `Mount` (a command of its own or a part
    /// of an `Act`, not an action) and `Kick` (which takes its keg).
    pub fn action(self) -> Option<UnitAction> {
        match self {
            ActionKind::Seize => Some(UnitAction::Seize),
            ActionKind::Escape => Some(UnitAction::Escape),
            ActionKind::Open => Some(UnitAction::Open),
            ActionKind::Evacuate => Some(UnitAction::Evacuate),
            ActionKind::Wait => Some(UnitAction::Wait),
            ActionKind::Shop
            | ActionKind::Talk
            | ActionKind::Dismount
            | ActionKind::Mount
            | ActionKind::Kick => None,
        }
    }
}

impl BattleState {
    /// What unit `id` may do after moving to `dest`, of the
    /// [`ActionKind`]s, in their order: each by the check `apply` runs for
    /// it. Nothing for a unit not on the map. Doesn't check that the unit
    /// can reach `dest` or (but for `Dismount` and `Mount`) still act.
    pub fn actions_at(&self, id: UnitId, dest: Pos) -> Vec<ActionKind> {
        let Some(unit) = self.unit(id) else {
            return Vec::new();
        };
        let offered = |kind| match kind {
            ActionKind::Seize => self.check_seize(unit, dest).is_ok(),
            ActionKind::Escape => self.check_escape(unit, dest).is_ok(),
            ActionKind::Shop => self.shop_at(unit, dest).is_ok(),
            ActionKind::Open => self.plan_open(unit, dest).is_ok(),
            ActionKind::Evacuate => self.plan_evacuate(unit, dest).is_ok(),
            ActionKind::Talk => !self.talk_targets(id, dest).is_empty(),
            ActionKind::Dismount => self.can_change_mount(id, dest, true),
            ActionKind::Mount => self.can_change_mount(id, dest, false),
            ActionKind::Kick => !self.kegs_next_to(dest).is_empty(),
            ActionKind::Wait => true,
        };
        [
            ActionKind::Seize,
            ActionKind::Escape,
            ActionKind::Shop,
            ActionKind::Open,
            ActionKind::Evacuate,
            ActionKind::Talk,
            ActionKind::Dismount,
            ActionKind::Mount,
            ActionKind::Kick,
            ActionKind::Wait,
        ]
        .into_iter()
        .filter(|&kind| offered(kind))
        .collect()
    }

    /// Whether unit `id` may choose [`UnitAction::Seize`] after moving to
    /// `dest`. Doesn't check that it can reach `dest` or still act.
    pub fn can_seize(&self, id: UnitId, dest: Pos) -> bool {
        self.unit(id)
            .is_some_and(|u| self.check_seize(u, dest).is_ok())
    }

    /// Whether unit `id` may choose [`UnitAction::Escape`] after moving to
    /// `dest`. Doesn't check that it can reach `dest` or still act.
    pub fn can_escape(&self, id: UnitId, dest: Pos) -> bool {
        self.unit(id)
            .is_some_and(|u| self.check_escape(u, dest).is_ok())
    }

    /// Whether unit `id` may choose [`UnitAction::Evacuate`] after moving
    /// to `dest`. Doesn't check that it can reach `dest` or still act.
    pub fn can_evacuate(&self, id: UnitId, dest: Pos) -> bool {
        self.unit(id)
            .is_some_and(|u| self.plan_evacuate(u, dest).is_ok())
    }

    /// The shop `unit` may visit at `dest`: a player unit's, on a shop.
    pub(super) fn shop_at(&self, unit: &Unit, dest: Pos) -> Result<&Shop, CommandError> {
        if unit.faction != Faction::Player {
            return Err(CommandError::PlayerOnly(unit.id));
        }
        self.map.shop(dest).ok_or(CommandError::NoShop(dest))
    }
}
