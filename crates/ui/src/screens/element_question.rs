//! "Pick Ellery's element for this battle.", asked before a battle with no
//! Preparations when the lead has none of the battle's elements: Chapter
//! 1's (ticket 1441, `magic.md`, *The lead picks one*). The answer goes
//! on the battle's setup, as Preparations' line puts it there.
//!
//! **The look is a skin** (ADR-0054): the view is the save prompt's (a
//! question, the elements, a help line) and so is the paint
//! ([`glyph::paint_prompt`]).

use crate::prelude::*;

use trpg_core::Element;

use crate::glyph_buffer::GlyphBuffer;
use crate::screen::{Ctx, FrameInput, Screen, Shuyi, Transition};
use crate::screens::battle::info::element_name;
use crate::screens::pick_one;
use crate::screens::save::{SavePromptView, glyph};
use crate::widgets::{Menu, MenuItem};

/// The key of the question in the language files ([`Ctx::text`]).
pub const QUESTION: &str = "element_question.question";

// engine-friction: engine#3257, moves (game 1418 deletes it)
/// The question, the first element focused. Pops with the element picked;
/// it can't be backed out of (no Cancel: the battle needs the answer).
#[derive(Debug, Clone)]
pub struct ElementQuestionScreen {
    /// The lead's name, in the question.
    who: String,
    menu: Menu<Element>,
}

// engine-friction: engine#3257, moves (game 1418 deletes it)
impl ElementQuestionScreen {
    /// Name reported by [`Screen::name`].
    pub const NAME: &'static str = "element_question";

    /// The question for the lead called `who`, offering `choices` in
    /// order, labelled in `ctx`'s language.
    pub fn new(ctx: &Ctx, who: &str, choices: &[Element]) -> Self {
        let items = choices
            .iter()
            .map(|&e| MenuItem::new(element_name(ctx.words(), e)).with_value(e))
            .collect();
        Self {
            who: who.to_owned(),
            menu: Menu::new(items),
        }
    }

    /// The screen as it is now, as plain data for a skin to paint: the
    /// question, the elements, and the help line.
    pub fn view(&self, ctx: &Ctx) -> SavePromptView {
        SavePromptView {
            question: ctx.text_with(QUESTION, &[("who", &self.who)]),
            menu: self.menu.view(),
            help: ctx.text_styled("element_question.help", &[]),
        }
    }
}

// engine-friction: engine#3257, moves (game 1418 deletes it)
impl Screen<Shuyi> for ElementQuestionScreen {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn actions(&self) -> Option<Vec<crate::input::Action>> {
        Some(crate::screens::actions::ELEMENT_QUESTION.to_vec())
    }

    fn update(&mut self, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        pick_one(&mut self.menu, ctx, input)
    }

    fn draw(&self, ctx: &Ctx, buf: &mut GlyphBuffer) {
        glyph::paint_prompt(ctx, &self.view(ctx), buf);
    }

    fn as_any(&self) -> Option<&dyn core::any::Any> {
        Some(self)
    }
}

#[cfg(test)]
mod tests;
