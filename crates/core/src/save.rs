//! What a save holds (ticket 0802, ADR-0039): the campaign and where in it
//! the player stopped. `ui` turns it into text and stores it; this module
//! is only the data.
//!
//! # Rules
//!
//! Source: `docs/design/death-and-difficulty.md`, *Saving*.
//!
//! - **A chapter save** ([`SavePoint::ChapterCleared`]) is made after a
//!   chapter's victory, into one of the save slots. Its campaign's
//!   [`chapter`](Campaign::chapter) is the chapter just won, already applied
//!   to the army; loading it goes on with the chapter after that one.
//! - **The suspend save** ([`SavePoint::Battle`]) is made from the map menu
//!   mid-battle. It holds the battle's whole [`BattleHistory`] (its first
//!   state, every command since and the rewind charges left), so the battle
//!   continues exactly where it was, rewinds included. The campaign is the
//!   one the battle started with.
//! - **Versions.** Every save names the [`SAVE_VERSION`] that wrote it. A
//!   save of another version is refused, not migrated ([`SaveHeader`] reads
//!   the version of a save whose other fields no longer parse). The rule
//!   and the header are the engine's ([`shuyi_core::save`]).
//!   Version 2 (ticket 1002) added the supports to the campaign and the
//!   battle state, and [`Event::SupportPoints`](crate::Event::SupportPoints).
//!   [`Campaign::tutorial`] (0835) came later without a new version, on
//!   purpose: it is left out of a save at its default and a save without
//!   it reads as that default, so every version 2 save still reads and
//!   writes back the same. [`Campaign::lessons_done`] (0456) likewise:
//!   left out while empty, and so is [`Campaign::world`] (1007) while
//!   `None`. [`SavePoint::WorldMap`] is a new variant: no older save holds
//!   it, so every version 2 save still reads and writes back the same.
//!   Version 3 (ticket 1768) took the elements out of the units, the maps
//!   and the battle state, and gave the powder kegs their own command and
//!   events.

use crate::prelude::*;

use serde::{Deserialize, Serialize};
use shuyi_core::prelude::SaveFormat;

use crate::campaign::Campaign;
use crate::history::BattleHistory;

/// The save format this build reads and writes. Raise it whenever a saved
/// type changes shape or meaning.
///
/// The golden saves of `crates/core/tests/it/save_format.rs` fail when a
/// saved type changed. Then raise `SAVE_VERSION` here, regenerate the
/// fixtures as `save_v<N>_*.ron` and delete the old ones (ADR-0039).
pub const SAVE_VERSION: u32 = 3;

/// One save: a slot's chapter save, or the suspend save.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveFile {
    /// The [`SAVE_VERSION`] that wrote it.
    pub version: u32,
    /// The player's game (its playtime included).
    pub campaign: Campaign,
    /// Where in the campaign the save was made.
    pub point: SavePoint,
}

/// Where in the campaign a save was made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SavePoint {
    /// Between chapters: the campaign's chapter is won, and play goes on
    /// with the chapter after it.
    ChapterCleared,
    /// In the campaign's chapter's battle (the suspend save).
    Battle(Box<BattleHistory>),
    /// On the world map, where [`Campaign::world`] says.
    WorldMap,
}

/// Just a save's version: parses any save, whatever the rest of it holds.
/// Its `version` is the [`SAVE_VERSION`] that wrote the save.
pub type SaveHeader = shuyi_core::save::SaveHeader<SaveFile>;

impl SaveFormat for SaveFile {
    const NAME: &'static str = "SaveFile";
    const VERSION: u32 = SAVE_VERSION;
}

impl SaveFile {
    /// A chapter save of `campaign`, whose chapter was just won.
    pub fn chapter_cleared(campaign: Campaign) -> Self {
        Self {
            version: SAVE_VERSION,
            campaign,
            point: SavePoint::ChapterCleared,
        }
    }

    /// A world-map save of `campaign`.
    pub fn world_map(campaign: Campaign) -> Self {
        Self {
            version: SAVE_VERSION,
            campaign,
            point: SavePoint::WorldMap,
        }
    }

    /// A suspend save: `campaign` as the battle started with it, and the
    /// battle's `history`.
    pub fn suspended(campaign: Campaign, history: BattleHistory) -> Self {
        Self {
            version: SAVE_VERSION,
            campaign,
            point: SavePoint::Battle(Box::new(history)),
        }
    }
}

#[cfg(test)]
mod tests;
