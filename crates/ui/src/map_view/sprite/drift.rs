// engine-friction: 1316 (the kit's MapScene has no slot for a look of the game's own over the whole map, so the battle's view carries the effects beside its scene)
//! The effects drifting over the battle map, on the sprite skin (tickets
//! 1316, 1550, `docs/design/look-and-feel.md`, *Moving tiles and
//! effects*): each of the battle's [`Effect`]s, a loop whose every frame
//! tiles seamlessly, laid over the whole map from its top-left corner (so
//! it moves with the map as the view scrolls) at the frame and shift
//! [`Effect::placed`] gives for its seed and the scene's clock.
//! The game draws none of a drawn effect's pixels (ADR-0038): each copy of
//! the frame is a sprite item of the effect's sheet. The one effect it
//! makes itself, the cloud shadows, has no sheet: its frame is a picture
//! the skin paints (`drift/made.rs`, ADR-0147), tiled the same way.
//!
//! **Draw order.** Over the ground and the units, under the cursor, the
//! threat arrows and the edge arrows, and under everything a screen draws
//! over the map (menus, the panel): the kit's `paint_over` step, the
//! battle's effects in its file's order, bottom first. Shade the player
//! keeps off the units ([`Drift::under_units`]) is instead the last thing
//! under them, the kit's `paint_under` step: over the ground, its ranges'
//! washes and the trees, under the path, the units and their marks.
//!
//! Like the moving tiles ([`super::moving`]), it plays at the `Full` tier
//! only (`ctx.platform.graphics`: the Playdate is `Reduced`, where an
//! effect shows nothing) and holds its frame at time 0 while idle motion
//! is off. It is in the map's light, unless it makes its own (fireflies).

use crate::prelude::*;

use shuyi_ui::frame::painted::{PaintedId, PaintedSprite};
use trpg_content::effect::Effect;
use trpg_content::lighting::Light;
use trpg_content::motion::{Drawn, Show};
use trpg_core::{Grid, Pos, TerrainId};

use crate::glyph_buffer::{GlyphBuffer, Layer, Paint, PxRect, Rect, Sprite};
use crate::map_view::grid::Grid as TileGrid;
use crate::map_view::scene::MapScene;
use crate::screen::{Ctx, IdleMotion};
use crate::settings::CloudShade;
use trpg_content::ImageId;

use super::{side, src_rect};

mod made;

/// What each copy of an effect's frame is drawn from.
#[derive(Clone, Copy)]
enum Frame {
    /// A cell of the effect's sheet, coloured as the paint says.
    Sheet(ImageId, PxRect, Paint),
    /// The picture the skin made of the frame, and the part that is it.
    Made(PaintedId, PxRect),
}

/// One effect a battle map shows drifting over it: plain data for the
/// screen's view, beside its scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drift {
    /// The effect's id, in the content's [`Effects`](trpg_content::Effects).
    pub effect: String,
    /// Where in its loop the map starts and how far its tiling is shifted
    /// ([`Effect::placed`]): the battle's and the effect's own.
    pub seed: u64,
    /// Whether it lies on the ground only, under the units: shade (an
    /// effect marked `ground`) while the player's setting keeps it off
    /// them (ticket 1550).
    pub under_units: bool,
}

impl Drift {
    /// The effects battle `battle` names in `ctx`'s content, bottom first,
    /// each with its own seed ([`seed_of`]); shade under the units when
    /// the player's settings keep it off them.
    pub fn of_battle(ctx: &Ctx, battle: &str) -> Vec<Self> {
        let effects = &ctx.game.content.effects;
        let off_units = ctx.settings().game.cloud_shade == CloudShade::GroundOnly;
        let named = effects.battles.get(battle).into_iter().flatten();
        let drifts = named.map(|id| Self {
            effect: id.clone(),
            seed: seed_of(battle, id),
            under_units: off_units && effects.effects.get(id).is_some_and(|e| e.ground),
        });
        drifts.collect()
    }
}

/// A battle's seed for one of its effects: the FNV-1a hash of the battle's
/// id, a `/` and the effect's, so a battle shows each effect the same way
/// every time it is played and two effects on one map don't line up.
pub fn seed_of(battle: &str, effect: &str) -> u64 {
    let bytes = battle.bytes().chain(*b"/").chain(effect.bytes());
    bytes.fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Paints `drift` over `scene` in `grid`, a part of the map whose terrain
/// is `map` (`None`: the scene is the map), with `ctx`'s tier, idle motion
/// and lights: on the layer under the units' pictures when it is
/// [`under_units`](Drift::under_units), over them otherwise. Nothing for an
/// effect the content hasn't or whose picture this build lacks; an effect
/// the game makes (`drift/made.rs`) needs none.
pub fn paint(
    ctx: &Ctx,
    drift: &Drift,
    scene: &MapScene,
    grid: &TileGrid,
    map: Option<&Grid<TerrainId>>,
    buf: &mut GlyphBuffer,
) {
    let Some(effect) = ctx.game.content.effects.effects.get(&drift.effect) else {
        return;
    };
    let t_ms = match effect.motion.drawn(ctx.platform.graphics) {
        Drawn::Still(Show::Nothing) => return,
        Drawn::Still(Show::FirstFrame) => 0,
        Drawn::Moving => match ctx.idle_motion {
            IdleMotion::On => scene.clock_ms,
            IdleMotion::Off => 0,
        },
    };
    let Some(shown) = shown(scene, grid, map) else {
        return;
    };
    let placed = effect.placed(drift.seed, t_ms);
    let light = light_of(ctx, effect, scene);
    let frame = match (&effect.clouds, effect.image) {
        (Some(clouds), _) => {
            let (r, g, b) = clouds.ink;
            let ink = light.map_or([r, g, b], |light| light.apply([r, g, b]));
            match made::picture(ctx, drift, (effect, clouds), (placed.frame, ink), buf) {
                Some((id, src)) => Frame::Made(id, src),
                None => return,
            }
        }
        (None, Some(image)) => Frame::Sheet(
            image,
            src_rect(effect.frame_rect(placed.frame)),
            light.map_or(Paint::Image, Paint::Shaded),
        ),
        (None, None) => return,
    };
    let layer = if drift.under_units {
        Layer::Under
    } else {
        Layer::Over
    };
    let (w, h) = (side(effect.frame_px.0), side(effect.frame_px.1));
    let (fw, fh) = (w * grid.zoom(), h * grid.zoom());
    // The map's top-left corner, the tiling shifted up and left from it.
    let (cx, cy) = grid.tile_px(Pos::new(0, 0));
    let x0 = cx - side(placed.shift.0) * grid.zoom();
    let y0 = cy - side(placed.shift.1) * grid.zoom();
    let top = shown.y - (shown.y - y0).rem_euclid(fh);
    let left = shown.x - (shown.x - x0).rem_euclid(fw);
    for y in (top..shown.y + shown.h).step_by(step(fh)) {
        for x in (left..shown.x + shown.w).step_by(step(fw)) {
            let dest = Rect::new(x, y, fw, fh);
            let Some(clip) = dest.intersect(&shown) else {
                continue;
            };
            match frame {
                Frame::Sheet(image, src, paint) => {
                    let mut sprite = Sprite::new(image, src, dest, layer);
                    sprite.clip = clip;
                    sprite.paint = paint;
                    buf.add_sprite(sprite);
                }
                Frame::Made(id, src) => {
                    let mut painted = PaintedSprite::new(id, src, dest, layer);
                    painted.clip = clip;
                    buf.add_painted(painted);
                }
            }
        }
    }
}

/// A frame's side in pixels as a step of a range: at least 1.
fn step(px: i32) -> usize {
    usize::try_from(px).unwrap_or(1).max(1)
}

/// The pixels the effect covers: the drawn tiles that are on the map.
fn shown(scene: &MapScene, grid: &TileGrid, map: Option<&Grid<TerrainId>>) -> Option<PxRect> {
    let view = grid.bounds();
    let (w, h) = match map {
        Some(map) => (i32::from(map.width()), i32::from(map.height())),
        // The scene is the map: its own tiles.
        None => scene.size,
    };
    let origin = match map {
        Some(_) => Pos::new(0, 0),
        None => scene.origin,
    };
    let (x, y) = grid.tile_px(origin);
    let (tw, th) = grid.tile;
    view.intersect(&Rect::new(x, y, tw * w, th * h))
}

/// The light the effect's pixels are coloured in: the scene's, or none
/// when that changes nothing or the effect makes its own.
fn light_of(ctx: &Ctx, effect: &Effect, scene: &MapScene) -> Option<Light> {
    let light = ctx.game.content.lighting.get(&scene.look.light);
    light.filter(|light| !effect.glows && !light.is_plain())
}

#[cfg(test)]
mod tests;
