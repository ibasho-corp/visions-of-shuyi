//! The cloud shadows' shade, made by the game's own code while it runs
//! (tickets 1521, 1550, ADR-0147; `docs/design/look-and-feel.md`, *Cloud
//! shadows*): the one effect no artist drew. An effect file with `clouds`
//! has no sheet. Each frame of its loop is worked out from its puffs, the
//! numbers `tools/effects/cloud_shadows.py` writes from the look Nick
//! picked.
//!
//! Each cloud is a cluster of soft round puffs. The whole sky drifts right
//! one frame's width a loop, and each puff swells, shrinks and wanders on
//! cycles that divide the loop, so the loop is seamless; every distance
//! wraps at the frame's sides, so a frame tiles in every direction. A
//! pixel is in shade where the puffs' fields (each `e^(-d²/r²)`, `d` the
//! distance to the puff's middle and `r` its radius) add up to the
//! threshold or more. [`Clouds::shade`] is a pure function of the frame's
//! number: look data, which no rule reads (ADR-0004).

use crate::prelude::*;

use serde::Deserialize;

/// How far a puff's radius swells and shrinks, of itself.
const SWELL: f64 = 0.22;
/// How far a puff wanders up and down, of how far it wanders across.
const WANDER_DOWN: f64 = 0.6;
/// A puff adds nothing past this many of its radii, where its field is
/// `e⁻¹⁶` of its middle's: all 256 frames of the game's cloud shadows are
/// then the same, pixel for pixel, as with every puff added over the whole
/// frame (the sheet `tools/effects/cloud_shadows.py --sheet` draws).
const REACH: f64 = 4.0;

/// One puff, as the effect file writes it: `(x, y, r, k, ph, wob, wk,
/// wph)`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Puff(f64, f64, f64, u32, f64, f64, u32, f64);

// The loader refuses a number that isn't finite.
impl Eq for Puff {}

/// Where a puff is in one frame.
struct Placed {
    /// Its middle, across and down, before wrapping.
    at: (f64, f64),
    /// Its radius.
    r: f64,
}

impl Puff {
    /// The puff `turn` of the way round the loop (in radians), the sky
    /// drifted `drift` pixels right.
    fn placed(&self, turn: f64, drift: f64) -> Placed {
        let Self(x, y, r, k, ph, wob, wk, wph) = *self;
        let wander = f64::from(wk) * turn + wph;
        Placed {
            at: (
                x + drift + wob * libm::cos(wander),
                y + wob * WANDER_DOWN * libm::sin(wander),
            ),
            r: r * (1.0 + SWELL * libm::sin(f64::from(k) * turn + ph)),
        }
    }

    /// The first problem with its numbers, if any.
    fn problem(&self) -> Option<&'static str> {
        let Self(x, y, r, _, ph, wob, _, wph) = *self;
        if ![x, y, r, ph, wob, wph].into_iter().all(f64::is_finite) {
            return Some("every number must be finite");
        }
        // Swollen or shrunk, it stays a puff.
        (r <= 0.0).then_some("a radius must be more than 0")
    }
}

/// The shade an effect makes itself: an effect file's `clouds`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Clouds {
    /// The shade's colour: red, green, blue.
    pub ink: (u8, u8, u8),
    /// Its darkness, of 255.
    pub alpha: u8,
    /// Where the puffs' field counts as shade.
    pub threshold: f64,
    /// Every puff of every cloud.
    pub puffs: Vec<Puff>,
}

// The loader refuses a number that isn't finite.
impl Eq for Clouds {}

impl Clouds {
    /// What is wrong with its numbers, each as a message.
    pub fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if !self.threshold.is_finite() || self.threshold <= 0.0 {
            problems.push("clouds: threshold must be more than 0".to_owned());
        }
        if self.puffs.is_empty() {
            problems.push("clouds: puffs must not be empty".to_owned());
        }
        for (i, puff) in self.puffs.iter().enumerate() {
            if let Some(problem) = puff.problem() {
                problems.push(format!("clouds: puff {i}: {problem}"));
            }
        }
        problems
    }

    /// Which pixels of frame `frame` of a loop of `frames` are in shade:
    /// a frame of `w × h` pixels, row by row from its top-left. The same
    /// numbers always give the same frame.
    ///
    /// A third of a millisecond for the game's 162 puffs on a 256 × 256
    /// frame (ticket 1550): a puff's field is the product of one line of
    /// numbers across and one down, each worked out from its neighbour
    /// ([`reach_along`]), added only to the pixels near it.
    pub fn shade(&self, frame: u32, frames: u32, (w, h): (u32, u32)) -> Vec<bool> {
        let (cols, rows) = (to_usize(w), to_usize(h));
        let mut field = vec![0.0_f32; cols * rows];
        let part = f64::from(frame) / f64::from(frames.max(1));
        let (turn, drift) = (core::f64::consts::TAU * part, f64::from(w) * part);
        let (mut across, mut down) = (Vec::new(), Vec::new());
        for puff in &self.puffs {
            let Placed { at, r } = puff.placed(turn, drift);
            let x0 = reach_along(&mut across, at.0, r, cols);
            let y0 = reach_along(&mut down, at.1, r, rows);
            // The pixels from `x0` to the row's end, then those wrapped
            // round to its start.
            let (head, tail) = across.split_at(across.len().min(cols - x0));
            for (j, &g) in down.iter().enumerate() {
                let row = &mut field[((y0 + j) % rows) * cols..][..cols];
                add(&mut row[x0..], head, g);
                add(row, tail, g);
            }
        }
        #[expect(clippy::cast_possible_truncation, reason = "a field's sum, as f32")]
        let threshold = self.threshold as f32;
        field.into_iter().map(|sum| sum >= threshold).collect()
    }
}

/// A side or a count as an index.
fn to_usize(n: u32) -> usize {
    usize::try_from(n).unwrap_or(usize::MAX)
}

/// Adds `g` times each of `values` to the pixel of `row` it lies on.
fn add(row: &mut [f32], values: &[f32], g: f32) {
    for (sum, value) in row.iter_mut().zip(values) {
        *sum += g * value;
    }
}

/// How far `at` is from `middle` on a line that wraps every `side`: at most
/// half of it, either way.
fn wrapped(at: f64, middle: f64, side: f64) -> f64 {
    let half = side / 2.0;
    libm::fmod(libm::fmod(at - middle + half, side) + side, side) - half
}

/// A puff's field along one line of `side` pixels that wraps: `e^(-d²/r²)`
/// for each pixel within [`REACH`] radii of `middle`, `d` its distance to
/// it. Fills `line` with them in order and answers the first one's pixel;
/// the next lie after it, wrapping at the line's end. Each pixel is there
/// once, even where the reach is the whole line.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "pixels of a frame, far under 2⁵³, and a field's part as f32"
)]
fn reach_along(line: &mut Vec<f32>, middle: f64, r: f64, side: usize) -> usize {
    line.clear();
    let rr = r * r;
    let reach = libm::ceil(REACH * r) as i64;
    let count = reach.saturating_mul(2).saturating_add(1);
    let side_px = i64::try_from(side).unwrap_or(i64::MAX);
    if count >= side_px {
        // The whole line: each pixel by its own wrapped distance.
        let field = |at: u32| {
            let d = wrapped(f64::from(at), middle, side as f64);
            libm::exp(-(d * d) / rr) as f32
        };
        line.extend((0..).take(side).map(field));
        return 0;
    }
    // Part of it, which doesn't wrap onto itself. One `exp` a pixel would
    // be most of the frame's cost, so each is its neighbour's times a
    // ratio, and each ratio the last one's times a constant:
    // `g(d + 1) = g(d) · e^(-(2d + 1)/r²)`.
    let first = (libm::round(middle) as i64).saturating_sub(reach);
    let d = first as f64 - middle;
    let mut g = libm::exp(-(d * d) / rr);
    let mut ratio = libm::exp(-(2.0 * d + 1.0) / rr);
    let step = libm::exp(-2.0 / rr);
    for _ in 0..count {
        line.push(g as f32);
        g *= ratio;
        ratio *= step;
    }
    usize::try_from(first.rem_euclid(side_px)).unwrap_or(0)
}

#[cfg(test)]
mod tests;
