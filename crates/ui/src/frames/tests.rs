//! The frame name → look helper (ticket 1380): the picture look, the
//! glyph look, and a build without the picture.

use shuyi_assets::image::{ImageInfo, ImageTable};
use trpg_content::frames::{Borders, NineSlice, UiFrames};

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::{BoxStyle, Sprite};
use crate::screen::tests::ctx;

/// The bought frames' stand-ins: the embedded `frames.ron` read over
/// images of the bought pictures' sizes, so a test sees what a build with
/// the art sees (never the art itself).
pub(crate) fn bought_frames() -> UiFrames {
    let panel = ImageInfo::new(96, 96);
    let images = ImageTable::new(
        [
            ("ui/panel.png", panel),
            ("ui/menu.png", panel),
            ("ui/map_menu.png", panel),
            ("ui/options.png", panel),
            ("ui/dialogue.png", panel),
            ("ui/portrait.png", ImageInfo::new(144, 144)),
            ("ui/plate.png", ImageInfo::new(33, 32)),
            ("ui/focus.png", ImageInfo::new(78, 18)),
            ("ui/hand.png", ImageInfo::new(28, 20)),
            ("ui/gauge.png", ImageInfo::new(142, 26)),
            ("ui/gauge_green.png", ImageInfo::new(1, 4)),
            ("ui/gauge_gold.png", ImageInfo::new(1, 4)),
            ("ui/gauge_red.png", ImageInfo::new(1, 4)),
            ("ui/icons/sword.png", ImageInfo::new(16, 16)),
            ("ui/icons/spear.png", ImageInfo::new(16, 16)),
            ("ui/icons/axe.png", ImageInfo::new(16, 16)),
            ("ui/icons/bow.png", ImageInfo::new(16, 16)),
            ("ui/icons/gauntlet.png", ImageInfo::new(16, 16)),
            ("ui/icons/armor.png", ImageInfo::new(16, 16)),
            ("ui/icons/accessory.png", ImageInfo::new(16, 16)),
            ("ui/icons/consumable.png", ImageInfo::new(16, 16)),
            ("ui/icons/seal.png", ImageInfo::new(16, 16)),
        ]
        .into(),
    );
    trpg_content::frames::load(&images).unwrap()
}

/// [`ctx`] with the bought frames' stand-ins.
pub(crate) fn framed_ctx() -> Ctx {
    let mut c = ctx();
    c.game.content.frames = bought_frames();
    c
}

/// Asserts that the window on the cells `window` wears the frame `image`
/// (its picture's path, `ui/panel.png`): the picture's sprites lie over
/// the window widened by the frame's outset (5 console pixels) and cover
/// all of it, and none lies over its inside cells. Only the sprites shown
/// within that widened window count, so a screen's other windows in the
/// same frame (side by side, or inside this one) are left out.
pub(crate) fn assert_framed(buf: &GlyphBuffer, image: &str, window: Rect) {
    let (cw, ch) = buf.spec().cell_px();
    let outer = Rect::new(
        window.x * cw - 5,
        window.y * ch - 5,
        window.w * cw + 10,
        window.h * ch + 10,
    );
    let inside = Rect::new(
        (window.x + 1) * cw,
        (window.y + 1) * ch,
        (window.w - 2) * cw,
        (window.h - 2) * ch,
    );
    let shown = outer.intersect(&buf.pixel_bounds());
    let within = |s: &Sprite| shown.is_some_and(|o| s.clip.intersect(&o) == Some(s.clip));
    let parts: Vec<_> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == image && within(s))
        .collect();
    assert_ne!(parts.len(), 0, "no {image} sprite for {window:?}");
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for s in &parts {
        x0 = x0.min(s.dest.x);
        y0 = y0.min(s.dest.y);
        x1 = x1.max(s.dest.x + s.dest.w);
        y1 = y1.max(s.dest.y + s.dest.h);
        assert_eq!(
            s.clip.intersect(&inside),
            None,
            "{image} over the inside: {s:?}"
        );
    }
    let bounds = buf.pixel_bounds();
    let expected = outer.intersect(&bounds).unwrap();
    let found = Rect::new(x0, y0, x1 - x0, y1 - y0)
        .intersect(&bounds)
        .unwrap();
    assert_eq!(found, expected, "{image} around {window:?}");
}

/// Asserts that a title plate (`ui/plate.png`) lies behind the text on the
/// cells `text` (the plate whose body starts nearest it, when a screen has
/// several titles).
pub(crate) fn assert_plated(buf: &GlyphBuffer, text: Rect) {
    let (cw, ch) = buf.spec().cell_px();
    let behind = Rect::new(text.x * cw, text.y * ch, text.w * cw, ch);
    let plate: Vec<_> = buf
        .sprites()
        .into_iter()
        .filter(|s| s.image.path() == "ui/plate.png")
        .collect();
    let off = |s: &&Sprite| ((s.dest.x - behind.x).abs(), (s.dest.y - behind.y).abs());
    let body = plate.iter().filter(|s| s.src.w == 1).min_by_key(off);
    let body = body.unwrap_or_else(|| panic!("no plate behind {text:?}: {plate:?}"));
    assert_eq!(
        body.dest.y,
        behind.y - 8,
        "the title's row 8 px down the plate"
    );
    assert_eq!(body.dest.x, behind.x - 6, "6 px of body before the title");
    assert_eq!(body.dest.w, behind.w + 12, "and after it");
}

fn plain() -> PanelLook {
    PanelLook::new(BoxStyle::Double, Rgb::new(1, 2, 3), Rgb::new(4, 5, 6))
}

#[test]
fn the_picture_look_frames_a_window_with_its_fill_and_the_plate() {
    let c = framed_ctx();
    let look = framed(&c, PANEL, plain());
    let frame = look.frame.expect("a frame");
    assert_eq!(frame.outset, 5);
    assert_eq!(
        frame.slice.borders,
        Borders {
            left: 22,
            top: 33,
            right: 22,
            bottom: 32
        }
    );
    assert_eq!(look.bg, Rgb::new(0x3a, 0x2c, 0x36));
    assert_eq!(look.text, plain().text);
    let plate = look.plate.expect("a plate");
    assert_eq!((plate.pad, plate.text_top), (6, 8));
    assert_eq!(bg(&c, MAP_MENU), Rgb::new(0x26, 0x38, 0x57));
    assert_eq!(framed(&c, MENU, plain()).bg, Rgb::new(0x38, 0x2b, 0x33));
}

#[test]
fn the_glyph_look_keeps_the_lines() {
    let mut c = framed_ctx();
    c.change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    assert_eq!(framed(&c, PANEL, plain()), plain());
    assert_eq!(bg(&c, PANEL), c.palette.get(UiColor::PanelBg));
}

#[test]
fn without_the_picture_the_lines_stay_whatever_the_look() {
    let c = ctx();
    assert_eq!(c.settings().game.window_look, WindowLook::Pictures);
    assert_eq!(framed(&c, PANEL, plain()), plain());
    // One frame's picture missing: that window keeps its lines.
    let mut c = framed_ctx();
    c.game.content.frames.frames.remove(MENU);
    assert_eq!(framed(&c, MENU, plain()), plain());
    assert!(framed(&c, PANEL, plain()).frame.is_some());
}

#[test]
fn the_playdate_keeps_its_one_bit_windows() {
    let mut c = framed_ctx();
    c.game.skin_set = SkinSet::Playdate;
    assert_eq!(framed(&c, PANEL, plain()), plain());
}

#[test]
fn a_plate_goes_behind_a_skins_own_title() {
    let c = framed_ctx();
    let mut buf = GlyphBuffer::new(
        20,
        4,
        crate::glyph_buffer::Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    plate_behind(&c, &mut buf, Rect::new(5, 0, 8, 1));
    let sprites = buf.sprites();
    assert_eq!(sprites.len(), 3, "{sprites:?}");
    let slice: NineSlice = bought_frames().plate(TITLE).unwrap().slice;
    assert!(sprites.iter().all(|s| s.image == slice.picture.image));
    let mut glyphs = ctx();
    glyphs.game.content.frames = bought_frames();
    glyphs
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let mut buf = GlyphBuffer::new(
        20,
        4,
        crate::glyph_buffer::Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    plate_behind(&glyphs, &mut buf, Rect::new(5, 0, 8, 1));
    assert_eq!(buf.sprites().len(), 0);
}

/// Asserts that the menu `view` painted at `at` wears the side panel's
/// frame (1381: the menus outside the battle).
pub(crate) fn assert_menu_framed(c: &Ctx, buf: &GlyphBuffer, view: &MenuView, at: (i32, i32)) {
    let (w, h) = menu_glyph::size(c, view);
    assert_framed(buf, "ui/panel.png", Rect::new(at.0, at.1, w, h));
}

#[test]
fn a_fading_menu_fades_its_frame_with_it() {
    let c = framed_ctx();
    let menu: crate::widgets::Menu = crate::widgets::Menu::new(vec![
        crate::widgets::MenuItem::new("Start"),
        crate::widgets::MenuItem::new("Quit"),
    ]);
    let view = menu.view();
    let stale = crate::glyph_buffer::Cell::new('x', Rgb::new(9, 9, 9), Rgb::new(9, 9, 9));
    let at = (4, 4);
    let (w, h) = menu_glyph::size(&c, &view);
    // As the menu painted at once, but for its pictures' brightness.
    let mut whole = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu(&c, &view, &mut whole, at, PANEL);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&c, &view, &mut buf, at, PANEL, 0.5);
    assert_menu_framed(&c, &buf, &view, at);
    for y in 0..i32::from(buf.height()) {
        for x in 0..i32::from(buf.width()) {
            assert_eq!(buf.get(x, y), whole.get(x, y), "({x}, {y})");
        }
    }
    assert_eq!(buf.get(at.0 + w, at.1).unwrap().glyph, 'x', "past the box");
    assert_eq!(buf.get(at.0 + w - 1, at.1 + h - 1).unwrap().glyph, ' ');
    assert_eq!(buf.hits(), whole.hits(), "the pointer's areas");
    let dim: Vec<_> = buf.sprites().iter().map(|s| s.brightness).collect();
    assert_eq!(dim, vec![128; whole.sprites().len()]);
    let mut solid = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&c, &view, &mut solid, at, PANEL, 1.0);
    assert_eq!(solid.sprites(), whole.sprites());
    // The glyph look: the menu as it always was.
    let mut glyphs = ctx();
    glyphs.game.content.frames = bought_frames();
    glyphs
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let mut lines = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    paint_menu_fading(&glyphs, &view, &mut lines, at, PANEL, 0.5);
    let mut plain = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    let base = menu_glyph::look(&glyphs);
    menu_glyph::paint_with(&glyphs, &view, &mut plain, at.0, at.1, &base);
    assert_eq!(lines.get(at.0, at.1), plain.get(at.0, at.1));
    assert_eq!(lines.get(at.0 + w - 1, at.1 + h - 1).unwrap().glyph, '┘');
    assert_eq!(lines.sprites().len(), 0);
}

/// `screen` drawn on the PC's console with `c`.
pub(crate) fn drawn(
    screen: &dyn crate::screen::Screen<crate::screen::Shuyi>,
    c: &Ctx,
) -> GlyphBuffer {
    let dark = Rgb::new(0, 0, 0);
    let empty = crate::glyph_buffer::Cell::new(' ', dark, dark);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, empty);
    screen.draw(c, &mut buf);
    buf
}

/// Asserts that `buf` holds a menu and that every menu in it (each
/// widget's whole box, as it records it for the pointer) wears the side
/// panel's frame (1381).
pub(crate) fn assert_menus_framed(buf: &GlyphBuffer) {
    let (cw, ch) = buf.spec().cell_px();
    let boxes: Vec<_> = buf
        .hits()
        .iter()
        .filter(|h| h.item == shuyi_ui::frame::Hit::AREA)
        .map(|h| Rect::new(h.rect.x / cw, h.rect.y / ch, h.rect.w / cw, h.rect.h / ch))
        .collect();
    assert_ne!(boxes.len(), 0, "no menu");
    for window in boxes {
        assert_framed(buf, "ui/panel.png", window);
    }
}

/// Asserts that `buf` holds a whole frame of the picture `image` (its
/// four corners and four edges at least) and a title plate.
fn assert_wears(buf: &GlyphBuffer, image: &str) {
    let parts = buf
        .sprites()
        .iter()
        .filter(|s| s.image.path() == image)
        .count();
    assert!(parts >= 8, "{parts} {image} sprites");
    let plate = buf
        .sprites()
        .iter()
        .any(|s| s.image.path() == "ui/plate.png");
    assert!(plate, "a title plate");
}

/// The engine's boxes take their frames by kind through the game's hook
/// (1381): Options its slate frame, the text box `Panel_G`, the rest the
/// side panel's; and none while the windows wear lines.
#[test]
fn the_engines_boxes_take_their_frames_by_kind() {
    assert_eq!(engine_frame(PanelKind::Options), OPTIONS);
    assert_eq!(engine_frame(PanelKind::TextBox), DIALOGUE);
    for kind in [
        PanelKind::KeyBindings,
        PanelKind::LayoutPicker,
        PanelKind::Profiles,
        PanelKind::Question,
        PanelKind::NameEntry,
        PanelKind::Menu,
    ] {
        assert_eq!(engine_frame(kind), PANEL, "{kind:?}");
    }
    let mut c = framed_ctx();
    sync(&c);
    let options = c.panel_look(PanelKind::Options, plain());
    assert_eq!(options.bg, Rgb::new(0x31, 0x35, 0x3a), "slate");
    assert!(options.frame.is_some() && options.plate.is_some());
    let text_box = c.panel_look(PanelKind::TextBox, plain());
    assert_eq!(text_box.frame, framed(&c, DIALOGUE, plain()).frame);
    c.change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    sync(&c);
    assert_eq!(c.panel_look(PanelKind::Options, plain()), plain());
    c.change_settings(|s| s.game.window_look = WindowLook::Pictures)
        .unwrap();
    sync(&c);
    c.use_playdate_skins();
    assert_eq!(c.panel_look(PanelKind::Question, plain()), plain());
}

/// Options in its slate frame; key bindings, the layout picker and the
/// profile screen in the side panel's, each title on its plate (1381).
#[test]
fn the_engines_screens_wear_their_frames() {
    let c = framed_ctx();
    let options = drawn(&crate::screens::options::screen(), &c);
    assert_wears(&options, "ui/options.png");
    // Ticket 1460: Options' panel rises to the screen's top row to hold
    // this game's rows, and its title's plate reaches above the screen:
    // the engine places it (engine#3813, game 1463 checks it whole). Nothing
    // else is cut there.
    let found = super::guard_tests::problems(&options, &bought_frames(), &[]);
    let title = |p: &String| p.starts_with("plate at Rect { x: 162, y: -8,");
    assert!(found.iter().all(title), "{found:?}");
    let keys = crate::screens::key_bindings::screen(&c);
    let profile = crate::screens::profile::screen(&c);
    let picker = crate::screens::layout_picker::change(&c);
    for buf in [drawn(&keys, &c), drawn(&profile, &c), drawn(&picker, &c)] {
        assert_wears(&buf, "ui/panel.png");
        super::guard_tests::assert_apart(&buf, &[]);
    }
    // Told the windows wear lines, the same screens draw none.
    let mut lines = framed_ctx();
    lines
        .change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    let buf = drawn(&crate::screens::options::screen(), &lines);
    assert_eq!(buf.sprites().len(), 0);
}

/// The sprites of `image` (its path) in `buf`.
pub(crate) fn sprites_of(buf: &GlyphBuffer, image: &str) -> Vec<Sprite> {
    buf.sprites()
        .into_iter()
        .filter(|s| s.image.path() == image)
        .collect()
}

/// Asserts that the picture look's cursor is on the cells `row`: the bar
/// (`ui/focus.png`) under the text over exactly those cells, the hand
/// (`ui/hand.png`) over the glyphs just left of it at half a console
/// pixel, and the row's text white (ticket 1382).
pub(crate) fn assert_cursor_on(buf: &GlyphBuffer, row: Rect) {
    assert_cursor_at(buf, row);
    let text = (row.x..row.x + row.w).filter_map(|x| buf.get(x, row.y));
    assert!(
        text.clone().all(|c| c.fg == cursor::TEXT),
        "white text on {row:?}"
    );
}

/// [`assert_cursor_on`] but for the text's colour.
pub(crate) fn assert_cursor_at(buf: &GlyphBuffer, row: Rect) {
    let at = px(buf, row).unwrap();
    let bar = sprites_of(buf, "ui/focus.png");
    assert!(!bar.is_empty(), "no cursor bar");
    assert!(
        bar.iter()
            .all(|s| s.layer == crate::glyph_buffer::Layer::Under)
    );
    let x0 = bar.iter().map(|s| s.dest.x).min().unwrap();
    let y0 = bar.iter().map(|s| s.dest.y).min().unwrap();
    let x1 = bar.iter().map(|s| s.dest.x + s.dest.w).max().unwrap();
    let y1 = bar.iter().map(|s| s.dest.y + s.dest.h).max().unwrap();
    assert_eq!(
        Rect::new(x0, y0, x1 - x0, y1 - y0),
        at,
        "the bar over {row:?}"
    );
    let hand = sprites_of(buf, "ui/hand.png");
    assert_eq!(hand.len(), 1, "one hand: {hand:?}");
    let hand = hand[0];
    assert_eq!(hand.layer, crate::glyph_buffer::Layer::Over);
    assert_eq!((hand.src.w, hand.src.h), (28, 20));
    assert_eq!((hand.dest.w, hand.dest.h), (14, 10), "half a console pixel");
    assert_eq!(
        hand.dest.x + hand.dest.w,
        at.x - 1,
        "at rest, a pixel short"
    );
    assert_eq!(hand.dest.y, at.y + (at.h - 10) / 2, "centred on the row");
}

/// Ticket 1382: a menu painted with icons leaves two cells before each
/// label for its icon, and the cursor sits on its focused row; in the
/// glyph look neither.
#[test]
fn a_menu_in_the_picture_look_has_its_icons_and_its_cursor() {
    use crate::widgets::menu::MenuItemView;
    use icons::IconKind;
    use trpg_core::weapon::WeaponKind;
    let item = |label: &str, focused| {
        let mut item = MenuItemView::new(label.into());
        item.focused = focused;
        item
    };
    let view = MenuView::new(vec![item("Iron Sword", false), item("Vulnerary", true)]);
    let kinds = [
        Some(IconKind::Weapon(WeaponKind::Sword)),
        Some(IconKind::Consumable),
    ];
    let paint = |c: &Ctx| {
        let mut buf = GlyphBuffer::with_spec(
            ConsoleSpec::PC,
            Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
        );
        let look = framed(c, MENU, menu_glyph::look(c));
        paint_menu_in(c, &view, &mut buf, (4, 3), &look, &kinds);
        buf
    };
    let c = framed_ctx();
    let buf = paint(&c);
    let row = |y: i32| {
        (6..20)
            .map(|x| buf.get(x, y).unwrap().glyph)
            .collect::<String>()
    };
    assert_eq!(row(4), "  Iron Sword  ");
    assert_eq!(row(5), "  Vulnerary   ");
    let (cw, ch) = buf.spec().cell_px();
    let sword = sprites_of(&buf, "ui/icons/sword.png");
    assert_eq!(sword.len(), 1);
    assert_eq!(sword[0].dest, Rect::new(6 * cw, 4 * ch, 16, 16));
    assert_eq!(
        sprites_of(&buf, "ui/icons/consumable.png")[0].dest.y,
        5 * ch
    );
    // The box grew by the icon's two cells.
    let (w, _) = menu_size(&c, &view, &kinds);
    assert_eq!(w, menu_glyph::size(&c, &view).0 + icons::CELLS);
    assert_cursor_on(&buf, Rect::new(5, 5, w - 2, 1));
    // The focused row's icon is drawn after its bar, so over it.
    let order = |path: &str| buf.sprites().iter().rposition(|s| s.image.path() == path);
    assert!(order("ui/icons/consumable.png") > order("ui/focus.png"));
    // The glyph look: the labels as they are, no picture at all.
    let glyphs = ctx();
    let buf = paint(&glyphs);
    assert!(buf.sprites().is_empty(), "no picture in the glyph look");
    assert_eq!(
        menu_size(&glyphs, &view, &kinds),
        menu_glyph::size(&glyphs, &view)
    );
    // The `minimal` tier keeps the glyph cursor; `reduced` a still hand.
    let mut minimal = framed_ctx();
    minimal.platform = minimal
        .platform
        .clone()
        .with_graphics(shuyi_ui::GraphicsTier::Minimal);
    assert!(
        sprites_of(&paint(&minimal), "ui/hand.png").is_empty(),
        "no hand on minimal"
    );
    let mut reduced = framed_ctx();
    reduced.platform = reduced
        .platform
        .clone()
        .with_graphics(shuyi_ui::GraphicsTier::Reduced);
    reduced.idle_motion = crate::screen::IdleMotion::On;
    reduced.clock_s = 0.25;
    let _ = paint(&reduced);
    reduced.clock_s = 0.5;
    let hand = sprites_of(&paint(&reduced), "ui/hand.png")[0];
    assert_eq!(hand.dest.x + hand.dest.w, (5 * cw) - 1, "still on reduced");
}

/// Ticket 1382: the hand nudges from rest each time the focus comes to a
/// row, and stays at rest while the focus keeps moving.
#[test]
fn the_hand_nudges_from_rest_where_the_focus_lands() {
    let mut c = framed_ctx();
    c.idle_motion = crate::screen::IdleMotion::On;
    let mut buf = GlyphBuffer::with_spec(
        ConsoleSpec::PC,
        Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    let tip = |c: &Ctx, buf: &mut GlyphBuffer, y: i32| {
        let mut b = buf.clone();
        cursor::focus_row(
            c,
            &mut b,
            Rect::new(5, y, 10, 1),
            (cursor::TEXT, Rgb::new(0, 0, 0)),
        );
        let hand = sprites_of(&b, "ui/hand.png")[0];
        hand.dest.x + hand.dest.w - 5 * 8 + 1
    };
    c.clock_s = 10.0;
    assert_eq!(tip(&c, &mut buf, 4), 0);
    c.clock_s = 10.35;
    assert_eq!(tip(&c, &mut buf, 4), 2, "a third of a second on");
    // The focus moves on: at rest again, though the clock ran.
    c.clock_s = 10.36;
    assert_eq!(tip(&c, &mut buf, 5), 0);
}

/// Ticket 1382: a clock that went back (a new battle, a reload) starts
/// the nudge over where the hand is.
#[test]
fn the_hand_rests_again_when_the_clock_goes_back() {
    let mut c = framed_ctx();
    c.idle_motion = crate::screen::IdleMotion::On;
    let buf = GlyphBuffer::with_spec(
        ConsoleSpec::PC,
        Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    let tip = |c: &Ctx| {
        let mut b = buf.clone();
        cursor::focus_row(
            c,
            &mut b,
            Rect::new(5, 4, 10, 1),
            (cursor::TEXT, Rgb::new(0, 0, 0)),
        );
        let hand = sprites_of(&b, "ui/hand.png")[0];
        hand.dest.x + hand.dest.w - 5 * 8 + 1
    };
    c.clock_s = 10.0;
    assert_eq!(tip(&c), 0);
    c.clock_s = 5.0;
    assert_eq!(tip(&c), 0);
    c.clock_s = 5.35;
    assert_eq!(tip(&c), 2, "a third of a second after the clock went back");
}

/// Ticket 1382: the gauge is the picture look's: none in the glyph look or
/// on the `minimal` tier, though the build has its pictures.
#[test]
fn the_gauge_needs_the_picture_look_and_more_than_minimal() {
    let mut c = framed_ctx();
    assert!(gauge::gauge(&c).is_some(), "the picture look has it");
    c.change_settings(|s| s.game.window_look = WindowLook::Glyphs)
        .unwrap();
    assert!(gauge::gauge(&c).is_none(), "not in the glyph look");
    let mut c = framed_ctx();
    c.platform = c
        .platform
        .clone()
        .with_graphics(shuyi_ui::GraphicsTier::Minimal);
    assert!(gauge::gauge(&c).is_none(), "not on minimal");
    let mut buf = GlyphBuffer::with_spec(
        ConsoleSpec::PC,
        Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    let drawn = gauge::hp_gauge(
        &c,
        &mut buf,
        Rect::new(2, 2, 10, 1),
        (5, 10),
        Rgb::new(0, 0, 0),
    );
    assert!(!drawn, "the caller draws its cells");
}

/// Ticket 1382: an icon smaller than its two cells is centred in them.
#[test]
fn an_icon_is_centred_on_its_two_cells() {
    let c = framed_ctx();
    let sword = c
        .game
        .content
        .frames
        .icons
        .get(icons::IconKind::Weapon(
            trpg_core::weapon::WeaponKind::Sword,
        ))
        .unwrap();
    let mut small = sword;
    small.rect.w = 8;
    small.rect.h = 6;
    let mut buf = GlyphBuffer::with_spec(
        ConsoleSpec::PC,
        Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0)),
    );
    icons::draw(&mut buf, small, (3, 2));
    let (cw, ch) = buf.spec().cell_px();
    // Two 8-pixel cells and a 16-pixel row: 8 × 8 around the middle.
    let dest = sprites_of(&buf, "ui/icons/sword.png")[0].dest;
    assert_eq!(dest, Rect::new(3 * cw + 4, 2 * ch + 4, 8, 8));
}
