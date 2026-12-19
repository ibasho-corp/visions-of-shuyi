//! The battle map's small touches (ticket 1334; `look-and-feel.md`,
//! *Particles and small touches*): what a unit's step onto each terrain
//! leaves, what a heal and a level up play on the unit's tile, and the
//! one drawn frame a landed blow pops with combat animations off. All of
//! it plays sheets of the bursts' table ([`Bursts::sheets`]), read with
//! it from its `map` section, so a new terrain is a row there. Look data
//! only: the rules never see it (ADR-0004).
//!
//! [`Bursts::sheets`]: super::Bursts::sheets
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;

use super::bursts::{Sheet, Spot};

/// The battle map's touches.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapTouches {
    /// What a step onto each terrain leaves, by the terrain's id
    /// (`plain`); a terrain not here leaves nothing.
    #[serde(default)]
    pub steps: BTreeMap<String, Vec<Touch>>,
    /// What a heal plays on the unit healed, as its number shows.
    #[serde(default)]
    pub heal: Vec<Touch>,
    /// What a level up plays on the unit, as its EXP bar fills past 100.
    #[serde(default)]
    pub level_up: Vec<Touch>,
    /// The frame a landed blow pops on the struck unit, with combat
    /// animations off.
    #[serde(default)]
    pub hit: Option<HitMark>,
}

/// One touch: a sheet of the bursts' table played once on a tile.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Touch {
    /// Its sheet's id.
    pub sheet: String,
    /// Where on the tile it plays: its feet (the bottom's middle) or its
    /// middle.
    pub at: Spot,
    /// Whether it starts once the touch before it in its list has played,
    /// rather than with it (the ripple after the splash).
    #[serde(default)]
    pub then: bool,
}

/// One frame of a sheet held for a moment: the map's hit star.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HitMark {
    /// Its sheet's id.
    pub sheet: String,
    /// The frame of the sheet's first row it shows.
    pub frame: u32,
    /// How long it shows, in ms.
    pub ms: u32,
}

impl MapTouches {
    /// What a step onto terrain `terrain` leaves.
    pub fn of_step(&self, terrain: &str) -> &[Touch] {
        self.steps.get(terrain).map_or(&[], Vec::as_slice)
    }

    /// Every sheet it names, each with the frame it must hold, if any.
    pub(super) fn named(&self) -> impl Iterator<Item = (&String, Option<u32>)> {
        let lists = self.steps.values().chain([&self.heal, &self.level_up]);
        let touches = lists.flatten().map(|t| (&t.sheet, None));
        touches.chain(self.hit.iter().map(|h| (&h.sheet, Some(h.frame))))
    }
}

/// When each of `touches` starts, in ms from the moment they play, its
/// first row's length in `sheets` after the one before it if it waits
/// for it ([`Touch::then`]); a touch whose sheet is missing plays for no
/// time.
pub fn starts(touches: &[Touch], sheets: &BTreeMap<String, Sheet>) -> Vec<u64> {
    let mut at = 0;
    let mut before = 0;
    touches
        .iter()
        .map(|t| {
            if t.then {
                at += before;
            }
            before = sheets.get(&t.sheet).map_or(0, |s| s.book.length_ms(0));
            at
        })
        .collect()
}
