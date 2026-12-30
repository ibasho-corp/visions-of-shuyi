//! The glyph look of the attack forecast (`look-and-feel.md` → *Attack
//! forecast*): a double box over the side panel, its title in the top
//! border; the two sides in columns (name in the faction colour, the
//! weapon and its uses, `HP 19 → 6` over a bar blinking what would be
//! lost, ticket 0480); the strikes numbered in the middle,
//! the attacker's on the left and the target's on the right, `!` after an
//! effective one, a skull on the kill and the strikes after it dimmed;
//! then the totals, a row per unit an art strikes (`Hound  Hit 82  11 →
//! 4`, the name in its faction colour) and the notes. When left and right
//! swap the weapon, a `◂▸` mark before the attacker's and `Left/Right
//! weapon` in the bottom border (Nick, 0463).

use crate::prelude::*;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;
use shuyi_ui::text::StyledText;
use trpg_content::ImageTable;
use trpg_content::image::KILL_MARK_PATH;
use trpg_core::{Side, StatValue};

use super::{TEXT_X, print_clipped};
use crate::color::{Rgb, UiColor};
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::frames;
use crate::glyph_buffer::{
    BoxStyle, Cell, GlyphBuffer, Layer, Overlay, Paint, PanelLook, PxRect, Rect, Sprite,
};
use crate::screen::{Ctx, loop_clock_s};
use crate::screens::battle::layout::{SIDE_PANEL, side_panel, side_panel_down};
use crate::screens::battle::units::{faction_color, lit_fill, meter_cells};
use crate::screens::battle::view::{
    ForecastSideView, ForecastView, LeftView, SkillLineView, StruckView,
};
use crate::screens::playdate::cut;

/// Left column (the attacker).
pub const LEFT_X: i32 = TEXT_X;

/// Right column (the target).
pub const RIGHT_X: i32 = SIDE_PANEL.x + 16;

/// Widest text in a column.
pub const COLUMN_W: usize = 13;

/// Row of the chosen art's or combat active's name (`Keen Edge`), under
/// the title (0412).
pub const SKILL_ROW: i32 = SIDE_PANEL.y + 1;

/// Widest text of the skill line, inside the panel's border.
const SKILL_W: usize = 26;

/// Row of the names; the weapons and their uses follow.
pub const NAME_ROW: i32 = SIDE_PANEL.y + 2;

/// Row of the weapons and their uses (`Iron Sword 20`).
pub const WEAPON_ROW: i32 = NAME_ROW + 1;

/// Row under the weapons: the uses an art spends (`20 → 16`) or
/// `(broken)`, when a side has either. The rows from the HP line down then
/// move down one ([`shift`]).
pub const UNDER_ROW: i32 = WEAPON_ROW + 1;

/// Row of the HP line (`HP 19 → 6`) without a row under the weapons (so
/// the row under them, when there is none); the bar, hit and crit follow.
pub const HP_ROW: i32 = UNDER_ROW;

/// Row of the line above the strikes, a blank row under the crit.
pub const RULE_ROW: i32 = HP_ROW + 5;

/// Row of the first strike.
pub const STRIKE_ROW: i32 = RULE_ROW + 1;

/// Length of each side's HP bar, in cells, on its own row (0480).
pub const HP_BAR_CELLS: i32 = 12;

/// How long the HP that would be lost is shown shaded, then full, in
/// seconds (0480, *tunable*).
pub const LOST_BLINK_S: f64 = 0.5;

/// Whether the HP a forecast's bar would lose is shaded at clock time
/// `clock_s` (else it is full, as now): shaded for the first
/// [`LOST_BLINK_S`], full for the next, and so on.
pub fn lost_shaded(clock_s: f64) -> bool {
    if !clock_s.is_finite() {
        return true;
    }
    // Whole halves of the blink so far (no `rem_euclid` without std, for
    // the Playdate's build); the clock only goes forward from 0.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let halves = (clock_s.max(0.0) / LOST_BLINK_S) as u64;
    halves.is_multiple_of(2)
}

/// The two sides, in the view's order.
pub const SIDES: [Side; 2] = [Side::Attacker, Side::Defender];

/// How many rows the forecast's rows from the HP line down move down: one
/// when a side shows a row under its weapon (an art's cost, `(broken)`).
pub fn shift(view: &ForecastView) -> i32 {
    let mut sides = view.sides.iter().zip(SIDES);
    i32::from(sides.any(|(s, by)| under(view, s, by).is_some()))
}

/// What the row under a side's weapon shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Under<'a> {
    /// The uses an art spends, before and after (the attacker's).
    Spends(u32, u32),
    /// The weapon is broken: what that is called.
    Broken(&'a str),
}

/// The row under `side`'s weapon (`by` says which side it is), if any:
/// the attacker's art's cost first, else `(broken)`.
pub fn under<'a>(
    view: &'a ForecastView,
    side: &'a ForecastSideView,
    by: Side,
) -> Option<Under<'a>> {
    let spends = view.skill.as_ref().and_then(|s| s.durability);
    match (by, spends, &side.left) {
        (Side::Attacker, Some((from, to)), _) => Some(Under::Spends(from, to)),
        (_, _, Some(LeftView::Broken(broken))) => Some(Under::Broken(broken)),
        _ => None,
    }
}

/// The uses shown after `side`'s weapon (`20`): none when the row under it
/// shows them or the weapon is broken.
pub fn uses_after_name(view: &ForecastView, side: &ForecastSideView, by: Side) -> Option<u32> {
    match (&side.left, under(view, side, by)) {
        (Some(LeftView::Count { left, .. }), None) => Some(*left),
        _ => None,
    }
}

/// Column of the strike numbers, between the two sides.
pub const NUMBER_X: i32 = SIDE_PANEL.x + 14;

/// Pixel row of the kill mark's top inside its cell: as the skull always
/// sat, 4 down in the PC's 16-pixel cell.
const KILL_MARK_TOP: i32 = 4;

/// The kill mark, a skull ([`KILL_MARK_PATH`]), in the cell at `(x, y)`
/// as a silhouette in `color`, at its picture's own size: none if `images`
/// has no such picture.
pub fn kill_mark(images: &ImageTable, x: i32, y: i32, color: Rgb) -> Option<Sprite> {
    let id = images.id(KILL_MARK_PATH)?;
    let info = images.info(id)?;
    let (w, h) = (
        i32::try_from(info.width).ok()?,
        i32::try_from(info.height).ok()?,
    );
    let (cw, ch) = ConsoleSpec::PC.cell_px();
    let dest = PxRect::new(x * cw, y * ch + KILL_MARK_TOP, w, h);
    let mut sprite = Sprite::new(id, PxRect::new(0, 0, w, h), dest, Layer::Over);
    sprite.paint = Paint::Solid(color);
    Some(sprite)
}

/// Widths of the rows of each triangle of the swap mark, top to bottom,
/// in pixels.
const SWAP_ROWS: [i32; 5] = [1, 2, 3, 2, 1];

/// Where the swap mark's right triangle starts inside its cell, in pixels
/// (the left one ends a pixel before it).
const SWAP_GAP_X: i32 = 4;

/// The swap mark drawn in the cell at `(x, y)` in `color`: a small `◂▸`
/// pair, in the cell before the attacker's weapon, when left and right
/// swap it (Nick, 0463). One overlay per row of each triangle.
pub fn swap_arrows(x: i32, y: i32, color: Rgb) -> Vec<Overlay> {
    let (cw, ch) = ConsoleSpec::PC.cell_px();
    let height = i32::try_from(SWAP_ROWS.len()).unwrap_or(0);
    let top = y * ch + (ch - height) / 2;
    let mut runs = Vec::new();
    for (dy, w) in (0..).zip(SWAP_ROWS) {
        let left = Rect::new(x * cw + SWAP_GAP_X - 1 - w, top + dy, w, 1);
        let right = Rect::new(x * cw + SWAP_GAP_X, top + dy, w, 1);
        runs.extend([left, right].map(|r| Overlay::new(r, color, Layer::Over)));
    }
    runs
}

/// How far the forecast's rows move down from the consts' (the glyph
/// look's): as far as the side panel does in `ctx`'s window look
/// ([`side_panel`], ticket 1460).
fn down(ctx: &Ctx) -> i32 {
    side_panel_down(ctx)
}

/// The forecast's bottom border row, where the side panel's is.
fn bottom_row(ctx: &Ctx) -> i32 {
    let panel = side_panel(ctx);
    panel.y + panel.h - 1
}

/// Paints the forecast `view` over the side panel.
pub fn paint(ctx: &Ctx, view: &ForecastView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder));
    let panel = side_panel(ctx);
    buf.panel(panel, &frames::framed(ctx, frames::PANEL, look), None);
    let top = Rect::new(panel.x, panel.y, panel.w, 1);
    frames::centred_title(ctx, buf, top, &view.title, c(UiColor::TextHighlight));
    for ((side, by), x) in view.sides.iter().zip(SIDES).zip([LEFT_X, RIGHT_X]) {
        paint_side(ctx, view, (side, by), x, buf);
    }
    if let Some(swap) = &view.swap {
        let hi = c(UiColor::TextHighlight);
        for o in swap_arrows(LEFT_X - 1, WEAPON_ROW + down(ctx), hi) {
            buf.add_overlay(o);
        }
        let bottom = Rect::new(panel.x, bottom_row(ctx), panel.w, 1);
        let mut line = StyledText::from(" ");
        line.append(swap).push_plain(" ");
        let w = i32::try_from(line.width(buf.widths())).unwrap_or(0);
        let x = bottom.x + (bottom.w - w) / 2;
        // On the panel as it is: the cells keep its background.
        let colors = |role| ctx.palette.text_colors(role, hi);
        buf.print_styled(x, bottom.y, &line, colors);
    }
    if let Some(skill) = &view.skill {
        paint_skill(ctx, skill, buf);
    }
    let total_row = paint_strikes(ctx, view, buf);
    let rows = i32::try_from(view.struck.len()).unwrap_or(0);
    for (y, row) in (total_row + 2..).zip(&view.struck) {
        paint_struck(ctx, view, row, y, buf);
    }
    let gap = i32::from(rows > 0);
    paint_notes(ctx, &view.notes, total_row + 2 + rows + gap, buf);
}

/// The name `side`'s weapon shows on a line of `column` cells with `uses`
/// after it (ticket 0498): its name if that fits, else its short name if
/// that fits (`Stl Sword 25`), else the shorter of the two cut with `…`
/// (the Playdate's `Stl Sw… 25`).
pub fn weapon_name(
    side: &ForecastSideView,
    uses: Option<u32>,
    column: usize,
    widths: &CellWidths,
) -> String {
    let taken = uses.map_or(0, |u| u.to_string().len() + 1);
    let room = column.saturating_sub(taken);
    if text_width(&side.weapon, widths) <= room {
        return side.weapon.clone();
    }
    // `cut` leaves a short name that fits as it is.
    cut(side.short.as_deref().unwrap_or(&side.weapon), room, widths)
}

/// `side`'s weapon at `(x, y)`, dimmed, and its uses after it (`Iron
/// Sword 20`), named as [`weapon_name`] says.
fn paint_weapon(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    side: &ForecastSideView,
    uses: Option<u32>,
) {
    let c = |u| ctx.palette.get(u);
    let shown = weapon_name(side, uses, COLUMN_W, buf.widths());
    print_clipped(buf, (x, y), COLUMN_W, &shown, c(UiColor::TextDim));
    if let Some(uses) = uses {
        let uses = uses.to_string();
        let at = x + buf.text_cells(&shown) + 1;
        print_clipped(buf, (at, y), uses.len(), &uses, c(UiColor::Text));
    }
}

/// `before → after` from `(x, y)`: `before` in the text colour, the arrow
/// dimmed, `after` in `after_fg`.
fn paint_change(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    (before, after): (&str, &str),
    after_fg: Rgb,
) {
    let c = |u| ctx.palette.get(u);
    let arrow = x + buf.text_cells(before) + 1;
    print_clipped(buf, (x, y), 3, before, c(UiColor::Text));
    print_clipped(buf, (arrow, y), 1, "→", c(UiColor::TextDim));
    print_clipped(buf, (arrow + 2, y), 3, after, after_fg);
}

/// Widest name in a row of the units an art strikes.
const STRUCK_NAME_W: usize = 9;

/// A row of a unit an art strikes, at row `y`: its name, the hit and its
/// HP before and after a hit (`Hound  Hit 82  11 → 4`), `!` after an
/// effective strike.
fn paint_struck(ctx: &Ctx, view: &ForecastView, row: &StruckView, y: i32, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (text, dim) = (c(UiColor::Text), c(UiColor::TextDim));
    let name_fg = c(faction_color(row.faction));
    // check-text: not a data name (the view's own)
    print_clipped(buf, (LEFT_X, y), STRUCK_NAME_W, &row.name, name_fg);
    print_clipped(buf, (LEFT_X + 10, y), 3, &view.hit_name, dim);
    print_clipped(buf, (LEFT_X + 13, y), 4, &format!("{:>4}", row.hit), text);
    let (before, after) = row.hp;
    let hp = format!("{before:>2} → {after}");
    print_clipped(buf, (LEFT_X + 19, y), 7, &hp, text);
    if row.effective {
        print_clipped(buf, (LEFT_X + 17, y), 1, "!", c(UiColor::TextHighlight));
    }
}

/// The notes, one per row from `row`, stopping above the bottom border.
fn paint_notes(ctx: &Ctx, notes: &[String], row: i32, buf: &mut GlyphBuffer) {
    let bottom = bottom_row(ctx);
    let fg = ctx.palette.get(UiColor::Effect);
    for (y, note) in (row..bottom).zip(notes) {
        print_clipped(buf, (LEFT_X, y), SKILL_W, note, fg);
    }
}

/// The art's or combat active's line: `Guard Break` (the uses it spends
/// show under the weapon, 0480).
fn paint_skill(ctx: &Ctx, skill: &SkillLineView, buf: &mut GlyphBuffer) {
    let fg = ctx.palette.get(UiColor::TextHighlight);
    let row = SKILL_ROW + down(ctx);
    // check-text: not a data name (the view's own)
    print_clipped(buf, (LEFT_X, row), SKILL_W, &skill.name, fg);
}

/// One side's block at column `x`: name, weapon and its uses, the row
/// under the weapon (an art's cost, `(broken)`), `HP 19 → 6` over its
/// bar, hit, crit.
fn paint_side(
    ctx: &Ctx,
    view: &ForecastView,
    (side, by): (&ForecastSideView, Side),
    x: i32,
    buf: &mut GlyphBuffer,
) {
    let c = |u| ctx.palette.get(u);
    let (text, dim) = (c(UiColor::Text), c(UiColor::TextDim));
    let name_fg = c(faction_color(side.faction));
    let dy = down(ctx);
    // check-text: not a data name (the view's own)
    print_clipped(buf, (x, NAME_ROW + dy), COLUMN_W, &side.name, name_fg);
    let uses = uses_after_name(view, side, by);
    paint_weapon(ctx, buf, (x, WEAPON_ROW + dy), side, uses);
    match under(view, side, by) {
        Some(Under::Spends(from, to)) => {
            let (from, to) = (from.to_string(), to.to_string());
            let hi = c(UiColor::TextHighlight);
            paint_change(ctx, buf, (x, UNDER_ROW + dy), (&from, &to), hi);
        }
        Some(Under::Broken(broken)) => {
            print_clipped(
                buf,
                (x, UNDER_ROW + dy),
                COLUMN_W,
                broken,
                c(UiColor::HpLow),
            );
        }
        None => {}
    }
    let hp_row = HP_ROW + shift(view) + dy;
    let hp = side.hp;
    print_clipped(buf, (x, hp_row), 2, &view.hp_name, dim);
    let (now, after) = (format!("{:>2}", hp.now), hp.after.to_string());
    let after_fg = c(lit_fill(hp.after, hp.max, HP_BAR_CELLS).1);
    paint_change(ctx, buf, (x + 3, hp_row), (&now, &after), after_fg);
    let shaded = lost_shaded(loop_clock_s(ctx));
    paint_bar(
        ctx,
        buf,
        (x, hp_row + 1),
        (hp.now, hp.after, hp.max),
        shaded,
    );
    let shown = |v: Option<u8>| v.map_or_else(|| "--".to_owned(), |v| v.to_string());
    print_clipped(buf, (x, hp_row + 2), 3, &view.hit_name, dim);
    print_clipped(buf, (x + 5, hp_row + 2), 3, &shown(side.hit), text);
    print_clipped(buf, (x, hp_row + 3), 4, &view.crit_name, dim);
    print_clipped(buf, (x + 5, hp_row + 3), 3, &shown(side.crit), text);
}

/// The HP bar at `(x, y)`, [`HP_BAR_CELLS`] long: `after` HP filled in its
/// HP colour, the HP that would be lost (`hp - after`) shaded in `hp_low`
/// when `shaded` (else full, in the colour of `hp`), the rest empty. A
/// unit with HP keeps a cell ([`lit_fill`]).
fn paint_bar(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    (hp, after, max): (StatValue, StatValue, StatValue),
    shaded: bool,
) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let cells = Rect::new(x, y, HP_BAR_CELLS, 1);
    if frames::gauge::hp_change(ctx, buf, cells, (hp, after, max), (shaded, bg)) {
        return;
    }
    let (kept, color) = lit_fill(after, max, HP_BAR_CELLS);
    let (now, now_color) = lit_fill(hp.max(after), max, HP_BAR_CELLS);
    let lost = if shaded {
        Cell::new('▒', c(UiColor::HpLow), bg)
    } else {
        Cell::new('█', c(now_color), bg)
    };
    let empty = Cell::new('░', c(UiColor::TextDim), bg);
    meter_cells(buf, Rect::new(x, y, HP_BAR_CELLS, 1), now, lost, empty);
    let full = Cell::new('█', c(if shaded { color } else { now_color }), bg);
    meter_cells(buf, Rect::new(x, y, now, 1), kept, full, lost);
}

/// The strike list and the totals under it. Returns the totals' row.
fn paint_strikes(ctx: &Ctx, view: &ForecastView, buf: &mut GlyphBuffer) -> i32 {
    let c = |u| ctx.palette.get(u);
    let (text, dim) = (c(UiColor::Text), c(UiColor::TextDim));
    let rule = c(UiColor::PanelBorder);
    let rule_w = usize::try_from(SIDE_PANEL.w - 4).unwrap_or(0);
    let line = "─".repeat(rule_w);
    let dy = shift(view) + down(ctx);
    let (rule_row, strike_row) = (RULE_ROW + dy, STRIKE_ROW + dy);
    print_clipped(buf, (LEFT_X, rule_row), rule_w, &line, rule);
    for (y, (n, s)) in (strike_row..).zip(view.strikes.iter().enumerate()) {
        print_clipped(buf, (NUMBER_X, y), 1, &(n + 1).to_string(), dim);
        let fg = if s.after_a_fall { dim } else { text };
        let (dmg_x, arrow_x, arrow) = match s.by {
            Side::Attacker => (LEFT_X, LEFT_X + 9, "→"),
            Side::Defender => (RIGHT_X + 2, RIGHT_X, "←"),
        };
        print_clipped(buf, (dmg_x, y), 7, &s.text, fg);
        print_clipped(buf, (arrow_x, y), 1, arrow, dim);
        if s.effective {
            print_clipped(buf, (dmg_x + 6, y), 1, "!", c(UiColor::TextHighlight));
        }
        if s.kills {
            let images = &ctx.game.content.images;
            if let Some(mark) = kill_mark(images, dmg_x + 7, y, c(UiColor::HpLow)) {
                buf.add_sprite(mark);
            }
        }
    }
    if let Some(none) = &view.no_counter {
        print_clipped(buf, (RIGHT_X + 2, strike_row), 11, none, dim);
    }
    let rows = i32::try_from(view.strikes.len()).unwrap_or(0);
    let total_row = strike_row + rows + 1;
    print_clipped(buf, (LEFT_X, total_row - 1), rule_w, &line, rule);
    print_clipped(buf, (NUMBER_X - 2, total_row), 5, &view.total_name, dim);
    for (side, x) in view.sides.iter().zip([LEFT_X, RIGHT_X + 2]) {
        if let Some(total) = side.total {
            let shown = format!("{:>2} ×{}", total.damage, total.strikes);
            print_clipped(buf, (x, total_row), 7, &shown, text);
        }
    }
    total_row
}

#[cfg(test)]
mod tests;
