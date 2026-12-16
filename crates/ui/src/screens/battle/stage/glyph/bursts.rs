//! The stage's bursts (ticket 1333): in the picture look, each a sprite
//! item of its sheet at the stage's [`ZOOM`], its anchor on the point it
//! plays at; in the glyph look, or without the sheet (a build without the
//! bought art), the font's marks of its [`Glyph`] (*Claude's starting
//! rule*: `*` `+` `•` `°`, snapped to the text grid, spreading as it
//! plays and darkening, like the title's embers).

use crate::prelude::*;

use trpg_content::effect::bursts::{Glyph, Sheet};

use super::{CELL_H, CELL_W, FEET_Y, ZOOM, fighter_dest, int, scene_px};
use crate::color::{Rgb, UiColor};
use crate::glyph_buffer::{Cell, GlyphBuffer, Layer, PxRect, Sprite};
use crate::screen::Ctx;
use crate::screens::battle::stage::view::{BurstView, Place, StageView};
use crate::settings::MapLook;

/// Where on its picture's height, from the top, a blow lands (*tunable*).
const BLOW_HEIGHT: (i32, i32) = (2, 5);
/// How far in from its picture's near side a blow lands: its width over
/// this (a quarter).
const EDGE_IN: i32 = 4;
/// A mark dimmer than this is gone, as an ember is.
pub const MARK_GONE: f32 = 0.3;
/// Where a burst's marks go round its middle, in steps of its spread: a
/// column is half as tall as a row is wide.
const AROUND: [(i32, i32); 8] = [
    (2, 0),
    (-2, 0),
    (1, -1),
    (-1, -1),
    (1, 1),
    (-1, 1),
    (0, -1),
    (0, 1),
];

/// Fighter `i`'s picture as it stands now, or a box where it would.
fn body(view: &StageView, i: usize) -> PxRect {
    fighter_dest(view, i).unwrap_or_else(|| {
        let middle = super::MIDDLES[usize::from(view.left != i)];
        let scene = scene_px();
        let zoom = int(ZOOM);
        let (w, h) = (32 * zoom, 64 * zoom);
        PxRect::new(scene.x + middle - w / 2, scene.y + FEET_Y - h, w, h)
    })
}

/// Where a blow on fighter `i` lands: near its side toward its opponent,
/// at [`BLOW_HEIGHT`].
fn edge(view: &StageView, i: usize) -> (i32, i32) {
    let r = body(view, i);
    let inset = r.w / EDGE_IN;
    let x = if view.left == i {
        r.x + r.w - inset
    } else {
        r.x + inset
    };
    (x, r.y + r.h * BLOW_HEIGHT.0 / BLOW_HEIGHT.1)
}

/// Where burst `b` plays, in console pixels.
pub fn point(view: &StageView, b: &BurstView) -> (i32, i32) {
    let i = b.fighter.min(1);
    match b.at {
        Place::Edge => edge(view, i),
        Place::Feet => {
            let r = body(view, i);
            (r.x + r.w / 2, scene_px().y + FEET_Y)
        }
        Place::Flying(part) => {
            let ((x0, y0), (x1, y1)) = (edge(view, 1 - i), edge(view, i));
            #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
            let along = |a: i32, b: i32| a + ((b - a) as f32 * part).round() as i32;
            (along(x0, x1), along(y0, y1))
        }
    }
}

/// Burst `b` as a sprite item of `sheet` at [`ZOOM`], inside the scene;
/// `None` without the sheet's picture.
pub fn sprite(view: &StageView, b: &BurstView, sheet: &Sheet) -> Option<Sprite> {
    let book = &sheet.book;
    let (at_x, at_y) = point(view, b);
    let zoom = int(ZOOM);
    let (width, height) = (int(book.frame_px.0), int(book.frame_px.1));
    let (anchor_x, anchor_y) = (int(book.anchor.0), int(book.anchor.1));
    let dest = PxRect::new(
        at_x - anchor_x * zoom,
        at_y - anchor_y * zoom,
        width * zoom,
        height * zoom,
    );
    let cell = book.rect(b.row, b.frame)?;
    let src = PxRect::new(int(cell.x), int(cell.y), int(cell.w), int(cell.h));
    let mut sprite = Sprite::new(book.image?, src, dest, Layer::Under);
    sprite.clip = dest.intersect(&scene_px())?;
    Some(sprite)
}

/// One mark of a burst in the glyph look.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mark {
    /// Its column.
    pub x: i32,
    /// Its row.
    pub y: i32,
    /// Its glyph.
    pub glyph: char,
    /// How bright it is: 1 as the burst starts, less as it plays.
    pub brightness: f32,
}

/// Burst `b`'s marks in the glyph look, `spread` cells at most from its
/// middle: one mark in flight; else a mark on its point, then a ring
/// that spreads as it plays (on the ground only for one at the feet),
/// darkening until it is gone ([`MARK_GONE`]).
pub fn marks(view: &StageView, b: &BurstView, glyph: &Glyph, spread: i32) -> Vec<Mark> {
    let brightness = 1.0 - b.part * (1.0 - MARK_GONE);
    let (x, y) = point(view, b);
    let (cx, cy) = (x / CELL_W, y / CELL_H);
    let chars: Vec<char> = glyph.marks.chars().collect();
    let mark = |n: usize, (dx, dy): (i32, i32)| Mark {
        x: cx + dx,
        y: cy + dy,
        glyph: chars.get(n % chars.len().max(1)).copied().unwrap_or('*'),
        brightness,
    };
    if brightness <= MARK_GONE {
        return Vec::new();
    }
    if matches!(b.at, Place::Flying(_)) {
        return vec![mark(0, (0, 0))];
    }
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    let r = 1 + (b.part * spread as f32) as i32;
    let ground = b.at == Place::Feet;
    let ring = AROUND.iter().filter(|(_, dy)| !ground || *dy <= 0);
    // On the ground the ring keeps to its row and the one over it.
    let ring = ring.map(|&(dx, dy)| (dx * r, if ground { dy } else { dy * r }));
    core::iter::once((0, 0))
        .chain(ring)
        .enumerate()
        .map(|(n, at)| mark(n, at))
        .collect()
}

/// Whether cell `(x, y)` is in the pictures' part of the stage, where
/// marks go (never over the plates).
pub fn in_scene(x: i32, y: i32) -> bool {
    let scene = super::SCENE;
    (scene.x..scene.x + scene.w).contains(&x) && (scene.y..scene.y + scene.h).contains(&y)
}

/// Paints `view`'s bursts over its fighters, the first under the rest.
pub fn paint(ctx: &Ctx, view: &StageView, buf: &mut GlyphBuffer, bg: Rgb) {
    let table = &ctx.game.content.effects.bursts;
    let pictures = ctx.settings().game.map_look == MapLook::Pictures;
    for b in &view.bursts {
        let Some(sheet) = table.sheets.get(&b.sheet) else {
            continue;
        };
        if let Some(sprite) = sprite(view, b, sheet).filter(|_| pictures) {
            buf.add_sprite(sprite);
            continue;
        }
        let color = UiColor::ALL
            .iter()
            .find(|c| c.name() == sheet.glyph.color)
            .map_or(UiColor::White, |c| *c);
        // As far as the sheet's frame reaches at the stage's zoom: two
        // cells a step across.
        let spread = int(sheet.book.frame_px.0) * int(ZOOM) / 32;
        for m in marks(view, b, &sheet.glyph, spread) {
            if in_scene(m.x, m.y) {
                let fg = ctx.palette.get(color).scale(m.brightness);
                buf.set(m.x, m.y, Cell::new(m.glyph, fg, bg));
            }
        }
    }
}
