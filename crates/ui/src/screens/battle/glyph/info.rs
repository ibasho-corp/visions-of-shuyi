//! The glyph look of the unit info screen: a double box over the map,
//! an 18 × 10 portrait frame on the left (the unit's face
//! filling it, ticket 1305; drawn as on the level-up page, 1295, an unnamed enemy's
//! the shared soldier face, 1303; a placeholder box and label for a unit
//! with no face: a generic unit that isn't an enemy, or a build without
//! the private portraits), Mov,
//! tags, weapon ranks (each with its kind's trait, ticket 0489),
//! affinities and supports under it; name, class, EXP, HP with a
//! bar, stats, timed effects and skills in the middle; weapons, armour,
//! accessory and spells on the right. Lists stop where the box does.

use super::print_clipped;
use crate::color::{Palette, Rgb, UiColor};
use crate::frames;
use crate::glyph_buffer::{BoxStyle, GlyphBuffer, PanelLook, Rect};
use crate::portrait::draw_portrait_in;
use crate::prelude::*;
use crate::screen::Ctx;
use crate::screens::battle::layout::MAP_VIEW;
use crate::screens::battle::units::{faction_color, paint_hp_bar};
use crate::screens::battle::view::{GearView, InfoView, InfoWeaponView};

/// The info box: a 100 × 30 window centred over the map view, the side
/// panel left beside it (ticket 1524; centred on the whole width, it
/// touched the side panel with all the room on its left). Every cell it
/// draws is placed from its top left (the `Pen`'s origin), so the rows
/// and columns below are the box's own.
pub const INFO: Rect = Rect::centered_in(MAP_VIEW, INFO_W, INFO_H);

/// The info box's size, in cells.
const INFO_W: i32 = 100;

/// See [`INFO_W`].
const INFO_H: i32 = 30;

/// The info screen in the picture look (ticket 1460): a row shorter, as
/// when the box reached down to the help bar.
pub const INFO_FRAMED: Rect = Rect::new(INFO.x, INFO.y, INFO.w, INFO.h - 1);

/// Where the info screen goes in `ctx`'s window look.
pub fn info_box(ctx: &Ctx) -> Rect {
    frames::place(ctx, INFO, INFO_FRAMED)
}

/// The portrait frame: its inside, 16 × 8 cells, is 128 × 128 console
/// pixels, which the portraits fill with no empty band (ticket 1305): the
/// bought faces (64 × 64) at 2×, the placeholders (32 × 32) at 4×.
pub const PORTRAIT: Rect = Rect::new(2, 1, 18, 10);

/// Left column (under the portrait): movement, tags, weapon ranks.
const LEFT_X: i32 = 3;

/// Where a weapon rank starts, from the left column.
const RANK_X: i32 = 9;

/// The column the left column's text stops before: one cell clear of the
/// middle column.
const LEFT_END: i32 = MID_X - 1;

/// Middle column: name, level, HP, stats, skills.
const MID_X: i32 = 29;

/// Right column: loadout and spells.
const RIGHT_X: i32 = 56;

/// Widest text in the right column, so nothing reaches the border.
const RIGHT_W: usize = 42;

/// Widest item name or bonus, indented two cells in the right column.
const ITEM_W: usize = 40;

/// Most skills listed, two rows each: name and cost, then the effect (rows
/// 16..28).
const SKILL_MAX: usize = 6;

/// Column of the timed effects, right of the stats.
const EFFECT_X: i32 = 37;

/// Widest text in the effects column.
const EFFECT_W: usize = 18;

/// Most timed effects listed, three rows each (rows 7..13).
const EFFECT_MAX: usize = 2;

/// Most spells listed (rows 18..28).
const SPELL_ROWS: usize = 10;

/// Length of the HP bar, in cells.
const HP_BAR_CELLS: i32 = 10;

/// Shown for an empty list or slot.
const NOTHING: &str = "--";

/// Where the screen is being drawn and in which colours. Its cells are
/// the box's own: `(0, 0)` is the box's top left ([`Pen::origin`]).
struct Pen<'a> {
    buf: &'a mut GlyphBuffer,
    palette: &'a Palette,
    bg: Rgb,
    /// The box's top left on the screen ([`info_box`]).
    origin: (i32, i32),
    /// The box's bottom border row, from its top.
    bottom: i32,
}

impl Pen<'_> {
    /// `text` from the box's cell `(x, y)`; the box's column after it.
    fn text(&mut self, x: i32, y: i32, text: &str, color: UiColor) -> i32 {
        let fg = self.palette.get(color);
        let (ox, oy) = self.origin;
        let n = self.buf.print(ox + x, oy + y, text, fg, self.bg);
        x + i32::from(n)
    }

    /// `text`, cut to `width` cells ([`print_clipped`]).
    fn cut(&mut self, x: i32, y: i32, text: &str, width: usize, color: UiColor) {
        let (ox, oy) = self.origin;
        let fg = self.palette.get(color);
        print_clipped(self.buf, (ox + x, oy + y), width, text, fg);
    }

    /// The box's `rect` on the screen.
    const fn on_screen(&self, rect: Rect) -> Rect {
        Rect::new(
            rect.x + self.origin.0,
            rect.y + self.origin.1,
            rect.w,
            rect.h,
        )
    }
}

/// Paints the info screen `view`.
pub fn paint(ctx: &Ctx, view: &InfoView, buf: &mut GlyphBuffer) {
    let palette = &ctx.palette;
    let text = palette.get(UiColor::Text);
    let look = PanelLook::new(BoxStyle::Double, text, palette.get(UiColor::PanelBg))
        .with_border(palette.get(UiColor::PanelBorder));
    let look = frames::framed(ctx, frames::PANEL, look);
    let bg = look.bg;
    let at = info_box(ctx);
    buf.panel(at, &look, None);
    let mut pen = Pen {
        buf,
        palette,
        bg,
        origin: (at.x, at.y),
        bottom: at.h - 1,
    };
    let dim = palette.get(UiColor::TextDim);
    let frame = pen.on_screen(PORTRAIT);
    pen.buf.draw_box(frame, BoxStyle::Single, dim, bg);
    let inside = (frame.x + 1, frame.y + 1);
    let room = (frame.w - 2, frame.h - 2);
    let drawn = view.face.as_ref().is_some_and(|face| {
        let art = ctx.game.content.portraits.get(&face.portrait);
        art.is_some_and(|art| {
            draw_portrait_in(pen.buf, inside, room, art, &face.expression, 0.0, false)
        })
    });
    if !drawn {
        // The row through the box's middle, the label centred by cells.
        let row = Rect::new(frame.x, frame.y + frame.h / 2, frame.w, 1);
        pen.buf.print_centered(row, &view.portrait, dim);
    }
    paint_left(ctx, &mut pen, view);
    paint_middle(ctx, &mut pen, view);
    paint_right(&mut pen, view);
}

/// Under the portrait: Mov and movement type, class tags, the unit's
/// element, weapon ranks, and the class's affinities if it has any.
fn paint_left(ctx: &Ctx, pen: &mut Pen<'_>, view: &InfoView) {
    let mut y = PORTRAIT.y + PORTRAIT.h + 1;
    let label = format!("{} ", view.mov_name);
    let x = pen.text(LEFT_X, y, &label, UiColor::TextDim);
    let x = pen.text(x, y, &view.mov.to_string(), UiColor::Text);
    if let Some(name) = &view.movement {
        pen.text(x + 2, y, name, UiColor::Text);
    }
    y += 1;
    if !view.tags.is_empty() {
        pen.text(LEFT_X, y, &view.tags.join(" "), UiColor::Text);
    }
    // Its innate element on the row under (1441), its mark after it (1537).
    if let Some(element) = &view.element {
        y += 1;
        let label = format!("{} ", element.label);
        let x = pen.text(LEFT_X, y, &label, UiColor::TextDim);
        // check-text: not a data name (the view's own, already in the player's language)
        let x = pen.text(x, y, &element.name, UiColor::Text) + 1;
        let (ox, oy) = pen.origin;
        super::paint_element_mark(ctx, pen.buf, (ox + x, oy + y), element.element);
    }
    y += 2;
    pen.text(LEFT_X, y, &view.ranks_title, UiColor::TextHighlight);
    for r in &view.ranks {
        y += 1;
        let x = pen.text(LEFT_X, y, &r.kind, UiColor::Text);
        let x = pen.text((x + 1).max(LEFT_X + RANK_X), y, &r.rank, UiColor::Text);
        let Some(trait_) = &r.trait_ else {
            continue;
        };
        // After the rank if it fits before the middle column, else on a
        // row of its own under it.
        let at = x + 1;
        if at + pen.buf.text_cells(trait_) <= LEFT_END {
            pen.text(at, y, trait_, UiColor::TextDim);
        } else {
            y += 1;
            let room = usize::try_from(LEFT_END - LEFT_X - 2).unwrap_or(0);
            pen.cut(LEFT_X + 2, y, trait_, room, UiColor::TextDim);
        }
    }
    if !view.affinities.is_empty() {
        y += 2;
        pen.text(LEFT_X, y, &view.affinities_title, UiColor::TextHighlight);
        for (element, affinity) in &view.affinities {
            y += 1;
            let x = pen.text(LEFT_X, y, element, UiColor::Text);
            pen.text(x.max(LEFT_X + 10), y, affinity, UiColor::Text);
        }
    }
    if view.supports.is_empty() {
        return;
    }
    // The heading and the list stop where the box does.
    let mut rows = (y + 2)..pen.bottom;
    let Some(heading) = rows.next() else {
        return;
    };
    pen.text(
        LEFT_X,
        heading,
        &view.supports_title,
        UiColor::TextHighlight,
    );
    for (row, (partner, rank)) in rows.zip(&view.supports) {
        pen.cut(LEFT_X, row, partner, SUPPORT_NAME_W, UiColor::Text);
        pen.text(LEFT_X + SUPPORT_RANK_X, row, rank, UiColor::Text);
    }
}

/// Widest partner name in the supports list.
const SUPPORT_NAME_W: usize = 18;

/// Column of a partner's rank, from the left column.
const SUPPORT_RANK_X: i32 = 20;

/// Name, class and level, EXP, HP with a bar, stats, effects, skills.
fn paint_middle(ctx: &Ctx, pen: &mut Pen<'_>, view: &InfoView) {
    let x = MID_X;
    // check-text: not a data name (the view's own)
    pen.cut(x, 1, &view.name, 25, faction_color(view.faction));
    pen.cut(x, 2, &view.class_level, 25, UiColor::Text);
    let exp = view
        .exp
        .map_or_else(|| NOTHING.to_owned(), |e| e.to_string());
    let label = format!("{} ", view.exp_name);
    let ex = pen.text(x, 3, &label, UiColor::TextDim);
    pen.text(ex, 3, &exp, UiColor::Text);
    let label = format!("{} ", view.hp_name);
    let hx = pen.text(x, 4, &label, UiColor::TextDim);
    let hp = format!("{}/{}", view.hp, view.max);
    pen.text(hx, 4, &hp, UiColor::Text);
    let bar = pen.on_screen(Rect::new(x + 11, 4, HP_BAR_CELLS, 1));
    if !frames::gauge::hp_gauge(ctx, pen.buf, bar, (view.hp, view.max), pen.bg) {
        paint_hp_bar(pen.buf, pen.palette, bar, (view.hp, view.max), pen.bg);
    }
    pen.text(x, 6, &view.stats_title, UiColor::TextHighlight);
    // A raised or lowered stat shows in the effect colour.
    for (y, stat) in (7..).zip(&view.stats) {
        // check-text: not a data name (the view's own)
        pen.text(x, y, &stat.name, UiColor::Text);
        let value = format!("{:>3}", stat.value);
        let color = if stat.changed {
            UiColor::Effect
        } else {
            UiColor::Text
        };
        pen.text(x + 4, y, &value, color);
    }
    paint_effects(pen, view);
    paint_skills(pen, view);
}

/// The timed effects right of the stats: name, what it changes, and until
/// when it lasts.
fn paint_effects(pen: &mut Pen<'_>, view: &InfoView) {
    if view.effects.is_empty() {
        return;
    }
    pen.text(EFFECT_X, 6, &view.effects_title, UiColor::TextHighlight);
    let mut y = 7;
    for effect in view.effects.iter().take(EFFECT_MAX) {
        // check-text: not a data name (the view's own)
        pen.cut(EFFECT_X, y, &effect.name, EFFECT_W, UiColor::Effect);
        pen.cut(EFFECT_X, y + 1, &effect.mods, EFFECT_W, UiColor::Text);
        pen.cut(EFFECT_X, y + 2, &effect.until, EFFECT_W, UiColor::TextDim);
        y += 3;
    }
}

/// The skills block: the mark, the name, an active's cost at the right,
/// and each effect in a line under it.
fn paint_skills(pen: &mut Pen<'_>, view: &InfoView) {
    let x = MID_X;
    pen.text(x, 15, &view.skills_title, UiColor::TextHighlight);
    if view.skills.is_empty() {
        pen.text(x, 16, NOTHING, UiColor::TextDim);
    }
    for (y, skill) in (16..).step_by(2).zip(view.skills.iter().take(SKILL_MAX)) {
        pen.text(x, y, &skill.mark, UiColor::TextHighlight);
        let name_w = if skill.cost.is_some() { 16 } else { 23 };
        // check-text: not a data name (the view's own)
        pen.cut(x + 2, y, &skill.name, name_w, UiColor::Text);
        if let Some(cost) = &skill.cost {
            let w = i32::try_from(cost.len()).unwrap_or(0);
            pen.text(x + 25 - w, y, cost, UiColor::TextDim);
        }
        pen.cut(x + 2, y + 1, &skill.effect, 23, UiColor::TextDim);
    }
}

/// The weapon slots (the equipped one marked, durability `20/20` or
/// `broken`), armour, accessory, then the spells.
fn paint_right(pen: &mut Pen<'_>, view: &InfoView) {
    let x = RIGHT_X;
    pen.text(x, 1, &view.weapons_title, UiColor::TextHighlight);
    let mut y = 2;
    for weapon in &view.weapons {
        match weapon {
            Some(w) => paint_weapon(pen, view, w, y),
            None => {
                pen.text(x + 2, y, NOTHING, UiColor::TextDim);
            }
        }
        y += 2;
    }
    y += 1;
    for gear in [&view.armour, &view.accessory] {
        paint_gear(pen, gear, y);
        y += 4;
    }
    paint_spells(pen, view, y);
}

/// One weapon on rows `y` and `y + 1`.
fn paint_weapon(pen: &mut Pen<'_>, view: &InfoView, w: &InfoWeaponView, y: i32) {
    let x = RIGHT_X;
    let mark = if w.equipped {
        view.equipped_mark.as_str()
    } else {
        " "
    };
    let mark = &format!("{mark} ");
    let color = if w.broken.is_some() {
        UiColor::HpLow
    } else {
        UiColor::Text
    };
    pen.text(x, y, mark, UiColor::TextHighlight);
    // check-text: not a data name (the view's own)
    pen.cut(x + 2, y, &w.name, 28, color);
    let dur = w
        .broken
        .clone()
        .unwrap_or_else(|| format!("{:>2}/{}", w.left, w.max));
    let dw = i32::try_from(dur.len()).unwrap_or(0);
    let right = x + i32::try_from(RIGHT_W).unwrap_or(0);
    pen.text(right - dw, y, &dur, color);
    pen.cut(x + 2, y + 1, &w.numbers, ITEM_W, UiColor::TextDim);
}

/// A piece of gear from row `y`: its heading, name and bonus.
fn paint_gear(pen: &mut Pen<'_>, gear: &GearView, y: i32) {
    let x = RIGHT_X;
    pen.text(x, y, &gear.title, UiColor::TextHighlight);
    match &gear.item {
        Some((name, bonus)) => {
            pen.cut(x + 2, y + 1, name, ITEM_W, UiColor::Text);
            pen.cut(x + 2, y + 2, bonus, ITEM_W, UiColor::TextDim);
        }
        None => {
            pen.text(x + 2, y + 1, NOTHING, UiColor::TextDim);
        }
    }
}

/// The spells block from row `y`: each learned spell with its uses left,
/// the equipped one marked.
fn paint_spells(pen: &mut Pen<'_>, view: &InfoView, y: i32) {
    let x = RIGHT_X;
    pen.text(x, y, &view.spells_title, UiColor::TextHighlight);
    if view.spells.is_empty() {
        pen.text(x + 2, y + 1, NOTHING, UiColor::TextDim);
    }
    for (row, spell) in (y + 1..).zip(view.spells.iter().take(SPELL_ROWS)) {
        if spell.equipped {
            pen.text(x, row, &view.equipped_mark, UiColor::TextHighlight);
        }
        // check-text: not a data name (the view's own)
        pen.cut(x + 2, row, &spell.name, 28, UiColor::Text);
        let text = format!("{}/{}", spell.left, spell.uses);
        let w = pen.buf.text_cells(&text);
        let right = x + i32::try_from(RIGHT_W).unwrap_or(0);
        pen.text(right - w, row, &text, UiColor::Text);
    }
}

#[cfg(test)]
mod tests;
