//! The lead's element (`magic.md`, *The lead picks one*, ticket 1441):
//! when the lead may take one, [`super::Command::PickElement`].
//!
//! # Rules
//!
//! **The lead's element**: the lead's unit (character
//! [`LEAD_ID`]) takes one of the six elements ([`Element::SIX`]) as its
//! innate element ([`Unit::element`]), free, like equipping
//! ([`Event::ElementPicked`]). When, `elements.ron`'s
//! [`LeadSwitch`] says:
//! - [`LeadSwitch::BeforeBattle`] (today's): only before anything has
//!   happened, in turn 1's Player Phase while no player unit has acted:
//!   the question a battle without Preparations asks before its first
//!   Player Phase. Preparations sets the element on the battle's setup
//!   instead, before the battle starts.
//! - [`LeadSwitch::DuringBattle`]: in any Player Phase, before the lead
//!   acts (Nick's "C", ready to be turned on).
//!
//! Anything else is [`CommandError::CannotPickElement`]: another unit,
//! [`Element::None`], or too late. Which elements a battle offers is
//! [`BattleDef::lead_choices`](crate::BattleDef::lead_choices)' (the
//! game's question asks only those). The pick lasts: the unit carries it
//! back to the roster, and the next battle starts with it.

use super::{BattleState, CommandError, Event, Phase};
use crate::element::LeadSwitch;
use crate::lead::LEAD_ID;
use crate::magic::Element;
use crate::prelude::*;
use crate::unit::{Faction, Unit, UnitId};

/// Whether `unit` is the lead's.
fn is_lead(unit: &Unit) -> bool {
    unit.character.as_ref().is_some_and(|c| c.0 == LEAD_ID)
}

impl BattleState {
    /// Validates a [`super::Command::PickElement`] (see the module docs).
    pub(super) fn check_pick_element(
        &self,
        id: UnitId,
        element: Element,
    ) -> Result<(), CommandError> {
        let unit = self.check_ready(id)?;
        let refused = CommandError::CannotPickElement(id);
        if !is_lead(unit) || element == Element::None {
            return Err(refused);
        }
        let allowed = match self.tables.terrain.elements.lead_switch {
            LeadSwitch::BeforeBattle => self.before_first_action(),
            LeadSwitch::DuringBattle => true,
        };
        if allowed { Ok(()) } else { Err(refused) }
    }

    /// Whether nothing has happened yet: turn 1's Player Phase, no player
    /// unit has acted.
    fn before_first_action(&self) -> bool {
        self.turn() == 1
            && self.phase == Phase::Player
            && !self
                .units
                .iter()
                .any(|u| u.faction == Faction::Player && u.acted)
    }

    /// The validated pick: unit `id` takes `element`.
    pub(super) fn pick_element(&mut self, id: UnitId, element: Element, events: &mut Vec<Event>) {
        if let Some(u) = self.unit_mut(id) {
            u.element = Some(element);
        }
        events.push(Event::ElementPicked { unit: id, element });
    }
}
