//! Scripted test of the Guides list (ticket 0458) through the real game:
//! New Game on the test chapter at `None` (no tips, no lessons), Guides
//! from the battle's map menu, stepping through the topics, and back.

use crate::support::battle;
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::battle::guides::GuidesScreen;
use trpg_ui::{Ctx, MemoryStorage, Storage};

/// Acceptance: at `None` the map menu's Guides lists every lesson and
/// tip; moving through it shows each one's text with the keys; Cancel
/// goes back to the map menu.
#[test]
fn guides_opens_from_the_map_menu_at_none_and_steps_through_the_topics() {
    let mut storage: Box<dyn Storage> = Box::new(MemoryStorage::new());
    if let Err(e) = storage.write("layout", RIGHT_HANDED.name()) {
        panic!("saving the layout: {e}");
    }
    let mut ctx = Ctx::embedded()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_storage(storage);
    ctx.game.content.new_game = trpg_content::NewGameDef::test_chapter();
    // The help's keys as their words (ticket 0254).
    ctx.game.key_caps = false;
    let mut h = Harness::from_game(trpg_ui::game::start(ctx));
    h.with_lessons();
    // New Game in Classic, the familiarity answer two rows below "Not
    // familiar" (None), the default lead, the intro scene skipped, the
    // battle notes and turn 1's banner closed.
    h.keys("f f Down Down f Up f");
    // The chapter's title card (0812).
    h.keys("f");
    assert_eq!(h.top_screen(), "dialogue");
    // The scene skipped, the lead's first element taken (1441).
    h.keys("d f f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // The notes, the objective's banner, turn 1's banner.
    h.keys("f")
        .wait(0.1)
        .keys("f")
        .wait(0.1)
        .keys("f")
        .wait(0.1);
    let level = h
        .flow()
        .and_then(|f| f.campaign_now(h.game().ctx()))
        .map(|c| c.tutorial);
    assert_eq!(level, Some(trpg_core::TutorialLevel::None));
    assert_eq!(battle(&h).shown_lesson(), None);
    // The map menu: Units, Objective, Guides.
    h.keys("d Down Down f");
    assert!(h.screen::<GuidesScreen>().is_some());
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "guides"]);
    let screen = h.snapshot_whole();
    for text in [
        "Guides",
        "Moving the cursor",
        "That's your cursor. It picks tiles and units.",
        "Move it up: ↑",
        "Danger zone",
        "Terrain",
        "arrows choose · d close",
    ] {
        assert!(screen.contains(text), "{text}:\n{screen}");
    }
    h.keys("Down");
    assert!(
        h.snapshot_whole()
            .contains("No mouse here; it's all keys. And every key")
    );
    h.keys("Up Up");
    let screen = h.snapshot_whole();
    assert!(
        screen.contains("A profile can go out to a file"),
        "{screen}"
    );
    h.keys("Up Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("A spear's might counts double"), "{screen}");
    h.keys("Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("Foot units can wade a river"), "{screen}");
    h.keys("Up");
    let screen = h.snapshot_whole();
    assert!(screen.contains("Mind the ground."), "{screen}");
    // Back to the map menu, then to the map.
    h.keys("d");
    assert!(h.screen::<GuidesScreen>().is_none());
    assert!(h.snapshot_whole().contains("Restart Battle"));
    h.keys("d");
    assert!(!h.snapshot_whole().contains("Restart Battle"));
}

/// Ticket 0469: every topic's picture plays its whole loop in its staged
/// battle, read from the battle's scene. Each starts on the battle, does
/// something a player would see (the scene changes, or a screen opens
/// over the battle), and starts over on the battle as it began; but a
/// loop that only zooms the map, where the map look has one zoom (the
/// glyphs). The public stand-in has none; the game's own file stages
/// them.
#[test]
fn every_topics_picture_plays_its_loop_in_its_battle() {
    use trpg_content::guide_picture::Step;
    use trpg_ui::input::Action;
    use trpg_ui::screens::battle::BattleScreen;
    use trpg_ui::screens::battle::guides::picture::Picture;

    let ctx = Ctx::embedded().unwrap_or_else(|e| panic!("{e}"));
    let scene = |p: &Picture| {
        let game = p.game()?;
        Some(game.screen::<BattleScreen>()?.scene(game.ctx()))
    };
    for def in ctx.game.content.guide_pictures.iter() {
        let topic = &def.topic;
        let mut p = Picture::new(&ctx, def).unwrap_or_else(|| panic!("{topic:?}: no picture"));
        let game = p
            .game()
            .unwrap_or_else(|| panic!("{topic:?}: its battle didn't start"));
        assert_eq!(game.top_screen(), Some(BattleScreen::NAME), "{topic:?}");
        let start = scene(&p);
        assert!(start.is_some(), "{topic:?}: no map scene");
        let mut changed = false;
        // A frame at a time, to the last wait.
        while !p.at_end() {
            p.tick(1.0 / 60.0);
            let game = p
                .game()
                .unwrap_or_else(|| panic!("{topic:?}: its game stopped"));
            assert!(
                game.screens().contains(&BattleScreen::NAME),
                "{topic:?}: the battle left the stack: {:?}",
                game.screens()
            );
            changed |= game.top_screen() != Some(BattleScreen::NAME) || scene(&p) != start;
        }
        let zooms_only = def
            .steps
            .iter()
            .all(|s| !matches!(s, Step::Act(a) if *a != Action::ZoomMap));
        let can_change = !zooms_only || ctx.game.map_skin.can_zoom();
        assert!(
            changed || !can_change,
            "{topic:?}: nothing happened in its loop"
        );
        // The last wait, then the battle afresh.
        while p.at_end() {
            p.tick(1.0 / 60.0);
        }
        assert_eq!(scene(&p), start, "{topic:?}: it didn't start over");
    }
}

/// Ticket 1321: the game's own cursor lesson, opening in the battle its
/// picture is staged in, shows that picture in its box, and it plays: the
/// staged cursor moves. A test of the real content (ADR-0118): the
/// public stand-in has no pictures.
#[test]
fn the_cursor_lessons_box_plays_its_picture() {
    use trpg_content::guide_picture::Topic;
    use trpg_ui::screens::battle::BattleScreen;

    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let mut ctx = Ctx::embedded().unwrap_or_else(|e| panic!("{e}"));
    let topic = Topic::Lesson("cursor".into());
    let def = ctx.game.content.guide_pictures.of(&topic).cloned();
    let def = def.expect("the cursor lesson's picture");
    ctx.game.lessons = trpg_ui::screen::Lessons::On;
    let game = trpg_ui::game::start_on_battle(ctx, &def.battle).unwrap_or_else(|e| panic!("{e}"));
    let mut h = Harness::from_game(game);
    // Its notes and banners closed, a press at a time, until the lesson
    // is up.
    for _ in 0..8 {
        h.wait(0.1);
        if battle(&h).shown_lesson() == Some("cursor") {
            break;
        }
        h.keys("f");
    }
    assert_eq!(
        battle(&h).shown_lesson(),
        Some("cursor"),
        "{:?}",
        h.screens()
    );
    let lesson = h.battle_view().and_then(|v| v.lesson);
    assert!(lesson.and_then(|l| l.picture).is_some(), "no picture");
    let staged = |h: &Harness| {
        let picture = battle(h).guide_picture(h.game().ctx())?;
        let game = picture.game()?;
        game.screen::<BattleScreen>()?
            .scene(game.ctx())
            .cursor_tile()
    };
    let start = staged(&h).expect("the staged cursor");
    let mut moved = false;
    for _ in 0..40 {
        h.wait(0.1);
        moved |= staged(&h).is_some_and(|at| at != start);
    }
    assert!(moved, "the staged cursor stayed at {start:?}");
}

/// Ticket 1459: every topic's picture frames its whole region in both
/// boxes, at every step of its loop: Guides' (32 × 12) and Vix's
/// (22 × 12) frames, at 1:1, hold the region the picture is about at
/// that moment (its first, then each `Show`'s), and are their size. The
/// staged screen is the screen the regions are checked against.
#[test]
fn every_topics_picture_frames_its_whole_region_in_both_boxes() {
    use trpg_content::guide_picture::{Rect, SCREEN, Step};
    use trpg_ui::console::{ConsoleSizes, ConsoleSpec};
    use trpg_ui::screens::battle::glyph::guides::PICTURE;
    use trpg_ui::screens::battle::guides::picture::{Picture, frame_at};
    use trpg_ui::tips::glyph::PICTURE_CELLS;

    let pc = ConsoleSpec::PC;
    assert_eq!(SCREEN, (i32::from(pc.cols), i32::from(pc.rows)));
    let boxes = [(PICTURE.w, PICTURE.h), PICTURE_CELLS];
    let whole = |r: Rect, (cols, rows): (i32, i32)| {
        let (x, y) = frame_at(r, (cols, rows), SCREEN);
        x <= r.x && r.x + r.w <= x + cols && y <= r.y && r.y + r.h <= y + rows
    };
    let ctx = Ctx::embedded().unwrap_or_else(|e| panic!("{e}"));
    for def in ctx.game.content.guide_pictures.iter() {
        let topic = &def.topic;
        let shows = def.steps.iter().filter_map(|s| match s {
            Step::Show(r) => Some(*r),
            _ => None,
        });
        for region in core::iter::once(def.show).chain(shows) {
            for size in boxes {
                assert!(whole(region, size), "{topic:?}: {region:?} in {size:?}");
            }
        }
        let mut p = Picture::new(&ctx, def).unwrap_or_else(|| panic!("{topic:?}: no picture"));
        let mut seen = vec![p.region()];
        // A frame at a time, through the loop and into the next.
        let mut ended = false;
        while !ended || p.at_end() {
            ended |= p.at_end();
            let screen = p.game().map(|g| g.buffer().clone());
            let screen = screen.unwrap_or_else(|| panic!("{topic:?}: its game stopped"));
            assert_eq!(
                (i32::from(screen.width()), i32::from(screen.height())),
                SCREEN
            );
            for (cols, rows) in boxes {
                let frame = p.frame(cols, rows).unwrap_or_else(|| panic!("{topic:?}"));
                let size = (i32::from(frame.width()), i32::from(frame.height()));
                assert_eq!(size, (cols, rows), "{topic:?}");
                assert!(
                    whole(p.region(), (cols, rows)),
                    "{topic:?}: {:?}",
                    p.region()
                );
            }
            if seen.last() != Some(&p.region()) {
                seen.push(p.region());
            }
            p.tick(1.0 / 60.0);
        }
        // It started over on its first region, having shown each Show's.
        assert_eq!(p.region(), def.show, "{topic:?}");
        let shows = def
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Show(_)))
            .count();
        assert!(seen.len() > shows, "{topic:?}: {seen:?}");
    }
}
