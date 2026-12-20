//! The glyph look of the battle screen (ADR-0018, `look-and-feel.md`):
//! the map viewport on the left (painted by the map skin, ADR-0038), the
//! side panel in a box on the right (double-bordered while a unit is
//! selected), the message and help rows at the bottom, menus beside their
//! tile, and boxes and banners centred on the map. The forecast, the info
//! screen, the fight box, the EXP and level-up pages, and the rewind and
//! Guides screens over the battle have a module each. Everything about the look lives here; nothing here
//! decides what the screen shows. Another look is another `paint` of the
//! same view (ADR-0054).

pub mod fight_box;
pub mod forecast;
pub mod guides;
pub mod info;
pub mod progress;
pub mod rewind;
pub mod shop;

use crate::prelude::*;
use crate::screens::clip;
use shuyi_assets::font::CellWidths;
use shuyi_assets::lang::text_width;
use shuyi_ui::text::StyledText;
use trpg_core::{Element, Phase};

use super::banner::BannerKind;
use super::layer::LayerGuideView;
use super::layout::{
    HELP_BAR, HELP_ROW, MAP_VIEW, SIDE_PANEL, map_boxes, side_panel, side_panel_down,
};
use super::units::{faction_color, paint_hp_bar};
use super::view::{
    BannerView, BattleMenuView, BattleView, DialogView, MenuHeader, MenuPlace, MessageKind,
    NotesView, ObjectiveLine, PanelCellView, PanelPreviewView, PanelUnitView, PanelView,
};
use super::{PopupKind, objective, stage};
use crate::color::{Rgb, UiColor};
use crate::frames;
use crate::glyph_buffer::{
    BoxStyle, Cell, GlyphBuffer, GlyphStyle, Layer, PanelLook, Rect, Sprite,
};
use crate::map_view::{MapOver, MapScene};
use crate::screen::Ctx;
use crate::screens::paint_debug_hint;
use crate::screens::playdate::{to_i32, wrap as wrap_words};
use crate::tips as tip_box;
use crate::tips::{LessonView, LessonsEndView};
use crate::widgets::menu;
use trpg_core::Outcome;

/// Length of the side panel's HP bar, in cells.
pub const HP_BAR_CELLS: i32 = 10;

/// The side panel's first text column: inside the border, one blank
/// column in.
pub const TEXT_X: i32 = SIDE_PANEL.x + 2;

/// The side panel's widest line of text, so nothing reaches the right
/// border.
pub const TEXT_W: usize = 26;

/// Row of the terrain name in the side panel; its bonuses follow.
pub const TERRAIN_ROW: i32 = SIDE_PANEL.y + 1;

/// Row of the unit's name in the side panel; the rest of the unit block
/// follows.
pub const UNIT_ROW: i32 = SIDE_PANEL.y + 5;

/// Side panel row of the party's gold: the last inside the border.
pub const GOLD_ROW: i32 = SIDE_PANEL.y + SIDE_PANEL.h - 2;

/// Column of the side panel's HP bar, after `HP 999/999 `.
pub const HP_BAR_X: i32 = TEXT_X + 11;

/// Row of a unit's first stats in the side panel, a blank row under its
/// block (0484).
pub const STATS_ROW: i32 = UNIT_ROW + 5;

/// Width of one name and number in the side panel (`Hit 104`).
pub const PANEL_CELL_W: usize = 7;

/// Columns from the first name and number of a row to the second.
pub const PANEL_CELL_GAP: i32 = 12;

/// Width of the weapon line: its uses end there (`Iron Sword        20/20`).
pub const PANEL_WEAPON_W: usize = 23;

/// Banner box width, in cells.
pub const BANNER_W: i32 = 24;

/// Banner box height: border, blank, title, second line, blank, border.
pub const BANNER_H: i32 = 6;

/// Paints `view`: the map, then what is over it, then the bars.
pub fn paint(ctx: &Ctx, view: &BattleView, buf: &mut GlyphBuffer) {
    clear(ctx, buf);
    let map = view.map.as_ref();
    let over = MapOver {
        drift: view.drift.as_ref(),
        touches: &view.touches,
        reactions: &view.reactions,
        critters: &view.critters,
    };
    ctx.game
        .map_skin
        .paint_battle(ctx, &view.scene, map, over, MAP_VIEW, buf);
    if let Some(m) = &view.menu
        && let MenuPlace::Beside(tile) = m.place
    {
        paint_menu_beside(ctx, view, m, tile, buf);
    }
    paint_popups(ctx, view, buf);
    if let Some(b) = &view.fight_box {
        // Combat animations are off: the plain box.
        fight_box::paint(ctx, b, buf);
    }
    if let Some(p) = &view.progress {
        progress::paint(ctx, p, buf);
    }
    if let Some(f) = &view.forecast {
        forecast::paint(ctx, f, buf);
    }
    if let Some(panel) = &view.panel {
        paint_panel(ctx, panel, buf);
    }
    if let Some(stage) = &view.stage {
        // Over the map and the side panel, which the plates replace.
        stage::glyph::paint(ctx, stage, buf);
    }
    paint_dialogs(ctx, view, buf);
    if let Some(lesson) = &view.lesson {
        paint_lesson(ctx, &view.scene, lesson, buf);
    }
    if let Some(end) = &view.lessons_end {
        paint_lessons_end(ctx, &view.scene, end, buf);
    }
    if let Some(tip) = &view.tip {
        tip_box::glyph::paint(ctx, tip, buf);
    }
    if let Some(guide) = &view.layer_guide {
        paint_layer_guide(ctx, guide, buf);
    }
    paint_bar(ctx, view, buf);
}

/// The trigger layer's guide (1538): its title and its rows in a small
/// box at the map's bottom left, just above the help bar, under the
/// toggles' row that names the layer's toggles.
fn paint_layer_guide(ctx: &Ctx, guide: &LayerGuideView, buf: &mut GlyphBuffer) {
    let lines: Vec<(StyledText, UiColor)> =
        core::iter::once((guide.title.clone(), UiColor::TextHighlight))
            .chain(guide.rows.iter().map(|r| (r.clone(), UiColor::Text)))
            .collect();
    let (w, h) = dialog_size("", &lines, buf.widths());
    let area = map_boxes(ctx);
    let top = HELP_BAR.y - h;
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(BoxStyle::Single, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder));
    let look = frames::framed(ctx, frames::PANEL, look);
    paint_text_box(
        ctx,
        buf,
        (Rect::new(area.x, top, w, h), top),
        "",
        &lines,
        &look,
    );
}

/// Whether `lesson`'s box goes against the bottom edge of the map view:
/// while the tile it must not hide is under its strip at the top, as the
/// map skin draws `scene` (0456; 1518 made the box a slim strip, so only
/// a tile under it sends it down). Else (or with that tile out of view)
/// against the top edge.
pub fn lesson_at_bottom(ctx: &Ctx, scene: &MapScene, lesson: &LessonView) -> bool {
    let widths = crate::widgets::help::frame_widths(ctx);
    let top = tip_box::glyph::lesson_rect_in(map_boxes(ctx), lesson, false, &widths);
    clear_at_bottom(ctx, scene, lesson.clear_of, top)
}

/// Whether the box at the end of the lessons goes against the bottom edge,
/// as [`lesson_at_bottom`].
fn end_at_bottom(ctx: &Ctx, scene: &MapScene, end: &LessonsEndView) -> bool {
    let widths = crate::widgets::help::frame_widths(ctx);
    let top = tip_box::glyph::lessons_end_rect_in(map_boxes(ctx), end, false, &widths);
    clear_at_bottom(ctx, scene, end.clear_of, top)
}

/// Whether a box at `top` (against the map's top edge) that must not hide
/// `tile` goes against the bottom edge instead: while `tile` is under it
/// ([`steps_aside`]).
fn clear_at_bottom(ctx: &Ctx, scene: &MapScene, tile: trpg_core::Pos, top: Rect) -> bool {
    let tile = ctx.game.map_skin.tile_cells(scene, MAP_VIEW, tile);
    tile.is_some_and(|t| steps_aside(t, top))
}

/// Whether a box at `top` steps aside for the cells `tile`: they are in its
/// rows and, for a box narrower than the map (one put away, 1517), left of
/// its right edge (every box starts at the map's left edge).
pub fn steps_aside(tile: Rect, top: Rect) -> bool {
    under(tile, top) && tile.x < top.x + top.w
}

/// Where `view`'s lesson box, or the box at the end of the lessons, is
/// painted, if one is up: for a test's snapshot of the box alone (1290).
pub fn lesson_box(ctx: &Ctx, view: &BattleView) -> Option<Rect> {
    let widths = crate::widgets::help::frame_widths(ctx);
    let scene = &view.scene;
    if let Some(lesson) = &view.lesson {
        let at_bottom = lesson_at_bottom(ctx, scene, lesson);
        let area = map_boxes(ctx);
        return Some(tip_box::glyph::lesson_rect_in(
            area, lesson, at_bottom, &widths,
        ));
    }
    let end = view.lessons_end.as_ref()?;
    let at_bottom = end_at_bottom(ctx, scene, end);
    let area = map_boxes(ctx);
    Some(tip_box::glyph::lessons_end_rect_in(
        area, end, at_bottom, &widths,
    ))
}

/// Paints the box at the end of the lessons over the map that shows `scene`,
/// clear of the cursor's tile.
pub fn paint_lessons_end(ctx: &Ctx, scene: &MapScene, end: &LessonsEndView, buf: &mut GlyphBuffer) {
    let at_bottom = end_at_bottom(ctx, scene, end);
    tip_box::glyph::paint_lessons_end(ctx, end, at_bottom, buf);
}

/// Paints `lesson`'s box over the map that shows `scene`, clear of the
/// cursor's tile.
pub fn paint_lesson(ctx: &Ctx, scene: &MapScene, lesson: &LessonView, buf: &mut GlyphBuffer) {
    let at_bottom = lesson_at_bottom(ctx, scene, lesson);
    tip_box::glyph::paint_lesson(ctx, lesson, at_bottom, buf);
}

/// Where `view`'s lesson box is painted, if it has one.
pub fn lesson_rect(ctx: &Ctx, view: &BattleView) -> Option<Rect> {
    let lesson = view.lesson.as_ref()?;
    let at_bottom = lesson_at_bottom(ctx, &view.scene, lesson);
    let widths = crate::widgets::help::frame_widths(ctx);
    let area = map_boxes(ctx);
    Some(tip_box::glyph::lesson_rect_in(
        area, lesson, at_bottom, &widths,
    ))
}

/// Whether the cells `tile` are under the box at `rect`: any row of
/// theirs is one of its rows.
pub fn under(tile: Rect, rect: Rect) -> bool {
    tile.y < rect.y + rect.h && rect.y < tile.y + tile.h
}

/// Paints the help line `help`, its keys as key caps, and the debug hint
/// `hint`, if any, at the right of the help row.
fn paint_help(ctx: &Ctx, help: &StyledText, hint: Option<&StyledText>, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let colors = ctx
        .palette
        .text_colors_on(c(UiColor::TextDim), c(UiColor::Black));
    buf.print_styled(1, HELP_ROW, help, colors);
    if let Some(hint) = hint {
        paint_debug_hint(&ctx.palette, hint, buf, HELP_ROW);
    }
}

/// Clears the whole of `buf` to the blank black cell, for a screen that
/// paints all of it.
fn clear(ctx: &Ctx, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    buf.fill_rect(
        buf.bounds(),
        Cell::new(' ', c(UiColor::Text), c(UiColor::Black)),
    );
}

/// Where a menu of `(w, h)` cells goes beside the tile covering the cells
/// `tile`: one cell right of the tile (clear of the cursor's marks), or
/// left of it if it would run past the map view; its first item level with
/// the tile's top row, moved to fit the view. A menu too wide for either
/// side goes below the tile's rows (or above them), never over the tile;
/// only a menu that fits nowhere keeps the clamped place beside it
/// (ticket 0454).
pub fn menu_origin(tile: Rect, size: (i32, i32)) -> (i32, i32) {
    menu_origin_in(MAP_VIEW, tile, size)
}

/// [`menu_origin`] in the map area `area` (the Playdate's whole screen,
/// ticket 1038).
pub fn menu_origin_in(area: Rect, tile: Rect, (w, h): (i32, i32)) -> (i32, i32) {
    let right = tile.x + tile.w + 1;
    let (area_right, area_bottom) = (area.x + area.w, area.y + area.h);
    let my = (tile.y - 1).min(area_bottom - h).max(area.y);
    if right + w <= area_right {
        return (right, my);
    }
    let left = tile.x - 1 - w;
    if left >= area.x {
        return (left, my);
    }
    let x = tile.x.min(area_right - w).max(area.x);
    let below = tile.y + tile.h;
    if below + h <= area_bottom {
        return (x, below);
    }
    if tile.y - h >= area.y {
        return (x, tile.y - h);
    }
    (left.max(area.x), my)
}

/// The smallest rectangle holding `tile` and every rectangle of `clear`:
/// what a menu that keeps clear of an area skill's reach goes beside
/// (ticket 0492), with [`menu_origin_in`]'s rule, so the list sits just
/// past the reach's edge.
pub fn beside_all(tile: Rect, clear: impl IntoIterator<Item = Rect>) -> Rect {
    clear.into_iter().fold(tile, |a, r| {
        let (x, y) = (a.x.min(r.x), a.y.min(r.y));
        let right = (a.x + a.w).max(r.x + r.w);
        let bottom = (a.y + a.h).max(r.y + r.h);
        Rect::new(x, y, right - x, bottom - y)
    })
}

/// The cells beside which the map skin paints `m` in `area`: its tile's,
/// grown to hold the tiles it keeps clear of that the camera shows.
pub fn menu_anchor(
    tile_cells: impl Fn(trpg_core::Pos) -> Option<Rect>,
    m: &BattleMenuView,
    tile: trpg_core::Pos,
) -> Option<Rect> {
    let cells = tile_cells(tile)?;
    Some(beside_all(
        cells,
        m.clear_of.iter().filter_map(|&p| tile_cells(p)),
    ))
}

/// Paints the menu `m` beside where the map skin has `tile` of the scene
/// (and the reach it keeps clear of), with its header in the top border.
fn paint_menu_beside(
    ctx: &Ctx,
    view: &BattleView,
    m: &BattleMenuView,
    tile: trpg_core::Pos,
    buf: &mut GlyphBuffer,
) {
    let skin = &ctx.game.map_skin;
    let Some(cells) = menu_anchor(|p| skin.tile_cells(&view.scene, MAP_VIEW, p), m, tile) else {
        return;
    };
    let size = frames::menu_size(ctx, &m.menu, &m.icons);
    let (x, y) = menu_origin_in(map_boxes(ctx), cells, size);
    let name = if m.map_menu {
        frames::MAP_MENU
    } else {
        frames::MENU
    };
    let look = frames::framed(ctx, name, menu::glyph::look(ctx));
    frames::paint_menu_in(ctx, &m.menu, buf, (x, y), &look, &m.icons);
    if let Some(header) = &m.header {
        paint_header(ctx, header, buf, (x, y), look.bg);
    }
}

/// Prints `header` in the top border of a menu at `(x, y)` on `bg`: its
/// name lit, then the uses left, in the warning colour once none are; on
/// the title plate in the picture look.
fn paint_header(
    ctx: &Ctx,
    header: &MenuHeader,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    bg: Rgb,
) {
    let c = |u| ctx.palette.get(u);
    let at = x + 2;
    // check-text: not a data name (the view's own)
    let name = format!(" {} ", header.name);
    let n = i32::from(buf.print(at, y, &name, c(UiColor::TextHighlight), bg));
    let mut end = at + n - 1;
    if let Some(uses) = &header.uses {
        let color = if uses.spent {
            UiColor::HpLow
        } else {
            UiColor::Text
        };
        let text = format!("{} ", uses.text);
        end += i32::from(buf.print(at + n, y, &text, c(color), bg));
    }
    frames::plate_behind(ctx, buf, Rect::new(at + 1, y, end - at - 1, 1));
}

/// The colour of a heal or burn number.
pub const fn popup_color(kind: PopupKind) -> UiColor {
    match kind {
        PopupKind::Heal => UiColor::HpHigh,
        PopupKind::Burn => UiColor::HpLow,
    }
}

/// Paints the heal and burn numbers over the units they tell of: over
/// where the map skin has their tiles, a row up.
fn paint_popups(ctx: &Ctx, view: &BattleView, buf: &mut GlyphBuffer) {
    for p in &view.popups {
        let fg = ctx.palette.get(popup_color(p.kind));
        let Some(tile) = ctx.game.map_skin.tile_cells(&view.scene, MAP_VIEW, p.pos) else {
            continue;
        };
        let y = (tile.y - 1).max(MAP_VIEW.y);
        let bg = ctx.palette.get(UiColor::Black);
        buf.print(tile.x, y, &p.text(), fg, bg);
    }
    paint_reaction_names(ctx, view, buf);
}

/// How far a reaction's name rises over its unit while it shows, in
/// console pixels. *Tunable.*
pub const REACTION_RISE_PX: i32 = 8;

/// Paints the name of each pair reaction playing on the map (1536,
/// combat animations off) a row over its unit (or its tile, once it fell
/// to it: 1548), rising
/// [`REACTION_RISE_PX`] as it shows, bold, in the colour of the hit's
/// element (its mark's, *the agent's starting rule*) on black, as the heal
/// numbers are.
fn paint_reaction_names(ctx: &Ctx, view: &BattleView, buf: &mut GlyphBuffer) {
    let on_units = view.scene.units.iter();
    let on_units = on_units.filter_map(|u| Some((u.pos, u.reaction.as_ref()?)));
    let on_tiles = view.reactions.iter().map(|(pos, r)| (*pos, r));
    for (pos, r) in on_units.chain(on_tiles) {
        let Some(tile) = ctx.game.map_skin.tile_cells(&view.scene, MAP_VIEW, pos) else {
            continue;
        };
        let ink = crate::map_view::states::mark_color(r.element);
        let fg = ink.and_then(|name| ctx.palette.lookup(name));
        let fg = fg.unwrap_or_else(|| ctx.palette.get(UiColor::TextHighlight));
        let bg = ctx.palette.get(UiColor::Black);
        let y = (tile.y - 1).max(MAP_VIEW.y);
        let shown = r.ms.min(super::playback::reacted::REACTION_MS);
        let rise = i32::try_from(shown).unwrap_or(0) * REACTION_RISE_PX
            / i32::try_from(super::playback::reacted::REACTION_MS).unwrap_or(1);
        let style = GlyphStyle::new(0, i8::try_from(-rise).unwrap_or(0), true);
        // check-text: not a data name (the reaction's name, already in the player's language)
        let cells = buf.print(tile.x, y, &r.name, fg, bg);
        for x in tile.x..tile.x + i32::from(cells) {
            buf.set_glyph_style(x, y, style);
        }
    }
}

/// The mark of a unit's own element in the cell `(x, y)`, beside its line
/// in the side panel or the unit info (1537): while the windows wear
/// pictures, the mark's first frame at half its size in the cell's
/// middle; otherwise (or with no sheet) a square glyph in the mark's
/// colour, as on the glyph look's map.
pub fn paint_element_mark(ctx: &Ctx, buf: &mut GlyphBuffer, (x, y): (i32, i32), element: Element) {
    let (cw, ch) = crate::map_view::grid::CELL_PX;
    let sprite = frames::pictures(ctx)
        .then(|| crate::map_view::sprite::units::own_element_mark(ctx, element))
        .flatten();
    if let Some((image, src)) = sprite {
        let side = crate::map_view::sprite::units::ELEMENT_MARK_PX;
        let dest = Rect::new(x * cw, y * ch + (ch - side) / 2, side, side);
        buf.add_sprite(Sprite::new(image, src, dest, Layer::Over));
        return;
    }
    let ink = crate::map_view::states::mark_color(element);
    if let Some(fg) = ink.and_then(|name| ctx.palette.lookup(name)) {
        let bg = buf.get(x, y).map_or(fg, |cell| cell.bg);
        buf.set(x, y, Cell::new(ELEMENT_MARK_GLYPH, fg, bg));
    }
}

/// The glyph of a unit's own element's mark in a window drawn with lines
/// (1537).
pub const ELEMENT_MARK_GLYPH: char = '■';

/// Prints `text` in `fg` from `(x, y)` in at most `width` cells, keeping
/// the cells' background. The glyph skins cut a long line hard, with no
/// `…` (the panel's and the forecast's tests), which is why this is not
/// the engine's `print_cut`.
pub fn print_clipped(buf: &mut GlyphBuffer, (x, y): (i32, i32), width: usize, text: &str, fg: Rgb) {
    let shown: String = clip(text, width, buf.widths());
    buf.print_fg(x, y, &shown, fg);
}

/// Paints the side panel: its box, the terrain, then the unit.
fn paint_panel(ctx: &Ctx, panel: &PanelView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    // Double-line while a unit is selected (`look-and-feel.md`).
    let style = if panel.selected {
        BoxStyle::Double
    } else {
        BoxStyle::Single
    };
    let look = PanelLook::new(style, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder));
    // In the picture look a row down and shorter (1460): its rows with it.
    let at = side_panel(ctx);
    let shift = side_panel_down(ctx);
    buf.panel(at, &frames::framed(ctx, frames::PANEL, look), None);
    // The aimed preview's block first; the rest moves down under it.
    let dy = shift
        + panel
            .preview
            .as_ref()
            .map_or(0, |p| paint_panel_preview(ctx, p, buf, TERRAIN_ROW + shift));
    let top = TERRAIN_ROW + dy;
    if let Some(t) = &panel.terrain {
        // check-text: not a data name (the view's own)
        print_clipped(
            buf,
            (TEXT_X, top),
            TEXT_W,
            &t.name,
            c(UiColor::TextHighlight),
        );
        print_clipped(buf, (TEXT_X, top + 1), TEXT_W, &t.bonuses, c(UiColor::Text));
        if let Some(heals) = &t.heals {
            print_clipped(buf, (TEXT_X, top + 2), TEXT_W, heals, c(UiColor::Text));
        }
    }
    if let Some(unit) = &panel.unit {
        paint_panel_unit(ctx, unit, buf, dy);
    }
    print_clipped(
        buf,
        (TEXT_X, at.y + at.h - 2),
        TEXT_W,
        &panel.gold,
        c(UiColor::Text),
    );
}

/// The aimed spell, item or skill's block at the top of the side panel
/// (1286, `look-and-feel.md` *Side panel*): its name, what it will do
/// wrapped to the panel, then a rule, from row `top`. The rows it takes.
fn paint_panel_preview(
    ctx: &Ctx,
    preview: &PanelPreviewView,
    buf: &mut GlyphBuffer,
    top: i32,
) -> i32 {
    let c = |u| ctx.palette.get(u);
    // check-text: not a data name (the view's own)
    let title = &preview.title;
    print_clipped(buf, (TEXT_X, top), TEXT_W, title, c(UiColor::TextHighlight));
    let mut y = top + 1;
    for line in wrap_words(&preview.text, TEXT_W, buf.widths()) {
        print_clipped(buf, (TEXT_X, y), TEXT_W, &line, c(UiColor::Text));
        y += 1;
    }
    let rule = "─".repeat(TEXT_W);
    print_clipped(buf, (TEXT_X, y), TEXT_W, &rule, c(UiColor::PanelBorder));
    // The title, the lines and the rule.
    y + 1 - top
}

/// The unit block: name (faction colour), class and level, HP with a bar,
/// faction; `dy` rows down, under the aimed preview's block.
fn paint_panel_unit(ctx: &Ctx, unit: &PanelUnitView, buf: &mut GlyphBuffer, dy: i32) {
    let c = |u| ctx.palette.get(u);
    let y = UNIT_ROW + dy;
    // check-text: not a data name (the view's own)
    print_clipped(
        buf,
        (TEXT_X, y),
        TEXT_W,
        &unit.name,
        c(faction_color(unit.faction)),
    );
    print_clipped(
        buf,
        (TEXT_X, y + 1),
        TEXT_W,
        &unit.class_level,
        c(UiColor::Text),
    );
    paint_panel_hp(ctx, unit, buf, y + 2);
    print_clipped(
        buf,
        (TEXT_X, y + 3),
        TEXT_W,
        &unit.faction_name,
        c(UiColor::TextDim),
    );
    // Its element after the faction, on the same line (1441), its mark
    // a cell after it, or right after it where only that fits (1537).
    if let Some(element) = &unit.element {
        let x = TEXT_X + buf.text_cells(&unit.faction_name) + 2;
        let room = TEXT_W.saturating_sub(usize::try_from(x - TEXT_X).unwrap_or(TEXT_W));
        // check-text: not a data name (the view's own, already in the player's language)
        let line = format!("{} {}", element.label, element.name);
        print_clipped(buf, (x, y + 3), room, &line, c(UiColor::Text));
        let end = TEXT_X + i32::try_from(TEXT_W).unwrap_or(0);
        let text_end = x + buf.text_cells(&line);
        let at = if text_end + 1 < end {
            text_end + 1
        } else {
            text_end
        };
        if at < end {
            paint_element_mark(ctx, buf, (at, y + 3), element.element);
        }
    }
    // A blank row, the stats, a blank row, the weapon, the combat numbers.
    let below = paint_panel_cells(ctx, &unit.stats, buf, STATS_ROW + dy);
    let weapon_row = below + 1;
    match &unit.weapon {
        Some(weapon) => paint_panel_weapon(ctx, weapon, buf, weapon_row),
        None => print_clipped(
            buf,
            (TEXT_X, weapon_row),
            TEXT_W,
            &unit.no_weapon,
            c(UiColor::Text),
        ),
    }
    paint_panel_cells(ctx, &unit.combat, buf, weapon_row + 1);
}

/// The HP line at row `y` with its bar: `HP 6/17`, or with a heal aimed
/// at the unit `HP 6 → 17/17` lit, the bar after it showing the HP it
/// would have (1286).
fn paint_panel_hp(ctx: &Ctx, unit: &PanelUnitView, buf: &mut GlyphBuffer, y: i32) {
    let c = |u| ctx.palette.get(u);
    let (hp, shown, color) = match unit.hp_then {
        Some(then) => (
            format!("{} {} → {}/{}", unit.hp_name, unit.hp, then, unit.max),
            then,
            UiColor::TextHighlight,
        ),
        None => (
            format!("{} {}/{}", unit.hp_name, unit.hp, unit.max),
            unit.hp,
            UiColor::Text,
        ),
    };
    print_clipped(buf, (TEXT_X, y), TEXT_W, &hp, c(color));
    // The bar where it always is, or after a longer line, kept inside
    // (none when no cell is left: the meter draws no cell then).
    let text_end = TEXT_X + buf.text_cells(&hp) + 1;
    let x = HP_BAR_X.max(text_end);
    let cells = HP_BAR_CELLS.min(TEXT_X + to_i32(TEXT_W) - x);
    let bar = Rect::new(x, y, cells, 1);
    let bg = frames::bg(ctx, frames::PANEL);
    if !frames::gauge::hp_gauge(ctx, buf, bar, (shown, unit.max), bg) {
        paint_hp_bar(buf, &ctx.palette, bar, (shown, unit.max), bg);
    }
}

/// Paints `cells` two to a row from row `top`, the names dim and the
/// numbers lit (a timed effect's in its colour) and right-aligned; the row
/// after the last.
fn paint_panel_cells(ctx: &Ctx, cells: &[PanelCellView], buf: &mut GlyphBuffer, top: i32) -> i32 {
    let c = |u| ctx.palette.get(u);
    let mut y = top;
    for row in cells.chunks(2) {
        for (x, cell) in [TEXT_X, TEXT_X + PANEL_CELL_GAP].into_iter().zip(row) {
            // check-text: not a data name (the view's own)
            let name = &cell.name;
            print_clipped(buf, (x, y), PANEL_CELL_W, name, c(UiColor::TextDim));
            let name_w = text_width(name, buf.widths());
            let value = format!(
                "{:>w$}",
                cell.value,
                w = PANEL_CELL_W.saturating_sub(name_w)
            );
            let color = if cell.changed {
                UiColor::Effect
            } else {
                UiColor::Text
            };
            let at = x + i32::try_from(name_w).unwrap_or(0);
            print_clipped(buf, (at, y), PANEL_CELL_W, &value, c(color));
        }
        y += 1;
    }
    y
}

/// Paints the weapon line: its name, then its uses right-aligned (in the
/// warning colour once none are left).
fn paint_panel_weapon(ctx: &Ctx, weapon: &MenuHeader, buf: &mut GlyphBuffer, y: i32) {
    let c = |u| ctx.palette.get(u);
    let uses = weapon.uses.as_ref();
    let uses_w = uses.map_or(0, |u| text_width(&u.text, buf.widths()));
    let name_w = PANEL_WEAPON_W.saturating_sub(uses_w + 1).min(TEXT_W);
    // The weapon's icon before its name, in the picture look (1382).
    let icon = frames::icons::draw_kind(ctx, buf, weapon.icon, (TEXT_X, y));
    let name_w = name_w.saturating_sub(usize::try_from(icon).unwrap_or(0));
    // check-text: not a data name (the view's own)
    print_clipped(
        buf,
        (TEXT_X + icon, y),
        name_w,
        &weapon.name,
        c(UiColor::Text),
    );
    if let Some(uses) = uses {
        let color = if uses.spent {
            UiColor::HpLow
        } else {
            UiColor::Text
        };
        let at = TEXT_X + i32::try_from(PANEL_WEAPON_W - uses_w).unwrap_or(0);
        print_clipped(buf, (at, y), uses_w, &uses.text, c(color));
    }
}

/// Paints the boxes over the map: the unit list, the objective page (the
/// notes under it), a question or the info screen, then the battle notes
/// box and the banner.
fn paint_dialogs(ctx: &Ctx, view: &BattleView, buf: &mut GlyphBuffer) {
    if let Some(m) = &view.menu
        && m.place == MenuPlace::Centred
    {
        paint_centred_menu(ctx, m, buf);
    }
    match &view.dialog {
        Some(DialogView::Objective(o)) => {
            let mut lines: Vec<_> = objective::padded(&o.lines, ctx.widths())
                .into_iter()
                .chain(o.village.clone())
                .chain([o.turn.clone()])
                .map(|l| (l.into(), UiColor::Text))
                .collect();
            if let Some(notes) = &o.notes {
                lines.push((StyledText::new(), UiColor::Text));
                lines.push((notes.title.as_str().into(), UiColor::TextDim));
                let text = notes
                    .lines
                    .iter()
                    .map(|l| (l.as_str().into(), UiColor::Text));
                lines.extend(text);
            }
            let (_, h) = dialog_size(&o.title, &lines, buf.widths());
            let top = notes_top(ctx, view, h);
            draw_dialog_at(ctx, buf, &o.title, &lines, top);
        }
        Some(DialogView::Question(q)) => {
            let lines = [
                (q.text.as_str().into(), UiColor::Text),
                (q.keys.clone().unwrap_or_default(), UiColor::TextDim),
            ];
            draw_dialog(ctx, buf, "", &lines);
        }
        None => {}
    }
    if let Some(i) = &view.info {
        info::paint(ctx, i, buf);
    }
    if let Some(notes) = &view.notes {
        paint_notes(ctx, view, notes, buf);
    }
    if let Some(b) = &view.banner {
        paint_banner(ctx, b, buf);
    }
}

/// Paints the battle notes box, off the rows of the units they are about.
fn paint_notes(ctx: &Ctx, view: &BattleView, notes: &NotesView, buf: &mut GlyphBuffer) {
    let lines: Vec<_> = notes
        .lines
        .iter()
        .map(|l| (l.as_str().into(), UiColor::Text))
        .collect();
    let (_, h) = dialog_size(&notes.title, &lines, buf.widths());
    let top = notes_top(ctx, view, h);
    draw_dialog_at(ctx, buf, &notes.title, &lines, top);
}

/// The top row of a box `h` rows tall listing the battle notes: off the
/// rows of the units they are about ([`box_top`]), where the map skin has
/// their tiles.
fn notes_top(ctx: &Ctx, view: &BattleView, h: i32) -> i32 {
    let rows: Vec<i32> = view
        .noted
        .iter()
        .filter_map(|&pos| ctx.game.map_skin.tile_cells(&view.scene, MAP_VIEW, pos))
        .map(|cells| cells.y)
        .collect();
    box_top_in(map_boxes(ctx), h, &rows)
}

/// The top row of a box `h` rows tall centred on the map view.
pub const fn centred_top(h: i32) -> i32 {
    MAP_VIEW.y + (MAP_VIEW.h - h) / 2
}

/// The top row of a box `h` rows tall that lists the notes: centred on the
/// map view, unless it would then cover one of `rows` (the screen rows of
/// the units the notes are about); then one row from the top of the view,
/// or one row from its bottom, whichever covers none of them. Centred if
/// every place covers one.
pub fn box_top(h: i32, rows: &[i32]) -> i32 {
    box_top_in(MAP_VIEW, h, rows)
}

/// [`box_top`] in the map area `area` (the Playdate's whole screen,
/// ticket 1038).
pub fn box_top_in(area: Rect, h: i32, rows: &[i32]) -> i32 {
    let centred = area.y + (area.h - h) / 2;
    let top = area.y + 1;
    let bottom = area.y + area.h - h - 1;
    let clear = |y: i32| !rows.iter().any(|&r| r >= y && r < y + h);
    [centred, top, bottom]
        .into_iter()
        .find(|&y| clear(y))
        .unwrap_or(centred)
}

/// The size (width, height) of the [`paint_text_box`] box of `lines`
/// under `title`, in cells.
pub fn dialog_size(
    title: &str,
    lines: &[(StyledText, UiColor)],
    widths: &CellWidths,
) -> (i32, i32) {
    let widest = lines
        .iter()
        .map(|(l, _)| l.width(widths))
        .chain(core::iter::once(text_width(title, widths) + 2))
        .max()
        .unwrap_or(0);
    let w = i32::try_from(widest).unwrap_or(0) + 4;
    let h = i32::try_from(lines.len()).unwrap_or(0) + 4;
    (w, h)
}

/// Draws a box of `lines` (text and colour) centred on the map view, one
/// blank column and row inside a double border; `title` over the top
/// border.
fn draw_dialog(ctx: &Ctx, buf: &mut GlyphBuffer, title: &str, lines: &[(StyledText, UiColor)]) {
    let (_, h) = dialog_size(title, lines, buf.widths());
    let area = map_boxes(ctx);
    draw_dialog_at(ctx, buf, title, lines, area.y + (area.h - h) / 2);
}

/// [`draw_dialog`], with the box's top border on row `top` instead of
/// centred top to bottom.
fn draw_dialog_at(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    title: &str,
    lines: &[(StyledText, UiColor)],
    top: i32,
) {
    let c = |u| ctx.palette.get(u);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg))
        .with_border(c(UiColor::PanelBorder))
        .with_title(c(UiColor::TextHighlight));
    let look = frames::framed(ctx, frames::PANEL, look);
    paint_text_box(ctx, buf, (map_boxes(ctx), top), title, lines, &look);
}

/// The game's box sized to its text (the battle's questions and notes,
/// class change's question): `lines` (text and colour) one blank column
/// and row inside `look`'s border, `title` over the top border, the box
/// centred across `area` with its top border on row `top`.
pub fn paint_text_box(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (area, top): (Rect, i32),
    title: &str,
    lines: &[(StyledText, UiColor)],
    look: &PanelLook,
) {
    let (w, h) = dialog_size(title, lines, buf.widths());
    let rect = Rect::new(area.x + (area.w - w) / 2, top, w, h);
    buf.panel(rect, look, Some(title).filter(|t| !t.is_empty()));
    for (y, (line, color)) in (rect.y + 2..).zip(lines) {
        let colors = ctx.palette.text_colors_on(ctx.palette.get(*color), look.bg);
        buf.print_styled(rect.x + 2, y, line, colors);
    }
}

/// Paints `shown`'s menu centred on the map view (on the boxes' room in
/// the picture look, [`map_boxes`]).
fn paint_centred_menu(ctx: &Ctx, shown: &BattleMenuView, buf: &mut GlyphBuffer) {
    let (w, h) = frames::menu_size(ctx, &shown.menu, &shown.icons);
    let area = map_boxes(ctx);
    let x = area.x + (area.w - w) / 2;
    let y = area.y + (area.h - h) / 2;
    let look = frames::framed(ctx, frames::MENU, menu::glyph::look(ctx));
    frames::paint_menu_in(ctx, &shown.menu, buf, (x, y), &look, &shown.icons);
}

/// The colour of a banner announcing `kind`: the phase's faction's, or
/// lit for a victory and the warning colour for a defeat.
pub const fn banner_color(kind: BannerKind) -> UiColor {
    match kind {
        BannerKind::Phase { phase, .. } => match phase {
            Phase::Player => UiColor::Player,
            Phase::Enemy => UiColor::Enemy,
            Phase::Beast => UiColor::Beast,
            Phase::Other => UiColor::Ally,
        },
        BannerKind::Outcome(Outcome::Victory) => UiColor::TextHighlight,
        BannerKind::Outcome(Outcome::Defeat) => UiColor::HpLow,
        BannerKind::Objective => UiColor::Player,
    }
}

/// Paints the banner centred on the map view, in a double box of its
/// colour.
fn paint_banner(ctx: &Ctx, banner: &BannerView, buf: &mut GlyphBuffer) {
    if banner.kind == BannerKind::Objective {
        paint_objective_banner(ctx, banner, buf);
        return;
    }
    let c = |u| ctx.palette.get(u);
    let rect = Rect::new(
        MAP_VIEW.x + (MAP_VIEW.w - BANNER_W) / 2,
        MAP_VIEW.y + (MAP_VIEW.h - BANNER_H) / 2,
        BANNER_W,
        BANNER_H,
    );
    let color = banner_color(banner.kind);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg));
    buf.panel(
        rect,
        &frames::framed(ctx, frames::PANEL, look.with_border(c(color))),
        None,
    );
    let row = |dy| Rect::new(rect.x, rect.y + dy, rect.w, 1);
    buf.print_centered(row(2), &banner.title, c(color));
    buf.print_centered(row(3), &banner.subtitle, c(UiColor::Text));
}

/// The objective banner's size for `lines` under `title`: the lines,
/// their labels in a column ([`objective::label_width`]), a border and two
/// blank columns each side; the title, a blank row, the lines and a blank
/// row between borders.
pub fn objective_banner_size(
    title: &str,
    lines: &[ObjectiveLine],
    widths: &CellWidths,
) -> (i32, i32) {
    let cells = |s: &str| to_i32(text_width(s, widths));
    let w = objective::padded(lines, widths)
        .iter()
        .map(|l| cells(l))
        .chain([cells(title)])
        .max()
        .unwrap_or(0);
    let rows = i32::try_from(lines.len()).unwrap_or(0);
    (w + 6, rows + 6)
}

/// Paints the objective banner (0481) centred on the map view: the title
/// in the banner's colour, then each line, its label highlighted.
fn paint_objective_banner(ctx: &Ctx, banner: &BannerView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let bg = frames::bg(ctx, frames::PANEL);
    let (w, h) = objective_banner_size(&banner.title, &banner.lines, buf.widths());
    let area = map_boxes(ctx);
    let rect = Rect::new(area.x + (area.w - w) / 2, area.y + (area.h - h) / 2, w, h);
    let color = banner_color(banner.kind);
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), c(UiColor::PanelBg));
    buf.panel(
        rect,
        &frames::framed(ctx, frames::PANEL, look.with_border(c(color))),
        None,
    );
    buf.print_centered(
        Rect::new(rect.x, rect.y + 2, rect.w, 1),
        &banner.title,
        c(color),
    );
    let indent = i32::try_from(objective::label_width(&banner.lines, ctx.widths())).unwrap_or(0);
    for (y, l) in (rect.y + 4..).zip(&banner.lines) {
        buf.print(rect.x + 3, y, &l.label, c(UiColor::TextHighlight), bg);
        buf.print(rect.x + 3 + indent, y, &l.text, c(UiColor::Text), bg);
    }
}

/// Paints the bar under the map and panel (0445): the toggles' row, the
/// danger-zone hint from where the help starts and auto-end above the
/// help's end turn, or a combat's or a preview's line at its left; then
/// the help row. A note or a warning is painted over the map just above
/// the bar.
fn paint_bar(ctx: &Ctx, view: &BattleView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let black = c(UiColor::Black);
    buf.fill_rect(HELP_BAR, Cell::new(' ', c(UiColor::Text), black));
    if let Some(t) = &view.toggles {
        let colors = || ctx.palette.text_colors_on(c(UiColor::TextDim), black);
        buf.print_styled(1, HELP_BAR.y, &t.left, colors());
        if let Some((auto_end, column)) = &t.auto_end {
            let x = 1 + i32::try_from(*column).unwrap_or(0);
            buf.print_styled(x, HELP_BAR.y, auto_end, colors());
        }
    }
    match &view.message {
        Some(m) if m.kind == MessageKind::Said => {
            buf.print(1, HELP_BAR.y, &m.text, c(UiColor::Text), black);
        }
        Some(m) if m.kind == MessageKind::Toast => paint_note(ctx, &m.text, buf),
        Some(m) => paint_warning(ctx, &m.text, buf),
        None => {}
    }
    paint_help(ctx, &view.help, view.debug_hint.as_ref(), buf);
}

/// Paints a note on a shaded strip across the map's bottom rows, just
/// above the bar: one row, more if it has to wrap to the map's width.
fn paint_note(ctx: &Ctx, text: &str, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (fg, bg) = (c(UiColor::TextHighlight), c(UiColor::PanelBg));
    let lines = wrap_words(text, MESSAGE_W, buf.widths());
    let rows = i32::try_from(lines.len()).unwrap_or(1);
    let top = HELP_BAR.y - rows;
    buf.fill_rect(
        Rect::new(MAP_VIEW.x, top, MAP_VIEW.w, rows),
        Cell::new(' ', fg, bg),
    );
    for (y, line) in (top..).zip(&lines) {
        buf.print(MAP_VIEW.x + 1, y, line, fg, bg);
    }
}

/// Paints a warning in a box at the map's bottom left, just above the
/// bar, wrapped to fit inside the map.
fn paint_warning(ctx: &Ctx, text: &str, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (fg, bg) = (c(UiColor::TextHighlight), frames::bg(ctx, frames::PANEL));
    // Just above the bar, as wide as the map lets it; in the picture look
    // in the boxes' room ([`map_boxes`]).
    let area = map_boxes(ctx);
    let room = WARNING_W - usize::try_from(MAP_VIEW.w - area.w).unwrap_or(0);
    let lines = wrap_words(text, room, buf.widths());
    let cells = |s: &String| buf.text_cells(s);
    let w = lines.iter().map(cells).max().unwrap_or(0) + 4;
    let h = i32::try_from(lines.len()).unwrap_or(1) + 2;
    let bottom = area.y + area.h;
    let rect = Rect::new(area.x, bottom - h, w, h);
    let look = PanelLook::new(BoxStyle::Single, fg, c(UiColor::PanelBg)).with_border(fg);
    buf.panel(rect, &frames::framed(ctx, frames::PANEL, look), None);
    for (y, line) in (rect.y + 1..).zip(&lines) {
        buf.print(rect.x + 2, y, line, fg, bg);
    }
}

/// The widest line of a note: the map's width less a blank column each
/// side.
const MESSAGE_W: usize = MAP_VIEW.w.unsigned_abs() as usize - 2;

/// The widest line of a warning: the map's width less the box's border
/// and a blank column each side.
const WARNING_W: usize = MAP_VIEW.w.unsigned_abs() as usize - 4;

#[cfg(test)]
mod apart_tests;
#[cfg(test)]
pub(crate) mod tests;
