//! The HP gauge in the picture look (ticket 1382;
//! `docs/design/look-and-feel.md`, *Windows (the picture look)*, question
//! 4): Pixel Quest's bar made symmetric, stretched between its caps over
//! the cells the glyph bar takes, its slot filled to the HP left, green
//! above half, gold down to a quarter, red at a quarter or less. The side
//! panel, unit info, the forecast, the fight box and the fight's stage
//! draw it in place of their bar of cells; in the glyph look, without the
//! pictures or on the `minimal` tier they keep the cells (ADR-0131).

use crate::prelude::*;

use shuyi_ui::GraphicsTier;
use trpg_content::frames::Gauge;
use trpg_core::StatValue;

use super::{pictures, px};
use crate::color::Rgb;
use crate::glyph_buffer::{Cell, GlyphBuffer, Layer, PxRect, Rect, Sprite};
use crate::screen::Ctx;

/// How see-through the HP a forecast's fight would take is drawn while it
/// blinks shaded (the glyph bar's `▒`), of 255.
pub const LOST_OPACITY: u8 = 110;

/// Which fill a gauge shows: the HP left's band.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    /// Above half the HP: green.
    High = 0,
    /// Half or less, above a quarter: gold.
    Mid = 1,
    /// A quarter or less: red.
    Low = 2,
}

/// The band of `hp` of `max` (*the agent's starting rule, tunable*): green
/// above half, gold down to a quarter, red at a quarter or less (and with
/// no HP, or a `max` of 0).
pub fn band(hp: StatValue, max: StatValue) -> Band {
    let (hp, max) = (i64::from(hp), i64::from(max));
    if max > 0 && 2 * hp > max {
        Band::High
    } else if max > 0 && 4 * hp > max {
        Band::Mid
    } else {
        Band::Low
    }
}

/// How many of a `slot`-pixel slot `hp` of `max` fills: rounded half up,
/// at least one pixel while any HP is left, none with none (HP clamped to
/// `0..=max`; none for a `max` of 0).
pub fn fill_px(hp: StatValue, max: StatValue, slot: i32) -> i32 {
    if max <= 0 || slot <= 0 {
        return 0;
    }
    let (hp, max, slot) = (i64::from(hp.clamp(0, max)), i64::from(max), i64::from(slot));
    let px = ((2 * slot * hp + max) / (2 * max)).max(i64::from(hp > 0));
    i32::try_from(px).unwrap_or(0)
}

/// The gauge, when the windows wear pictures, this build has it and the
/// tier draws more than the glyph bars.
pub fn gauge(ctx: &Ctx) -> Option<Gauge> {
    let shown = pictures(ctx) && ctx.platform.graphics != GraphicsTier::Minimal;
    shown.then_some(ctx.game.content.frames.gauge).flatten()
}

/// The gauge's picture over the console pixels `at` (a row of cells):
/// as wide, its height its picture's, centred on the row.
fn dest(gauge: &Gauge, at: PxRect) -> PxRect {
    let h = i32::try_from(gauge.slice.picture.rect.h).unwrap_or(at.h);
    Rect::new(at.x, at.y + (at.h - h) / 2, at.w, h)
}

/// The slot of the gauge drawn over `dest`, in console pixels.
fn slot(gauge: &Gauge, dest: PxRect) -> PxRect {
    let side = |v: u32| i32::try_from(v).unwrap_or(0);
    let s = gauge.slot;
    Rect::new(
        dest.x + side(s.left),
        dest.y + side(s.top),
        dest.w - side(s.left) - side(s.right),
        dest.h - side(s.top) - side(s.bottom),
    )
}

/// A fill of `band`'s colour over the first `w` pixels of `slot` from
/// pixel `from`.
fn fill(gauge: &Gauge, slot: PxRect, (from, w): (i32, i32), band: Band) -> Option<Sprite> {
    let picture = gauge.fills[band as usize];
    let at = Rect::new(slot.x + from, slot.y, w, slot.h);
    (w > 0).then(|| Sprite::new(picture.image, picture.rect.into(), at, Layer::Under))
}

/// Draws the gauge over the cells `rect` (cleared to `bg`), showing `hp`
/// of `max`. Returns whether it did; otherwise the caller draws its bar of
/// cells.
pub fn hp_gauge(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    rect: Rect,
    (hp, max): (StatValue, StatValue),
    bg: Rgb,
) -> bool {
    hp_change(ctx, buf, rect, (hp, hp, max), (false, bg))
}

/// [`hp_gauge`] for the forecast (ticket 0480): `after` HP filled in its
/// band, the HP the fight would take (`now - after`) in `now`'s band, or
/// see-through red while `shaded` ([`LOST_OPACITY`]).
pub fn hp_change(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    rect: Rect,
    (now, after, max): (StatValue, StatValue, StatValue),
    (shaded, bg): (bool, Rgb),
) -> bool {
    let Some(gauge) = gauge(ctx) else {
        return false;
    };
    buf.fill_rect(rect, Cell::new(' ', bg, bg));
    let Some(at) = px(buf, rect) else {
        return true;
    };
    let dest = dest(&gauge, at);
    buf.nine_slice(&gauge.slice, dest, Layer::Under);
    for sprite in fills(&gauge, dest, (now, after, max), shaded) {
        buf.add_sprite(sprite);
    }
    true
}

/// The fills of a gauge over `dest` showing `after` of `max` HP kept and
/// `now - after` about to go ([`hp_change`]).
fn fills(
    gauge: &Gauge,
    dest: PxRect,
    (now, after, max): (StatValue, StatValue, StatValue),
    shaded: bool,
) -> Vec<Sprite> {
    let slot = slot(gauge, dest);
    let kept = fill_px(after, max, slot.w);
    let all = fill_px(now.max(after), max, slot.w);
    let (lost_band, kept_band) = if shaded {
        (Band::Low, band(after, max))
    } else {
        (band(now, max), band(now, max))
    };
    let lost = fill(gauge, slot, (kept, all - kept), lost_band).map(|mut s| {
        s.opacity = if shaded { LOST_OPACITY } else { u8::MAX };
        s
    });
    [fill(gauge, slot, (0, kept), kept_band), lost]
        .into_iter()
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use shuyi_assets::image::{ImageId, ImageInfo, ImageRect, ImageTable, Picture};
    use trpg_content::frames::{Borders, NineSlice};

    use super::*;

    #[test]
    fn the_band_is_green_above_half_gold_to_a_quarter_red_below() {
        use Band::{High, Low, Mid};
        let bands: Vec<Band> = [40, 21, 20, 11, 10, 1, 0].map(|hp| band(hp, 40)).into();
        assert_eq!(bands, [High, High, Mid, Mid, Low, Low, Low]);
        assert_eq!(band(5, 0), Low);
    }

    #[test]
    fn the_fill_at_0_1_a_quarter_half_and_full() {
        // A 48-pixel slot (a 10-cell gauge) of 40 HP.
        let widths = [0, 1, 10, 20, 40].map(|hp| fill_px(hp, 40, 48));
        assert_eq!(widths, [0, 1, 12, 24, 48]);
        // One HP of 99 is still a pixel; past the ends it is clamped.
        assert_eq!(fill_px(1, 99, 48), 1);
        assert_eq!(fill_px(60, 40, 48), 48);
        assert_eq!(fill_px(-3, 40, 48), 0);
        assert_eq!(fill_px(5, 0, 48), 0);
        assert_eq!(fill_px(5, 10, 0), 0);
    }

    const NAMES: [&str; 4] = ["gauge", "green", "gold", "red"];

    /// The picture called `name` of [`NAMES`].
    fn id(name: &str) -> ImageId {
        let table = ImageTable::new(NAMES.map(|n| (n, ImageInfo::new(1, 1))).into());
        table.id(name).unwrap()
    }

    fn gauge() -> Gauge {
        let pic = |name: &str, w, h| Picture {
            image: id(name),
            rect: ImageRect { x: 0, y: 0, w, h },
        };
        Gauge {
            slice: NineSlice::new(
                pic("gauge", 142, 26),
                Borders {
                    left: 35,
                    top: 0,
                    right: 35,
                    bottom: 0,
                },
            ),
            slot: Borders {
                left: 16,
                top: 11,
                right: 16,
                bottom: 11,
            },
            fills: [pic("green", 1, 4), pic("gold", 1, 4), pic("red", 1, 4)],
        }
    }

    #[test]
    fn the_gauge_sits_on_its_row_and_the_fill_in_its_slot() {
        let g = gauge();
        // Ten cells of a row at (8, 2): 80 × 16 console pixels.
        let at = Rect::new(64, 32, 80, 16);
        let d = dest(&g, at);
        assert_eq!(d, Rect::new(64, 27, 80, 26));
        assert_eq!(slot(&g, d), Rect::new(80, 38, 48, 4));
        // Full HP: one green fill over the whole slot.
        let full = fills(&g, d, (40, 40, 40), false);
        assert_eq!(full.len(), 1);
        assert_eq!(full[0].dest, Rect::new(80, 38, 48, 4));
        assert_eq!(full[0].image, id("green"));
        // A quarter: red, 12 pixels; none at 0.
        let low = fills(&g, d, (10, 10, 40), false);
        assert_eq!((low[0].dest.w, low[0].image), (12, id("red")));
        assert!(
            fills(&g, d, (0, 0, 40), false).is_empty(),
            "no fill at 0 HP"
        );
    }

    #[test]
    fn the_forecast_shows_what_the_fight_would_take() {
        let g = gauge();
        let d = dest(&g, Rect::new(0, 16, 80, 16));
        // 30 of 40 down to 10: kept 12 px red, 24 px about to go.
        let shaded = fills(&g, d, (30, 10, 40), true);
        assert_eq!(shaded.len(), 2);
        assert_eq!((shaded[0].dest.w, shaded[0].image), (12, id("red")));
        assert_eq!(
            (shaded[1].dest.x - shaded[0].dest.x, shaded[1].dest.w),
            (12, 24)
        );
        assert_eq!(shaded[1].opacity, LOST_OPACITY);
        // Between blinks: all of it in the band of the HP now, solid.
        let solid = fills(&g, d, (30, 10, 40), false);
        assert!(
            solid
                .iter()
                .all(|s| s.image == id("green") && s.opacity == u8::MAX)
        );
    }
}
