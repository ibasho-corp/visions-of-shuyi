//! The game's screens. Debug-only screens live in [`crate::debug`].

pub mod actions;
pub mod backdrop;
pub mod battle;
pub mod camp;
pub mod chapter_card;
pub mod class_change;
pub mod credits;
pub mod dialogue;
pub mod familiarity;
pub mod files;
pub mod game_over;
pub mod key_bindings;
pub mod language_list;
pub mod layout_picker;
pub mod lead_select;
pub mod mode_select;
pub mod options;
pub mod playdate;
pub mod preparations;
pub mod profile;
pub mod results;
pub mod save;
pub mod save_import;
pub mod shop;
pub mod title;
pub mod town;
pub mod voices_question;
pub mod world_map;

use crate::prelude::*;
pub use battle::BattleScreen;
pub use camp::CampScreen;
pub use chapter_card::ChapterCardScreen;
pub use class_change::{ChangeKind, ClassChangeScreen};
pub use credits::CreditsScreen;
pub use dialogue::DialogueScreen;
pub use familiarity::FamiliarityScreen;
pub use game_over::{DemoEndScreen, GameOverScreen, ToBeContinuedScreen};
pub use key_bindings::KeyBindingsScreen;
pub use language_list::LanguageListScreen;
pub use layout_picker::LayoutPickerScreen;
pub use lead_select::LeadSelectScreen;
pub use mode_select::ModeSelectScreen;
pub use options::OptionsScreen;
pub use preparations::PreparationsScreen;
pub use profile::ProfileScreen;
pub use results::ResultsScreen;
pub use save::{SavePromptScreen, SlotPickerScreen};
pub use save_import::{ImportDone, ImportScreen};
pub use title::TitleScreen;
pub use town::TownScreen;
pub use voices_question::VoicesQuestionScreen;
pub use world_map::{WorldBattle, WorldMapScreen};

use crate::color::Palette;
use crate::glyph_buffer::GlyphBuffer;
use crate::screen::{Ctx, FrameInput, SkinSet, Transition};
use crate::widgets::{Menu, MenuEvent};
use shuyi_ui::text::StyledText;

/// What paints a view.
pub type Paint<V> = fn(&Ctx, &V, &mut GlyphBuffer);

/// A screen's skins, one for each [`SkinSet`] (ADR-0083): the glyph skin
/// on the PC, the one-bit skin on the Playdate (ticket 1045). A screen's
/// `draw` is `SKINS.paint(ctx, &self.view(ctx), buf);`.
pub struct Skins<V> {
    /// The PC's (`<screen>/glyph.rs`).
    pub glyph: Paint<V>,
    /// The Playdate's (`<screen>/playdate.rs`).
    pub playdate: Paint<V>,
}

impl<V> Skins<V> {
    /// The skin of `ctx`'s skin set.
    pub fn of(&self, ctx: &Ctx) -> Paint<V> {
        match ctx.game.skin_set {
            SkinSet::Glyph => self.glyph,
            SkinSet::Playdate => self.playdate,
        }
    }

    /// Paints `view` over `buf` with the skin of `ctx`'s skin set.
    pub fn paint(&self, ctx: &Ctx, view: &V, buf: &mut GlyphBuffer) {
        (self.of(ctx))(ctx, view, buf);
    }
}

pub(crate) use shuyi_ui::screens::{center_x, print_centered, print_centered_styled};

/// The text key of the line under a yes/no question naming its keys
/// (`{Confirm} yes / {Cancel} no`), for [`Ask::yes_no`](crate::widgets::Ask::yes_no).
pub const YES_NO: &str = "ask.yes_no";

// engine-friction: engine#2291, moves (game 1410 deletes it)
/// The start of `text` that fits in `w` cells as `widths` measure them,
/// cut with no mark (the engine's `cut` ends with `…`): a wide character
/// that would end past `w` is left out whole (ticket 0236).
pub(crate) fn clip(text: &str, w: usize, widths: &shuyi_assets::font::CellWidths) -> String {
    let mut used = 0;
    text.chars()
        .take_while(|&c| {
            used += widths.of_char(c);
            used <= w
        })
        .collect()
}

// engine-friction: engine#2291, moves (game 1410 deletes it)
/// `text` and as many spaces after it as make it `w` cells as `widths`
/// measure them, none if it is wider: a column padded in cells, where
/// `format!`'s width counts characters (ticket 0263).
pub(crate) fn pad_cells(text: &str, w: usize, widths: &shuyi_assets::font::CellWidths) -> String {
    let used = shuyi_assets::lang::text_width(text, widths);
    let mut padded = String::from(text);
    padded.extend(core::iter::repeat_n(' ', w.saturating_sub(used)));
    padded
}

/// The cells of `line` before `marker` as `widths` measure them: where a
/// column built with [`pad_cells`] starts, for its tests (ticket 0263).
#[cfg(test)]
pub(crate) fn cells_before(
    line: &str,
    marker: &str,
    widths: &shuyi_assets::font::CellWidths,
) -> usize {
    let at = line
        .find(marker)
        .unwrap_or_else(|| panic!("{marker:?} in {line:?}"));
    shuyi_assets::lang::text_width(&line[..at], widths)
}

// engine-friction: engine#3257, moves (game 1418 deletes it)
/// A pick-one screen's frame: `input` goes to `menu`, and the item chosen
/// pops the screen with its value for the screen below; Cancel pops it
/// with nothing.
pub(crate) fn pick_one<T: Clone + 'static>(
    menu: &mut Menu<T>,
    ctx: &mut Ctx,
    input: &FrameInput,
) -> Transition {
    for &action in &input.actions {
        match menu.handle_with_sound(action, &mut ctx.audio) {
            Some(MenuEvent::Chosen(v)) => return Transition::pop_with(v),
            Some(MenuEvent::Cancelled) => return Transition::Pop,
            None => {}
        }
    }
    Transition::None
}

/// What `transition` pops with, as a `T`: for the tests of a screen that
/// pops with its answer.
#[cfg(test)]
pub(crate) fn popped_with<T: 'static>(transition: Transition) -> Option<T> {
    match transition {
        Transition::PopWith(result) => result.take(),
        _ => None,
    }
}

// engine-friction: engine#3299, moves (game 1519 deletes it)
/// The debug-menu hint, e.g. `F2 debug`, its key in a key span (ticket
/// 0266): `None` unless debug tools are on and the Debug action has a key
/// ([`shuyi_ui::debug::hint`], whose words it keeps). The Debug key is
/// keyboard-only, so it is a key cap on a controller too.
pub(crate) fn debug_hint(ctx: &Ctx) -> Option<StyledText> {
    use crate::widgets::help::{HelpKeys, key_name, key_styled};
    let plain = shuyi_ui::debug::hint(ctx)?;
    let keys = HelpKeys::keyboard(&ctx.keymap);
    let key = key_name(keys, crate::input::Action::Debug);
    let mut hint = key_styled(keys, &key);
    hint.push_plain(plain.strip_prefix(key.as_str()).unwrap_or(&plain));
    Some(hint)
}

// engine-friction: engine#3299, moves (game 1519 deletes it)
/// Prints `hint` (a screen's view holds the [`debug_hint`]) right-aligned
/// on row `y`, one cell in from the edge, its key a key cap where the
/// frame draws caps, unless those cells or the one before them already
/// hold text (as [`shuyi_ui::debug::glyph::paint_hint`] does plain text).
pub(crate) fn paint_debug_hint(
    palette: &Palette,
    hint: &StyledText,
    buf: &mut GlyphBuffer,
    y: i32,
) {
    use crate::color::EngineColor;
    let len = i32::try_from(hint.width(buf.widths())).unwrap_or(i32::MAX);
    let x = i32::from(buf.width()) - 1 - len;
    let free = (x - 1..x + len).all(|cx| buf.get(cx, y).is_some_and(|c| c.glyph == ' '));
    if free {
        let (dim, bg) = (EngineColor::TextDim, EngineColor::Background);
        let colors = palette.text_colors_on(palette.engine(dim), palette.engine(bg));
        buf.print_styled(x, y, hint, colors);
    }
}

/// A debug hint as [`debug_hint`] makes it, `F2` in a key span, for the
/// tests of a skin that paints one.
#[cfg(test)]
pub(crate) fn test_debug_hint() -> StyledText {
    let mut hint = StyledText::new();
    hint.push_key("F2").push_plain(" debug");
    hint
}

/// Ticket 0266: the debug hint names its key in a key cap.
#[cfg(test)]
mod debug_hint_tests {
    use super::{debug_hint, paint_debug_hint, test_debug_hint};
    use crate::color::EngineColor;
    use crate::glyph_buffer::{Cell, GlyphBuffer};
    use crate::input::{Action, Chord, Device, Key, Keymap, PadKind};
    use crate::screen::tests::ctx;
    use crate::widgets::help::{HelpKeys, key_name, key_spans};

    /// Acceptance: the hint's key span holds the Debug action's key name,
    /// and its words are the engine's hint's.
    #[test]
    fn the_hint_names_the_debug_key_in_a_key_span() {
        let mut c = ctx();
        c.debug_tools = true;
        let hint = debug_hint(&c).expect("debug tools are on");
        let key = key_name(HelpKeys::keyboard(&c.keymap), Action::Debug);
        assert_eq!(key_spans(&hint), [key.as_str()]);
        assert_eq!(hint.plain(), format!("{key} debug"));
        assert_eq!(Some(hint.plain()), shuyi_ui::debug::hint(&c));
        c.debug_tools = false;
        assert_eq!(debug_hint(&c), None);
    }

    /// Acceptance: rebinding Debug changes the cap's name.
    #[test]
    fn a_rebound_debug_key_is_the_cap_s_name() {
        let mut c = ctx();
        c.debug_tools = true;
        let before = key_spans(&debug_hint(&c).expect("a hint"));
        c.keymap = Keymap::new([(Chord::plain(Key::F9), Action::Debug)], c.keymap.repeat());
        let after = key_spans(&debug_hint(&c).expect("a hint"));
        assert_eq!(
            after,
            [key_name(HelpKeys::keyboard(&c.keymap), Action::Debug)]
        );
        assert_ne!(before, after);
    }

    /// The Debug key is keyboard-only: a cap with a controller in use too.
    #[test]
    fn the_hint_is_a_cap_with_a_controller_in_use() {
        let mut c = ctx();
        c.debug_tools = true;
        c.device = Device::Pad(PadKind::Xbox);
        let hint = debug_hint(&c).expect("a hint");
        assert_eq!(key_spans(&hint).len(), 1, "{}", hint.plain());
    }

    /// The row `y` of `buf` as text.
    fn row(buf: &GlyphBuffer, y: i32) -> String {
        (0..i32::from(buf.width()))
            .map(|x| buf.get(x, y).map_or('?', |c| c.glyph))
            .collect()
    }

    /// Acceptance: painted right-aligned, one cell in, its key a cap where
    /// the frame draws caps; never over text.
    #[test]
    fn the_hint_is_painted_at_the_right_with_its_key_a_cap() {
        let mut c = ctx();
        c.game.key_caps = true;
        let p = &c.palette;
        let (fg, bg) = (
            p.engine(EngineColor::Text),
            p.engine(EngineColor::Background),
        );
        let mut buf = GlyphBuffer::new(30, 2, Cell::new(' ', fg, bg));
        buf.set_key_caps(c.key_caps());
        paint_debug_hint(p, &test_debug_hint(), &mut buf, 1);
        let bottom = row(&buf, 1);
        assert!(bottom.ends_with("F2  debug "), "{bottom:?}");
        let at = |glyph| i32::try_from(bottom.find(glyph).unwrap()).unwrap();
        // The cap: its name in bold, its box in the key's cells.
        let (key, word) = (at('F'), at('d'));
        assert!(buf.glyph_style(key, 1).bold && !buf.glyph_style(word, 1).bold);
        let cell_w = i32::from(buf.spec().cell_w);
        let boxes = buf.overlays();
        assert!(!boxes.is_empty(), "no cap's box");
        let inside = |x: i32| (key * cell_w..(word - 1) * cell_w).contains(&x);
        assert!(boxes.iter().all(|o| inside(o.rect.x)), "{boxes:?}");
        assert_eq!(buf.get(word, 1).unwrap().fg, p.engine(EngineColor::TextDim));
        // Text where it would go, or in the cell just before it: no hint.
        for x in [25, key - 1] {
            let mut buf = GlyphBuffer::new(30, 2, Cell::new(' ', fg, bg));
            buf.set_key_caps(c.key_caps());
            buf.print(x, 1, "x", fg, bg);
            paint_debug_hint(p, &test_debug_hint(), &mut buf, 1);
            assert_eq!(row(&buf, 1).trim(), "x", "text at {x}");
        }
    }
}

#[cfg(test)]
mod clip_tests {
    use super::{clip, pad_cells};
    use shuyi_platform::prelude::text::CellWidths;

    /// `clip` keeps what fits in cells: a wide character counts two and is
    /// never cut in half (ticket 0236).
    #[test]
    fn clip_counts_cells_and_keeps_wide_characters_whole() {
        let narrow = CellWidths::NARROW;
        assert_eq!(clip("Steel Sword", 5, &narrow), "Steel");
        assert_eq!(clip("Iron", 10, &narrow), "Iron");
        let wide = CellWidths::wide(['姝', '怡']);
        assert_eq!(clip("姝怡A", 4, &wide), "姝怡");
        assert_eq!(clip("姝怡A", 3, &wide), "姝");
        assert_eq!(clip("A姝怡", 2, &wide), "A");
        assert_eq!(clip("姝", 0, &wide), "");
    }

    /// `pad_cells` pads to a width in cells: a wide character takes two of
    /// them, and text already wider gets no spaces (ticket 0263).
    #[test]
    fn pad_cells_pads_by_cells() {
        let wide = CellWidths::wide(['姝', '怡']);
        assert_eq!(pad_cells("姝怡", 6, &wide), "姝怡  ");
        assert_eq!(pad_cells("姝怡", 6, &CellWidths::NARROW), "姝怡    ");
        assert_eq!(pad_cells("Iron", 6, &wide), "Iron  ");
        assert_eq!(pad_cells("姝怡A", 4, &wide), "姝怡A");
        assert_eq!(pad_cells("", 2, &wide), "  ");
    }
}
