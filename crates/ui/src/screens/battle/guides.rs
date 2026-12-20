//! The Guides list (ticket 0458, `docs/design/tutorial.md`, *Guides*):
//! opened from the map menu, it lists every lesson (in their order) and
//! then every tip (in theirs) by title, with the highlighted one's text
//! beside it, its keys named from the player's keymap. A lesson's
//! checklist and a tip's instructions (`how`) show as plain lines after a
//! blank one, apart from what the guide says (0475). Every topic can be read, seen or not,
//! at every tutorial level. Back closes it.
//!
//! Like the rewind screen it is pushed over the battle, which waits under
//! it untouched, its map menu open. [`GuidesScreen::view`] says what it
//! shows; the battle skin paints it (ADR-0054).
//!
//! The highlighted topic's picture plays under its text (ticket 0469,
//! [`picture`]): a few seconds of the topic happening in the real game,
//! then again.

use crate::prelude::*;

use trpg_content::guide_picture::Topic as PictureOf;
use trpg_content::{Content, Lesson, Tip};

use super::glyph::guides as glyph;
use super::view::{GuidesScreenView, GuidesView};
use crate::audio::MenuSound;
use crate::glyph_buffer::GlyphBuffer;
use crate::input::Action;
use crate::screen::{Ctx, FrameInput, Screen, Shuyi, Transition};
use crate::tips::fill_placeholders;
use crate::widgets::ListCursor;

/// Text key of the screen's title.
pub const TITLE: &str = "battle.guides.title";

/// Text key of the help line while it is open.
pub const HELP: &str = "battle.guides.help";

/// One topic of the list.
#[derive(Debug, Clone, Copy)]
enum Topic<'a> {
    /// A checklist lesson.
    Lesson(&'a Lesson),
    /// A one-time tip.
    Tip(&'a Tip),
}

impl Topic<'_> {
    /// What its picture is listed as.
    fn picture_of(self) -> PictureOf {
        match self {
            Topic::Lesson(l) => PictureOf::Lesson(l.id.clone()),
            Topic::Tip(t) => PictureOf::Tip(t.id.clone()),
        }
    }
}

/// Every topic, in list order: the lessons, then the tips, each in their
/// file's order.
fn topics(content: &Content) -> Vec<Topic<'_>> {
    let lessons = content.lessons.lessons.iter().map(Topic::Lesson);
    let tips = content.tips.tips.iter().map(Topic::Tip);
    lessons.chain(tips).collect()
}

/// What an input did on the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidesEffect {
    /// Nothing.
    None,
    /// The highlight moved.
    Moved,
    /// Close the list.
    Close,
}

/// How many topics the list's box shows.
const ROWS: usize = glyph::LIST_ROWS.cast_unsigned() as usize;

/// The open Guides list: which topic is highlighted, and its picture.
#[derive(Debug)]
pub struct GuidesScreen {
    cursor: ListCursor,
    /// The highlighted topic's picture, playing, and the topic it is of;
    /// `None` before the first frame, or for a topic with no picture.
    picture: Option<(usize, picture::Picture)>,
}

impl GuidesScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &'static str = "guides";

    /// The list of `content`'s topics, on the first.
    pub fn new(content: &Content) -> Self {
        let mut cursor = ListCursor::new(topics(content).len());
        cursor.window(ROWS);
        Self {
            cursor,
            picture: None,
        }
    }

    /// The highlighted topic's picture, if it has one playing.
    pub fn picture(&self) -> Option<&picture::Picture> {
        self.picture
            .as_ref()
            .filter(|(at, _)| *at == self.cursor.focus())
            .map(|(_, p)| p)
    }

    /// Plays the highlighted topic's picture on by `dt` seconds, starting
    /// it if the highlight moved to it.
    pub fn play_picture(&mut self, ctx: &Ctx, dt: f32) {
        let focus = self.cursor.focus();
        if let Some((_, p)) = self.picture.as_mut().filter(|(at, _)| *at == focus) {
            p.tick(dt);
            return;
        }
        let all = topics(&ctx.game.content);
        let def = all
            .get(focus)
            .and_then(|t| ctx.game.content.guide_pictures.of(&t.picture_of()));
        self.picture = def
            .and_then(|d| picture::Picture::new(ctx, d))
            .map(|p| (focus, p));
    }

    /// The highlighted topic's place in the list.
    pub fn focus(&self) -> usize {
        self.cursor.focus()
    }

    /// Handles one action: up and down move the highlight (wrapping),
    /// Cancel closes; anything else does nothing.
    pub fn step(&mut self, action: Action) -> GuidesEffect {
        match action {
            Action::Cancel => GuidesEffect::Close,
            Action::CursorDown | Action::CursorUp
                if self
                    .cursor
                    .step(action == Action::CursorDown, true, |_| true) =>
            {
                self.cursor.window(ROWS);
                GuidesEffect::Moved
            }
            _ => GuidesEffect::None,
        }
    }

    /// What the list shows, in the player's language and with their keys.
    pub fn list_view(&self, ctx: &Ctx) -> GuidesView {
        let words = ctx.words();
        let keys = ctx.help_keys();
        let all = topics(&ctx.game.content);
        let titles = all
            .iter()
            .map(|t| match t {
                Topic::Lesson(l) => words.lesson_title(l).to_owned(),
                Topic::Tip(t) => words.tip_title(t).to_owned(),
            })
            .collect();
        let (heading, lines) = match all.get(self.cursor.focus()) {
            Some(Topic::Lesson(l)) => {
                let text = fill_placeholders(words.lesson_text(l), keys);
                let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
                // The checklist, after a blank line, as plain lines; an
                // item whose key is unbound is left out (1545).
                lines.push(String::new());
                lines.extend(
                    (0..l.items.len())
                        .filter(|&i| !super::lessons::unbound(ctx, l.items[i].done_when))
                        .map(|i| fill_placeholders(words.lesson_item(l, i), keys)),
                );
                (words.lesson_title(l).to_owned(), lines)
            }
            Some(Topic::Tip(t)) => {
                let text = fill_placeholders(words.tip_text(t), keys);
                let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
                let how = fill_placeholders(words.tip_how(t), keys);
                if !how.is_empty() {
                    lines.push(String::new());
                    lines.extend(how.lines().map(str::to_owned));
                }
                (words.tip_title(t).to_owned(), lines)
            }
            None => (String::new(), Vec::new()),
        };
        GuidesView {
            title: ctx.text(TITLE).to_owned(),
            topics: titles,
            focus: self.cursor.focus(),
            first: self.cursor.first_shown(),
            heading,
            lines,
            picture: self
                .picture()
                .and_then(|p| p.frame(glyph::PICTURE.w, glyph::PICTURE.h)),
        }
    }

    /// The whole screen (ADR-0054): the list, the help and the debug hint.
    pub fn view(&self, ctx: &Ctx) -> GuidesScreenView {
        GuidesScreenView {
            list: self.list_view(ctx),
            help: ctx.text_styled(HELP, &[]),
            debug_hint: crate::screens::debug_hint(ctx),
        }
    }
}

impl Screen<Shuyi> for GuidesScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<crate::input::Action>> {
        Some(crate::screens::actions::GUIDES.to_vec())
    }

    /// Steps the list for each action, with its menu sound; Cancel pops
    /// back to the battle's map menu, which nothing else changes. The
    /// highlighted topic's picture plays on.
    fn update(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        for &action in &input.actions {
            match self.step(action) {
                GuidesEffect::None => {}
                GuidesEffect::Moved => ctx.audio.menu(MenuSound::Move),
                GuidesEffect::Close => {
                    ctx.audio.menu(MenuSound::Cancel);
                    return Transition::Pop;
                }
            }
        }
        self.play_picture(ctx, input.dt());
        Transition::None
    }

    /// Paints the whole screen: the battle under it isn't drawn.
    fn draw(&self, ctx: &Ctx, buf: &mut GlyphBuffer) {
        glyph::paint(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

pub mod picture;

#[cfg(test)]
mod tests;
