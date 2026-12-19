//! The battle map's creatures (ticket 1547; `docs/design/look-and-feel.md`,
//! *Moving tiles and effects* and *Creatures on the map*): the artist
//! `ByteWright`'s *Ambient Critters*, idling on open plain and running from
//! units. Each critter is a row of the critters' table ([`CRITTERS_PATH`],
//! its format in `assets/effects/README.md`): its sheet, its rows' frame
//! times, its speeds, how far it runs and whether it flies, copied from
//! the pack's `.json`, so a new critter is a row. A battle file names how
//! many of which it has ([`crate::battle::critters`]). Look data only: the
//! rules never see it (ADR-0004).
//!
//! The sheets are bought art (`assets-private/game/effects/critters/`,
//! ADR-0040): a build without them has the table and no pictures
//! ([`Critter::image`] is `None`), and the glyph look's mark stands in.
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;
use shuyi_assets::anim::{AnimationClip, ClipFrame, Repeat};

use super::bursts::Glyph;
use crate::bundle;
use crate::error::ContentError;
use crate::image::{ImageId, ImageTable};
use crate::motion::Motion;
use crate::ron_loader::parse_ron;
use crate::tileset::ImageRect;

/// The critters' table inside the asset bundle.
pub const CRITTERS_PATH: &str = "data/critters.ron";

/// A critter's frame, across and down, in the pack: 16 px, its feet on
/// the frame's row 14.
pub const FRAME_PX: u32 = 16;

/// The row of the frame a critter's feet rest on.
pub const FEET_ROW: u32 = 14;

/// The pack's sheets hold ten rows for each way a critter faces (side,
/// front, back, in that order).
const ROWS_A_FACING: u32 = 10;

/// What a critter is doing: one of the pack's rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Act {
    /// Standing (its `idle` row), looping.
    Idle,
    /// Walking about its tile, looping.
    Walk,
    /// Running from a unit, looping.
    Run,
    /// Startled, once.
    Startle,
}

impl Act {
    /// Its row in the pack's sheet, facing the side.
    const fn row(self) -> u32 {
        match self {
            Self::Idle => 0,
            Self::Walk => 1,
            Self::Run => 2,
            Self::Startle => 5,
        }
    }
}

/// Which way a critter faces: the pack draws its side facing right,
/// flipped for the left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    /// To the right: the side as drawn.
    Right,
    /// To the left: the side, flipped.
    Left,
    /// Down the map, toward the player.
    Front,
    /// Up the map.
    Back,
}

impl Facing {
    /// Which of the pack's three facings it is drawn as.
    const fn drawn(self) -> u32 {
        match self {
            Self::Right | Self::Left => 0,
            Self::Front => 1,
            Self::Back => 2,
        }
    }
}

/// Every critter, and those each battle names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Critters {
    /// Each critter, by id (`rabbit`).
    pub kinds: BTreeMap<String, Critter>,
    /// The critters each battle file names, by battle id.
    pub battles: BTreeMap<String, BattleCritters>,
}

/// The critters a battle file names: how many of which, and its seed.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BattleCritters {
    /// The battle's seed: where they start, the same every time.
    pub seed: u64,
    /// How many of each critter, by id.
    pub count: BTreeMap<String, u32>,
}

/// One critter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Critter {
    /// Its sheet, if this build has it (bought art).
    pub image: Option<ImageId>,
    /// Each act's clip: its frames' indexes and times.
    pub acts: BTreeMap<Act, AnimationClip<u32>>,
    /// How long it stands between walks about its tile, in ms, from the
    /// first to the second.
    pub idle_ms: (u32, u32),
    /// Its walking speed, in the art's pixels a second.
    pub speed: u32,
    /// Its running speed, in the art's pixels a second.
    pub run_speed: u32,
    /// How many tiles it runs from a unit: two or three.
    pub flees: u32,
    /// Whether it flies (drawn over the units).
    pub flies: bool,
    /// Whether it starts only on plain beside water (the duck).
    pub by_water: bool,
    /// What the glyph look shows in its place.
    pub glyph: Glyph,
    /// Where it moves and what each lesser tier shows (ADR-0131).
    pub motion: Motion,
}

impl Critter {
    /// The frame of `act` shown `t_ms` after it started: a looping act's
    /// in turn, the startle's last once it has played.
    pub fn frame_at(&self, act: Act, t_ms: u64) -> u32 {
        let clip = self.acts.get(&act);
        let frame = clip.and_then(|c| Some(c.frames.get(c.index_at(t_ms)?)?.show));
        frame.unwrap_or(0)
    }

    /// How long `act` plays once, in ms.
    pub fn length_ms(&self, act: Act) -> u64 {
        self.acts.get(&act).map_or(0, AnimationClip::cycle_ms)
    }
}

/// The part of a critter's sheet frame `frame` of `act`, facing `facing`,
/// is.
pub fn rect(act: Act, facing: Facing, frame: u32) -> ImageRect {
    let row = facing.drawn() * ROWS_A_FACING + act.row();
    ImageRect::cell((frame, row), (FRAME_PX, FRAME_PX), (0, 0))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCritter {
    image: String,
    idle: Vec<u32>,
    walk: Vec<u32>,
    run: Vec<u32>,
    startle: Vec<u32>,
    idle_ms: (u32, u32),
    speed: u32,
    run_speed: u32,
    flees: u32,
    #[serde(default)]
    flies: bool,
    #[serde(default)]
    by_water: bool,
    glyph: Glyph,
    motion: Motion,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCritters {
    critters: BTreeMap<String, RawCritter>,
}

/// The bundle's table, checked against `images`, with the critters each of
/// `battles` names (by battle id); none in a bundle without it (the
/// Playdate's, which shows none).
pub fn load(
    images: &ImageTable,
    battles: &BTreeMap<String, BattleCritters>,
) -> Result<Critters, Vec<ContentError>> {
    let Some(source) = bundle::file(CRITTERS_PATH) else {
        return Ok(Critters::default());
    };
    let file = bundle::display_path(CRITTERS_PATH);
    let kinds = from_source(&file, &source, images)?;
    let mut errors = Vec::new();
    for (battle, named) in battles {
        let path = format!("{}/{battle}.ron", crate::battle::BATTLES_DIR);
        for id in named.count.keys().filter(|id| !kinds.contains_key(*id)) {
            let message = format!("critters: no critter \"{id}\" in {CRITTERS_PATH}");
            errors.push(ContentError::new(&bundle::display_path(&path), message));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Critters {
        kinds,
        battles: battles.clone(),
    })
}

/// Parses table `source` (attributing errors to `file`), checked against
/// `images`: each critter's frames fit its sheet, its speeds and times are
/// more than 0, and it runs two or three tiles.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<BTreeMap<String, Critter>, Vec<ContentError>> {
    let raw: RawCritters = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    let mut kinds = BTreeMap::new();
    for (id, c) in raw.critters {
        let rows = [&c.idle, &c.walk, &c.run, &c.startle];
        let frames = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        if rows.iter().any(|r| r.is_empty() || r.contains(&0)) {
            problems.push(format!(
                "critter \"{id}\": each row needs frames of 1 ms or more"
            ));
        }
        let (min, max) = c.idle_ms;
        if c.speed.min(c.run_speed).min(min) == 0 || max < min {
            problems.push(format!(
                "critter \"{id}\": speed, run_speed and idle_ms must be more than 0"
            ));
        }
        if !(2..=3).contains(&c.flees) {
            problems.push(format!(
                "critter \"{id}\": flees {} tiles, not 2 or 3",
                c.flees
            ));
        }
        let image = images.id(&c.image);
        if let Some(info) = image.and_then(|i| images.info(i)) {
            let across = u32::try_from(frames).unwrap_or(u32::MAX) * FRAME_PX;
            let down = 3 * ROWS_A_FACING * FRAME_PX;
            if across > info.width || down > info.height {
                problems.push(format!(
                    "critter \"{id}\": image \"{}\" needs {across}×{down} px, and it is {}×{} px",
                    c.image, info.width, info.height
                ));
            }
        }
        let clip = |ms: &[u32], repeat| {
            let frames = (0..).zip(ms).map(|(show, &ms)| ClipFrame { show, ms });
            AnimationClip::new(frames.collect()).with_repeat(repeat)
        };
        let acts = [
            (Act::Idle, clip(&c.idle, Repeat::Loop)),
            (Act::Walk, clip(&c.walk, Repeat::Loop)),
            (Act::Run, clip(&c.run, Repeat::Loop)),
            (Act::Startle, clip(&c.startle, Repeat::Once)),
        ];
        let critter = Critter {
            image,
            acts: acts.into_iter().collect(),
            idle_ms: c.idle_ms,
            speed: c.speed,
            run_speed: c.run_speed,
            flees: c.flees,
            flies: c.flies,
            by_water: c.by_water,
            glyph: c.glyph,
            motion: c.motion,
        };
        kinds.insert(id, critter);
    }
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| ContentError::new(file, p))
            .collect());
    }
    Ok(kinds)
}

/// Every critter of `critters`, named as a message shows it, with its
/// [`Motion`]: what the stills check reads (ADR-0131).
pub fn moving_rows(critters: &Critters) -> Vec<(String, &Motion)> {
    let rows = critters.kinds.iter();
    rows.map(|(id, c)| (format!("critter \"{id}\""), &c.motion))
        .collect()
}

#[cfg(test)]
mod tests;
