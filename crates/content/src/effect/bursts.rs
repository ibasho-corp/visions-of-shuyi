//! What each strike throws on the combat stage (ticket 1333,
//! `docs/design/look-and-feel.md`, *Hits in the fight*): its sheets
//! ([`Flipbook`]s of the artist `ByteWright`'s *Pixel VFX & SFX Mega
//! Pack*) and, for each kind of strike, the bursts it plays and where.
//! Read from [`BURSTS_PATH`], its format in `assets/effects/README.md`; a
//! new kind of strike is a row there. Look data only: the rules never see
//! it (ADR-0004). The map's touches read the same sheets, from the table's
//! `map` section ([`MapTouches`], 1334).
//!
//! The sheets are bought art (`assets-private/game/effects/bursts/`,
//! ADR-0040): a build without them has the table and no pictures
//! ([`Flipbook::image`] is `None`), and the glyph look's marks
//! ([`Glyph`]) stand in.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use trpg_core::WeaponKind;

use crate::bundle;
use crate::error::ContentError;
use crate::flipbook::{self, Flipbook, FlipbookFile};
use crate::image::ImageTable;
use crate::motion::Motion;
use crate::ron_loader::parse_ron;
use crate::spell::SpellLook;

use super::touches::MapTouches;

/// The bursts' table inside the asset bundle.
pub const BURSTS_PATH: &str = "data/bursts.ron";

/// Every burst a strike may throw.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Bursts {
    /// The sheets, by id.
    pub sheets: BTreeMap<String, Sheet>,
    /// What a hit with a weapon of each kind throws.
    pub weapons: BTreeMap<WeaponKind, Vec<Burst>>,
    /// What a hit with a spell of each look throws.
    pub spells: BTreeMap<SpellLook, Vec<Burst>>,
    /// What flies from the striker to its target before a weapon of each
    /// kind lands (the bow's arrow).
    pub flights: BTreeMap<WeaponKind, Flight>,
    /// What a critical throws, under its kind's own.
    pub crit: Vec<Burst>,
    /// What a miss throws.
    pub miss: Vec<Burst>,
    /// The battle map's small touches (1334).
    pub map: MapTouches,
}

/// One sheet: its frames, its stand-in in the glyph look, its tiers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    /// Its frames.
    pub book: Flipbook,
    /// What the glyph look shows in its place.
    pub glyph: Glyph,
    /// Where it plays and what each lesser tier shows (ADR-0131).
    pub motion: Motion,
}

/// A burst in the glyph look (*Claude's starting rule*): the font's
/// marks, snapped to the text grid, spreading and darkening.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Glyph {
    /// The marks it scatters, in turn (`*+`).
    pub marks: String,
    /// Their colour, by its name in the palette (`text_highlight`).
    pub color: String,
}

/// Where a burst plays on its fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Spot {
    /// The target's near edge, where the blow lands.
    Edge,
    /// The fighter's feet.
    Feet,
}

/// One burst: a sheet played once where it says.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Burst {
    /// Its sheet's id.
    pub sheet: String,
    /// Where it plays.
    pub at: Spot,
}

/// What flies from the striker to its target, landing as the blow does.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    /// Its sheet's id.
    pub sheet: String,
    /// The sheet's row that flies right, and the one that flies left.
    pub rows: (u32, u32),
    /// How long it flies, in ms.
    pub ms: u32,
}

impl Bursts {
    /// What a hit with a spell of `look` throws.
    pub fn of_spell(&self, look: SpellLook) -> &[Burst] {
        self.spells.get(&look).map_or(&[], Vec::as_slice)
    }

    /// What a hit with a weapon of `kind` throws.
    pub fn of_weapon(&self, kind: WeaponKind) -> &[Burst] {
        self.weapons.get(&kind).map_or(&[], Vec::as_slice)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSheet {
    frames: FlipbookFile,
    glyph: Glyph,
    motion: Motion,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBursts {
    sheets: BTreeMap<String, RawSheet>,
    weapons: BTreeMap<WeaponKind, Vec<Burst>>,
    spells: BTreeMap<SpellLook, Vec<Burst>>,
    flights: BTreeMap<WeaponKind, Flight>,
    crit: Vec<Burst>,
    miss: Vec<Burst>,
    #[serde(default)]
    map: MapTouches,
}

/// The bundle's table, checked against `images`; none in a bundle without
/// it (the Playdate's, which shows no bursts).
pub fn load(images: &ImageTable) -> Result<Bursts, Vec<ContentError>> {
    match bundle::file(BURSTS_PATH) {
        Some(source) => from_source(&bundle::display_path(BURSTS_PATH), &source, images),
        None => Ok(Bursts::default()),
    }
}

/// Parses table `source` (attributing errors to `file`), checked against
/// `images`: every sheet's frames, and every sheet a burst names.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<Bursts, Vec<ContentError>> {
    let raw: RawBursts = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    let mut sheets = BTreeMap::new();
    for (id, sheet) in raw.sheets {
        match flipbook::read(sheet.frames, images) {
            Ok(book) => {
                sheets.insert(
                    id,
                    Sheet {
                        book,
                        glyph: sheet.glyph,
                        motion: sheet.motion,
                    },
                );
            }
            Err(e) => problems.extend(e.into_iter().map(|p| format!("sheet \"{id}\": {p}"))),
        }
    }
    let named = raw.weapons.values().chain(raw.spells.values());
    let named = named.chain([&raw.crit, &raw.miss]).flatten();
    let flights = raw.flights.values().map(|f| (&f.sheet, Some(f.rows)));
    for (id, rows) in named.map(|b| (&b.sheet, None)).chain(flights) {
        match (sheets.get(id), rows) {
            (None, _) => problems.push(format!("no sheet \"{id}\"")),
            (Some(sheet), Some((right, left))) if sheet.book.length_ms(right.max(left)) == 0 => {
                problems.push(format!("sheet \"{id}\": no row {}", right.max(left)));
            }
            _ => {}
        }
    }
    for (id, frame) in raw.map.named() {
        match (sheets.get(id), frame) {
            (None, _) => problems.push(format!("map: no sheet \"{id}\"")),
            (Some(sheet), Some(frame)) if sheet.book.rect(0, frame).is_none() => {
                problems.push(format!("map: sheet \"{id}\" has no frame {frame}"));
            }
            _ => {}
        }
    }
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| ContentError::new(file, p))
            .collect());
    }
    Ok(Bursts {
        sheets,
        weapons: raw.weapons,
        spells: raw.spells,
        flights: raw.flights,
        crit: raw.crit,
        miss: raw.miss,
        map: raw.map,
    })
}

/// Every sheet of `bursts`, named as a message shows it, with its
/// [`Motion`]: what the stills check reads (ADR-0131).
pub fn moving_rows(bursts: &Bursts) -> Vec<(String, &Motion)> {
    let rows = bursts.sheets.iter();
    rows.map(|(id, sheet)| (format!("burst \"{id}\""), &sheet.motion))
        .collect()
}

#[cfg(test)]
mod tests;
