//! The element states' pictures on the battle map, on the sprite skin
//! (ticket 1535, `docs/design/look-and-feel.md`, *The states on a tile*;
//! the sheets: [`StatePictures`]). The game draws none of their pixels
//! (ADR-0038): each is a sprite item of a sheet the artist drew, laid by
//! these rules, and the engine's masks (engine#4127) keep a ripple, a mist
//! or a spark inside its patch.
//!
//! **The patch.** A state's picture is laid on each of its tiles and again
//! between every two of its tiles that touch ([`laying`]), so a patch
//! reads as one body of water, ice or oil. Wet and charged ground are one
//! water (*the agent's starting rule*: charged ground is wet ground with a
//! field on it, so the two join).
//!
//! **Draw order.** The ground's pictures ([`paint_ground`]) go on the
//! ground, under the trees and the units: the water, its ripple, the
//! charged field, the ice and its mist, the oil. Steam ([`paint_steam`])
//! goes over the units' pictures, thinner over a unit, with the unit's
//! outline drawn again on top; the HP bars and marks come after it.
//!
//! **Time.** The scene's clock, at the `Full` tier with idle motion on; the
//! lesser tiers and idle motion off hold the first frame (time 0, when no
//! ripple has started yet), as the sheets' [`Motion`] says (ADR-0131).
//!
//! The numbers marked *tunable* are the mockups' (1440's `states3.py` to
//! `states7.py`), in the art's pixels.

use crate::prelude::*;

use alloc::collections::BTreeSet;

use shuyi_ui::grid::scene::RangeName;
use trpg_content::effect::states::{Sheet, StatePictures};
use trpg_content::motion::{Drawn, Motion, Show};
use trpg_core::Pos;

use crate::color::Rgb;
use crate::glyph_buffer::{
    Blend, GlyphBuffer, Layer, MaskId, Masking, Paint, PxRect, Rect, Sprite,
};
use crate::map_view::grid::Grid;
use crate::map_view::scene::{MapScene, states as state};
use crate::map_view::states::Grounds;
use crate::screen::{Ctx, IdleMotion};

use super::{side, src_rect};

/// How often a ripple starts on the water, in ms. *Tunable.*
pub const RIPPLE_EVERY_MS: u64 = 3600;
/// How long after a ripple its fainter echo follows, in ms. *Tunable.*
pub const ECHO_MS: u64 = 450;
/// How strong the echo is, of the ripple (out of 255). *Tunable.*
pub const ECHO_OPACITY: u8 = 160;
/// How bright a ripple's light is (its sprite's brightness: what it adds
/// to the water is its soft blue times this, out of 255). *Tunable.*
pub const RIPPLE_LIGHT: u8 = 90;
/// How strong a ring bounced back off the shore is, of the ring (out of
/// 100). *Tunable.*
pub const BOUNCE_PERCENT: u32 = 55;
/// The colour the shore brightens to where a ring laps it, and how much
/// (out of 255). *Tunable.*
pub const LAP: (Rgb, u8) = (Rgb::new(196, 230, 250), 190);
/// How far in from a water tile's side, top and bottom its puddle's
/// shore is, for the ring's bounce. *Tunable.*
pub const SHORE_INSET: (i32, i32) = (1, 2);
/// How often the cold mist crosses a row of ice, how long it takes a tile
/// and how long it fades in and out, in ms. *Tunable.*
pub const MIST_MS: (u64, u64, u64) = (4000, 1600, 400);
/// How strong the mist is at its strongest (out of 255): a quarter.
/// *Tunable.*
pub const MIST_OPACITY: u8 = 64;
/// How far the mist drifts right over a tile. *Tunable.*
pub const MIST_DRIFT: i32 = 6;
/// How much of the steam shows over a unit standing in it (out of 255).
/// *Tunable.*
pub const STEAM_OVER_UNIT: u8 = 153;
/// How far the charged field may rise above the water's top edge.
/// *Tunable.*
pub const CHARGE_RISE: i32 = 5;
/// How strong the charged field's crackling ring is (out of 255).
/// *Tunable.*
pub const CRACKLE_OPACITY: u8 = 150;

/// The masks the states make: the water, the ice, and the water with a
/// band above its top edge for the charged field.
const WATER: u8 = 0;
const ICE: u8 = 1;
const CHARGE: u8 = 2;
/// The mask the shapes of the units in steam make, their outlines drawn
/// on its edge ([`super::units::paint_outlines`]).
pub const IN_STEAM: u8 = 3;

/// Mask `n` of the buffer.
pub fn mask(n: u8) -> MaskId {
    MaskId::new(n).unwrap_or_else(|| unreachable!("{n} is one of the buffer's masks"))
}

/// A point of the map in the art's pixels: a tile, and an offset from its
/// top-left corner (past its side for a point between two tiles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// The tile.
    pub tile: Pos,
    /// The offset, in the art's pixels.
    pub at: (i32, i32),
}

/// Where a patch of `tiles` lays its picture, its anchor at `dy` below
/// each tile's top: the middle of each tile, then the middle of every two
/// that touch, right and below, in the order of `tiles`.
pub fn laying(tiles: &BTreeSet<Pos>, art: PxRect, dy: i32) -> Vec<Spot> {
    let mid = art.w / 2;
    let mut spots: Vec<Spot> = tiles
        .iter()
        .map(|&tile| Spot {
            tile,
            at: (mid, dy),
        })
        .collect();
    for &tile in tiles {
        if tiles.contains(&Pos::new(tile.x + 1, tile.y)) {
            spots.push(Spot {
                tile,
                at: (art.w, dy),
            });
        }
        if tiles.contains(&Pos::new(tile.x, tile.y + 1)) {
            spots.push(Spot {
                tile,
                at: (mid, dy + art.h / 2),
            });
        }
    }
    spots
}

/// The tiles of `grounds` holding any of the states of `kinds`.
fn tiles_of(grounds: &Grounds, kinds: &[RangeName]) -> BTreeSet<Pos> {
    let ids: Vec<&str> = kinds.iter().filter_map(|&k| state::id(k)).collect();
    let holding = grounds.0.iter().filter(|(_, id)| ids.contains(id));
    holding.map(|&(pos, _)| pos).collect()
}

/// A small hash of numbers, for where and when things start: the same
/// every time.
fn hash(values: &[i64]) -> u64 {
    values.iter().fold(0x811c_9dc5, |h: u64, &v| {
        ((h ^ (v.cast_unsigned() & 0xffff_ffff)).wrapping_mul(0x0100_0193)) & 0xffff_ffff
    })
}

/// The time the states' pictures show at: the scene's clock where they
/// move, 0 where they hold their first frame; `None` where they show
/// nothing.
fn clock(ctx: &Ctx, motion: &Motion, scene: &MapScene) -> Option<u64> {
    match motion.drawn(ctx.platform.graphics) {
        Drawn::Still(Show::Nothing) => None,
        Drawn::Still(Show::FirstFrame) => Some(0),
        Drawn::Moving => Some(match ctx.idle_motion {
            IdleMotion::On => scene.clock_ms,
            IdleMotion::Off => 0,
        }),
    }
}

/// What lays a sheet's frames on the grid.
struct Laid<'a> {
    grid: &'a Grid,
    sheet: &'a Sheet,
    layer: Layer,
}

/// One frame of a sheet to lay, and how.
#[derive(Clone, Copy)]
struct Frame {
    row: u32,
    index: u32,
    opacity: u8,
    brightness: u8,
    paint: Paint,
    blend: Blend,
    masking: Masking,
}

impl Frame {
    const fn of(row: u32, index: u32) -> Self {
        Self {
            row,
            index,
            opacity: u8::MAX,
            brightness: u8::MAX,
            paint: Paint::Image,
            blend: Blend::Alpha,
            masking: Masking::Free,
        }
    }

    const fn masked(self, masking: Masking) -> Self {
        Self { masking, ..self }
    }

    const fn faded(self, opacity: u8) -> Self {
        Self { opacity, ..self }
    }
}

impl Laid<'_> {
    /// Lays `frame` with its anchor on `spot`, cut to the grid's view.
    fn lay(&self, spot: Spot, frame: Frame, buf: &mut GlyphBuffer) {
        let book = &self.sheet.book;
        let (Some(image), Some(rect)) = (book.image, book.rect(frame.row, frame.index)) else {
            return;
        };
        let (w, h) = (side(book.frame_px.0), side(book.frame_px.1));
        let (ax, ay) = (side(book.anchor.0), side(book.anchor.1));
        let art = Rect::new(spot.at.0 - ax, spot.at.1 - ay, w, h);
        let dest = self.grid.zoomed(self.grid.tile_px(spot.tile), art);
        let Some(clip) = dest.intersect(&self.grid.bounds()) else {
            return;
        };
        let mut sprite = Sprite::new(image, src_rect(rect), dest, self.layer)
            .painted(frame.paint)
            .blended(frame.blend)
            .masked(frame.masking);
        sprite.clip = clip;
        sprite.opacity = frame.opacity;
        sprite.brightness = frame.brightness;
        buf.add_sprite(sprite);
    }

    /// The frame of row `row` shown `t_ms` into it, the last when it has
    /// ended (a held still), looping when the sheet does.
    fn frame_at(&self, row: u32, t_ms: u64) -> u32 {
        let book = &self.sheet.book;
        let length = book.length_ms(row).max(1);
        book.frame_at(row, t_ms % length).unwrap_or(0)
    }
}

/// Paints the states of `grounds` that lie on the ground (wet, charged,
/// frozen and oily) under `scene`'s units, in `grid`.
pub fn paint_ground(
    ctx: &Ctx,
    grounds: &Grounds,
    scene: &MapScene,
    grid: &Grid,
    buf: &mut GlyphBuffer,
) {
    let sheets = &ctx.game.content.effects.states;
    let (Some(puddle), Some(t)) = (
        sheets.get("puddle"),
        sheets
            .get("puddle")
            .and_then(|s| clock(ctx, &s.motion, scene)),
    ) else {
        return;
    };
    let art = grid.art_tile();
    let water = tiles_of(grounds, &[state::WET, state::CHARGED]);
    if !water.is_empty() {
        let lay = Laid {
            grid,
            sheet: puddle,
            layer: Layer::Under,
        };
        // The puddle twice on each tile, higher and lower: deep water.
        let spots = [laying(&water, art, 11), laying(&water, art, 14)].concat();
        for &spot in &spots {
            lay.lay(
                spot,
                Frame::of(0, 0).masked(Masking::Marks(mask(WATER))),
                buf,
            );
        }
        paint_ripple(sheets, grid, &water, t, buf);
        let charged = tiles_of(grounds, &[state::CHARGED]);
        if !charged.is_empty() {
            // The same water, unseen, and again a little higher: where the
            // field may be.
            for &spot in &spots {
                let up = Spot {
                    at: (spot.at.0, spot.at.1 - CHARGE_RISE),
                    ..spot
                };
                for spot in [spot, up] {
                    let unseen = Frame::of(0, 0)
                        .faded(0)
                        .masked(Masking::Marks(mask(CHARGE)));
                    lay.lay(spot, unseen, buf);
                }
            }
            paint_charge(sheets, grid, &charged, t, buf);
        }
    }
    let frozen = tiles_of(grounds, &[state::FROZEN]);
    if let (Some(ice), false) = (sheets.get("ice"), frozen.is_empty()) {
        let lay = Laid {
            grid,
            sheet: ice,
            layer: Layer::Under,
        };
        for spot in laying(&frozen, art, 13) {
            lay.lay(spot, Frame::of(0, 0).masked(Masking::Marks(mask(ICE))), buf);
        }
        // The crack at each tile's middle.
        for &tile in &frozen {
            lay.lay(
                Spot {
                    tile,
                    at: (art.w / 2, 13),
                },
                Frame::of(0, 1),
                buf,
            );
        }
        if let Some(mist) = sheets.get("mist") {
            paint_mist(
                &Laid {
                    grid,
                    sheet: mist,
                    layer: Layer::Under,
                },
                &frozen,
                art,
                t,
                buf,
            );
        }
    }
    let oily = tiles_of(grounds, &[state::OILY]);
    if let (Some(oil), false) = (sheets.get("oil"), oily.is_empty()) {
        paint_oil(
            &Laid {
                grid,
                sheet: oil,
                layer: Layer::Under,
            },
            &oily,
            art,
            t,
            buf,
        );
    }
}

/// The ripple on `water` at `t_ms`: one every [`RIPPLE_EVERY_MS`], from a
/// spot of the water, its rings growing across the whole of it as light,
/// cut at the water's edge, with a fainter echo; each ring bounces off the
/// shore, fainter, and laps it.
fn paint_ripple(
    sheets: &StatePictures,
    grid: &Grid,
    water: &BTreeSet<Pos>,
    t_ms: u64,
    buf: &mut GlyphBuffer,
) {
    let Some(ripple) = sheets.get("ripple") else {
        return;
    };
    let lay = Laid {
        grid,
        sheet: ripple,
        layer: Layer::Under,
    };
    // The rings in turn, each `step` ms: the sheet's one row.
    let book = &ripple.book;
    let frames = (0..=u32::MAX)
        .take_while(|&i| book.rect(0, i).is_some())
        .count();
    let frames = u64::try_from(frames).unwrap_or(0);
    let step = book.length_ms(0) / frames.max(1);
    let art = grid.art_tile();
    let k = t_ms / RIPPLE_EVERY_MS;
    if t_ms == 0 {
        // The first frame: no ripple has started.
        return;
    }
    let tiles: Vec<Pos> = water.iter().copied().collect();
    let pick = hash(&[i64::try_from(k).unwrap_or(0), 5]);
    let tile = tiles[usize::try_from(pick).unwrap_or(0) % tiles.len()];
    let dx = i32::try_from((pick >> 3) % 5).unwrap_or(2) - 2;
    let origin = Spot {
        tile,
        at: (art.w / 2 + dx, 11),
    };
    let since = t_ms - k * RIPPLE_EVERY_MS;
    let rings = [(0, u8::MAX), (ECHO_MS, ECHO_OPACITY)];
    for (delay, strength) in rings {
        let Some(i) = since.checked_sub(delay).map(|s| s / step.max(1)) else {
            continue;
        };
        if i >= frames {
            continue;
        }
        let fade = u64::from(strength) * (frames + 3 - i) / (frames + 3);
        let fade = u8::try_from(fade).unwrap_or(u8::MAX);
        let frame = u32::try_from(i).unwrap_or(0);
        let light = Frame {
            brightness: RIPPLE_LIGHT,
            blend: Blend::Add,
            ..Frame::of(0, frame)
                .masked(Masking::Inside(mask(WATER)))
                .faded(fade)
        };
        let bounced = percent(fade, BOUNCE_PERCENT);
        let (lap_color, lap_strength) = LAP;
        let lap = Frame {
            paint: Paint::Solid(lap_color),
            ..Frame::of(0, frame).masked(Masking::Edge(mask(WATER), 1))
        };
        lay.lay(origin, light, buf);
        lay.lay(
            origin,
            lap.faded(percent(fade, u32::from(lap_strength) * 100 / 255)),
            buf,
        );
        for mirror in mirrors(water, origin, art) {
            lay.lay(mirror, light.faded(bounced), buf);
            let laps = percent(bounced, u32::from(lap_strength) * 100 / 255);
            lay.lay(mirror, lap.faded(laps), buf);
        }
    }
}

/// `from − back`, wrapped into `0..every`.
fn wrapped(from: u64, back: u64, every: u64) -> u64 {
    let (from, back) = (i128::from(from), i128::from(back));
    u64::try_from((from - back).rem_euclid(i128::from(every.max(1)))).unwrap_or(0)
}

/// `value` × `percent` / 100.
fn percent(value: u8, percent: u32) -> u8 {
    u8::try_from(u32::from(value) * percent / 100).unwrap_or(u8::MAX)
}

/// Where a ring from `origin` shows mirrored off the shore of `water`: the
/// nearest shore left, right, up and down of it along its row and column
/// (each [`SHORE_INSET`] in from the last water tile's side).
pub fn mirrors(water: &BTreeSet<Pos>, origin: Spot, art: PxRect) -> [Spot; 4] {
    let o = origin.tile;
    // How many water tiles follow `o` that way, before the shore.
    let run = |dx: i32, dy: i32| {
        let ahead = (1..).map(|n| Pos::new(o.x + dx * n, o.y + dy * n));
        let n = ahead.take_while(|p| water.contains(p)).count();
        i32::try_from(n).unwrap_or(0)
    };
    let (ox, oy) = origin.at;
    let (ix, iy) = SHORE_INSET;
    let left = -run(-1, 0) * art.w + ix;
    let right = (run(1, 0) + 1) * art.w - ix;
    let up = -run(0, -1) * art.h + iy;
    let down = (run(0, 1) + 1) * art.h - iy;
    let at = |x: i32, y: i32| Spot {
        tile: o,
        at: (x, y),
    };
    [
        at(2 * left - ox, oy),
        at(2 * right - ox, oy),
        at(ox, 2 * up - oy),
        at(ox, 2 * down - oy),
    ]
}

/// The charged field on each of `charged`'s tiles, with its crackling
/// ring, kept to the water and the band above it.
fn paint_charge(
    sheets: &StatePictures,
    grid: &Grid,
    charged: &BTreeSet<Pos>,
    t_ms: u64,
    buf: &mut GlyphBuffer,
) {
    let inside = Masking::Inside(mask(CHARGE));
    let art = grid.art_tile();
    let mid = art.w / 2;
    if let Some(field) = sheets.get("static") {
        let lay = Laid {
            grid,
            sheet: field,
            layer: Layer::Under,
        };
        let rows = u64::try_from(field.book.clips.len().max(1)).unwrap_or(1);
        for &tile in charged {
            let h = hash(&[tile.x.into(), tile.y.into()]);
            let row = u32::try_from(h % rows).unwrap_or(0);
            let frame = lay.frame_at(row, t_ms + h % 900);
            lay.lay(
                Spot {
                    tile,
                    at: (mid, 13),
                },
                Frame::of(row, frame).masked(inside),
                buf,
            );
        }
    }
    if let Some(ring) = sheets.get("crackle") {
        let lay = Laid {
            grid,
            sheet: ring,
            layer: Layer::Under,
        };
        for &tile in charged {
            let h = hash(&[tile.y.into(), tile.x.into()]);
            let frame = lay.frame_at(0, t_ms + h % 900);
            let ring = Frame::of(0, frame).masked(inside).faded(CRACKLE_OPACITY);
            lay.lay(
                Spot {
                    tile,
                    at: (mid, 11),
                },
                ring,
                buf,
            );
        }
    }
}

/// The cold mist drifting left to right along each row of `frozen`, tile
/// to tile, over the ice only.
fn paint_mist(
    lay: &Laid<'_>,
    frozen: &BTreeSet<Pos>,
    art: PxRect,
    t_ms: u64,
    buf: &mut GlyphBuffer,
) {
    let (every, tile_ms, fade_ms) = MIST_MS;
    for (tile, run) in runs(frozen) {
        let start = hash(&[tile.y.into()]);
        // Where this tile is in the crossing: each tile `tile_ms` after
        // the one left of it.
        let ph = wrapped(t_ms + start, run * tile_ms, every);
        let rise = tile_ms.saturating_sub(ph).min(ph).min(fade_ms);
        let opacity = u64::from(MIST_OPACITY) * rise / fade_ms;
        if opacity == 0 {
            continue;
        }
        let drift = i64::from(MIST_DRIFT) * i64::try_from(ph).unwrap_or(0)
            / i64::try_from(tile_ms).unwrap_or(1);
        let at = (art.w / 2 + i32::try_from(drift).unwrap_or(0), 9);
        let frame = lay.frame_at(0, t_ms);
        let mist = Frame::of(0, frame)
            .masked(Masking::Inside(mask(ICE)))
            .faded(u8::try_from(opacity).unwrap_or(MIST_OPACITY));
        lay.lay(Spot { tile, at }, mist, buf);
    }
}

/// Each tile of `tiles` and how many tiles of its row's run come before
/// it: the run is the tiles side by side, left to right.
pub fn runs(tiles: &BTreeSet<Pos>) -> Vec<(Pos, u64)> {
    let mut run = 0;
    let mut last: Option<Pos> = None;
    // A set of `Pos` is ordered by row, then left to right.
    tiles
        .iter()
        .map(|&tile| {
            let next_to = last.is_some_and(|l| l.y == tile.y && l.x + 1 == tile.x);
            run = if next_to { run + 1 } else { 0 };
            last = Some(tile);
            (tile, run)
        })
        .collect()
}

/// One black slick on `oily`: every pool's rim, then one flat inside over
/// every rim, then the moving sheen at each tile's middle.
fn paint_oil(lay: &Laid<'_>, oily: &BTreeSet<Pos>, art: PxRect, t_ms: u64, buf: &mut GlyphBuffer) {
    let spots = [laying(oily, art, 9), laying(oily, art, 15)].concat();
    for (k, &spot) in spots.iter().enumerate() {
        let shift = u64::try_from(k).unwrap_or(0) * 370;
        lay.lay(spot, Frame::of(0, lay.frame_at(0, t_ms + shift)), buf);
    }
    for &spot in &spots {
        lay.lay(spot, Frame::of(1, 0), buf);
    }
    for &tile in oily {
        let h = hash(&[tile.x.into(), tile.y.into()]);
        let frame = lay.frame_at(2, t_ms + h);
        lay.lay(
            Spot {
                tile,
                at: (art.w / 2, 12),
            },
            Frame::of(2, frame),
            buf,
        );
    }
}

/// The steam of `grounds` over `scene`'s unit pictures: three white clouds
/// on each tile, staggered, thinner over a unit. The units standing in it
/// are given back their outlines by the caller.
pub fn paint_steam(
    ctx: &Ctx,
    grounds: &Grounds,
    scene: &MapScene,
    grid: &Grid,
    buf: &mut GlyphBuffer,
) -> BTreeSet<Pos> {
    let steam = tiles_of(grounds, &[state::STEAM]);
    let sheets = &ctx.game.content.effects.states;
    let Some(sheet) = sheets.get("steam") else {
        return BTreeSet::new();
    };
    let Some(t_ms) = clock(ctx, &sheet.motion, scene) else {
        return BTreeSet::new();
    };
    let lay = Laid {
        grid,
        sheet,
        layer: Layer::Over,
    };
    let length = sheet.book.length_ms(0).max(1);
    let art = grid.art_tile();
    let standing: BTreeSet<Pos> = scene.units.iter().map(|u| u.pos).collect();
    for &tile in &steam {
        let h = hash(&[tile.x.into(), tile.y.into()]);
        let opacity = if standing.contains(&tile) {
            STEAM_OVER_UNIT
        } else {
            u8::MAX
        };
        for (delay, dx, dy) in [(0, 0, 0), (450, -4, -3), (900, 4, -1)] {
            let frame = lay.frame_at(0, wrapped(t_ms + h, delay, length));
            let at = (art.w / 2 + dx, 11 + dy);
            lay.lay(Spot { tile, at }, Frame::of(0, frame).faded(opacity), buf);
        }
    }
    steam
}

#[cfg(test)]
mod tests;
