//! Tests of the Guides list (ticket 0458): every lesson then every tip,
//! the highlighted one's text with the player's keys, opened from the map
//! menu at every tutorial level, closed by Cancel.

use crate::input::LEFT_HANDED;
use crate::screens::battle::layout::{ABOVE_HELP_ROW, snap};
use crate::screens::battle::testing::Values as _;
use insta::assert_snapshot;
use trpg_core::TutorialLevel;

use super::*;
use crate::color::Rgb;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::screen::FrameInput;
use crate::screen::tests::ctx;
use crate::screens::battle::map_menu::MapEntry;
use crate::screens::battle::mode::Mode;
use crate::screens::battle::testing::Stacked;
use crate::screens::battle::{BattleScreen, quick_battle};

/// Every topic's title, as listed.
fn titles(c: &Ctx) -> Vec<String> {
    GuidesScreen::new(&c.game.content).list_view(c).topics
}

#[test]
fn lessons_come_first_then_the_tips_in_their_order() {
    let c = ctx();
    let lessons = c
        .game
        .content
        .lessons
        .lessons
        .iter()
        .map(|l| l.title.clone());
    let tips = c.game.content.tips.tips.iter().map(|t| t.title.clone());
    let want: Vec<String> = lessons.chain(tips).collect();
    assert_eq!(titles(&c), want);
    // The story's lessons (0457) first; the new tips are listed too.
    let all = titles(&c);
    assert_eq!(all[0], "Moving the cursor");
    for title in ["Your move", "Skills", "Magic", "Terrain"] {
        assert!(all.iter().any(|t| t == title), "{title}: {all:?}");
    }
}

#[test]
fn a_lessons_checklist_shows_as_plain_lines_with_the_keys() {
    let c = ctx();
    let view = GuidesScreen::new(&c.game.content).list_view(&c);
    assert_eq!(view.title, "Guides");
    assert_eq!(view.focus, 0);
    assert_eq!(view.heading, "Moving the cursor");
    assert_eq!(
        view.lines,
        [
            "That's your cursor. It picks tiles and units.",
            "One tile each way, so you know the feel.",
            "",
            "Move it up: \u{2191}",
            "Move it down: \u{2193}",
            "Move it left: \u{2190}",
            "Move it right: \u{2192}",
        ]
    );
}

/// Ticket 0475: a tip shows the guide's line, then its instructions with
/// the keys after a blank line, as its box does.
#[test]
fn a_tips_instructions_show_after_its_line() {
    let c = ctx();
    let mut g = GuidesScreen::new(&c.game.content);
    let lessons = c.game.content.lessons.lessons.len();
    let low_hp = c
        .game
        .content
        .tips
        .tips
        .iter()
        .position(|t| t.id == "low_hp");
    for _ in 0..lessons + low_hp.unwrap() {
        g.step(Action::CursorDown);
    }
    let view = g.list_view(&c);
    assert_eq!(view.heading, "Low HP");
    assert_eq!(view.lines[2], "mistake, Rewind can undo it.");
    assert_eq!(view.lines[3..], ["", "Rewind: r"]);
}

#[test]
fn up_and_down_move_through_the_topics_and_wrap() {
    let c = ctx();
    let n = titles(&c).len();
    let mut g = GuidesScreen::new(&c.game.content);
    assert_eq!(g.step(Action::CursorUp), GuidesEffect::Moved);
    assert_eq!(g.focus(), n - 1);
    let view = g.list_view(&c);
    assert_eq!(view.heading, "Exporting a profile");
    assert_eq!(view.lines.len(), 4);
    assert_eq!(g.step(Action::CursorDown), GuidesEffect::Moved);
    assert_eq!(g.focus(), 0);
    g.step(Action::CursorDown);
    let view = g.list_view(&c);
    assert_eq!(view.heading, "Played on the keys");
    assert_eq!(view.lines[0], "No mouse here; it's all keys. And every key");
    // Other keys do nothing; Cancel closes.
    for action in [Action::Confirm, Action::CursorLeft, Action::Info] {
        assert_eq!(g.step(action), GuidesEffect::None);
    }
    assert_eq!(g.focus(), 1);
    assert_eq!(g.step(Action::Cancel), GuidesEffect::Close);
}

/// A list longer than its box keeps its window while the focus moves
/// inside it (1238): Up from the last topic does not scroll.
#[test]
fn up_from_the_last_topic_keeps_the_first_row_shown() {
    let mut c = ctx();
    // The game's topics fit the 45-row screen's box (ticket 0267): more
    // tips, copies of the first, make the list longer than it.
    let first_tip = c.game.content.tips.tips[0].clone();
    for i in 0..=ROWS {
        let mut extra = first_tip.clone();
        extra.title = format!("Extra {i}");
        c.game.content.tips.tips.push(extra);
    }
    let n = titles(&c).len();
    assert!(n > ROWS, "the list must be longer than its box");
    let mut g = GuidesScreen::new(&c.game.content);
    g.step(Action::CursorUp);
    let first = g.list_view(&c).first;
    assert_eq!(first, n - ROWS);
    g.step(Action::CursorUp);
    let view = g.list_view(&c);
    assert_eq!((view.focus, view.first), (n - 2, first));
}

#[test]
fn an_empty_list_does_not_move() {
    let mut g = GuidesScreen {
        cursor: ListCursor::new(0),
        picture: None,
    };
    assert_eq!(g.step(Action::CursorDown), GuidesEffect::None);
    assert_eq!(g.step(Action::CursorUp), GuidesEffect::None);
    let mut one = GuidesScreen {
        cursor: ListCursor::new(1),
        picture: None,
    };
    assert_eq!(one.step(Action::CursorDown), GuidesEffect::None);
    assert_eq!(one.step(Action::CursorUp), GuidesEffect::None);
    // Two topics: both ways move.
    let mut two = GuidesScreen {
        cursor: ListCursor::new(2),
        picture: None,
    };
    assert_eq!(two.step(Action::CursorUp), GuidesEffect::Moved);
    assert_eq!(two.focus(), 1);
    assert_eq!(two.step(Action::CursorDown), GuidesEffect::Moved);
    assert_eq!(two.focus(), 0);
}

// ---- On the battle screen ------------------------------------------------------

fn press(s: &mut Stacked, c: &mut Ctx, actions: &[Action]) {
    s.update(c, &FrameInput::new(actions.to_vec(), 0.0, vec![]));
}

fn render(s: &Stacked, c: &Ctx) -> GlyphBuffer {
    let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    s.paint(c, &mut buf);
    buf
}

/// The Quick Battle with the Guides list opened from the map menu.
fn opened(c: &mut Ctx) -> Stacked {
    let mut s = Stacked::new(BattleScreen::new(quick_battle(&c.game.content).unwrap()));
    // Out of the way first: the tips on screen.
    press(&mut s, c, &[]);
    while s.shown_tip().is_some() {
        press(&mut s, c, &[Action::Confirm]);
    }
    // Cancel with nothing to cancel opens the map menu; Guides is third.
    press(&mut s, c, &[Action::Cancel]);
    assert!(matches!(s.mode(), Mode::MapMenu { .. }), "{:?}", s.mode());
    press(&mut s, c, &[Action::CursorDown, Action::CursorDown]);
    press(&mut s, c, &[Action::Confirm]);
    s
}

#[test]
fn the_map_menu_opens_it_at_every_level_and_cancel_goes_back() {
    for level in [
        None,
        Some(TutorialLevel::Full),
        Some(TutorialLevel::Short),
        Some(TutorialLevel::None),
    ] {
        let mut c = ctx();
        c.game.tips_enabled = true;
        c.game.campaign_tutorial = level;
        let mut s = opened(&mut c);
        let view = s.view(&c);
        let shown = s.guides().expect("the list is open").view(&c);
        let guides = &shown.list;
        assert_eq!(guides.heading, "Moving the cursor", "{level:?}");
        assert_eq!(shown.help.plain(), "arrows choose · d close");
        // No tip or lesson shows over it.
        assert_eq!(s.shown_tip(), None, "{level:?}");
        assert_eq!(s.shown_lesson(), None, "{level:?}");
        assert!(view.tip.is_none() && view.lesson.is_none());
        // Stepping through the topics shows each one's text.
        press(&mut s, &mut c, &[Action::CursorDown]);
        let guides = s.guides().unwrap().list_view(&c);
        assert_eq!(guides.focus, 1);
        assert_eq!(guides.heading, "Played on the keys");
        assert!(guides.lines.iter().any(|l| l.contains("Open Options")));
        // The map's keys don't reach the map.
        let cursor = s.cursor.pos;
        press(&mut s, &mut c, &[Action::CursorRight, Action::NextUnit]);
        assert_eq!(s.cursor.pos, cursor);
        assert!(s.guides().is_some());
        // Cancel goes back to the map menu, still on Guides.
        press(&mut s, &mut c, &[Action::Cancel]);
        assert!(s.guides().is_none());
        let Mode::MapMenu { menu } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MapEntry::Guides);
    }
}

#[test]
fn the_text_names_the_keys_the_player_has_bound() {
    let mut c = ctx();
    c.use_layout(LEFT_HANDED);
    let mut s = opened(&mut c);
    let lines = s.guides().unwrap().list_view(&c).lines;
    assert_eq!(lines[3], "Move it up: w");
    press(&mut s, &mut c, &[Action::CursorDown]);
    let lines = s.guides().unwrap().list_view(&c).lines;
    // The cursor lesson before it asked for the cursor already (1306).
    assert!(
        !lines.iter().any(|l| l.contains("Move the cursor")),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"Open Options from the map menu: k".to_owned()),
        "{lines:?}"
    );
    assert_eq!(
        s.guides().unwrap().view(&c).help.plain(),
        "w\u{a0}a\u{a0}s\u{a0}d choose · k close"
    );
}

#[test]
fn the_list_renders() {
    let mut c = ctx();
    let mut s = opened(&mut c);
    assert_snapshot!("lesson", snap(&render(&s, &c), &c, ABOVE_HELP_ROW));
    press(&mut s, &mut c, &[Action::CursorUp]);
    assert_snapshot!("tip", snap(&render(&s, &c), &c, ABOVE_HELP_ROW));
}

#[test]
fn guides_declares_its_actions() {
    let screen = GuidesScreen::new(&crate::screen::tests::ctx().game.content);
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::GUIDES);
}

// ---- Pictures (ticket 0469) --------------------------------------------------

/// `c` with one picture, of the first lesson, staged in the test battle
/// `quick`: the cursor up after a tenth of a second.
fn with_a_picture(c: &mut Ctx) {
    let lesson = c.game.content.lessons.lessons[0].id.clone();
    let source = format!(
        "(pictures: [(topic: Lesson(\"{lesson}\"), battle: \"quick\", show: (x: 18, y: 13, w: 4, h: 2), \
         steps: [Wait(0.1), Act(\"CursorUp\"), Wait(1.0)])])"
    );
    let content = &c.game.content;
    let refs = trpg_content::guide_picture::Refs {
        lessons: &content.lessons,
        tips: &content.tips,
        battles: &content.battles,
    };
    let pictures = trpg_content::guide_picture::from_source("p.ron", &source, &refs);
    c.game.content.guide_pictures = pictures.unwrap_or_else(|e| panic!("{e:?}"));
}

#[test]
fn the_highlighted_topics_picture_plays_and_another_topic_has_none() {
    let mut c = ctx();
    with_a_picture(&mut c);
    let mut s = opened(&mut c);
    // Its first frame plays from the first update.
    press(&mut s, &mut c, &[]);
    let view = s.guides().unwrap().list_view(&c);
    let picture = view.picture.expect("the first lesson has a picture");
    assert_eq!((picture.width(), picture.height()), (32, 12));
    let staged = s.guides().unwrap().picture().unwrap();
    assert!(!staged.at_end());
    // Time passes for it with the frames: its steps play.
    s.update(&mut c, &FrameInput::new(vec![], 0.2, vec![]));
    assert!(s.guides().unwrap().picture().unwrap().at_end());
    // The next topic has none.
    press(&mut s, &mut c, &[Action::CursorDown]);
    assert!(s.guides().unwrap().picture().is_none());
    assert!(s.guides().unwrap().list_view(&c).picture.is_none());
    // Back on the first, it starts again.
    press(&mut s, &mut c, &[Action::CursorUp]);
    assert!(!s.guides().unwrap().picture().unwrap().at_end());
}

#[test]
fn the_list_renders_with_a_picture() {
    let mut c = ctx();
    with_a_picture(&mut c);
    let mut s = opened(&mut c);
    press(&mut s, &mut c, &[]);
    assert_snapshot!("picture", snap(&render(&s, &c), &c, ABOVE_HELP_ROW));
}

/// Every topic's text and items fit above the picture's frame, so a
/// picture never covers them.
#[test]
fn every_topics_text_fits_above_the_picture() {
    let c = ctx();
    let mut g = GuidesScreen::new(&c.game.content);
    let rows = usize::try_from(glyph::PICTURE_TEXT_ROWS).unwrap();
    for _ in 0..topics(&c.game.content).len() {
        let view = g.list_view(&c);
        assert!(
            view.lines.len() <= rows,
            "{}: {} lines, {rows} fit",
            view.heading,
            view.lines.len()
        );
        g.step(Action::CursorDown);
    }
}
