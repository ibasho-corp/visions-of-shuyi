//! The title's intro cinematic through the real game (ticket 0819;
//! `docs/design/title-screen.md`, *Intro cinematic*): left alone, the menu
//! fades out and `assets-private/content/cinematics/title.ron` plays in time with the
//! title song; a press skips to the logo and the menu. Since ticket 0843
//! the menu and the title's picture go to black first, and the cinematic
//! comes in from black.
//!
//! The song is 133.743 s long; its cinematic's last shot, the logo, starts
//! at 115.8 s. What shows is read from the title's view, never from cells.
//!
//! The tests of how the title runs a cinematic (ADR-0118 §1 (b)) play the
//! test files' `test_title` as the title's ([`with_test_title`]): it is
//! timed to the same song, a pan over the test battle, its fight at
//! 69.95 s and its logo at 115.8 s.
//!
//! The game's own cinematic is tickets 0820 and 0833's: the storyboard's
//! shots (`docs/design/title-screen.md`, *Storyboard* and *As built*),
//! one snapshot of each. Its two tests are tests of the game's content
//! (ADR-0118 §1 (a)): they skip without it, and their pictures, of the
//! game's map, are the private repository's (§3).

use trpg_core::{Faction, Pos, UnitId};
use trpg_ui::Ctx;
use trpg_ui::Storage;
use trpg_ui::audio::{AudioRequest, MusicCommand};
use trpg_ui::cinematic::{CinematicPlayer, Frame};
use trpg_ui::glyph_buffer::Rect;
use trpg_ui::harness::{Harness, with_picture_look};
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::map_view::MapScene;
use trpg_ui::screens::TitleScreen;
use trpg_ui::screens::title::glyph::MENU_ROW;
use trpg_ui::screens::title::{TITLE_CINEMATIC, TitleView};

const SCREEN: Rect = trpg_ui::console::PC_SCREEN;
/// The title song's length, in seconds (`assets/audio/audio.ron`).
const SONG: f32 = 133.743;
/// Where the logo shot starts, in seconds.
const LOGO: f32 = 115.8;

/// Where the test cinematic's fight starts, in seconds.
const TEST_FIGHT: f32 = 69.95;

/// Makes the test files' `test_title` the title's cinematic (ADR-0118):
/// it is timed to the title song as the game's own is, its fight at
/// 69.95 s and its logo at 115.8 s.
pub fn with_test_title(ctx: &mut Ctx) {
    let cinematics = &mut ctx.game.content.cinematics;
    let mut title = cinematics["test_title"].clone();
    TITLE_CINEMATIC.clone_into(&mut title.id);
    cinematics.insert(title.id.clone(), title);
}

/// A launch after the right-handed layout was picked, at the menu, with
/// the test cinematic as the title's.
fn title() -> Harness {
    Harness::with_layout_and(RIGHT_HANDED, with_test_title)
}

/// [`title`], waiting for the first key as `app` launches the game.
fn title_at_prompt() -> Harness {
    Harness::at_prompt_with_layout_and(RIGHT_HANDED, with_test_title)
}

/// A launch at the menu with the game's own title cinematic.
fn the_games_title() -> Harness {
    Harness::with_layout(RIGHT_HANDED)
}

fn screen(h: &Harness) -> &TitleScreen {
    let screen = h.game().screen::<TitleScreen>();
    screen.unwrap_or_else(|| panic!("no title screen"))
}

fn view(h: &Harness) -> TitleView {
    screen(h).view(h.game().ctx())
}

/// Seconds into the cinematic, as the title has it.
fn time(h: &Harness) -> f32 {
    screen(h).cinematic_time()
}

/// How far into the title song the music is (not a number in silence).
fn song(h: &Harness) -> f32 {
    let clock = h.music_clock().filter(|c| c.cue == "title");
    clock.map_or(f32::NAN, |c| c.position)
}

/// Lets `seconds` pass, however many.
fn wait(h: &mut Harness, seconds: f32) {
    let mut left = seconds;
    while left > 0.0 {
        h.wait(left.min(30.0));
        left -= 30.0;
    }
}

/// Waits until the song is `position` seconds in (later in this loop).
fn wait_until(h: &mut Harness, position: f32) {
    if song(h).is_nan() {
        // Nothing has run yet: the first frame starts the song.
        h.wait(0.05);
    }
    let now = song(h);
    assert!(position >= now, "{position} is before {now}");
    wait(h, position - now);
}

/// What shows.
#[derive(Debug, PartialEq)]
enum Shows {
    /// The logo and the menu, this solid (255: fully).
    Menu(u8),
    /// The logo and the menu going to black, no cinematic under them.
    ToBlack,
    /// The cinematic coming in from black, alone.
    FromBlack,
    /// The cinematic alone, this many seconds in.
    Alone(f32),
}

fn shows(h: &Harness) -> Shows {
    let view = view(h);
    let Some(shot) = &view.cinematic else {
        assert!(view.menu.is_some() && view.help.is_some());
        if view.picture < 255 {
            assert_eq!(view.menu_opacity, view.picture);
            return Shows::ToBlack;
        }
        return Shows::Menu(view.menu_opacity);
    };
    // Nothing of the title over a cinematic shot (ticket 0843).
    assert_eq!(
        (&view.menu, &view.help, &view.notice),
        (&None, &None, &None)
    );
    assert_eq!((view.menu_opacity, view.picture), (0, 0));
    assert_eq!(view.prompt, None);
    if shot.brightness < 255 {
        return Shows::FromBlack;
    }
    #[allow(clippy::cast_precision_loss)]
    let t = shot.t_ms as f32 / 1000.0;
    Shows::Alone(t)
}

/// Asserts the cinematic is showing alone, within a frame or two of `t`
/// seconds.
fn assert_alone_at(h: &Harness, t: f32) {
    match shows(h) {
        Shows::Alone(at) if (at - t).abs() < 0.05 => {}
        other => panic!("not the cinematic at {t}: {other:?}"),
    }
}

/// The cinematic's frame now (nothing if it isn't showing).
fn frame(h: &Harness) -> Frame {
    let shot = view(h).cinematic;
    #[allow(clippy::cast_precision_loss)]
    let shown = shot.map(|s| {
        s.player
            .frame(h.game().ctx(), s.t_ms as f32 / 1000.0, SCREEN)
    });
    shown.unwrap_or(Frame::Blank)
}

/// The music cues the run asked for, in order.
fn music(h: &Harness) -> Vec<String> {
    let requests = h.audio_requests().into_iter();
    requests
        .filter_map(|r| match r {
            AudioRequest::PlayMusic { cue, .. } => Some(cue),
            _ => None,
        })
        .collect()
}

/// The focused menu line.
fn focused(h: &Harness) -> Option<String> {
    let menu = view(h).menu?;
    menu.focused().map(|i| h.game().ctx().label(&i.label))
}

/// Acceptance: after the first press the menu shows; left alone, the
/// Ticket 0266: with debug tools on, the debug hint names its key in a
/// key span, and the frame draws that key as a cap (its box under the
/// key's cells, on the bottom row), as the key of every other hint.
fn assert_debug_hint_is_a_cap(h: &Harness) {
    use trpg_ui::input::Action;
    use trpg_ui::widgets::help::{HelpKeys, key_name, key_spans};
    let ctx = h.game().ctx();
    let key = key_name(HelpKeys::keyboard(&ctx.keymap), Action::Debug);
    let hint = view(h)
        .debug_hint
        .unwrap_or_else(|| panic!("debug tools are on"));
    assert_eq!(key_spans(&hint), [key.as_str()]);
    let buf = h.game().buffer();
    let y = i32::from(buf.height()) - 1;
    let row: String = (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).map_or('?', |c| c.glyph))
        .collect();
    let shown = format!("{}  debug ", key.to_uppercase());
    let at = row.find(&shown).unwrap_or_else(|| panic!("{row:?}"));
    let x = i32::try_from(row[..at].chars().count()).unwrap_or(0);
    let spec = buf.spec();
    let (cell_w, cell_h) = (i32::from(spec.cell_w), i32::from(spec.cell_h));
    let cap = |o: &&trpg_ui::glyph_buffer::Overlay| {
        (x * cell_w..(x + 3) * cell_w).contains(&o.rect.x)
            && (y * cell_h..(y + 1) * cell_h).contains(&o.rect.y)
    };
    let boxes = buf.overlays();
    assert!(
        boxes.iter().any(|o| cap(&o)),
        "no cap's box at {x}: {boxes:?}"
    );
}

/// Ticket 0266: the debug hint is a cap on the menu and over the
/// cinematic alone.
#[test]
fn the_debug_hint_s_key_is_a_cap_on_the_menu_and_over_the_cinematic() {
    let mut h = title();
    h.with_key_caps();
    assert_eq!(shows(&h), Shows::Menu(255));
    assert_debug_hint_is_a_cap(&h);
    wait_until(&mut h, 17.0);
    assert_alone_at(&h, 17.0);
    assert_debug_hint_is_a_cap(&h);
}

/// cinematic takes over 15 s in, where the song is; the logo has the
/// menu; and it loops with the song.
#[test]
fn left_alone_the_cinematic_joins_the_song_shows_the_logo_and_loops() {
    let mut h = title_at_prompt();
    // Before the first press: the prompt, however long; no cinematic.
    h.wait(20.0);
    let waiting = view(&h);
    assert!(waiting.prompt.is_some() && waiting.cinematic.is_none());
    assert_eq!(waiting.menu_opacity, 255);
    h.keys("z");
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, 10.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, 14.9);
    assert_eq!(shows(&h), Shows::Menu(255));
    // The menu goes to black, then the cinematic comes in from black.
    wait_until(&mut h, 15.1);
    assert_eq!(shows(&h), Shows::ToBlack);
    wait_until(&mut h, 15.45);
    assert_eq!(shows(&h), Shows::FromBlack);
    let half = view(&h).cinematic.map_or(0, |c| c.brightness);
    assert!((100..156).contains(&half), "{half}");
    wait_until(&mut h, 17.0);
    assert_alone_at(&h, 17.0);
    // The first shot, from where the song is; then the other shots, to
    // the logo.
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    wait_until(&mut h, 53.0);
    assert_alone_at(&h, 53.0);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    wait_until(&mut h, LOGO - 0.1);
    assert_alone_at(&h, LOGO - 0.1);
    // The logo: the menu fades in on it over half a second.
    wait_until(&mut h, LOGO + 0.25);
    match shows(&h) {
        Shows::Menu(solid) if (90..170).contains(&solid) => {}
        other => panic!("{other:?}"),
    }
    wait_until(&mut h, 120.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    // It is the title's own screen: the same picture as at launch.
    assert_eq!(h.snapshot(), title().snapshot());
    wait_until(&mut h, SONG - 0.1);
    assert_eq!(shows(&h), Shows::Menu(255));
    // The song loops: to black, and the pan plays from its start.
    wait(&mut h, 0.2);
    assert_eq!(shows(&h), Shows::ToBlack);
    wait(&mut h, 0.3);
    assert_eq!(shows(&h), Shows::FromBlack);
    wait(&mut h, 1.1);
    assert_alone_at(&h, 1.5);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    // All by itself: one request for the song, and the sounds of the
    // fight, as its combat scene plays them in a battle (ticket 0843).
    assert_eq!(music(&h), ["title"]);
    let player = CinematicPlayer::new(h.game().ctx(), "title", None).unwrap();
    let fight = player.sounds(TEST_FIGHT, 74.499);
    assert_ne!(fight, Vec::<String>::new());
    assert_eq!(crate::one_shots(&h), fight);
    // The campfire's crackle (ticket 0922): with the menu, then again with
    // the logo, where the title's picture is back.
    let looped: Vec<String> = h
        .sounds()
        .into_iter()
        .filter(|cue| !fight.contains(&cue.as_str()))
        .collect();
    assert_eq!(looped, ["title_campfire"; 2]);
}

/// Ticket 0843: going idle, the frames go from the menu to black, then
/// from black to the cinematic; no frame shows the menu or the title's
/// picture over a cinematic shot.
#[test]
fn going_idle_the_frames_go_through_black() {
    let mut h = title_at_prompt();
    h.keys("z");
    wait_until(&mut h, 14.8);
    let mut seen = Vec::new();
    let mut first_shot = None;
    while song(&h) < 16.5 {
        h.wait(1.0 / 60.0);
        // `shows` checks nothing of the title is over the cinematic.
        let now = match shows(&h) {
            Shows::Menu(_) => "menu",
            Shows::ToBlack => "to black",
            Shows::FromBlack => "from black",
            Shows::Alone(_) => "cinematic",
        };
        if first_shot.is_none() {
            first_shot = view(&h).cinematic.map(|c| c.brightness);
        }
        if seen.last() != Some(&now) {
            seen.push(now);
        }
    }
    assert_eq!(seen, ["menu", "to black", "from black", "cinematic"]);
    // The cinematic's first frame is black.
    assert_eq!(first_shot, Some(0));
}

/// Acceptance: while the track loads the picture holds at its start, then
/// follows the music.
#[test]
fn the_picture_holds_at_its_start_until_the_music_sounds() {
    let mut h = title();
    h.music_load_delay(2.0);
    h.wait(1.9);
    assert!(song(&h).is_nan());
    assert!(time(&h).abs() < f32::EPSILON, "{}", time(&h));
    h.wait(0.6);
    assert!((song(&h) - 0.5).abs() < 0.05, "{}", song(&h));
    assert!((time(&h) - song(&h)).abs() < f32::EPSILON);
    // The 15 seconds are the player's, not the song's: the cinematic
    // shows 13 seconds into the song.
    wait(&mut h, 14.0);
    assert_alone_at(&h, song(&h));
    assert!((song(&h) - 14.5).abs() < 0.05, "{}", song(&h));
}

/// Acceptance: with no music at all the cinematic runs on the frame clock
/// after three seconds, and still loops at the track's length.
#[test]
fn without_music_the_cinematic_runs_anyway_and_loops() {
    let mut h = title();
    h.without_music();
    h.wait(2.9);
    assert!(time(&h).abs() < f32::EPSILON, "{}", time(&h));
    h.wait(1.1);
    assert!((time(&h) - 1.0).abs() < 0.05, "{}", time(&h));
    wait(&mut h, 16.0);
    assert_alone_at(&h, 17.0);
    wait(&mut h, 103.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    assert!((time(&h) - 120.0).abs() < 0.2, "{}", time(&h));
    // 3 s held and the song's length: the start again.
    wait(&mut h, SONG - 120.0 + 2.0);
    assert_alone_at(&h, 2.0);
    assert_eq!(music(&h), ["title"]);
}

/// Claude's starting rule: any press while the menu is up restarts the 15
/// seconds, moving the cursor included.
#[test]
fn a_press_at_14_seconds_keeps_the_menu_another_15() {
    let mut h = title();
    wait_until(&mut h, 14.0);
    h.keys("Down");
    assert_eq!(focused(&h).as_deref(), Some("Quick Battle"));
    wait_until(&mut h, 28.9);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, 30.5);
    assert_alone_at(&h, 30.5);
    // A key bound to nothing and a controller button count too.
    for pad in [false, true] {
        let mut h = title();
        wait_until(&mut h, 14.0);
        if pad {
            h.pad("North");
        } else {
            h.keys("z");
        }
        wait_until(&mut h, 28.9);
        assert_eq!(shows(&h), Shows::Menu(255), "{pad}");
        assert_eq!(focused(&h).as_deref(), Some("New Game"));
        wait_until(&mut h, 30.5);
        assert_alone_at(&h, 30.5);
    }
    // A press while the menu goes to black brings it back, and acts on it.
    let mut h = title();
    wait_until(&mut h, 15.1);
    assert_eq!(shows(&h), Shows::ToBlack);
    h.keys("Down");
    assert_eq!(shows(&h), Shows::Menu(255));
    assert_eq!(focused(&h).as_deref(), Some("Quick Battle"));
    assert_eq!(crate::one_shots(&h), ["menu_move"]);
}

/// Rule 4: a press during the cinematic plays the skip sound, stops the
/// song and shows the logo and menu; it does nothing else. The song
/// starts again when its silence would have ended.
#[test]
fn a_press_during_the_cinematic_skips_to_the_logo_and_the_silence() {
    for press in ["f", "Down", "z"] {
        let mut h = title();
        wait_until(&mut h, 40.0);
        assert_alone_at(&h, 40.0);
        h.clear_audio();
        h.keys(press);
        assert_eq!(crate::one_shots(&h), ["hit_sword"], "{press}");
        // And the logo's campfire crackles again (ticket 0922).
        let asked = h.audio_requests();
        assert_eq!(
            asked[..2],
            [
                AudioRequest::play_sound("hit_sword", 1.0),
                AudioRequest::StopMusic
            ]
        );
        assert_eq!(asked[2].cue(), Some("title_campfire"), "{asked:?}");
        assert_eq!(asked.len(), 3, "{asked:?}");
        // The logo and the menu at once; the press chose and moved nothing.
        assert_eq!(shows(&h), Shows::Menu(255), "{press}");
        assert_eq!(h.screens(), ["title"], "{press}");
        assert_eq!(focused(&h).as_deref(), Some("New Game"), "{press}");
        assert!((time(&h) - LOGO).abs() < 0.05, "{}", time(&h));
        // The song fades out as any music does, and is gone.
        h.wait(1.0);
        assert!(song(&h).is_nan());
        assert!(h.music_commands().contains(&MusicCommand::Stop {
            cue: "title".into()
        }));
        // The silence lasts as long as the song's own: 17.9 s.
        h.clear_audio();
        wait(&mut h, SONG - LOGO - 1.2);
        assert_eq!(shows(&h), Shows::Menu(255));
        assert!(h.audio_requests().is_empty(), "{:?}", h.audio_requests());
        h.wait(0.3);
        assert_eq!(music(&h), ["title"]);
        assert!(
            h.music_commands()
                .contains(&MusicCommand::start("title", 1.0))
        );
        // Left alone, the menu goes to black and the cinematic plays from
        // its start, with the song.
        h.wait(2.0);
        assert_alone_at(&h, song(&h));
        assert!(song(&h) < 2.2, "{}", song(&h));
        assert_eq!(music(&h), ["title"], "asked once");
    }
}

/// Rule 4 again: the menu is one press away, and works at once.
#[test]
fn after_a_skip_the_menu_works_and_a_second_skip_is_another_press() {
    let mut h = title();
    wait_until(&mut h, 20.0);
    h.keys("f f");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
    // Back on the title its music is asked for again, from its start
    // (the skip had stopped it), and the 15 seconds start over.
    h.wait(1.0);
    h.keys("d");
    h.wait(0.5);
    assert!(song(&h) < 0.6, "{}", song(&h));
    assert!((time(&h) - song(&h)).abs() < f32::EPSILON);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, 16.5);
    assert_alone_at(&h, 16.5);
    h.clear_audio().pad("South");
    assert_eq!(crate::one_shots(&h), ["hit_sword"]);
    assert_eq!(shows(&h), Shows::Menu(255));
    assert_eq!(h.screens(), ["title"]);
    // Out and back before the song has faded out (half a second, as any
    // music): asked for again it plays on (ADR-0026), and the picture
    // follows it instead of counting the silence out.
    h.keys("f d");
    assert!((song(&h) - 16.6).abs() < 0.2, "{}", song(&h));
    assert!((time(&h) - song(&h)).abs() < f32::EPSILON);
    assert_eq!(shows(&h), Shows::Menu(255));
    h.wait(15.2);
    assert!(
        matches!(shows(&h), Shows::ToBlack | Shows::FromBlack),
        "{:?}",
        shows(&h)
    );
}

/// Claude's starting rule: a press in the silence puts the menu on the
/// 15-second rule, so it stays past the loop.
#[test]
fn a_press_in_the_silence_keeps_the_menu_past_the_loop() {
    let mut h = title();
    wait_until(&mut h, 125.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    h.keys("Down");
    // The song loops under the menu.
    wait(&mut h, 12.0);
    assert!(song(&h) < 4.0, "{}", song(&h));
    assert_eq!(shows(&h), Shows::Menu(255));
    wait(&mut h, 2.9);
    assert_eq!(shows(&h), Shows::Menu(255));
    // 15 seconds after the press the cinematic joins the song.
    wait(&mut h, 1.3);
    assert_alone_at(&h, song(&h));
    assert!(
        (song(&h) - (125.0 + 16.2 - SONG)).abs() < 0.2,
        "{}",
        song(&h)
    );

    // After a skip too.
    let mut h = title();
    wait_until(&mut h, 30.0);
    h.keys("z");
    h.wait(5.0);
    h.keys("Down");
    // The silence ends 16.7 s after the skip: the menu is still up, and
    // stays 15 s from the press.
    wait(&mut h, 14.5);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait(&mut h, 1.7);
    assert_alone_at(&h, song(&h));

    // 15 seconds that run out on the logo wait for the loop: the logo
    // shot always has the menu.
    let mut h = title();
    wait_until(&mut h, 116.3);
    h.keys("Down");
    wait_until(&mut h, 133.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, SONG - 0.1);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait(&mut h, 1.6);
    assert_alone_at(&h, 1.5);
}

/// Claude's starting rule: the 15 seconds only run on the title itself.
#[test]
fn the_timer_does_not_run_under_load_game_or_options() {
    let mut h = title();
    let slot = trpg_ui::save::slot_key(3);
    if let Err(e) = h.ctx_mut().storage.write(&slot, "junk") {
        panic!("{e}");
    }
    // The title looks for saves when it is shown again.
    h.keys("f d");
    h.wait(10.0);
    assert_eq!(focused(&h).as_deref(), Some("New Game"));
    h.keys("Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "save_slots"]);
    wait(&mut h, 40.0);
    assert_eq!(h.screens(), ["title", "game_flow", "save_slots"]);
    h.keys("d");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(shows(&h), Shows::Menu(255));
    // 15 seconds from coming back, the song having played on.
    h.wait(14.5);
    assert_eq!(shows(&h), Shows::Menu(255));
    h.wait(1.7);
    assert_alone_at(&h, song(&h));
    assert!(song(&h) > 60.0, "{}", song(&h));

    let mut h = title();
    h.wait(10.0);
    // Load Game can't be chosen: Quick Battle, then Options.
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    wait(&mut h, 40.0);
    h.keys("d");
    assert_eq!(h.screens(), ["title"]);
    h.wait(14.5);
    assert_eq!(shows(&h), Shows::Menu(255));
    h.wait(1.7);
    assert_alone_at(&h, song(&h));
}

/// Rule 7: back from a battle the title shows its menu, the song starts
/// from its beginning, and the same rules run.
#[test]
fn back_from_a_battle_the_menu_shows_and_the_song_starts_over() {
    let mut h = title();
    wait_until(&mut h, 20.0);
    assert_alone_at(&h, 20.0);
    // Skip, then Quick Battle: `Fight!`, the banners.
    h.keys("z");
    h.to_quick_battle().dismiss_battle_start();
    wait(&mut h, 40.0);
    assert!(song(&h).is_nan(), "the battle's music");
    // The map menu's Suspend, confirmed: the title.
    h.clear_audio();
    h.keys("d Down Down Down Down f f");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(shows(&h), Shows::Menu(255));
    assert_eq!(music(&h), ["title"]);
    // The battle's music fades for half a second; the picture waits at
    // its start, then follows the song from 0.
    h.wait(0.3);
    assert!(time(&h).abs() < f32::EPSILON, "{}", time(&h));
    h.wait(1.2);
    assert!((0.5..1.5).contains(&song(&h)), "{}", song(&h));
    assert!((time(&h) - song(&h)).abs() < f32::EPSILON);
    wait_until(&mut h, 13.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    wait_until(&mut h, 16.0);
    assert_alone_at(&h, 16.0);
}

/// The map scene the cinematic shows now (none if it isn't a map shot).
fn scene(h: &Harness) -> Option<MapScene> {
    let shot = view(h).cinematic?;
    #[allow(clippy::cast_precision_loss)]
    let t = shot.t_ms as f32 / 1000.0;
    shot.player.scene(t)
}

/// Where the unit `id` is shown on the map now (nowhere once it fell).
fn tile(h: &Harness, id: u32) -> Option<Pos> {
    scene(h)?.unit(UnitId(id)).map(|u| u.pos)
}

/// How many units of `faction` the map shows now.
fn count(h: &Harness, faction: Faction) -> usize {
    let scene = scene(h).unwrap_or_else(|| panic!("no map"));
    let of = scene.units.iter().filter(|u| u.faction == faction);
    of.count()
}

/// Where the two combat shots start, in seconds (ticket 0843).
const ROAD_FIGHT: f32 = 69.95;
const FOOTBRIDGE_FIGHT: f32 = 88.2;

/// The party, by its slots in battle `ch01`, and the three enemies the
/// cinematic moves.
const LEAD: u32 = 1;
const RETAINER: u32 = 2;
const SERGEANT: u32 = 3;
const POACHER: u32 = 4;
const ROAD_BRIGAND: u32 = 7;
const ROAD_ARCHER: u32 = 9;
const FOOTBRIDGE_BRIGAND: u32 = 11;

/// The combat shot's fight now: who attacks whom (their names, the
/// attacker first), and how far in it is.
fn fight(h: &Harness) -> Option<([String; 2], f32)> {
    let shot = view(h).cinematic?;
    #[allow(clippy::cast_precision_loss)]
    let t = shot.t_ms as f32 / 1000.0;
    let Frame::Combat { seconds } = shot.player.frame(h.game().ctx(), t, SCREEN) else {
        return None;
    };
    let stage = shot.player.stage(h.game().ctx(), t)?;
    let names = stage.fighters.each_ref().map(|f| f.name.clone());
    Some((names, seconds))
}

/// The display name of character `id` (the names table's), its first word
/// alone if `first`.
fn name_of(h: &Harness, id: &str, first: bool) -> String {
    let names = &h.game().ctx().game.content.names;
    let name = names.get(id).unwrap_or_else(|| panic!("no name for {id}"));
    let name = if first {
        name.split_whitespace().next().unwrap_or(name)
    } else {
        name
    };
    name.to_owned()
}

/// Tickets 0820 and 0833: the storyboard's shots in order, each where the
/// song changes, with a snapshot of each (the battle's shots: below).
/// They show the game's lines, faces and map, so their snapshots are in
/// the private repository's `content/tests/snapshots/` (ADR-0118).
#[test]
fn the_storyboard_plays_shot_by_shot() {
    let Some(dir) = trpg_content::bundle::content_tests() else {
        return;
    };
    let mut h = the_games_title();
    // 2 (0:15): the opening lines of `ch01_intro`, three boxes.
    wait_until(&mut h, 22.0);
    assert_alone_at(&h, 22.0);
    assert!(matches!(frame(&h), Frame::Talk { index: 1, .. }));
    let talk = h.snapshot();
    assert_private_snapshot!(dir, "title_cinematic_2_intro_lines", talk);
    wait_until(&mut h, 30.5);
    assert!(matches!(frame(&h), Frame::Talk { index: 2, .. }));
    // 3 (0:30.75): the six faces, crossing from the right.
    wait_until(&mut h, 31.0);
    let Frame::Characters { x: early, step } = frame(&h) else {
        panic!("not the faces: {:?}", frame(&h));
    };
    assert!(step > 0, "{step}");
    wait_until(&mut h, 40.0);
    let Frame::Characters { x, .. } = frame(&h) else {
        panic!("not the faces: {:?}", frame(&h));
    };
    assert!(x < early, "{early} to {x}");
    let faces = h.snapshot();
    for id in ["sergeant", "poacher"] {
        assert!(faces.contains(&name_of(&h, id, true)), "{id}");
    }
    assert_private_snapshot!(dir, "title_cinematic_3_faces", faces);
    // 4 (0:48.5): the opening line of `ch01_prebattle`, one box, for
    // seven and a half seconds (ticket 0843).
    wait_until(&mut h, 48.4);
    assert!(matches!(frame(&h), Frame::Characters { .. }));
    wait_until(&mut h, 48.6);
    assert!(matches!(frame(&h), Frame::Talk { index: 0, .. }));
    wait_until(&mut h, 53.0);
    assert!(matches!(frame(&h), Frame::Talk { index: 0, .. }));
    let line = h.snapshot();
    assert_private_snapshot!(dir, "title_cinematic_4_prebattle_line", line);
    wait_until(&mut h, 55.9);
    assert!(matches!(frame(&h), Frame::Talk { index: 0, .. }));
    // 12 (1:55.8, on the last chord): the logo, with the menu, until the
    // song loops.
    wait_until(&mut h, LOGO - 0.05);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 2, .. }));
    wait_until(&mut h, 125.0);
    assert_eq!(shows(&h), Shows::Menu(255));
    assert!((time(&h) - 125.0).abs() < 0.05, "{}", time(&h));
    // The logo over the field, without the public menu under it (1290).
    let over_the_menu = Rect::new(0, 0, trpg_ui::console::PC_COLS, MENU_ROW);
    assert_private_snapshot!(dir, "title_cinematic_12_logo", h.snapshot_of(over_the_menu));
    // 1 (0:00), seen from the first loop on: the party where the battle
    // starts, nobody moving, the camera drifting to them at 3×.
    wait(&mut h, SONG - 125.0 + 3.0);
    assert_alone_at(&h, song(&h));
    let Frame::MapPan { origin_px, zoom: 4 } = frame(&h) else {
        panic!("not the pan: {:?}", frame(&h));
    };
    let standing = scene(&h).map(|s| s.units);
    assert_eq!(tile(&h, LEAD), Some(Pos::new(4, 12)));
    assert_eq!(
        (count(&h, Faction::Player), count(&h, Faction::Enemy)),
        (6, 14)
    );
    wait_until(&mut h, 8.0);
    assert_private_snapshot!(dir, "title_cinematic_1_party", h.snapshot());
    wait_until(&mut h, 14.0);
    let Frame::MapPan {
        origin_px: later, ..
    } = frame(&h)
    else {
        panic!("not the pan: {:?}", frame(&h));
    };
    assert!(
        later.0 < origin_px.0 && later.1 > origin_px.1,
        "{origin_px:?} to {later:?}"
    );
    // Only the map's clock has moved (ticket 0884).
    assert_eq!(scene(&h).map(|s| s.units), standing);
}

/// Ticket 1516: [`the_storyboard_plays_shot_by_shot`] in the picture look
/// (the test tileset whose water flows, the bought frames' stand-ins, key
/// caps, idle motion: [`with_picture_look`]), each shot's sprites in a
/// private snapshot: the opening's map, the faces and the text boxes are
/// pictures there, which the cells don't show. A moving shot at two
/// moments: the first map shot, over the river, and the faces, crossing
/// the right edge and then both edges.
#[test]
fn the_storyboard_in_the_picture_look() {
    let Some(dir) = trpg_content::bundle::content_tests() else {
        return;
    };
    let mut h = Harness::with_layout_and(RIGHT_HANDED, with_picture_look);
    let ctx = h.game().ctx();
    assert_eq!(ctx.game.map_skin.tileset_id(), Some("test_auto"));
    assert!(trpg_ui::frames::pictures(ctx));
    let sprites = |h: &mut Harness, t: f32, name: &str| {
        wait_until(h, t);
        let shown = h.sprite_snapshot();
        assert!(shown.contains(" -> "), "{name}: no sprites");
        assert_private_snapshot!(dir, name, shown);
    };
    sprites(&mut h, 22.0, "title_cinematic_pictures_2_intro_lines");
    // The faces come in at the right; later the first is cut by the left
    // edge and the last by the right.
    sprites(&mut h, 31.3, "title_cinematic_pictures_3_faces_coming");
    assert!(
        matches!(frame(&h), Frame::Characters { x, .. } if x > 50 && x < trpg_ui::console::PC_COLS)
    );
    sprites(&mut h, 40.3, "title_cinematic_pictures_3_faces_crossing");
    let Frame::Characters { x, step } = frame(&h) else {
        panic!("not the faces: {:?}", frame(&h));
    };
    let on_screen = (0..6)
        .map(|i| x + i * step)
        .filter(|c| (-step..trpg_ui::console::PC_COLS).contains(c));
    let edges: Vec<i32> = on_screen
        .filter(|c| *c < 0 || c + step > trpg_ui::console::PC_COLS)
        .collect();
    assert_eq!(edges.len(), 2, "{x} {step}");
    sprites(&mut h, 53.0, "title_cinematic_pictures_4_prebattle_line");
    sprites(&mut h, 60.0, "title_cinematic_pictures_5_turn_one");
    sprites(&mut h, 125.0, "title_cinematic_pictures_12_logo");
    // 1, seen from the first loop on, alone: the river in the window, at
    // two moments.
    wait(&mut h, SONG - 125.0 + 3.0);
    sprites(&mut h, 8.0, "title_cinematic_pictures_1_party");
    assert!(h.sprite_snapshot().contains("--- backdrop"));
    sprites(&mut h, 14.0, "title_cinematic_pictures_1_party_later");
}

/// Ticket 0833: the storyboard's battle, shots 5 to 11, played as turns,
/// one unit moving at a time, its fights the combat scene. Nobody in the
/// party falls.
#[test]
fn the_battle_plays_as_turns_with_the_combat_scene() {
    let Some(dir) = trpg_content::bundle::content_tests() else {
        return;
    };
    let mut h = the_games_title();
    // 5 (0:56): turn 1 at 3×. Everyone is still at the cut; then one
    // after another: the `sergeant` first, the lead next.
    wait_until(&mut h, 56.1);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, LEAD), Some(Pos::new(4, 12)));
    assert_eq!(tile(&h, SERGEANT), Some(Pos::new(6, 11)));
    wait_until(&mut h, 59.0);
    assert_eq!(tile(&h, SERGEANT), Some(Pos::new(3, 7)));
    assert_eq!(tile(&h, LEAD), Some(Pos::new(4, 12)));
    wait_until(&mut h, 60.5);
    assert_eq!(tile(&h, LEAD), Some(Pos::new(8, 11)));
    assert_eq!(tile(&h, RETAINER), Some(Pos::new(5, 11)));
    assert_private_snapshot!(dir, "title_cinematic_5_turn_one", h.snapshot());
    // Then the brigand comes down to the road beside the lead, on the
    // phrase at 1:08.5; the lead's HP is still whole.
    wait_until(&mut h, 68.4);
    assert_eq!(tile(&h, ROAD_BRIGAND), Some(Pos::new(10, 10)));
    wait_until(&mut h, ROAD_FIGHT - 0.05);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, ROAD_BRIGAND), Some(Pos::new(9, 11)));
    let lead = scene(&h).and_then(|s| s.unit(UnitId(LEAD)).map(|u| u.hp));
    // 6 (1:09.95): the combat scene: the brigand attacks the lead, and
    // falls; the shot holds half a second after the last blow.
    wait_until(&mut h, ROAD_FIGHT + 1.5);
    let (names, seconds) = fight(&h).unwrap_or_else(|| panic!("{:?}", frame(&h)));
    assert_eq!(names, ["Brigand", "Ellery"]);
    assert!((seconds - 1.5).abs() < 0.05, "{seconds}");
    assert_private_snapshot!(dir, "title_cinematic_6_road_fight", h.snapshot());
    wait_until(&mut h, 74.4);
    let (_, seconds) = fight(&h).unwrap_or_else(|| panic!("{:?}", frame(&h)));
    assert!((3.9..4.2).contains(&seconds), "{seconds}");
    // 7 (1:14.5): turn 2 at 3×: the brigand is gone; the archer falls
    // back; the party moves up; the `sergeant` goes to the footbridge's
    // brigand.
    wait_until(&mut h, 75.0);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, ROAD_BRIGAND), None);
    assert_eq!(count(&h, Faction::Enemy), 13);
    let hurt = scene(&h).and_then(|s| s.unit(UnitId(LEAD)).map(|u| u.hp));
    assert!(hurt < lead, "{lead:?} to {hurt:?}");
    wait_until(&mut h, 80.0);
    assert_eq!(tile(&h, ROAD_ARCHER), Some(Pos::new(11, 6)));
    assert_eq!(tile(&h, LEAD), Some(Pos::new(11, 9)));
    assert_private_snapshot!(dir, "title_cinematic_7_turn_two", h.snapshot());
    wait_until(&mut h, FOOTBRIDGE_FIGHT - 0.05);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, SERGEANT), Some(Pos::new(5, 5)));
    assert_eq!(tile(&h, FOOTBRIDGE_BRIGAND), Some(Pos::new(5, 4)));
    // 8 (1:28.2): the combat scene: the `sergeant` attacks it, and it
    // falls; the shot holds half a second after the last blow.
    wait_until(&mut h, FOOTBRIDGE_FIGHT + 1.75);
    let (names, _) = fight(&h).unwrap_or_else(|| panic!("{:?}", frame(&h)));
    assert_eq!(
        names,
        [name_of(&h, "sergeant", false), "Brigand".to_owned()]
    );
    let picture = h.snapshot();
    assert_private_snapshot!(dir, "title_cinematic_8_footbridge_fight", picture);
    wait_until(&mut h, 91.2);
    let (_, seconds) = fight(&h).unwrap_or_else(|| panic!("{:?}", frame(&h)));
    assert!((2.4..2.7).contains(&seconds), "{seconds}");
    // 9 (1:31.25): the footbridge at 4×: the `poacher` crosses after.
    wait_until(&mut h, 91.5);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, FOOTBRIDGE_BRIGAND), None);
    assert_eq!(tile(&h, POACHER), Some(Pos::new(3, 9)));
    wait_until(&mut h, 94.0);
    assert_eq!(tile(&h, POACHER), Some(Pos::new(4, 5)));
    assert_private_snapshot!(dir, "title_cinematic_9_footbridge", h.snapshot());
    // 10 (1:35.5): turn 3 at 3×: the party moves up to the road bridge.
    wait_until(&mut h, 102.0);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 4, .. }));
    assert_eq!(tile(&h, LEAD), Some(Pos::new(11, 8)));
    assert_private_snapshot!(dir, "title_cinematic_10_turn_three", h.snapshot());
    // 11 (1:44.5): the whole map at 2×, the two moving on.
    wait_until(&mut h, 110.0);
    assert!(matches!(frame(&h), Frame::MapPan { zoom: 2, .. }));
    let picture = h.snapshot();
    assert_private_snapshot!(dir, "title_cinematic_11_whole_field", picture);
    wait_until(&mut h, LOGO - 0.1);
    assert_eq!(tile(&h, SERGEANT), Some(Pos::new(9, 5)));
    assert_eq!(tile(&h, ROAD_ARCHER), Some(Pos::new(11, 6)));
    // Two enemies fell and nobody of the party.
    assert_eq!(count(&h, Faction::Player), 6);
    assert_eq!(count(&h, Faction::Enemy), 12);
}
