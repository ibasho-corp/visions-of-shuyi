//! The pictures of Guides' topics (`assets/data/guide_pictures.ron`,
//! ticket 0469, `docs/design/tutorial.md`, *A picture of each topic*):
//! each is a short loop of the real game, a battle of `battles/` started
//! afresh and the player's actions played into it at their times, of
//! which the screens frame the part the topic is about, its region
//! (`show`, ADR-0136; ticket 1459).
//!
//! The file says only what is staged; the ui plays it and its skins paint
//! it, so a picture always looks as the game does (ADR-0038).
use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::Deserialize;

use crate::BattleDef;
use crate::Content;
use crate::error::{ContentError, ContentErrors};
use crate::keymap::Action;
use crate::lesson::LessonTable;
use crate::ron_loader::parse_ron;
use crate::tip::TipTable;
use shuyi_assets::keymap::ActionSet;

/// Path of the pictures file inside the asset bundle.
pub const PATH: &str = "data/guide_pictures.ron";

/// Longest loop, in seconds: a picture shows the topic, not a battle.
pub const MAX_LOOP_S: u32 = 8;

/// The staged game's screen, in cells: the PC's console (`trpg-ui`'s
/// `ConsoleSpec::PC`, 16:9 since ticket 0267), the only one pictures show
/// on (the Playdate has none). A region lies inside it.
pub const SCREEN: (i32, i32) = (160, 45);

/// A region of the staged game's screen, in cells: the part a picture is
/// about (the cursor and its tile; a unit, its path and menu; attacker,
/// target and forecast), which every box that shows the picture frames
/// whole (ticket 1459).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rect {
    /// Its first column.
    pub x: i32,
    /// Its first row.
    pub y: i32,
    /// Its width, in cells.
    pub w: i32,
    /// Its height, in cells.
    pub h: i32,
}

impl Rect {
    /// Whether it has cells and all of them are on the staged [`SCREEN`].
    pub fn on_screen(&self) -> bool {
        self.w > 0
            && self.h > 0
            && self.x >= 0
            && self.y >= 0
            && self.x.checked_add(self.w).is_some_and(|r| r <= SCREEN.0)
            && self.y.checked_add(self.h).is_some_and(|b| b <= SCREEN.1)
    }
}

/// Which topic of Guides a picture is of, by its id in `lessons.ron` or
/// `tips.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub enum Topic {
    /// A checklist lesson.
    Lesson(String),
    /// A one-time tip.
    Tip(String),
}

/// One step of a picture's loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Let this many milliseconds pass (the file writes seconds).
    Wait(u32),
    /// The player does this action, as if its key were pressed.
    Act(Action),
    /// From now on, the picture is about this region (a screen over the
    /// map, such as the forecast or a fight, shows elsewhere); the loop
    /// starts again on [`GuidePicture::show`].
    Show(Rect),
}

/// One topic's picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuidePicture {
    /// The topic it shows.
    pub topic: Topic,
    /// The battle it is staged in, by id; started afresh each loop.
    pub battle: String,
    /// The region of the game's screen the picture is about at the start
    /// of each loop, until a [`Step::Show`]: each box frames it whole.
    pub show: Rect,
    /// What happens, in order; then it starts again.
    pub steps: Vec<Step>,
}

impl GuidePicture {
    /// How long one loop lasts, in seconds.
    pub fn length_ms(&self) -> u32 {
        self.steps
            .iter()
            .map(|s| match s {
                Step::Wait(ms) => *ms,
                Step::Act(_) | Step::Show(_) => 0,
            })
            .sum()
    }
}

/// Every topic's picture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GuidePictures {
    pictures: BTreeMap<Topic, GuidePicture>,
}

impl GuidePictures {
    /// The picture of `topic`, if it has one.
    pub fn of(&self, topic: &Topic) -> Option<&GuidePicture> {
        self.pictures.get(topic)
    }

    /// Every picture, by topic.
    pub fn iter(&self) -> impl Iterator<Item = &GuidePicture> {
        self.pictures.values()
    }
}

/// A step as the file writes it: an action by its name.
#[derive(Debug, Deserialize)]
enum RawStep {
    Wait(f32),
    Act(String),
    Show(Rect),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPicture {
    topic: Topic,
    battle: String,
    show: Rect,
    steps: Vec<RawStep>,
}

/// The file as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPictures {
    pictures: Vec<RawPicture>,
}

/// What the pictures are checked against.
pub struct Refs<'a> {
    /// The lessons.
    pub lessons: &'a LessonTable,
    /// The tips.
    pub tips: &'a TipTable,
    /// The battles, by id.
    pub battles: &'a BTreeMap<String, BattleDef>,
}

/// Parses and checks pictures `source`, attributing errors to `file`.
/// Reports every problem found: a topic or a battle that doesn't exist, a
/// topic with two pictures, an action with no such name, a wait that
/// isn't a positive number, a region that is empty or not wholly on the
/// staged [`SCREEN`], a loop with nothing in it or longer than
/// [`MAX_LOOP_S`].
pub fn from_source(
    file: &str,
    source: &str,
    refs: &Refs,
) -> Result<GuidePictures, Vec<ContentError>> {
    let raw: RawPictures = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut errors = Vec::new();
    let mut pictures = BTreeMap::new();
    for p in raw.pictures {
        let mut problem = |message: String| {
            errors.push(ContentError::new(
                file,
                format!("the picture of {:?}: {message}", p.topic),
            ));
        };
        let known = match &p.topic {
            Topic::Lesson(id) => refs.lessons.lessons.iter().any(|l| &l.id == id),
            Topic::Tip(id) => refs.tips.tips.iter().any(|t| &t.id == id),
        };
        if !known {
            problem("there is no such topic".into());
        }
        if !refs.battles.contains_key(&p.battle) {
            problem(format!("there is no battle \"{}\"", p.battle));
        }
        let mut region = |r: &Rect| {
            if !r.on_screen() {
                problem(format!(
                    "the region {r:?} is empty or not wholly on the {} x {} screen",
                    SCREEN.0, SCREEN.1
                ));
            }
        };
        region(&p.show);
        for step in &p.steps {
            if let RawStep::Show(r) = step {
                region(r);
            }
        }
        let mut steps = Vec::new();
        for step in &p.steps {
            match step {
                // Whole milliseconds; at most a minute, so the sum can't overflow.
                RawStep::Wait(s) if s.is_finite() && *s >= 0.001 && *s <= 60.0 => {
                    // Rounded: positive, so adding a half and truncating
                    // rounds (no_std has no `round`).
                    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    steps.push(Step::Wait((s * 1000.0 + 0.5) as u32));
                }
                RawStep::Wait(s) => problem(format!("a wait of {s} s: waits are positive")),
                RawStep::Show(at) => steps.push(Step::Show(*at)),
                RawStep::Act(name) => match Action::from_name(name) {
                    Some(a) => steps.push(Step::Act(a)),
                    None => problem(format!("there is no action \"{name}\"")),
                },
            }
        }
        let picture = GuidePicture {
            topic: p.topic.clone(),
            battle: p.battle.clone(),
            show: p.show,
            steps,
        };
        let length = picture.length_ms();
        if length == 0 || length > MAX_LOOP_S * 1000 {
            #[expect(clippy::cast_precision_loss)]
            let seconds = length as f32 / 1000.0;
            problem(format!(
                "its loop lasts {seconds} s: more than 0 and at most {MAX_LOOP_S}"
            ));
        }
        if pictures.insert(p.topic.clone(), picture).is_some() {
            problem("the topic has two pictures".into());
        }
    }
    if errors.is_empty() {
        Ok(GuidePictures { pictures })
    } else {
        Err(errors)
    }
}

/// `content` with its Guides' pictures, read from the bundle and checked
/// against its lessons, tips and battles; or the errors.
///
/// # Errors
///
/// The file's problems ([`from_source`]).
pub fn attach(mut content: Content) -> Result<Content, ContentErrors> {
    let file = crate::bundle::display_path(PATH);
    let Some(source) = crate::bundle::file(PATH) else {
        let missing = ContentError::new(&file, "file not found in asset bundle");
        return Err(ContentErrors(vec![missing]));
    };
    let refs = Refs {
        lessons: &content.lessons,
        tips: &content.tips,
        battles: &content.battles,
    };
    content.guide_pictures = from_source(&file, &source, &refs).map_err(ContentErrors)?;
    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refs_check(source: &str) -> Result<GuidePictures, Vec<String>> {
        let content = crate::load_embedded().unwrap_or_else(|e| panic!("{e:?}"));
        let refs = Refs {
            lessons: &content.lessons,
            tips: &content.tips,
            battles: &content.battles,
        };
        from_source("p.ron", source, &refs).map_err(|e| e.into_iter().map(|e| e.message).collect())
    }

    /// The first lesson's id and a battle's, whatever content is embedded.
    fn names() -> (String, String) {
        let content = crate::load_embedded().unwrap_or_else(|e| panic!("{e:?}"));
        let lesson = content.lessons.lessons.first().map(|l| l.id.clone());
        let battle = content.battles.keys().next().cloned();
        (lesson.unwrap_or_default(), battle.unwrap_or_default())
    }

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn the_shipped_file_loads() {
        let content = crate::load_embedded().unwrap_or_else(|e| panic!("{e:?}"));
        for p in content.guide_pictures.iter() {
            assert!(p.length_ms() > 0, "{:?}", p.topic);
        }
    }

    #[test]
    fn a_picture_loads_with_its_actions_and_its_length() {
        let (lesson, battle) = names();
        let content = crate::load_embedded().unwrap_or_else(|e| panic!("{e:?}"));
        let tip = content.tips.tips[0].id.clone();
        // The second lasts exactly the most a loop may.
        let source = format!(
            "(pictures: [(topic: Lesson(\"{lesson}\"), battle: \"{battle}\", \
             show: (x: 10, y: 12, w: 8, h: 4), steps: [Wait(0.5), Act(\"CursorUp\"), \
             Show((x: 60, y: 7, w: 22, h: 12)), Wait(1.0)]), \
             (topic: Tip(\"{tip}\"), battle: \"{battle}\", show: (x: 0, y: 0, w: 100, h: 32), \
             steps: [Wait(8.0)])])"
        );
        let pictures = refs_check(&source).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(pictures.iter().count(), 2);
        let eight = pictures.of(&Topic::Tip(tip)).map(GuidePicture::length_ms);
        assert_eq!(eight, Some(8000));
        let p = pictures.of(&Topic::Lesson(lesson)).unwrap();
        assert_eq!(p.show, rect(10, 12, 8, 4));
        assert_eq!(p.steps[1], Step::Act(Action::CursorUp));
        assert_eq!(p.steps[2], Step::Show(rect(60, 7, 22, 12)));
        assert_eq!(p.length_ms(), 1500);
    }

    #[test]
    fn every_problem_is_reported() {
        let (lesson, battle) = names();
        let source = format!(
            "(pictures: [
                (topic: Tip(\"no_such_tip\"), battle: \"no_such_battle\", show: (x: 0, y: 0, w: 1, h: 1),
                 steps: [Wait(-1.0), Act(\"Jump\")]),
                (topic: Lesson(\"no_such_lesson\"), battle: \"{battle}\", show: (x: 0, y: 0, w: 1, h: 1),
                 steps: [Wait(61.0)]),
                (topic: Lesson(\"{lesson}\"), battle: \"{battle}\", show: (x: 0, y: 0, w: 1, h: 1), steps: [Wait(9.0)]),
                (topic: Lesson(\"{lesson}\"), battle: \"{battle}\", show: (x: 0, y: 0, w: 1, h: 1), steps: [Wait(1.0)]),
            ])"
        );
        let errors = refs_check(&source).err().unwrap_or_default();
        let has = |s: &str| errors.iter().any(|e| e.contains(s));
        assert!(
            has("Tip(\"no_such_tip\"): there is no such topic"),
            "{errors:?}"
        );
        assert!(
            has("Lesson(\"no_such_lesson\"): there is no such topic"),
            "{errors:?}"
        );
        assert!(has("a wait of 61 s"), "{errors:?}");
        assert!(has("no battle \"no_such_battle\""), "{errors:?}");
        assert!(has("a wait of -1 s"), "{errors:?}");
        assert!(has("no action \"Jump\""), "{errors:?}");
        assert!(has("its loop lasts 0 s"), "{errors:?}");
        assert!(has("its loop lasts 9 s"), "{errors:?}");
        assert!(has("two pictures"), "{errors:?}");
    }

    /// Ticket 1459: a region has cells and lies on the staged screen, the
    /// picture's first one and each `Show`'s; one along the screen's edges
    /// is fine.
    #[test]
    fn a_region_off_the_screen_or_empty_is_an_error() {
        let (lesson, battle) = names();
        let picture = |show: &str, shown: &str| {
            format!(
                "(pictures: [(topic: Lesson(\"{lesson}\"), battle: \"{battle}\", show: {show}, \
                 steps: [Wait(1.0), Show({shown})])])"
            )
        };
        let whole = "(x: 0, y: 0, w: 160, h: 45)";
        let corner = "(x: 159, y: 44, w: 1, h: 1)";
        assert!(refs_check(&picture(whole, corner)).is_ok());
        for bad in [
            "(x: -1, y: 0, w: 4, h: 4)",
            "(x: 0, y: -1, w: 4, h: 4)",
            "(x: 157, y: 0, w: 4, h: 4)",
            "(x: 0, y: 42, w: 4, h: 4)",
            "(x: 10, y: 10, w: 0, h: 4)",
            "(x: 10, y: 10, w: 4, h: 0)",
            "(x: 10, y: 10, w: -4, h: 4)",
            "(x: 2147483647, y: 0, w: 1, h: 1)",
        ] {
            for source in [picture(bad, whole), picture(whole, bad)] {
                let errors = refs_check(&source).err().unwrap_or_default();
                let off = |e: &String| e.contains("not wholly on the 160 x 45 screen");
                assert_eq!(
                    errors.iter().filter(|e| off(e)).count(),
                    1,
                    "{bad}: {errors:?}"
                );
            }
        }
    }
}
