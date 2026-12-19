//! What a tip box shows, as plain data (ADR-0054): the guide's name, their
//! face, the tip's heading, her lines, the instructions apart from them
//! (ticket 0475: her lines are spoken and name no key) and the close hint. A skin paints it
//! ([`super::glyph::paint`]). A lesson's box (0456) is the same box with a
//! checklist instead of the close hint ([`LessonView`],
//! [`super::glyph::paint_lesson`]). Either may show its Guides picture
//! beside the text (ticket 1321), a frame of it the battle plays.

use crate::prelude::*;
use trpg_content::tip::{self, GUIDE_PORTRAIT};
use trpg_content::{Lesson, Tip};
use trpg_core::Pos;

use shuyi_ui::text::StyledText;

use super::{fill_placeholders, fill_styled};
use crate::glyph_buffer::GlyphBuffer;
use crate::screen::Ctx;
use crate::widgets::Ask;
use crate::widgets::help::styled_lines;

/// Names-table id of the guide's name, the box's title (0731).
pub const GUIDE_NAME: &str = "guide";
/// Text key of the close hint under the tip.
pub const CLOSE_HINT: &str = "battle.help.close";
/// Text key of the count under a lesson's checklist: `{n} of {m} done`.
pub const LESSON_PROGRESS: &str = "battle.lesson.progress";

/// Text key of the heading of the box at the end of the lessons (0465).
pub const LESSONS_END_HEADING: &str = "battle.lessons_end.heading";
/// Text key of that box's text.
pub const LESSONS_END_TEXT: &str = "battle.lessons_end.text";
/// The guide's expression in that box: pointing out a way out.
const LESSONS_END_FACE: &str = "sly";

/// One tip box.
#[derive(Debug, Clone, PartialEq)]
pub struct TipView {
    /// The box's title: the guide's name.
    pub title: String,
    /// The guide's face, if the game has the guide's portrait.
    pub face: Option<FaceView>,
    /// The tip's own title, the first line.
    pub heading: String,
    /// What the guide says, one entry per line. It names no key.
    pub lines: Vec<String>,
    /// The tip's instructions apart from her lines, its keys named (each
    /// in a key span, ticket 0254), one entry per line; empty if it has
    /// none.
    pub how: Vec<StyledText>,
    /// The close hint, e.g. `f close`, its key in a key span.
    pub close: StyledText,
    /// Its Guides picture's frame now (ticket 1321): the part of its
    /// staged game's screen the box shows beside the text, painted by the
    /// game's own skins; `None` if it has none or pictures aren't shown.
    pub picture: Option<GlyphBuffer>,
    /// Put away to one line (ticket 1517): the hint that shows it whole
    /// again (`v show Vix`, its key in a key span). `None` shown whole.
    pub tucked: Option<StyledText>,
}

/// A face beside the text: an expression of a portrait.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceView {
    /// The portrait's id (`trpg_content::Content::portraits`).
    pub portrait: String,
    /// The expression shown.
    pub expression: String,
}

impl TipView {
    /// The box that shows `tip`, spoken by the guide: with their face when
    /// the guide's portrait has the tip's expression (only the bought art
    /// has the portrait).
    pub fn new(ctx: &Ctx, tip: &Tip) -> Self {
        let words = ctx.words();
        let guide = ctx.game.content.portraits.get(GUIDE_PORTRAIT);
        let face = guide
            .is_some_and(|p| p.get(tip::face(tip)).is_some())
            .then(|| FaceView {
                portrait: GUIDE_PORTRAIT.to_owned(),
                expression: tip::face(tip).to_owned(),
            });
        let text = fill_placeholders(words.tip_text(tip), ctx.help_keys());
        let how = fill_styled(ctx, words.tip_how(tip));
        Self {
            title: words.name(&ctx.game.content.names, GUIDE_NAME).to_owned(),
            face,
            heading: words.tip_title(tip).to_owned(),
            lines: text.lines().map(str::to_owned).collect(),
            how: if how.is_empty() {
                Vec::new()
            } else {
                styled_lines(&how)
            },
            close: ctx.text_styled(CLOSE_HINT, &[]),
            picture: None,
            tucked: None,
        }
    }
}

/// One lesson's box (0456): the tip box, with the lesson's checklist and
/// how much of it is done in place of the close hint (a lesson takes no
/// keys).
#[derive(Debug, Clone, PartialEq)]
pub struct LessonView {
    /// The box's title: the guide's name.
    pub title: String,
    /// The guide's face, if the game has the guide's portrait.
    pub face: Option<FaceView>,
    /// The lesson's own title, the first line.
    pub heading: String,
    /// What the guide says above the checklist, one entry per line. It
    /// names no key; the items do.
    pub lines: Vec<String>,
    /// The checklist, in order.
    pub items: Vec<LessonItemView>,
    /// How much is done, e.g. `2 of 4 done`.
    pub progress: String,
    /// The map tile the box must not hide: the cursor's. The skin puts the
    /// box where it doesn't.
    pub clear_of: Pos,
    /// Its Guides picture's frame now, as [`TipView::picture`].
    pub picture: Option<GlyphBuffer>,
    /// Put away to one line, as [`TipView::tucked`]: the strip shows the
    /// heading, how much is done and this hint.
    pub tucked: Option<StyledText>,
}

/// One item of a lesson's checklist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonItemView {
    /// What to do, its keys named (each in a key span).
    pub label: StyledText,
    /// Whether it is done (ticked).
    pub done: bool,
}

/// An answer to the box at the end of the lessons (0465), in the box's order:
/// the cursor starts on the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndAnswer {
    /// The battle goes on.
    KeepGoing,
    /// Back to turn 1; the lessons stay done.
    Restart,
    /// Back to turn 1; this battle's lessons show again.
    RestartWithLessons,
}

impl EndAnswer {
    /// Every answer, in the box's order.
    pub const ALL: [Self; 3] = [Self::KeepGoing, Self::Restart, Self::RestartWithLessons];

    /// The box's question: every answer, the first in focus. Cancel
    /// answers nothing: the box asks for an answer.
    pub fn ask() -> Ask<Self> {
        Ask::new(LESSONS_END_TEXT, Self::ALL.map(|a| (a, a.text_key())))
    }

    /// Text key of its label.
    pub fn text_key(self) -> &'static str {
        match self {
            Self::KeepGoing => "battle.lessons_end.keep_going",
            Self::Restart => "battle.lessons_end.restart",
            Self::RestartWithLessons => "battle.lessons_end.restart_with_lessons",
        }
    }
}

/// The guide's box at the end of the lessons (0465): the tip box, with
/// answers in place of the close hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonsEndView {
    /// The box's title: the guide's name.
    pub title: String,
    /// The guide's face, if the game has the guide's portrait.
    pub face: Option<FaceView>,
    /// The first line.
    pub heading: String,
    /// The text, its keys named (each in a key span), one entry per line.
    pub lines: Vec<StyledText>,
    /// The answers, in order.
    pub answers: Vec<String>,
    /// The answer the cursor is on.
    pub focus: usize,
    /// The map tile the box must not hide: the cursor's.
    pub clear_of: Pos,
}

impl LessonsEndView {
    /// The box asking `ask` ([`EndAnswer::ask`]), its answers and focus
    /// as `ask` has them, clear of map tile `clear_of`.
    pub fn new(ctx: &Ctx, ask: &Ask<EndAnswer>, clear_of: Pos) -> Self {
        let asked = ask.view(ctx);
        let words = ctx.words();
        let guide = ctx.game.content.portraits.get(GUIDE_PORTRAIT);
        let face = guide
            .is_some_and(|p| p.get(LESSONS_END_FACE).is_some())
            .then(|| FaceView {
                portrait: GUIDE_PORTRAIT.to_owned(),
                expression: LESSONS_END_FACE.to_owned(),
            });
        let text = ctx.text_styled(LESSONS_END_TEXT, &[]);
        Self {
            title: words.name(&ctx.game.content.names, GUIDE_NAME).to_owned(),
            face,
            heading: ctx.text(LESSONS_END_HEADING).to_owned(),
            lines: styled_lines(&text),
            focus: asked.answers.iter().position(|a| a.focused).unwrap_or(0),
            answers: asked.answers.into_iter().map(|a| a.label).collect(),
            clear_of,
        }
    }
}

impl LessonView {
    /// The box of `lesson`, spoken by the guide, its items ticked as
    /// `ticked` says and left out as `hidden` says (in order; an item past
    /// either's end isn't), at the bottom clear of map tile `clear_of`.
    pub fn new(
        ctx: &Ctx,
        lesson: &Lesson,
        ticked: &[bool],
        hidden: &[bool],
        clear_of: Pos,
    ) -> Self {
        let words = ctx.words();
        let keys = ctx.help_keys();
        let guide = ctx.game.content.portraits.get(GUIDE_PORTRAIT);
        let face = guide
            .is_some_and(|p| p.get(lesson.face()).is_some())
            .then(|| FaceView {
                portrait: GUIDE_PORTRAIT.to_owned(),
                expression: lesson.face().to_owned(),
            });
        let text = fill_placeholders(words.lesson_text(lesson), keys);
        let items: Vec<LessonItemView> = (0..lesson.items.len())
            .filter(|&i| !hidden.get(i).copied().unwrap_or(false))
            .map(|i| LessonItemView {
                label: fill_styled(ctx, words.lesson_item(lesson, i)),
                done: ticked.get(i).copied().unwrap_or(false),
            })
            .collect();
        let done = items.iter().filter(|i| i.done).count();
        let progress = ctx.text_with(LESSON_PROGRESS, &[("n", &done), ("m", &items.len())]);
        Self {
            title: words.name(&ctx.game.content.names, GUIDE_NAME).to_owned(),
            face,
            heading: words.lesson_title(lesson).to_owned(),
            lines: text.lines().map(str::to_owned).collect(),
            items,
            progress,
            clear_of,
            picture: None,
            tucked: None,
        }
    }
}
