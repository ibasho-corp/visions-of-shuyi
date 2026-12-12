//! The picture look's window frames (ticket 1380, `docs/design/look-and-feel.md`,
//! *Windows (the picture look)*): a window's skin builds its
//! [`PanelLook`] as before and passes it through [`framed`] with the
//! frame's name. With the *Window look* option on pictures and the
//! frame's picture in this build, the look gets the picture frame, the
//! frame's fill as its background and the title plate; otherwise it comes
//! back as it went in, so the glyph look draws exactly as before.
//!
//! The frames themselves are data (`assets/ui/frames.ron`,
//! [`trpg_content::frames`]); the engine draws them
//! (`shuyi_ui::frame::draw::PanelFrame`, engine#3249).
//!
//! Ticket 1382 adds, from the same kit: the menus' cursor ([`cursor`]),
//! the HP gauge ([`gauge`]) and the icons before weapons' and items'
//! names ([`icons`]). [`paint_menu_in`] paints a menu with both its
//! cursor and its icons.

use crate::prelude::*;

use shuyi_ui::frame::draw::{PanelFrame, TitlePlate};
use trpg_content::frames::{Frame, Plate};

use crate::color::{Rgb, UiColor};
use crate::glyph_buffer::{Cell, GlyphBuffer, PanelLook, PxRect, Rect, Sprite};
use crate::screen::{Ctx, Shuyi, SkinSet};
use crate::settings::WindowLook;
use crate::widgets::menu::{MenuView, glyph as menu_glyph};
use alloc::borrow::Cow;
use icons::IconKind;
use shuyi_ui::frame::draw::PanelKind;
use shuyi_ui::text::Label;

pub mod cursor;
pub mod gauge;
pub mod icons;

/// The side panel's and the battle's boxes' frame.
pub const PANEL: &str = "panel";
/// The unit menu's and its sub-menus' frame.
pub const MENU: &str = "menu";
/// The map menu's frame.
pub const MAP_MENU: &str = "map_menu";
/// Options' frame (its fill slate grey-blue).
pub const OPTIONS: &str = "options";
/// The dialogue text box's frame.
pub const DIALOGUE: &str = "dialogue";
/// The dialogue portraits' frame, at 1.5x.
pub const PORTRAIT: &str = "portrait";
/// The plate a window's title sits on.
pub const TITLE: &str = "title";

/// Whether the windows wear pictures: the PC's skins, with *Window look*
/// on pictures, in a build with the bought frames (the side panel's). A
/// build without them draws lines everywhere, though it has the public
/// portraits' frame (CC0, `assets/ui/portrait.png`): one look, not a mix.
pub fn pictures(ctx: &Ctx) -> bool {
    ctx.game.skin_set == SkinSet::Glyph
        && ctx.settings().game.window_look == WindowLook::Pictures
        && ctx.game.content.frames.frame(PANEL).is_some()
}

/// `framed` while the windows wear pictures ([`pictures`]), else `lines`:
/// where a window goes in each look (ticket 1460). A frame is thicker
/// than a cell and reaches past its window, so in the picture look a
/// window keeps off the screen's top row (its title plate reaches above
/// it), off the row over a bar painted after it, and two columns from a
/// window beside it (`docs/design/look-and-feel.md`, *Windows (the
/// picture look)*). The glyph look keeps its place.
pub fn place<T>(ctx: &Ctx, lines: T, framed: T) -> T {
    if pictures(ctx) { framed } else { lines }
}

/// The frame called `name`, when the windows wear pictures and this
/// build has its picture.
pub fn frame(ctx: &Ctx, name: &str) -> Option<Frame> {
    pictures(ctx)
        .then(|| ctx.game.content.frames.frame(name))
        .flatten()
}

/// The title plate, when the windows wear pictures and this build has its
/// picture.
pub fn plate(ctx: &Ctx) -> Option<Plate> {
    pictures(ctx)
        .then(|| ctx.game.content.frames.plate(TITLE))
        .flatten()
}

/// The frame the engine's box of `kind` wears: Options its own, the
/// dialogue text box its own, every other box the side panel's.
pub fn engine_frame(kind: PanelKind) -> &'static str {
    match kind {
        PanelKind::Options => OPTIONS,
        PanelKind::TextBox => DIALOGUE,
        _ => PANEL,
    }
}

/// The look of the engine's box of `kind` ([`GameData::panel_look`]):
/// `look` in its frame ([`engine_frame`]) with the title plate, while the
/// windows wear pictures ([`Shuyi::windows_framed`]); else `look`.
///
/// [`GameData::panel_look`]: shuyi_ui::GameData::panel_look
pub fn engine_look(game: &Shuyi, kind: PanelKind, look: PanelLook) -> PanelLook {
    if !game.windows_framed.get() {
        return look;
    }
    let frames = &game.content.frames;
    framed_with(look, frames.frame(engine_frame(kind)), frames.plate(TITLE))
}

// engine-friction: engine#3283, moves (game 1450 deletes it)
/// Tells the engine's boxes whether the windows wear pictures now
/// ([`pictures`]): the game's skins call it before they draw an engine
/// screen or widget, since [`GameData::panel_look`] sees no settings.
///
/// [`GameData::panel_look`]: shuyi_ui::GameData::panel_look
pub fn sync(ctx: &Ctx) {
    ctx.game.windows_framed.set(pictures(ctx));
}

/// `look` in the frame called `name` ([`framed_with`]).
pub fn framed(ctx: &Ctx, name: &str, look: PanelLook) -> PanelLook {
    framed_with(look, frame(ctx, name), plate(ctx))
}

/// `look` with `frame`'s picture in place of its lines, `frame`'s fill as
/// its background and `plate` behind its title; `look` itself without a
/// frame.
pub fn framed_with(look: PanelLook, frame: Option<Frame>, plate: Option<Plate>) -> PanelLook {
    let Some(f) = frame else {
        return look;
    };
    let panel = PanelFrame::new(f.slice).with_outset(f.outset);
    let plate = plate.map(|p| {
        TitlePlate::new(p.slice)
            .with_pad(p.pad)
            .with_text_top(p.text_top)
    });
    let mut look = look.with_frame(Some(panel)).with_plate(plate);
    let [r, g, b] = f.fill;
    look.bg = Rgb::new(r, g, b);
    look
}

/// The console pixels of the cells `cells` of `buf`, or `None` past
/// `i32`.
pub fn px(buf: &GlyphBuffer, cells: Rect) -> Option<PxRect> {
    let (cw, ch) = buf.spec().cell_px();
    Some(Rect::new(
        cells.x.checked_mul(cw)?,
        cells.y.checked_mul(ch)?,
        cells.w.checked_mul(cw)?,
        cells.h.checked_mul(ch)?,
    ))
}

/// `view` as [`paint_menu_in`] paints it: with room for an icon before
/// each label when the picture look has one of `kinds` (one per item, by
/// index), else as it is.
pub fn with_icons<'a>(
    ctx: &Ctx,
    view: &'a MenuView,
    kinds: &[Option<IconKind>],
) -> Cow<'a, MenuView> {
    if !icons::any(ctx, kinds) {
        return Cow::Borrowed(view);
    }
    let gap = " ".repeat(usize::try_from(icons::CELLS).unwrap_or(0));
    let mut spaced = view.clone();
    for item in &mut spaced.items {
        item.label = Label::Text(format!("{gap}{}", ctx.label(&item.label)));
    }
    Cow::Owned(spaced)
}

/// The size of the menu `view` with the icons `kinds` ([`with_icons`]).
pub fn menu_size(ctx: &Ctx, view: &MenuView, kinds: &[Option<IconKind>]) -> (i32, i32) {
    menu_glyph::size(ctx, &with_icons(ctx, view, kinds))
}

/// Paints the menu `view` at `(x, y)` in `look` as the menu widget does,
/// then, in the picture look, the cursor on its focused row
/// ([`cursor::focus_row`]) and the icons `kinds` (one per item, by index;
/// none for a menu without) before its labels ([`with_icons`]).
pub fn paint_menu_in(
    ctx: &Ctx,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    look: &PanelLook,
    kinds: &[Option<IconKind>],
) {
    let shown = with_icons(ctx, view, kinds);
    menu_glyph::paint_with(ctx, &shown, buf, x, y, look);
    let (w, _) = menu_glyph::size(ctx, &shown);
    let first = view.first_shown.min(view.items.len());
    for (row, (index, item)) in (y + 1..).zip(view.shown_items().iter().enumerate()) {
        if item.focused {
            let fg = if item.enabled {
                cursor::TEXT
            } else {
                ctx.palette.get(UiColor::TextDim)
            };
            cursor::focus_row(ctx, buf, Rect::new(x + 1, row, w - 2, 1), (fg, look.bg));
        }
        // After the cursor's bar, so the icon shows over it.
        let kind = kinds.get(first + index).copied().flatten();
        if let Some(picture) = icons::icon(ctx, kind) {
            icons::draw(buf, picture, (x + 2, row));
        }
    }
}

/// Paints the menu `view` with its top-left corner at `(x, y)`, its box
/// in the frame called `name` (the menu widget's own look otherwise), with
/// the picture look's cursor ([`paint_menu_in`]). Returns the look it drew
/// with, for a skin's prints in its border.
pub fn paint_menu(
    ctx: &Ctx,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    at: (i32, i32),
    name: &str,
) -> PanelLook {
    let look = framed(ctx, name, menu_glyph::look(ctx));
    paint_menu_in(ctx, view, buf, at, &look, &[]);
    look
}

/// [`paint_menu`] for a menu that fades in, `solid` of the way: its
/// frame's pictures drawn that solid too ([`paint_fading`]).
pub fn paint_menu_fading(
    ctx: &Ctx,
    view: &MenuView,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    name: &str,
    solid: f32,
) -> PanelLook {
    let look = framed(ctx, name, menu_glyph::look(ctx));
    let (w, h) = menu_glyph::size(ctx, view);
    paint_fading(buf, Rect::new(x, y, w, h), solid, |b| {
        paint_menu_in(ctx, view, b, (x, y), &look, &[]);
    });
    look
}

// engine-friction: no engine ticket (accepted): `GlyphBuffer::dim` leaves
// sprites, and a buffer's items can't be changed once added.
/// Runs `paint`, which paints a window on the cells `rect`, with the
/// window's pictures (its frame, its plate) `solid` of the way bright:
/// for a window that fades in, whose cells the skin dims by `solid` after
/// (`GlyphBuffer::dim` fades cells, never sprites). `paint` paints into a
/// buffer of its own; its cells in `rect`, its hit areas and its sprites,
/// faded, come over to `buf`.
pub fn paint_fading(
    buf: &mut GlyphBuffer,
    rect: Rect,
    solid: f32,
    paint: impl FnOnce(&mut GlyphBuffer),
) {
    let how = Apart {
        solid,
        keep: &|_| true,
        lift: 0,
    };
    paint_apart(buf, rect, &how, paint);
}

// engine-friction: no engine ticket (accepted): a window and its frame lie
// on whole cells, and only a picture can stand between two rows.
/// Runs `paint`, which paints a window on the cells `rect`, with its
/// pictures (its frame, a portrait in it) drawn `lift` console pixels
/// higher than its cells, which stay where they are: for a frame that has
/// no room on whole rows (the dialogue's portraits, ticket 1460).
pub fn paint_lifted(
    buf: &mut GlyphBuffer,
    rect: Rect,
    lift: i32,
    paint: impl FnOnce(&mut GlyphBuffer),
) {
    let how = Apart {
        solid: 1.0,
        keep: &|_| true,
        lift,
    };
    paint_apart(buf, rect, &how, paint);
}

/// How [`paint_apart`] brings a window's pictures over.
#[derive(Clone, Copy)]
struct Apart<'a> {
    /// How solid they are drawn, 0 to 1.
    solid: f32,
    /// Which of them come over.
    keep: &'a dyn Fn(&Sprite) -> bool,
    /// How many console pixels higher than painted they are drawn.
    lift: i32,
}

/// [`paint_fading`], as `how` says: only the sprites it keeps, drawn as
/// solid and as high as it says.
fn paint_apart(
    buf: &mut GlyphBuffer,
    rect: Rect,
    how: &Apart<'_>,
    paint: impl FnOnce(&mut GlyphBuffer),
) {
    let Apart { solid, keep, lift } = *how;
    let empty = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let mut window = GlyphBuffer::with_spec(buf.spec(), empty).with_widths(buf.widths().clone());
    paint(&mut window);
    // As the window's own fill would, this cuts what lay under it.
    buf.fill_rect(rect, empty);
    for cy in rect.y..rect.y + rect.h {
        for cx in rect.x..rect.x + rect.w {
            if let Some(cell) = window.get(cx, cy) {
                buf.set(cx, cy, *cell);
            }
        }
    }
    for hit in window.hits() {
        buf.hit(hit.rect, hit.widget, hit.item);
    }
    window.fade(solid);
    for mut sprite in window.sprites().into_iter().filter(|s| keep(s)) {
        sprite.dest.y -= lift;
        sprite.clip.y -= lift;
        // A half-step frame's piece is laid out from its whole frame.
        if let Some(band) = &mut sprite.band {
            band.frame.y -= lift;
        }
        buf.add_sprite(sprite);
    }
}

/// [`paint_menu`] for a menu inside a framed window whose frame its own
/// would touch (camp's list in its panel, 1460): in the picture look its
/// box keeps the window's fill, its cursor and its icons but no frame of
/// its own; in the glyph look the menu as [`paint_menu`] paints it.
pub fn paint_menu_bare(ctx: &Ctx, view: &MenuView, buf: &mut GlyphBuffer, (x, y): (i32, i32)) {
    let look = framed(ctx, PANEL, menu_glyph::look(ctx));
    let Some(frame) = look.frame else {
        paint_menu(ctx, view, buf, (x, y), PANEL);
        return;
    };
    let (w, h) = menu_glyph::size(ctx, view);
    let own = frame.slice.picture.image;
    let keep = |s: &Sprite| s.image != own;
    let how = Apart {
        solid: 1.0,
        keep: &keep,
        lift: 0,
    };
    paint_apart(buf, Rect::new(x, y, w, h), &how, |b| {
        paint_menu_in(ctx, view, b, (x, y), &look, &[]);
    });
}

/// The background of a window framed as `name`: its frame's fill, or the
/// panels' colour in the glyph look. For a skin's prints inside the
/// window.
pub fn bg(ctx: &Ctx, name: &str) -> Rgb {
    frame(ctx, name).map_or_else(
        || ctx.palette.get(UiColor::PanelBg),
        |f| {
            let [r, g, b] = f.fill;
            Rgb::new(r, g, b)
        },
    )
}

/// Puts the title plate behind the text on the cells `text` when the
/// windows wear pictures, for a title a skin prints itself (centred, say)
/// rather than through the panel.
pub fn plate_behind(ctx: &Ctx, buf: &mut GlyphBuffer, text: Rect) {
    if let Some(p) = plate(ctx) {
        let plate = TitlePlate::new(p.slice)
            .with_pad(p.pad)
            .with_text_top(p.text_top);
        buf.title_plate(&plate, text);
    }
}

/// Prints `title` with a space each side, centred on the row `row`, in
/// `fg` (the cells keep their background), with the title plate behind
/// it in the picture look: a title a skin sets into a window's top
/// border itself.
pub fn centred_title(ctx: &Ctx, buf: &mut GlyphBuffer, row: Rect, title: &str, fg: Rgb) {
    let shown = format!(" {title} ");
    let cells = buf.text_cells(&shown).min(row.w);
    buf.print_centered(row, &shown, fg);
    let x = row.x + (row.w - cells) / 2;
    plate_behind(ctx, buf, Rect::new(x + 1, row.y, cells - 2, 1));
}

/// Prints `title` with a space each side from `at` in `colors` (its
/// text and background), with the title plate behind it in the picture
/// look. Returns how many cells it took.
pub fn title_at(
    ctx: &Ctx,
    buf: &mut GlyphBuffer,
    (x, y): (i32, i32),
    title: &str,
    (fg, bg): (Rgb, Rgb),
) -> i32 {
    let n = i32::from(buf.print(x, y, &format!(" {title} "), fg, bg));
    plate_behind(ctx, buf, Rect::new(x + 1, y, n - 2, 1));
    n
}

#[cfg(test)]
pub(crate) mod guard_tests;
#[cfg(test)]
pub(crate) mod tests;
