//! A pair reaction in a combat's playback (ticket 1536;
//! `look-and-feel.md`, *When a reaction fires*). The rules give it after
//! the combat ([`Event::MarkReacted`](trpg_core::Event::MarkReacted)); it
//! plays at the strike that set it off: the first hit landed on the marked
//! unit by the other side (`magic.md`, *Marks*: a side's first hit that
//! lands). The mark shows until that hit, then the hit, then the burst and
//! the name.

use crate::prelude::*;

use trpg_core::element::{Mark, ReactionId};
use trpg_core::{Element, Side, UnitId};

use super::{Beat, Bout, Playback};
use crate::map_view::scene::ReactionView;
use crate::screens::battle::forecast::reaction_name;
use crate::words::Words;

/// How long a reaction shows on the map from its strike's impact, its
/// name rising and its burst playing, in ms. *Tunable.*
pub const REACTION_MS: u64 = 1200;

/// Whether a reaction still shows `ms` after its strike's impact.
pub const fn shows(ms: u64) -> bool {
    ms < REACTION_MS
}

/// [`REACTION_MS`] in seconds.
#[allow(clippy::cast_precision_loss)] // a small number of ms
pub const REACTION_S: f32 = REACTION_MS as f32 / 1000.0;

/// A pair reaction a strike set off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reacted {
    /// Index into [`Playback::bouts`].
    pub bout: usize,
    /// Index into the bout's strikes: the hit that set it off.
    pub strike: usize,
    /// The unit it struck.
    pub unit: UnitId,
    /// The unit's own mark before the combat, if it had one (one on wet
    /// ground without one counts as marked with Water, and shows none).
    pub mark: Option<Mark>,
    /// The hit's element.
    pub hit: Element,
    /// The reaction's id (`melt`).
    pub id: String,
    /// Its name as the playback shows it (`MELT`).
    pub name: String,
}

impl Reacted {
    /// The reaction `id` of the mark of `unit` (`mark` before the combat)
    /// with a hit of `pair.1`, at the first hit landed on it by the other
    /// side of the last combat it fought in `bouts`; `None` if there is no
    /// such hit or the game has no words for the reaction.
    pub(super) fn of(
        words: Words<'_>,
        bouts: &[Bout],
        (unit, mark): (UnitId, Option<Mark>),
        pair: (Element, Element),
        id: &ReactionId,
    ) -> Option<Self> {
        let fights = |b: &&Bout| b.attacker.unit == unit || b.defender.unit == unit;
        let (b, bout) = bouts.iter().enumerate().rev().find(|(_, b)| fights(b))?;
        let by = if bout.defender.unit == unit {
            Side::Attacker
        } else {
            Side::Defender
        };
        let strike = bout
            .strikes
            .iter()
            .position(|s| s.by == by && s.hit && !s.healed)?;
        Some(Self {
            bout: b,
            strike,
            unit,
            mark,
            hit: pair.1,
            id: id.0.clone(),
            name: reaction_name(words, &id.0)?.to_uppercase(),
        })
    }
}

impl Playback {
    /// The pair reactions the strikes set off, in order.
    pub fn reactions(&self) -> &[Reacted] {
        &self.reactions
    }

    /// The reaction strike `strike` of combat `bout` set off, if any.
    pub fn reacted(&self, bout: usize, strike: usize) -> Option<&Reacted> {
        self.reactions
            .iter()
            .find(|r| r.bout == bout && r.strike == strike)
    }

    /// When `r`'s strike lands, in seconds from the start.
    fn impact(&self, r: &Reacted) -> Option<f32> {
        let beat = Beat::Result {
            bout: r.bout,
            strike: r.strike,
        };
        Some(self.step(beat)?.start)
    }

    /// The mark unit `id` still shows now: the one a reaction uses up,
    /// until the strike that sets it off lands.
    pub fn mark_until_hit(&self, id: UnitId) -> Option<Mark> {
        let waiting = |r: &&Reacted| self.impact(r).is_some_and(|at| self.t < at);
        self.reactions
            .iter()
            .filter(|r| r.unit == id)
            .find(waiting)?
            .mark
    }

    /// The reaction playing on unit `id` now, on the map: from its
    /// strike's impact for [`REACTION_MS`].
    pub fn reaction_on(&self, id: UnitId) -> Option<ReactionView> {
        self.reactions.iter().rev().find_map(|r| {
            let since = self.t - self.impact(r)?;
            let playing = r.unit == id && (0.0..REACTION_S).contains(&since);
            playing.then(|| r.view(since))
        })
    }
}

impl Reacted {
    /// How it shows on the map `since` seconds after its strike's impact.
    pub fn view(&self, since: f32) -> ReactionView {
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // under REACTION_S
        let ms = (since.max(0.0) * 1000.0) as u64;
        ReactionView {
            id: self.id.clone(),
            // check-text: not a data name (the reaction's name, already in the player's language)
            name: self.name.clone(),
            element: self.hit,
            ms,
        }
    }
}
