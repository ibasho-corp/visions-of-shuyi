//! The element states' pictures on the battle map (ticket 1535,
//! `docs/design/look-and-feel.md`, *The states on a tile*): the sheets
//! ([`Flipbook`]s cut from the artist `ByteWright`'s *Pixel VFX & SFX Mega
//! Pack*, recoloured as the design says) the sprite skin lays on a state's
//! tiles. Read from [`STATES_PATH`], beside the bursts' table and in its
//! format (`assets/effects/README.md`, *Element states*). Look data only:
//! the rules never see it (ADR-0004).
//!
//! The sheets are bought art (`assets-private/game/effects/states/`,
//! ADR-0040), cut by `tools/effects/states.py`: a build without them has
//! the table and no pictures ([`Flipbook::image`] is `None`), and the
//! skin draws no state there.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;

use crate::bundle;
use crate::error::ContentError;
use crate::flipbook::{self, Flipbook, FlipbookFile};
use crate::image::ImageTable;
use crate::motion::Motion;
use crate::ron_loader::parse_ron;

/// The states' table inside the asset bundle.
pub const STATES_PATH: &str = "data/states.ron";

/// Every sheet the table must have, by id: what the sprite skin draws.
pub const SHEETS: [&str; 8] = [
    "puddle", "ice", "ripple", "mist", "steam", "static", "crackle", "oil",
];

/// The states' sheets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatePictures {
    /// Each sheet, by id ([`SHEETS`]).
    pub sheets: BTreeMap<String, Sheet>,
}

/// One sheet: its frames and its tiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    /// Its frames.
    pub book: Flipbook,
    /// Where it moves and what each lesser tier shows (ADR-0131).
    pub motion: Motion,
}

impl StatePictures {
    /// Sheet `id`, if the table has it and this build its picture.
    pub fn get(&self, id: &str) -> Option<&Sheet> {
        self.sheets.get(id).filter(|s| s.book.image.is_some())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSheet {
    frames: FlipbookFile,
    motion: Motion,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawStates {
    sheets: BTreeMap<String, RawSheet>,
}

/// The bundle's table, checked against `images`; none in a bundle without
/// it.
pub fn load(images: &ImageTable) -> Result<StatePictures, Vec<ContentError>> {
    match bundle::file(STATES_PATH) {
        Some(source) => from_source(&bundle::display_path(STATES_PATH), &source, images),
        None => Ok(StatePictures::default()),
    }
}

/// Parses table `source` (attributing errors to `file`), checked against
/// `images`: every sheet's frames, and every sheet of [`SHEETS`] there.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<StatePictures, Vec<ContentError>> {
    let raw: RawStates = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    let mut sheets = BTreeMap::new();
    for (id, sheet) in raw.sheets {
        if !SHEETS.contains(&id.as_str()) {
            problems.push(format!("sheet \"{id}\": not one the map draws"));
            continue;
        }
        match flipbook::read(sheet.frames, images) {
            Ok(book) => {
                let motion = sheet.motion;
                sheets.insert(id, Sheet { book, motion });
            }
            Err(e) => problems.extend(e.into_iter().map(|p| format!("sheet \"{id}\": {p}"))),
        }
    }
    for id in SHEETS {
        if !sheets.contains_key(id) && !problems.iter().any(|p| p.contains(&format!("\"{id}\""))) {
            problems.push(format!("no sheet \"{id}\""));
        }
    }
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| ContentError::new(file, p))
            .collect());
    }
    Ok(StatePictures { sheets })
}

/// Every sheet of `states`, named as a message shows it, with its
/// [`Motion`]: what the stills check reads (ADR-0131).
pub fn moving_rows(states: &StatePictures) -> Vec<(String, &Motion)> {
    let rows = states.sheets.iter();
    rows.map(|(id, sheet)| (format!("state sheet \"{id}\""), &sheet.motion))
        .collect()
}

#[cfg(test)]
mod tests;
