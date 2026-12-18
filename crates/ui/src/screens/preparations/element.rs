//! The lead's element on the `Fight!` tab (ticket 1441, `magic.md`, *The
//! lead picks one*): a line under what the battle starts with, `Ellery's
//! element  ‹ Fire ›`. Down on the tab goes to it, Left and Right change
//! the element among the battle's ([`BattleDef::lead_choices`]), Up,
//! Confirm or Cancel go back to the tabs. The pick is written on the
//! setup's lead unit at once, so `Fight!` starts with it.
//!
//! A lead whose element the battle doesn't offer (or none yet) starts on
//! the first of the battle's (*the agent's starting rule*).
//!
//! [`BattleDef::lead_choices`]: trpg_core::BattleDef::lead_choices

use crate::prelude::*;

use trpg_core::{Element, LEAD_ID, Unit};

use super::view::PrepElementView;
use super::{Focus, PreparationsScreen};
use crate::audio::MenuSound;
use crate::screen::Ctx;
use crate::screens::battle::info::element_name;

impl PreparationsScreen {
    /// This screen offering the lead `choices` (the battle's elements):
    /// a lead with none of them takes the first.
    #[must_use]
    pub fn with_lead_choices(mut self, choices: Vec<Element>) -> Self {
        if let Some(lead) = self.lead_mut()
            && let Some(&first) = choices.first()
            && !lead.element.is_some_and(|e| choices.contains(&e))
        {
            lead.element = Some(first);
        }
        self.elements = choices;
        self
    }

    /// The lead's unit in the battle, if it is in it.
    fn lead(&self) -> Option<&Unit> {
        self.prep.setup.units.iter().find(|u| is_lead(u))
    }

    fn lead_mut(&mut self) -> Option<&mut Unit> {
        self.prep.setup.units.iter_mut().find(|u| is_lead(u))
    }

    /// Whether the tab has the element line: the lead is in the battle
    /// and the battle offers elements.
    pub(super) fn has_element_line(&self) -> bool {
        self.lead().is_some() && !self.elements.is_empty()
    }

    /// Left or Right on the line: the element before or after, wrapping.
    pub(super) fn step_element(&mut self, forward: bool, ctx: &mut Ctx) {
        let choices = self.elements.clone();
        let Some(lead) = self.lead_mut() else {
            return;
        };
        let at = lead
            .element
            .and_then(|e| choices.iter().position(|&c| c == e))
            .unwrap_or(0);
        let next = crate::widgets::wrap_step(at, choices.len(), forward);
        if let Some(&element) = choices.get(next) {
            lead.element = Some(element);
            ctx.audio.menu(MenuSound::Move);
        }
    }

    /// The line, if the tab has it.
    pub(super) fn element_view(&self, ctx: &Ctx) -> Option<PrepElementView> {
        let lead = self.lead().filter(|_| !self.elements.is_empty())?;
        let element = lead.element.unwrap_or(Element::None);
        let name = element_name(ctx.words(), element);
        let who = ctx.words().unit(lead);
        Some(PrepElementView {
            line: ctx.text_with("prep.element", &[("who", &who), ("element", &name)]),
            focused: self.focus == Focus::Element,
        })
    }
}

/// Whether `unit` is the lead's.
fn is_lead(unit: &Unit) -> bool {
    unit.character.as_ref().is_some_and(|c| c.0 == LEAD_ID)
}
