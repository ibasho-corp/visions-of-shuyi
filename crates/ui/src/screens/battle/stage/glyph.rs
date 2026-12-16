//! The combat stage's look (ADR-0054, ADR-0056): the backdrop and the two
//! pictures as sprite items at the map's 4× over the map and the side
//! panel, a plate per fighter under them, the strike's result over its
//! target.

use crate::prelude::*;
use crate::screens::clip;
use trpg_content::Battler;
use trpg_content::battler::Facing;
use trpg_core::StatKind;

use super::motion::Pose;
use super::view::{FighterView, StageView};
use crate::color::{Rgb, UiColor};
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Layer, Paint, PxRect, Rect, Sprite};
use crate::map_view::grid::px_rect;
use crate::portrait::dim_opacity;
use crate::screen::Ctx;
use crate::screens::battle::info::stat_name;
use crate::screens::battle::layout::{MAP_VIEW, SIDE_PANEL};
use crate::screens::battle::units::{faction_color, paint_hp_bar};

/// Console pixels per picture pixel: the battle map's 4×, so a fight's
/// pixels are whole screen pixels wherever the map's are (ticket 1522).
pub const ZOOM: u32 = 4;
/// [`ZOOM`] as a number of console pixels.
const Z: i32 = ZOOM.cast_signed();
/// The whole stage, in cells: the width of the map view and the side
/// panel, which says nothing during a fight that the plates don't, and
/// their whole height (ticket 1522).
pub const STAGE: Rect = Rect::new(
    MAP_VIEW.x,
    MAP_VIEW.y + (MAP_VIEW.h - STAGE_ROWS) / 2,
    MAP_VIEW.w + SIDE_PANEL.w,
    STAGE_ROWS,
);
/// How many rows the stage has: the scene's and the plates'.
pub const STAGE_ROWS: i32 = MAP_VIEW.h;
/// Rows of the pictures' part of the stage, from its top: all but the
/// plates'.
pub const SCENE_ROWS: i32 = STAGE_ROWS - 6;
/// The pictures' part of the stage, in cells.
pub const SCENE: Rect = Rect::new(STAGE.x, STAGE.y, STAGE.w, SCENE_ROWS);
/// The part of a backdrop that is shown, in its own pixels: at [`ZOOM`]
/// it is the whole scene, its middle 320 of 336 columns and the rows
/// round [`GROUND_ROW`].
pub const BACKDROP_SRC: PxRect = PxRect::new(8, 62, 320, 148);
/// The backdrops' row the fighters stand on, in their own pixels.
pub const GROUND_ROW: i32 = 178;
/// Where the fighters' feet are, in console pixels down from the scene's
/// top: on [`GROUND_ROW`].
pub const FEET_Y: i32 = (GROUND_ROW - BACKDROP_SRC.y) * Z;
/// The middle of the left and the right fighter, in console pixels from
/// the scene's left edge: [`APART`] apart, either side of the scene's
/// middle, whatever the console's width (ticket 0267).
pub const MIDDLES: [i32; 2] = [SCENE_MIDDLE - APART / 2, SCENE_MIDDLE + APART / 2];
/// How far apart the two fighters' middles are, in console pixels.
pub const APART: i32 = 150 * Z;
/// The middle of the scene, in console pixels from its left edge.
const SCENE_MIDDLE: i32 = SCENE.w * CELL_W / 2;
/// The moves' distances in pixels of the pictures, so they keep their size
/// against the pictures at any zoom: a stage's are these times its zoom
/// (the PC's below; the Playdate's draws its pictures at 2×).
pub mod art {
    /// How far a striker's picture overlaps its target's when it arrives.
    pub const OVERLAP: i32 = 12;
    /// How far a striker steps forward when it doesn't fight hand to hand.
    pub const STEP: i32 = 16;
    /// How far a critical's striker leans back first.
    pub const WIND_UP: f32 = 8.0;
    /// How far a missed target steps back.
    pub const DODGE: f32 = 14.0;
    /// How far a hit target is shaken to each side.
    pub const SHAKE: f32 = 2.5;
    /// How far a falling fighter sinks.
    pub const SINK: f32 = 6.0;
}
/// How far a striker's picture overlaps its target's when it arrives, in
/// console pixels.
pub const OVERLAP_PX: i32 = art::OVERLAP * Z;
/// How far a striker steps forward when it doesn't fight hand to hand.
pub const STEP_PX: i32 = art::STEP * Z;
/// How far a critical's striker leans back first.
pub const WIND_UP_PX: f32 = art::WIND_UP * ZOOM_F;
/// How far a missed target steps back.
pub const DODGE_PX: f32 = art::DODGE * ZOOM_F;
/// How far a hit target is shaken to each side.
pub const SHAKE_PX: f32 = art::SHAKE * ZOOM_F;
/// How far a falling fighter sinks.
pub const SINK_PX: f32 = art::SINK * ZOOM_F;
/// [`ZOOM`] as a float, for the moves.
const ZOOM_F: f32 = 4.0;
/// How solid the white over the stage is at a critical.
pub const VEIL_OPACITY: u8 = 150;
/// A plate's size in cells.
pub const PLATE: (i32, i32) = (STAGE.w / 2, STAGE.h - SCENE_ROWS);
/// Cells of a plate's HP bar.
pub const BAR_CELLS: i32 = 20;

/// A cell's size in console pixels: the battle screen is laid out on the
/// PC console, whose cells are the grid's.
const CELL_W: i32 = ConsoleSpec::PC.cell_w as i32;
const CELL_H: i32 = ConsoleSpec::PC.cell_h as i32;

/// The scene in console pixels.
fn scene_px() -> PxRect {
    px_rect(SCENE)
}

/// The backdrop `image` across the scene: its [`BACKDROP_SRC`] at
/// [`ZOOM`].
pub fn backdrop_sprite(image: trpg_content::ImageId) -> Sprite {
    Sprite::new(image, BACKDROP_SRC, scene_px(), Layer::Under)
}

/// A whole number of pixels for `v` (a bad number counts as 0).
fn px(v: f32) -> i32 {
    #[allow(clippy::cast_possible_truncation)]
    let whole = v.round() as i32;
    whole
}

/// `v` as an `i32` (pictures are small).
fn int(v: u32) -> i32 {
    i32::try_from(v).unwrap_or(i32::MAX)
}

/// A picture's size on the stage, in console pixels.
fn size_px(picture: &Battler) -> (i32, i32) {
    let (w, h) = picture.scaled(ZOOM);
    (int(w), int(h))
}

/// How far fighter `i`'s lunge takes it when it reaches its opponent, in
/// console pixels: for hand to hand, until the pictures overlap by
/// [`OVERLAP_PX`]; otherwise [`STEP_PX`].
pub fn reach_px(view: &StageView, i: usize) -> i32 {
    if !view.melee {
        return STEP_PX;
    }
    let width = |f: &FighterView| f.picture.as_ref().map_or(0, |p| size_px(p).0);
    let widths = width(&view.fighters[i]) + width(&view.fighters[1 - i]);
    let apart = MIDDLES[1] - MIDDLES[0];
    (apart - widths / 2 + OVERLAP_PX).max(STEP_PX)
}

/// How far `pose` moves a picture toward its opponent (negative: away)
/// and down, in console pixels, when a full lunge is `reach` pixels.
pub fn offset_px(pose: &Pose, reach: i32) -> (i32, i32) {
    offset_at(pose, reach, ZOOM_F)
}

/// [`offset_px`] on a stage drawing its pictures at `zoom`: the moves'
/// [`art`] distances times it.
pub fn offset_at(pose: &Pose, reach: i32, zoom: f32) -> (i32, i32) {
    #[allow(clippy::cast_precision_loss)] // a few hundred pixels
    let lunge = if pose.lunge >= 0.0 {
        pose.lunge * reach as f32
    } else {
        pose.lunge * art::WIND_UP * zoom
    };
    let toward = lunge - pose.dodge * art::DODGE * zoom - pose.shake * art::SHAKE * zoom;
    (px(toward), px(pose.fade * art::SINK * zoom))
}

/// Where fighter `i`'s picture is, if it has one: feet on the ground
/// line, moved by its pose.
pub fn fighter_dest(view: &StageView, i: usize) -> Option<PxRect> {
    let fighter = view.fighters.get(i)?;
    let (w, h) = size_px(fighter.picture.as_ref()?);
    let on_left = view.left == i;
    let (toward, down) = offset_px(&fighter.pose, reach_px(view, i));
    let scene = scene_px();
    let middle = MIDDLES[usize::from(!on_left)];
    let dx = if on_left { toward } else { -toward };
    Some(PxRect::new(
        scene.x + middle - w / 2 + dx,
        scene.y + FEET_Y - h + down,
        w,
        h,
    ))
}

/// Fighter `i`'s picture as a sprite, if it has one: at
/// [`fighter_dest`], turned toward its opponent.
pub fn fighter_sprite(view: &StageView, i: usize, white: Rgb) -> Option<Sprite> {
    let fighter = view.fighters.get(i)?;
    let picture = fighter.picture.as_ref()?;
    let on_left = view.left == i;
    let dest = fighter_dest(view, i)?;
    let scene = scene_px();
    let src = PxRect::new(0, 0, int(picture.size.width), int(picture.size.height));
    let mut sprite = Sprite::new(picture.image, src, dest, Layer::Under);
    sprite.clip = dest.intersect(&scene)?;
    // The left fighter looks right, the right one left.
    sprite.flip_x = (picture.faces == Facing::Right) != on_left;
    sprite.opacity = dim_opacity(fighter.pose.fade);
    if fighter.pose.flash {
        sprite.paint = Paint::Solid(white);
    }
    Some(sprite)
}

/// The row of the result over fighter `i`: the one above its picture's
/// top (never above the scene's second row).
pub fn result_row(view: &StageView, i: usize) -> i32 {
    let height = view.fighters[i]
        .picture
        .as_ref()
        .map_or(0, |p| size_px(p).1);
    SCENE.y + ((FEET_Y - height) / CELL_H - 1).max(1)
}

/// `text` in a label `w` cells wide at most, centred on console pixel
/// column `middle` (from the scene's left edge), kept inside the scene.
fn label(buf: &mut GlyphBuffer, middle: i32, y: i32, text: &str, fg: Rgb, bg: Rgb) {
    let width = usize::try_from(SCENE.w - 2).unwrap_or(0);
    let cut: String = clip(text, width, buf.widths());
    let w = buf.text_cells(&cut) + 2;
    let x = (SCENE.x + middle / CELL_W - w / 2).clamp(SCENE.x, SCENE.x + SCENE.w - w);
    buf.fill_rect(Rect::new(x, y, w, 1), Cell::new(' ', fg, bg));
    buf.print(x + 1, y, &cut, fg, bg);
}

/// The plate of the fighter in `slot` (0 left, 1 right): its name (lit
/// when it is about to strike), HP with a bar, and its numbers.
fn plate(ctx: &Ctx, buf: &mut GlyphBuffer, slot: i32, fighter: &FighterView) {
    let c = |u| ctx.palette.get(u);
    let words = ctx.words();
    let (bg, dim) = (c(UiColor::PanelBg), c(UiColor::TextDim));
    let color = c(faction_color(fighter.faction));
    let rect = Rect::new(
        STAGE.x + slot * PLATE.0,
        SCENE.y + SCENE.h,
        PLATE.0,
        PLATE.1,
    );
    buf.draw_box(rect, BoxStyle::Single, color, bg);
    let (x, y) = (rect.x + 2, rect.y + 1);
    let inner = usize::try_from(rect.w - 4).unwrap_or(0);
    let widths = buf.widths().clone();
    let cut = |text: &str| -> String { clip(text, inner, &widths) };
    let (fg, name_bg) = if fighter.lit {
        (bg, color)
    } else {
        (color, bg)
    };
    // check-text: not a data name (the view's own)
    buf.print(x, y, &cut(&fighter.name), fg, name_bg);
    let hp = format!("{} {:>2}", stat_name(words, StatKind::Hp), fighter.hp);
    buf.print(x, y + 1, &hp, c(UiColor::Text), bg);
    let bar = Rect::new(x + 6, y + 1, BAR_CELLS, 1);
    if !frames::gauge::hp_gauge(ctx, buf, bar, (fighter.hp, fighter.max), bg) {
        paint_hp_bar(buf, &ctx.palette, bar, (fighter.hp, fighter.max), bg);
    }
    buf.print(
        x + 7 + BAR_CELLS,
        y + 1,
        &format!("/{}", fighter.max),
        dim,
        bg,
    );
    let numbers = match fighter.numbers {
        Some(n) => {
            let key = if n.heals {
                "battle.forecast.strike_heal"
            } else {
                "battle.forecast.strike"
            };
            format!(
                "{}  {} {}  {} {}",
                ctx.text_with(key, &[("n", &n.damage)]),
                words.text("battle.forecast.hit"),
                n.hit,
                words.text("battle.forecast.crit"),
                n.crit,
            )
        }
        None => words.text("battle.forecast.no_counter").to_owned(),
    };
    buf.print(x, y + 3, &cut(&numbers), dim, bg);
}

/// Paints `view` over the map and the side panel.
pub fn paint(ctx: &Ctx, view: &StageView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (bg, white) = (c(UiColor::PanelBg), c(UiColor::White));
    buf.fill_rect(STAGE, Cell::new(' ', c(UiColor::Text), bg));
    let scene = scene_px();
    if let Some(backdrop) = view.backdrop {
        let paint = if view.shade.is_plain() {
            Paint::Image
        } else {
            Paint::Shaded(view.shade)
        };
        buf.add_sprite(backdrop_sprite(backdrop).painted(paint));
    }
    // The striker last: in front of its target when they meet.
    let behind = view.striker.map_or(0, |s| 1 - s);
    for i in [behind, 1 - behind] {
        if let Some(sprite) = fighter_sprite(view, i, white) {
            buf.add_sprite(sprite);
        }
    }
    bursts::paint(ctx, view, buf, bg);
    if let Some(backdrop) = view.backdrop.filter(|_| view.veil) {
        let mut veil = backdrop_sprite(backdrop).painted(Paint::Solid(white));
        veil.opacity = VEIL_OPACITY;
        buf.add_sprite(veil);
    }
    let highlight = c(UiColor::TextHighlight);
    if let Some(name) = &view.banner {
        label(buf, scene.w / 2, SCENE.y, name, highlight, bg);
    }
    if let Some((on, text)) = &view.result {
        let slot = usize::from(view.left != *on);
        label(
            buf,
            MIDDLES[slot],
            result_row(view, *on),
            text,
            highlight,
            bg,
        );
    }
    plate(ctx, buf, 0, &view.fighters[view.left]);
    plate(ctx, buf, 1, &view.fighters[1 - view.left]);
}

pub mod bursts;

#[cfg(test)]
mod tests;
