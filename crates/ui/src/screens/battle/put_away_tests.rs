//! Tests of putting the guide's box away to one line and bringing it back
//! (ticket 1517): her lesson ticks on put away, a tip put away gives the
//! battle its keys back and isn't seen, and one whose moment passes put
//! away comes again the next time its trigger fires.

use trpg_content::{DoneWhen, Lesson, LessonItem, LessonLevel, TipTrigger};
use trpg_core::Faction;

use super::testing::{render, step};
use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::Rect;
use crate::harness::Harness;
use crate::input::{Chord, Key, RIGHT_HANDED};
use crate::screen::tests::ctx;
use crate::storage::Storage;
use crate::tips::TIPS_SEEN_KEY;

/// The test lesson (`assets-test/data/lessons.ron`): the cursor's four
/// directions.
const TEST_LESSON: &str = "test_cursor";

/// A context with tips on.
fn tipped() -> Ctx {
    let mut c = ctx();
    c.game.tips_enabled = true;
    c
}

/// The Quick Battle at its start, as the game flow names it: the test
/// lesson starts in it.
fn quick() -> BattleScreen {
    BattleScreen::new(quick_battle(&ctx().game.content).unwrap()).in_battle(QUICK_BATTLE)
}

/// Whether the profile has seen the tip `id` (0467).
fn seen(c: &Ctx, id: &str) -> bool {
    let seen = c.storage.read(TIPS_SEEN_KEY).ok().flatten();
    seen.is_some_and(|s| s.lines().any(|l| l == id))
}

/// Whether some row of the battle screen of `c` painted holds `text`.
fn shows(s: &BattleScreen, c: &Ctx, text: &str) -> bool {
    let buf = render(s, c);
    (0..i32::from(ConsoleSpec::PC.rows)).any(|y| {
        let row: String = (0..i32::from(ConsoleSpec::PC.cols))
            .map(|x| buf.get(x, y).map_or(' ', |cell| cell.glyph))
            .collect();
        row.contains(text)
    })
}

/// The box of the lesson on screen in `h`'s battle.
fn lesson_view(h: &Harness) -> crate::tips::LessonView {
    let battle = h.battle().expect("a battle");
    battle.view(h.game().ctx()).lesson.expect("a lesson's box")
}

/// The help line of `h`'s battle.
fn help(h: &Harness) -> String {
    h.battle().expect("a battle").help(h.game().ctx())
}

/// A second lesson, after the test lesson: pressing Next unit.
fn next_lesson() -> Lesson {
    Lesson {
        id: "next".into(),
        level: LessonLevel::Full,
        trigger: TipTrigger::FirstBattleStart,
        battles: vec![],
        title: "Next".into(),
        text: "Next one.".into(),
        items: vec![LessonItem {
            label: "Next unit: {NextUnit}".into(),
            done_when: DoneWhen::Pressed(Action::NextUnit),
        }],
        face: None,
    }
}

/// Acceptance: the key puts the cursor lesson away to one line and brings
/// it back; the cursor keys pressed while it is put away tick it, and the
/// strip's count says so. Done put away, the next lesson opens whole.
#[test]
fn v_puts_the_cursor_lesson_away_and_its_ticks_show_in_the_strip() {
    let mut h = Harness::with_screen(Box::new(quick()));
    h.with_lessons();
    let lessons = &mut h.ctx_mut().game.content.lessons.lessons;
    lessons.retain(|l| l.id == TEST_LESSON);
    lessons.push(next_lesson());
    h.wait(0.1);
    assert_eq!(lesson_view(&h).tucked, None);
    assert!(help(&h).ends_with(" · v hide Vix"), "{}", help(&h));
    h.keys("v");
    let view = lesson_view(&h);
    let hint = view.tucked.as_ref().map(StyledText::plain);
    assert_eq!(hint.as_deref(), Some("v show Vix"));
    assert_eq!(view.picture, None);
    assert_eq!(view.progress, "0 of 4 done");
    assert!(help(&h).ends_with(" · v show Vix"), "{}", help(&h));
    // Put away isn't skipping: the cursor keys tick it, the strip counts.
    h.keys("Right Left");
    let battle = h.battle().expect("a battle");
    assert_eq!(battle.lesson_ticks(), [false, false, true, true]);
    let view = lesson_view(&h);
    assert_eq!(view.progress, "2 of 4 done");
    assert!(view.tucked.is_some());
    let c = h.game().ctx();
    assert!(shows(
        battle,
        c,
        "Moving the cursor  2 of 4 done  v show Vix"
    ));
    assert!(!shows(battle, c, "Move it up"), "no checklist on the strip");
    // Back whole, and away again.
    h.keys("v");
    assert_eq!(lesson_view(&h).tucked, None);
    assert!(shows(h.battle().unwrap(), h.game().ctx(), "Move it up"));
    h.keys("v Up Down");
    // Done put away: the next lesson opens whole.
    assert!(h.game().ctx().game.campaign_lessons.contains(TEST_LESSON));
    let view = lesson_view(&h);
    assert_eq!(view.heading, "Next");
    assert_eq!(view.tucked, None);
}

/// Acceptance: put away, a tip gives the battle its keys back: Confirm
/// then acts on the map (on an enemy, its range), not on the tip, which
/// is not seen; the key shows it whole again and Confirm closes it, seen.
#[test]
fn v_puts_a_tip_away_and_confirm_acts_on_the_map_until_v_brings_it_back() {
    let mut c = tipped();
    let mut s = quick();
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert!(seen(&c, "battle_start"));
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert_eq!(s.shown_tip(), None, "no tip takes the keys");
    let view = s.tip_view(&c).expect("its strip");
    let hint = view.tucked.as_ref().map(StyledText::plain);
    assert_eq!(hint.as_deref(), Some("v show Vix"));
    assert!(!seen(&c, "battle_start"), "put away isn't seen");
    assert!(s.help(&c).ends_with(" · v show Vix"), "{}", s.help(&c));
    assert!(shows(&s, &c, "Your move  v show Vix"));
    // Confirm on an enemy: its range, the tip still put away.
    let enemy = s
        .state()
        .units()
        .iter()
        .find(|u| u.faction == Faction::Enemy);
    s.cursor.jump(enemy.expect("an enemy").pos);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(
        matches!(s.mode(), Mode::Idle { threat: Some(_) }),
        "{:?}",
        s.mode()
    );
    step(&mut s, &mut c, &[]);
    assert!(s.tip_view(&c).is_some_and(|v| v.tucked.is_some()));
    assert!(!seen(&c, "battle_start"));
    // Shown whole again: seen, and Confirm closes it.
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert_eq!(s.tip_view(&c).and_then(|v| v.tucked), None);
    assert!(seen(&c, "battle_start"));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_ne!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert!(matches!(s.mode(), Mode::Idle { threat: Some(_) }));
    assert!(seen(&c, "battle_start"));
}

/// Acceptance: a tip put away whose moment ends (the player picks up a
/// unit: the kind of mode changes) leaves the queue unseen, and shows
/// whole the next time its trigger fires (1292): the battle's start still
/// holds, so in the new mode's moment.
#[test]
fn a_tip_put_away_whose_moment_ends_is_unseen_and_comes_again() {
    let mut c = tipped();
    let mut s = quick();
    step(&mut s, &mut c, &[]);
    step(&mut s, &mut c, &[Action::GuideToggle]);
    // The cursor starts on the lord: Confirm picks her up.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Selected(_)), "{:?}", s.mode());
    assert!(s.tip_view(&c).is_some_and(|v| v.tucked.is_some()));
    // The next frame's start: its moment has passed.
    s.guide.take_in_mode(&s.mode.clone());
    assert!(
        !s.guide
            .tips
            .queued()
            .any(|t| t == TipTrigger::FirstBattleStart)
    );
    assert!(!seen(&c, "battle_start"));
    // Its trigger fires again: it shows whole, and only then is seen.
    step(&mut s, &mut c, &[]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    assert_eq!(s.tip_view(&c).and_then(|v| v.tucked), None);
    assert!(seen(&c, "battle_start"));
}

/// A tip put away steps aside under a page of the battle's own (a unit's
/// info) and keeps its moment, as the tips queued do (1312): back on the
/// map, its strip is back. A screen over the battle (a scene, the rewind
/// screen) ends its moment: it leaves unseen.
#[test]
fn a_tip_put_away_waits_out_a_page_but_not_a_screen_over_the_battle() {
    let mut c = tipped();
    let mut s = quick();
    step(&mut s, &mut c, &[]);
    step(&mut s, &mut c, &[Action::GuideToggle]);
    step(&mut s, &mut c, &[Action::Info]);
    assert!(matches!(s.mode(), Mode::Info { .. }), "{:?}", s.mode());
    step(&mut s, &mut c, &[]);
    assert_eq!(s.tip_view(&c), None, "under the page");
    step(&mut s, &mut c, &[Action::Cancel]);
    step(&mut s, &mut c, &[]);
    assert!(s.tip_view(&c).is_some_and(|v| v.tucked.is_some()));
    assert!(!seen(&c, "battle_start"));
    Screen::covered(&mut s, &mut c);
    assert!(
        !s.guide
            .tips
            .queued()
            .any(|t| t == TipTrigger::FirstBattleStart)
    );
    assert!(!seen(&c, "battle_start"));
}

/// A key pressed before her box was ever drawn whole doesn't put it away
/// (as Confirm doesn't close it, 0467); with no box of hers up, the key
/// does nothing on the map.
#[test]
fn the_key_puts_away_only_a_box_drawn_whole() {
    let mut c = tipped();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert_eq!(s.shown_tip(), Some(TipTrigger::FirstBattleStart));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.shown_tip(), None);
    let mode = s.mode().clone();
    step(&mut s, &mut c, &[Action::GuideToggle]);
    assert_eq!(s.mode(), &mode);
    assert_eq!(s.tip_view(&c), None);
    assert!(!s.help(&c).contains("put away"), "{}", s.help(&c));
}

/// Acceptance: the help bar names the key through the player's keymap:
/// rebound in Options, it names the new key, which puts the box away;
/// with no key, the bar has no hint.
#[test]
fn rebinding_the_key_changes_the_help_bar() {
    let mut h = Harness::with_screen(Box::new(quick()));
    h.ctx_mut().game.tips_enabled = true;
    h.wait(0.1);
    assert_eq!(help(&h), "f close · v hide Vix");
    let mut keys = h.ctx_mut().layout_bindings(RIGHT_HANDED);
    keys.bind(Action::GuideToggle, 0, Chord::plain(Key::G))
        .unwrap();
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    assert_eq!(help(&h), "f close · g hide Vix");
    h.keys("g");
    assert!(help(&h).ends_with(" · g show Vix"), "{}", help(&h));
    let mut keys = h.ctx_mut().layout_bindings(RIGHT_HANDED);
    keys.clear(Action::GuideToggle, 0);
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    assert!(!help(&h).contains(" show"), "{}", help(&h));
}

/// 1518's rule on a narrower box (1517): a box steps aside for a tile in
/// its rows left of its right edge, never for one from that edge on, nor
/// for one in other rows.
#[test]
fn a_strip_put_away_steps_aside_only_for_a_tile_under_it() {
    use super::glyph::steps_aside;
    let strip = Rect::new(10, 0, 20, 3);
    let tile = |x, y| Rect::new(x, y, 2, 1);
    assert!(steps_aside(tile(10, 0), strip));
    assert!(steps_aside(tile(28, 2), strip), "its last tile");
    assert!(!steps_aside(tile(30, 1), strip), "from its right edge on");
    assert!(!steps_aside(tile(40, 1), strip));
    assert!(!steps_aside(tile(12, 3), strip), "below it");
    // A box as wide as the map: any tile in its rows.
    let whole = Rect::new(MAP_VIEW.x, MAP_VIEW.y, MAP_VIEW.w, 3);
    let last = MAP_VIEW.x + MAP_VIEW.w - 2;
    assert!(steps_aside(Rect::new(last, MAP_VIEW.y + 2, 2, 1), whole));
}

/// 1545: a lesson item for the key is left out of her box while the key
/// is unbound, and the lesson is done without it.
#[test]
fn the_item_for_the_key_is_left_out_while_it_is_unbound() {
    let hide = Lesson {
        id: "hide".into(),
        items: vec![
            LessonItem {
                label: "Next unit: {NextUnit}".into(),
                done_when: DoneWhen::Pressed(Action::NextUnit),
            },
            LessonItem {
                label: "Hide my box: {GuideToggle}".into(),
                done_when: DoneWhen::Pressed(Action::GuideToggle),
            },
        ],
        ..next_lesson()
    };
    let labels = |h: &Harness| -> Vec<String> {
        let items = lesson_view(h).items;
        items.iter().map(|i| i.label.plain()).collect()
    };
    let mut h = Harness::with_screen(Box::new(quick()));
    h.with_lessons();
    let mut keys = h.ctx_mut().layout_bindings(RIGHT_HANDED);
    keys.clear(Action::GuideToggle, 0);
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    h.ctx_mut().game.content.lessons.lessons = vec![hide];
    h.wait(0.1);
    assert_eq!(labels(&h), ["Next unit: s"]);
    assert_eq!(lesson_view(&h).progress, "0 of 1 done");
    // Pressing Next unit does the lesson.
    h.keys("s");
    assert!(h.game().ctx().game.campaign_lessons.contains("hide"));
}
