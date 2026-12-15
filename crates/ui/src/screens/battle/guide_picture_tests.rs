//! Tests of the picture in the guide's box (ticket 1321): a tip's or
//! lesson's Guides picture plays in its box while it shows, and goes when
//! it closes.

use insta::assert_snapshot;
use trpg_content::TipTrigger;
use trpg_content::guide_picture::{GuidePictures, Refs, from_source};

use super::layout::MAP_VIEW;
use super::testing::{frame, quick, step};
use super::*;
use crate::harness::Harness;
use crate::screen::tests::ctx;
use crate::tips::glyph::PICTURE_CELLS;

/// The test lesson (`assets-test/data/lessons.ron`): the cursor's.
const TEST_LESSON: &str = "test_cursor";

/// Pictures of the test lesson and of the first battle's tip, staged in
/// the Quick Battle: a tenth of a second, the cursor up, a tenth.
fn pictures(c: &Ctx) -> GuidePictures {
    let content = &c.game.content;
    let tip = content.tips.for_trigger(TipTrigger::FirstBattleStart);
    let tip = &tip.expect("the start tip").id;
    let picture = |topic: String| {
        format!(
            "(topic: {topic}, battle: \"quick\", show: (x: 18, y: 13, w: 4, h: 2), \
             steps: [Wait(0.1), Act(\"CursorUp\"), Wait(0.1)])"
        )
    };
    let source = format!(
        "(pictures: [{}, {}])",
        picture(format!("Lesson(\"{TEST_LESSON}\")")),
        picture(format!("Tip(\"{tip}\")"))
    );
    let refs = Refs {
        lessons: &content.lessons,
        tips: &content.tips,
        battles: &content.battles,
    };
    from_source("test", &source, &refs).unwrap_or_else(|e| panic!("{e:?}"))
}

/// A context with the test lesson on, the only one, and the pictures.
fn lessoned() -> Ctx {
    let mut c = ctx();
    c.game.lessons = crate::screen::Lessons::On;
    c.game
        .content
        .lessons
        .lessons
        .retain(|l| l.id == TEST_LESSON);
    c.game.content.guide_pictures = pictures(&c);
    c
}

/// The tile under the cursor of the picture's staged battle, read from its
/// map scene.
fn staged_cursor(s: &BattleScreen, c: &Ctx) -> Option<Pos> {
    let game = s.guide_picture(c)?.game()?;
    game.screen::<BattleScreen>()?
        .scene(game.ctx())
        .cursor_tile()
}

/// Acceptance: the cursor lesson's box has its picture, as big as the
/// box shows it, and it plays: its staged cursor moves up. Closing the
/// lesson drops it.
#[test]
fn the_cursor_lessons_box_plays_its_picture() {
    let mut c = lessoned();
    let mut s = quick().in_battle(QUICK_BATTLE);
    assert!(s.guide_picture(&c).is_none(), "nothing before the box");
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_lesson(), Some(TEST_LESSON));
    let picture = s.view(&c).lesson.and_then(|l| l.picture).unwrap();
    let (w, h) = PICTURE_CELLS;
    assert_eq!(
        (i32::from(picture.width()), i32::from(picture.height())),
        (w, h)
    );
    let start = staged_cursor(&s, &c).unwrap();
    // The battle's frames play it on: its first wait runs out, the staged
    // cursor goes up, and the box shows the frame it is at now.
    frame(&mut s, &mut c, &[], 0.06, false);
    assert_eq!(staged_cursor(&s, &c), Some(start));
    frame(&mut s, &mut c, &[], 0.06, false);
    assert_eq!(staged_cursor(&s, &c), Some(Pos::new(start.x, start.y - 1)));
    let now = s.view(&c).lesson.and_then(|l| l.picture).unwrap();
    assert_ne!(now, picture, "the box shows the picture's frame now");
    // Done: the box closes, and its picture goes with it.
    for action in [
        Action::CursorUp,
        Action::CursorDown,
        Action::CursorLeft,
        Action::CursorRight,
    ] {
        step(&mut s, &mut c, &[action]);
    }
    assert_eq!(s.shown_lesson(), None);
    assert!(s.guide_picture(&c).is_none());
}

/// A tip's box plays its picture too, from its first frame, and drops
/// it once dismissed.
#[test]
fn a_tips_box_plays_its_picture_until_it_closes() {
    let mut c = ctx();
    c.game.tips_enabled = true;
    c.game.content.guide_pictures = pictures(&c);
    let mut s = quick();
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert!(s.tip_view(&c).and_then(|t| t.picture).is_some());
    let start = staged_cursor(&s, &c).unwrap();
    frame(&mut s, &mut c, &[], 0.15, false);
    assert_eq!(staged_cursor(&s, &c), Some(Pos::new(start.x, start.y - 1)));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.shown_tip(), None);
    assert!(s.guide_picture(&c).is_none());
}

/// Ticket 1517: a box put away shows no picture, and its picture stops;
/// shown whole again, it plays from the start.
#[test]
fn a_box_put_away_plays_no_picture() {
    let mut c = lessoned();
    let mut s = quick().in_battle(QUICK_BATTLE);
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_lesson(), Some(TEST_LESSON));
    assert!(s.guide_picture(&c).is_some());
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert!(s.view(&c).lesson.is_some_and(|l| l.tucked.is_some()));
    assert!(s.guide_picture(&c).is_none(), "the lesson's");
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert!(s.guide_picture(&c).is_some());
    // A tip's box: the same.
    let mut c = ctx();
    c.game.tips_enabled = true;
    c.game.content.guide_pictures = pictures(&c);
    let mut s = quick();
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert!(s.guide_picture(&c).is_some());
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert!(s.tip_view(&c).is_some_and(|t| t.tucked.is_some()));
    assert!(s.guide_picture(&c).is_none(), "the tip's");
}

/// Below the `Full` graphics tier (the Playdate) the box has no picture
/// (0469: `picture::shown`).
#[test]
fn no_picture_in_the_box_below_the_full_graphics_tier() {
    let mut c = lessoned();
    c.platform = c
        .platform
        .clone()
        .with_graphics(crate::GraphicsTier::Reduced);
    let mut s = quick().in_battle(QUICK_BATTLE);
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_lesson(), Some(TEST_LESSON));
    assert!(s.view(&c).lesson.unwrap().picture.is_none());
    assert!(s.guide_picture(&c).is_none());
}

/// A lesson with no picture shows none, and a copy of the battle starts
/// its own picture afresh.
#[test]
fn a_topic_without_a_picture_shows_none_and_a_copy_starts_afresh() {
    let mut c = lessoned();
    c.game.content.guide_pictures = GuidePictures::default();
    let mut s = quick().in_battle(QUICK_BATTLE);
    step(&mut s, &mut c, &[]);
    assert!(s.view(&c).lesson.unwrap().picture.is_none());
    let mut c = lessoned();
    let mut s = quick().in_battle(QUICK_BATTLE);
    step(&mut s, &mut c, &[]);
    let copy = s.clone();
    assert!(s.guide_picture(&c).is_some());
    assert!(copy.guide_picture(&c).is_none());
}

/// Look: the lesson's box over the Quick Battle with its picture at the
/// top right, the staged cursor one tile up, and the text between.
#[test]
fn the_lesson_box_with_its_picture_snapshot() {
    let mut h = Harness::with_screen(Box::new(quick().in_battle(QUICK_BATTLE)));
    h.with_lessons();
    let c = lessoned();
    h.ctx_mut().game.content.lessons = c.game.content.lessons.clone();
    h.ctx_mut().game.content.guide_pictures = c.game.content.guide_pictures.clone();
    h.wait(0.15);
    let lesson = h.battle_view().and_then(|v| v.lesson);
    assert!(lesson.and_then(|l| l.picture).is_some());
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
}
