//! Effects drifting over the battle map (ticket 1316,
//! `docs/design/look-and-feel.md`, *Moving tiles and effects*): petals,
//! leaves, snow, ash and fireflies, each an effect file
//! (`assets/effects/<id>.ron`, its format in that folder's `README.md`).
//!
//! An effect is a **drawn loop**, not particles the game places: a sheet
//! of frames an artist drew, each a seamless picture that tiles in every
//! direction, played at the art's own speed and laid over the whole map
//! (the *Weather Overlays* of the artist `ByteWright`). The game draws
//! none of its pixels (ADR-0038); where the loop stands at a moment is [`Effect::placed`], a
//! pure function of a seed and the time. Look data only: the rules never
//! see it (ADR-0004). A battle file names its effect (`effect:
//! "leaves_summer"`, [`battle::effects`](crate::battle::effects)).
//!
//! The pictures are bought art (`assets-private/game/effects/`, ADR-0040):
//! a build without them has the effect files and no pictures, and draws
//! none ([`Effect::image`] is `None`).
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;

use crate::bundle;
use crate::error::ContentError;
use crate::image::{ImageId, ImageTable};
use crate::motion::Motion;
use crate::ron_loader::parse_ron;
use crate::tileset::ImageRect;

pub mod bursts;
pub mod critters;
pub mod states;
pub mod touches;

pub use bursts::Bursts;
pub use critters::Critters;
pub use states::StatePictures;

/// Directory of the effect files inside the asset bundle.
pub const EFFECTS_DIR: &str = "effects";

/// Every effect, and the one each battle names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Effects {
    /// Each effect, by id (its file's stem).
    pub effects: BTreeMap<String, Effect>,
    /// The effect each battle file names, by battle id.
    pub battles: BTreeMap<String, String>,
    /// What each strike throws on the combat stage (ticket 1333).
    pub bursts: Bursts,
    /// The element states' pictures on the battle map (ticket 1535).
    pub states: StatePictures,
    /// The creatures on the battle map, and those each battle names
    /// (ticket 1547).
    pub critters: Critters,
}

/// One effect: a loop of drawn frames that tiles over the map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Effect {
    /// The sheet of its frames, if this build has it (bought art).
    pub image: Option<ImageId>,
    /// A frame's size in the sheet, across × down: one seamless picture.
    pub frame_px: (u32, u32),
    /// Frames across the sheet, left to right, then the next row.
    pub columns: u32,
    /// How many frames the loop has.
    pub frames: u32,
    /// Frames a second: the art's own speed.
    pub fps: u32,
    /// Whether it makes its own light (fireflies): drawn as the art has it
    /// in every light, never shaded by the map's.
    pub glows: bool,
    /// Where it moves and what each lesser tier shows (ADR-0131).
    pub motion: Motion,
}

/// Where an effect's loop stands at a moment ([`Effect::placed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// The frame shown.
    pub frame: u32,
    /// How far the tiling is shifted right and down from the map's
    /// top-left corner, in the art's pixels: each less than a frame's side.
    pub shift: (u32, u32),
}

impl Effect {
    /// How long one round of the loop takes, in milliseconds.
    pub fn loop_ms(&self) -> u64 {
        u64::from(self.frames) * 1000 / u64::from(self.fps.max(1))
    }

    /// Where the loop stands `t_ms` into the battle for `seed`: each map
    /// starts at its own point of the loop and is shifted by its own
    /// amount, so two maps with one effect don't look the same. The same
    /// seed and time are always the same frame and shift.
    pub fn placed(&self, seed: u64, t_ms: u64) -> Placed {
        let mixed = mix(seed);
        let phase = mixed % self.loop_ms().max(1);
        let ticks = t_ms.wrapping_add(phase).wrapping_mul(u64::from(self.fps)) / 1000;
        let frame = u32::try_from(ticks % u64::from(self.frames.max(1))).unwrap_or(0);
        let (w, h) = self.frame_px;
        let across = u32::try_from((mixed >> 16) % u64::from(w.max(1))).unwrap_or(0);
        let down = u32::try_from((mixed >> 40) % u64::from(h.max(1))).unwrap_or(0);
        Placed {
            frame,
            shift: (across, down),
        }
    }

    /// The part of the sheet frame `frame` is.
    pub fn frame_rect(&self, frame: u32) -> ImageRect {
        let columns = self.columns.max(1);
        let (w, h) = self.frame_px;
        ImageRect {
            x: frame % columns * w,
            y: frame / columns * h,
            w,
            h,
        }
    }
}

/// `seed`'s bits stirred (the finish of `SplitMix64`), so seeds next to each other
/// place the loop far apart.
fn mix(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEffect {
    image: String,
    frame_px: (u32, u32),
    columns: u32,
    frames: u32,
    fps: u32,
    #[serde(default)]
    glows: bool,
    motion: Motion,
}

/// Loads every effect file of the bundle, checked against `images`, and the
/// effect each of `battles` (battle id to effect id) names; and the
/// critters' table, with those each of `critters` names (ticket 1547).
pub fn load(
    images: &ImageTable,
    battles: &BTreeMap<String, String>,
    critters: &BTreeMap<String, critters::BattleCritters>,
) -> Result<Effects, Vec<ContentError>> {
    let effects = bundle::load_each(EFFECTS_DIR, "ron", |file| {
        from_source(file.path, file.text, images)
    })?;
    let bursts = bursts::load(images);
    let states = states::load(images);
    let critters = critters::load(images, critters);
    let mut errors = Vec::new();
    for (battle, id) in battles {
        if !effects.contains_key(id) {
            let file =
                bundle::display_path(&format!("{}/{battle}.ron", crate::battle::BATTLES_DIR));
            errors.push(ContentError::new(
                &file,
                format!("effect: no effect \"{id}\" in {EFFECTS_DIR}/"),
            ));
        }
    }
    let bursts = bursts.unwrap_or_else(|e| {
        errors.extend(e);
        Bursts::default()
    });
    let states = states.unwrap_or_else(|e| {
        errors.extend(e);
        StatePictures::default()
    });
    let critters = critters.unwrap_or_else(|e| {
        errors.extend(e);
        Critters::default()
    });
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Effects {
        effects,
        battles: battles.clone(),
        bursts,
        states,
        critters,
    })
}

/// Parses effect file `source` (attributing errors to `file`), checked
/// against `images`. Reports every problem.
pub fn from_source(
    file: &str,
    source: &str,
    images: &ImageTable,
) -> Result<Effect, Vec<ContentError>> {
    let raw: RawEffect = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut problems = Vec::new();
    let (w, h) = raw.frame_px;
    for (what, n) in [
        ("frame_px", w.min(h)),
        ("columns", raw.columns),
        ("frames", raw.frames),
        ("fps", raw.fps),
    ] {
        if n == 0 {
            problems.push(format!("{what}: must be more than 0"));
        }
    }
    let image = images.id(&raw.image);
    if let Some(info) = image.and_then(|id| images.info(id))
        && problems.is_empty()
    {
        let rows = raw.frames.div_ceil(raw.columns);
        let across = raw.columns.min(raw.frames).saturating_mul(w);
        let down = rows.saturating_mul(h);
        if across > info.width || down > info.height {
            let (iw, ih) = (info.width, info.height);
            problems.push(format!(
                "image \"{}\": {} frames of {w}×{h} px, {} across, need {across}×{down} px, \
                 and it is {iw}×{ih} px",
                raw.image, raw.frames, raw.columns
            ));
        }
    }
    if !problems.is_empty() {
        return Err(problems
            .into_iter()
            .map(|p| ContentError::new(file, p))
            .collect());
    }
    Ok(Effect {
        image,
        frame_px: raw.frame_px,
        columns: raw.columns,
        frames: raw.frames,
        fps: raw.fps,
        glows: raw.glows,
        motion: raw.motion,
    })
}

/// Every effect of `effects`, every sheet of its bursts and states and every
/// critter, named as a
/// message shows it, with its [`Motion`]: what the stills check reads
/// (ADR-0131).
pub fn moving_rows(effects: &Effects) -> Vec<(String, &Motion)> {
    let rows = effects.effects.iter();
    let mut rows: Vec<_> = rows
        .map(|(id, effect)| (format!("effect \"{id}\""), &effect.motion))
        .collect();
    rows.extend(bursts::moving_rows(&effects.bursts));
    rows.extend(states::moving_rows(&effects.states));
    rows.extend(critters::moving_rows(&effects.critters));
    rows
}

#[cfg(test)]
mod tests;
