//! The glyph look of the world map (Nick, ticket 1007,
//! `docs/design/look-and-feel.md` *The world map*): the map's ground in
//! terrain glyphs on the left, the roads as a shaded band outlined by
//! lines (the same width across and down), each place a symbol plate of
//! its kind's colour with its level marker above, the army the lead's two
//! letters on a blue plate under a `▼` flag, the cursor's corner marks round
//! the plate under it; a place not open yet greyed, its road dimmed; the panel on the right, a list open over the map,
//! the help line at the bottom. Everything about the look lives here;
//! nothing here decides what the screen shows (ADR-0054).

use trpg_content::WorldMapDef;
use trpg_core::Pos;

use super::view::{ListView, PlaceMark, WorldMapView};
use crate::color::{Rgb, UiColor};
use crate::frames;
use crate::glyph_buffer::{BoxStyle, Cell, GlyphBuffer, Layer, Overlay, PanelLook, PxRect, Rect};
use crate::prelude::*;
use crate::screen::Ctx;

/// The map's part of the screen, in cells: where the battle's map view is.
pub const MAP: Rect = crate::screens::battle::layout::MAP_VIEW;
/// The panel beside the map: where the battle's side panel is.
pub const PANEL: Rect = crate::screens::battle::layout::SIDE_PANEL;
/// The panel in the picture look (ticket 1460), as the battle's side
/// panel: a row down, so its title's plate lies whole on the screen, and
/// a row shorter.
pub const PANEL_FRAMED: Rect = Rect::new(PANEL.x, PANEL.y + 1, PANEL.w, PANEL.h - 2);
/// Where a list open over the map starts (its title's row).
pub(super) const LIST: (i32, i32) = (36, 4);
/// A cell's size in pixels.
pub(super) const CELL: (i32, i32) = (8, 16);
/// The road band's width in pixels, across and down (TUNABLE).
pub const ROAD_PX: i32 = 12;
/// How far the band's shade goes from the ground toward the road's color.
const ROAD_SHADE: f32 = 0.25;
/// A place's plate: as wide as two cells, centred on its own.
pub(super) const PLATE_PX: (i32, i32) = (16, 16);
/// The army's plate, round its two letters.
const ARMY_PX: i32 = 24;
/// How long each arm of the cursor's corner marks is, in pixels.
const ARM: i32 = 3;

/// Where the map's cell `(0, 0)` is on the screen: the map centred in
/// [`MAP`].
pub fn origin(def: &WorldMapDef) -> (i32, i32) {
    let (w, h) = def.size;
    (
        MAP.x + (MAP.w - w).max(0) / 2,
        MAP.y + (MAP.h - h).max(0) / 2,
    )
}

/// A number from 0 to 99 for cell `(x, y)`, the same every frame: which
/// cells of a ground show a glyph.
fn speckle(x: i32, y: i32) -> u32 {
    let h = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)).unsigned_abs();
    ((h.wrapping_mul(2_654_435_761) >> 16) & 0xffff) % 100
}

// check-text: not player text (palette colour names)
/// The glyph, color and background names of ground `name` at `(x, y)`.
pub(super) fn ground(name: &str, x: i32, y: i32) -> (char, &'static str, &'static str) {
    let s = speckle(x, y);
    match name {
        "forest" => (if s < 75 { '♣' } else { ' ' }, "forest", "forest_bg"),
        "thicket" => ('♠', "thicket", "thicket_bg"),
        "mountain" => (if s < 35 { '^' } else { ' ' }, "mountain", "mountain_bg"),
        "peak" => (if s < 60 { '▲' } else { '^' }, "peak", "peak_bg"),
        "water" => ('≈', "water", "water_bg"),
        "sea" => (if s < 25 { '≈' } else { ' ' }, "water", "sea"),
        _ => match s {
            0..12 => ('.', "grass", "grass_bg"),
            12..18 => (',', "grass", "grass_bg"),
            _ => (' ', "grass", "grass_bg"),
        },
    }
}

// check-text: not player text (palette colour names)
/// The plate's color name and symbol of a place's mark.
pub(super) fn plate(mark: PlaceMark) -> (&'static str, char) {
    match mark {
        PlaceMark::StoryBattle => ("text_highlight", '‼'),
        PlaceMark::FixedSkirmish => ("enemy", '!'),
        PlaceMark::RandomSkirmish => ("text_dim", '?'),
        PlaceMark::SideQuest => ("ally", '♥'),
        PlaceMark::Town => ("wood", '⌂'),
        PlaceMark::Capital => ("fort", '⌂'),
        PlaceMark::Cleared => ("panel_border", '·'),
        PlaceMark::Empty => ("path", '●'),
    }
}

// check-text: not player text (palette colour names)
// check-text: not player text (a palette colour name)
/// The colour name of a place not open yet, and of its road's edge.
pub(super) const LOCKED: &str = "text_dim";

// check-text: not player text (palette colour names)
/// The level marker's color name of a place's mark.
pub(super) fn level_ink(mark: PlaceMark) -> &'static str {
    match mark {
        PlaceMark::SideQuest => "ally",
        PlaceMark::FixedSkirmish => "enemy",
        PlaceMark::RandomSkirmish => "text_dim",
        _ => "text_highlight",
    }
}

/// The pixel rectangle of a plate `w` pixels wide centred on cell `pos`.
pub(super) fn plate_px(pos: Pos, w: i32) -> PxRect {
    let (cw, ch) = CELL;
    PxRect::new(
        pos.x * cw + cw / 2 - w / 2,
        pos.y * ch,
        w,
        PLATE_PX.1.min(ch),
    )
}

/// The army's plate with its two letters' first cell at `army`: round
/// both letters, the cell beside its own.
pub(super) fn army_px(army: Pos) -> PxRect {
    let rect = plate_px(army, ARMY_PX);
    PxRect::new(rect.x + CELL.0 / 2, rect.y, rect.w, rect.h)
}

/// The cells a road `cells` (its turns) runs through, end to end.
pub(super) fn road_cells(cells: &[Pos]) -> Vec<Pos> {
    let mut out = Vec::new();
    for pair in cells.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (dx, dy) = ((b.x - a.x).signum(), (b.y - a.y).signum());
        // A count of steps, not a walk until `b`: a step that misses `b`
        // (a bent road, or a mutant in CI) can't run on forever.
        let steps = (b.x - a.x).abs().max((b.y - a.y).abs());
        out.extend((0..=steps).map(|t| Pos::new(a.x + dx * t, a.y + dy * t)));
    }
    out
}

/// The band of a road's run from `a` to `b` (screen cells), `grow` pixels
/// bigger all round.
pub(super) fn run_px(a: Pos, b: Pos, grow: i32) -> PxRect {
    let (cw, ch) = CELL;
    let centre = |p: Pos| (p.x * cw + cw / 2, p.y * ch + ch / 2);
    let ((ax, ay), (bx, by)) = (centre(a), centre(b));
    let half = ROAD_PX / 2 + grow;
    let (x0, y0) = (ax.min(bx) - half, ay.min(by) - half);
    PxRect::new(
        x0,
        y0,
        (ax - bx).abs() + half * 2,
        (ay - by).abs() + half * 2,
    )
}

/// Paints `view` over the whole of `buf`.
pub fn paint(ctx: &Ctx, view: &WorldMapView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let named = |n: &str| ctx.palette.lookup(n).unwrap_or_else(|| c(UiColor::Text));
    let black = c(UiColor::Black);
    buf.fill_rect(buf.bounds(), Cell::new(' ', c(UiColor::Text), black));
    if let Some(def) = ctx.game.content.worldmaps.get(&view.map) {
        paint_map(ctx, view, def, buf, &named);
    }
    paint_panel(ctx, view, buf);
    if let Some(list) = &view.list {
        paint_list(ctx, list, buf);
    }
    let bottom = i32::from(buf.height()) - 1;
    buf.print_styled(
        1,
        bottom,
        &view.help,
        ctx.palette.text_colors_on(c(UiColor::Text), black),
    );
}

/// The map: its ground, roads, places, army and cursor.
fn paint_map(
    ctx: &Ctx,
    view: &WorldMapView,
    def: &WorldMapDef,
    buf: &mut GlyphBuffer,
    named: &dyn Fn(&str) -> Rgb,
) {
    let (ox, oy) = origin(def);
    let on_screen = |p: Pos| Pos::new(p.x + ox, p.y + oy);
    paint_ground(def, (ox, oy), buf, named);
    let blank = |buf: &mut GlyphBuffer, p: Pos| put(buf, p, ' ', None);
    // The ground's glyphs give way to the roads (a run down is wider
    // than its cell, so its neighbours' too).
    let roads = view.roads.iter().chain(&view.locked_roads);
    for pair in roads.flat_map(|r| r.windows(2)) {
        let (a, b) = (on_screen(pair[0]), on_screen(pair[1]));
        for p in road_cells(&[a, b]) {
            blank(buf, p);
            if a.x == b.x {
                blank(buf, Pos::new(p.x - 1, p.y));
                blank(buf, Pos::new(p.x + 1, p.y));
            }
        }
    }
    let ink = named("panel_bg");
    for place in &view.places {
        let p = on_screen(place.pos);
        for x in p.x - 1..=p.x + 1 {
            blank(buf, Pos::new(x, p.y));
        }
        let (color, symbol) = plate(place.mark);
        let color = if place.locked { LOCKED } else { color };
        // An empty place is a dot on the road, with no plate.
        let fg = if place.mark == PlaceMark::Empty {
            named(color)
        } else {
            ink
        };
        put(buf, p, symbol, Some(fg));
        if let Some(level) = &place.level {
            let len = buf.text_cells(level);
            let x = p.x - (len - 1) / 2;
            for (i, ch) in level.chars().enumerate() {
                let at = Pos::new(x + i32::try_from(i).unwrap_or(0), p.y - 1);
                put(buf, at, ch, Some(named(level_ink(place.mark))));
            }
        }
    }
    let army = on_screen(view.army);
    let player = ctx.palette.get(UiColor::Player);
    for (i, ch) in view.army_label.chars().take(2).enumerate() {
        let x = army.x + i32::try_from(i).unwrap_or(0);
        put(buf, Pos::new(x, army.y), ch, Some(ink));
    }
    for dx in [-1, 2] {
        blank(buf, Pos::new(army.x + dx, army.y));
    }
    put(buf, Pos::new(army.x, army.y - 1), '▼', Some(player));
    // The pictures in pixels, under the glyphs: every road's outline
    // first, then its band (so roads that meet join), then the plates.
    // The roads not open yet first, dimmed, so open roads that meet them
    // are drawn over them.
    let runs = |roads: &[Vec<Pos>]| -> Vec<(Pos, Pos)> {
        let pairs = roads.iter().flat_map(|r| r.windows(2));
        pairs.map(|p| (on_screen(p[0]), on_screen(p[1]))).collect()
    };
    let shade = named("road_bg").lerp(named("road"), ROAD_SHADE);
    paint_bands(
        buf,
        &runs(&view.locked_roads),
        named(LOCKED),
        named("road_bg"),
    );
    paint_bands(
        buf,
        &runs(&view.roads),
        ctx.palette.get(UiColor::Path),
        shade,
    );
    for place in view.places.iter().filter(|p| p.mark != PlaceMark::Empty) {
        let (color, _) = plate(place.mark);
        let color = if place.locked { LOCKED } else { color };
        let rect = plate_px(on_screen(place.pos), PLATE_PX.0);
        buf.add_overlay(Overlay::new(rect, named(color), Layer::Under));
    }
    let army_rect = army_px(army);
    buf.add_overlay(Overlay::new(army_rect, player, Layer::Under));
    let cursor = if view.cursor_on_army {
        army_rect
    } else {
        plate_px(on_screen(view.cursor), PLATE_PX.0)
    };
    paint_cursor(ctx, cursor, view.cursor_brightness, buf);
}

/// The cursor's corner marks round `rect`, as bright as `brightness`.
fn paint_cursor(ctx: &Ctx, rect: PxRect, brightness: f32, buf: &mut GlyphBuffer) {
    let dark = ctx.palette.get(UiColor::Black);
    let color = ctx
        .palette
        .get(UiColor::Cursor)
        .lerp(dark, 1.0 - brightness);
    for arm in corner_arms(rect) {
        buf.add_overlay(Overlay::new(arm, color, Layer::Over));
    }
}

/// Writes `glyph` into the cell at `p`, in `fg` (or the cell's own
/// colour), keeping the cell's background; nothing off the buffer.
pub(super) fn put(buf: &mut GlyphBuffer, p: Pos, glyph: char, fg: Option<Rgb>) {
    if let Some(cell) = buf.get(p.x, p.y).copied() {
        let fg = fg.unwrap_or(cell.fg);
        buf.set(p.x, p.y, Cell { glyph, fg, ..cell });
    }
}

/// The map's ground in its cells, cell `(0, 0)` at `(ox, oy)`.
fn paint_ground(
    def: &WorldMapDef,
    (ox, oy): (i32, i32),
    buf: &mut GlyphBuffer,
    named: &dyn Fn(&str) -> Rgb,
) {
    let (w, h) = def.size;
    for y in 0..h {
        for x in 0..w {
            let (ch, fg, bg) = ground(def.ground_at(Pos::new(x, y)), x, y);
            buf.set(ox + x, oy + y, Cell::new(ch, named(fg), named(bg)));
        }
    }
}

/// Road bands along `runs`: every run's outline in `edge` first, then
/// every band in `band`, so roads that meet join.
fn paint_bands(buf: &mut GlyphBuffer, runs: &[(Pos, Pos)], edge: Rgb, band: Rgb) {
    for &(a, b) in runs {
        buf.add_overlay(Overlay::new(run_px(a, b, 1), edge, Layer::Under));
    }
    for &(a, b) in runs {
        buf.add_overlay(Overlay::new(run_px(a, b, 0), band, Layer::Under));
    }
}

/// The eight 1 px arms of corner marks just outside `rect`.
pub(super) fn corner_arms(rect: PxRect) -> [PxRect; 8] {
    let (l, t) = (rect.x - 1, rect.y);
    let (r, b) = (rect.x + rect.w, rect.y + rect.h - 1);
    let across = |x, y| PxRect::new(x, y, ARM, 1);
    let down = |x, y| PxRect::new(x, y, 1, ARM);
    [
        across(l, t),
        down(l, t),
        across(r - ARM + 1, t),
        down(r, t),
        across(l, b),
        down(l, b - ARM + 1),
        across(r - ARM + 1, b),
        down(r, b - ARM + 1),
    ]
}

/// The list's box at [`LIST`], its title on a tab above it.
pub(super) fn paint_list(ctx: &Ctx, list: &ListView, buf: &mut GlyphBuffer) {
    let colors = (
        ctx.palette.get(UiColor::TextHighlight),
        frames::bg(ctx, frames::PANEL),
    );
    frames::title_at(ctx, buf, (LIST.0 + 1, LIST.1), &list.title, colors);
    frames::paint_menu(ctx, &list.menu, buf, (LIST.0, LIST.1 + 1), frames::PANEL);
}

/// The panel: the place under the cursor.
pub(super) fn paint_panel(ctx: &Ctx, view: &WorldMapView, buf: &mut GlyphBuffer) {
    let c = |u| ctx.palette.get(u);
    let (border, bg) = (c(UiColor::PanelBorderFocus), frames::bg(ctx, frames::PANEL));
    let look = PanelLook::new(BoxStyle::Double, c(UiColor::Text), bg).with_border(border);
    let at = frames::place(ctx, PANEL, PANEL_FRAMED);
    buf.panel(at, &frames::framed(ctx, frames::PANEL, look), None);
    let panel = &view.panel;
    let top = Rect::new(at.x, at.y, at.w, 1);
    frames::centred_title(ctx, buf, top, &panel.title, c(UiColor::TextHighlight));
    let x = at.x + 2;
    buf.print(x, at.y + 1, &panel.act, c(UiColor::TextDim), bg);
    buf.print(x, at.y + 3, &panel.kind, c(UiColor::TextHighlight), bg);
    for (i, line) in panel.lines.iter().enumerate() {
        let y = at.y + 4 + i32::try_from(i).unwrap_or(0);
        buf.print(x, y, line, c(UiColor::Text), bg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_runs_through_every_cell_between_its_turns() {
        let p = Pos::new;
        assert_eq!(
            road_cells(&[p(1, 1), p(1, 3), p(3, 3)]),
            [p(1, 1), p(1, 2), p(1, 3), p(1, 3), p(2, 3), p(3, 3)]
        );
    }

    /// The band is as wide across as down (Nick: not narrow one way and
    /// wide the other).
    #[test]
    fn the_road_band_is_as_wide_across_as_down() {
        let p = Pos::new;
        let across = run_px(p(1, 1), p(5, 1), 0);
        let down = run_px(p(1, 1), p(1, 5), 0);
        assert_eq!((across.h, down.w), (ROAD_PX, ROAD_PX));
    }

    /// A map smaller than the screen's map area is centred in it.
    #[test]
    fn a_small_map_is_centred() {
        let ctx = crate::screen::tests::ctx();
        let maps = &ctx.game.content.worldmaps;
        let area = crate::screens::battle::layout::MAP_VIEW;
        let centred = |w: i32, h: i32| ((area.w - w) / 2, (area.h - h) / 2);
        assert_eq!(origin(&maps["test_world"]), centred(70, 30));
        assert_eq!(origin(&maps["test_world_2"]), centred(40, 12));
    }

    /// Each sparse ground shows its glyph below its threshold and not at
    /// it (the share of cells that show one).
    #[test]
    fn each_ground_shows_its_glyph_below_its_threshold() {
        let cell_with = |s: u32| {
            (0..200)
                .flat_map(|x| (0..200).map(move |y| (x, y)))
                .find(|&(x, y)| speckle(x, y) == s)
                .expect("a cell")
        };
        for (name, threshold, below, at) in [
            ("forest", 75, '♣', ' '),
            ("mountain", 35, '^', ' '),
            ("peak", 60, '▲', '^'),
            ("sea", 25, '≈', ' '),
            ("plain", 12, '.', ','),
            ("plain", 18, ',', ' '),
        ] {
            let (x, y) = cell_with(threshold - 1);
            assert_eq!(ground(name, x, y).0, below, "{name} at {}", threshold - 1);
            let (x, y) = cell_with(threshold);
            assert_eq!(ground(name, x, y).0, at, "{name} at {threshold}");
        }
        assert_eq!(ground("thicket", 0, 0).0, '♠');
        assert_eq!(ground("water", 0, 0).0, '≈');
    }

    /// A road's cells, turn to turn, each turn listed once at the end of
    /// a run and again at the start of the next; a run of no length is
    /// its one cell.
    #[test]
    fn a_roads_cells_run_from_turn_to_turn() {
        let p = |x, y| Pos::new(x, y);
        assert_eq!(
            road_cells(&[p(5, 2), p(2, 2), p(2, 0), p(2, 0)]),
            [
                p(5, 2),
                p(4, 2),
                p(3, 2),
                p(2, 2),
                p(2, 2),
                p(2, 1),
                p(2, 0),
                p(2, 0)
            ]
        );
    }

    #[test]
    fn the_ground_speckle_is_a_percentage() {
        for x in 0..70 {
            for y in 0..30 {
                assert!(speckle(x, y) < 100);
            }
        }
    }
}
