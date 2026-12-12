//! Scripted tests of the dialogue screen through the real game (ADR-0007
//! layer 4): the test scene (`assets-test/dialogue/test.dlg`) opened from the
//! debug menu, full-screen and over the battle map, and reply choices
//! (0708).

use insta::assert_snapshot;
use trpg_content::{ChoiceOption, MusicLine, Present, Scene, Side, Step};
use trpg_core::{CharacterId, LeadGender, LeadProfile};
use trpg_ui::audio::{AudioRequest, MusicCommand};
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::DialogueScreen;
use trpg_ui::screens::dialogue::view::{DialogueView, SkipView};

/// Text boxes in the test scene, picking the first reply.
const TEST_BOXES: usize = 11;
/// Reply choices in the test scene: one press each picks the first reply.
const TEST_CHOICES: usize = 1;
/// Presses of Confirm that play the test scene through: two per text box
/// (reveal, move on), one per choice.
const TEST_PRESSES: usize = 2 * TEST_BOXES + TEST_CHOICES;

/// At the title, then the debug menu's "Play test scene".
fn full_screen() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.keys("F2 Down Down f");
    assert_eq!(h.screens(), ["title", "debug_menu", "dialogue"]);
    h
}

/// In Quick Battle (its `PLAYER PHASE` banner closed), then the debug
/// menu's "Play test scene (overlay)".
fn over_the_map() -> Harness {
    let mut h = Harness::quick_battle();
    h.keys("F2 Down Down Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "dialogue"]);
    h
}

/// Presses `f` until the dialogue closes; returns how many presses it took.
fn play_to_the_end(h: &mut Harness) -> usize {
    for presses in 1..=100 {
        h.keys("f");
        if h.top_screen() != "dialogue" {
            return presses;
        }
    }
    panic!("the scene never ended");
}

/// What the dialogue screen shows.
fn view(h: &Harness) -> DialogueView {
    let Some(screen) = h.game().screen::<DialogueScreen>() else {
        panic!("no scene is playing: {:?}", h.screens());
    };
    screen.view(h.game().ctx())
}

/// The text box's text as revealed so far, its lines joined by spaces.
fn text(h: &Harness) -> String {
    view(h).text.revealed().join(" ")
}

/// The text box's page, in full, its lines joined by spaces.
fn page(h: &Harness) -> String {
    view(h).text.lines.join(" ")
}

#[test]
fn the_full_screen_scene_plays_to_the_end() {
    let mut h = full_screen();
    // One press reveals each box, the next moves on.
    assert_eq!(play_to_the_end(&mut h), TEST_PRESSES);
    assert_eq!(h.screens(), ["title", "debug_menu"]);
}

#[test]
fn the_overlay_scene_plays_to_the_end() {
    let mut h = over_the_map();
    assert_eq!(play_to_the_end(&mut h), TEST_PRESSES);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
}

#[test]
fn space_plays_the_scene_too() {
    let mut h = full_screen();
    for _ in 0..TEST_PRESSES {
        h.keys("Space");
    }
    assert_eq!(h.screens(), ["title", "debug_menu"]);
}

#[test]
fn holding_space_fast_forwards() {
    let mut h = full_screen();
    // The press that moves on to the knight's long line stays held.
    h.keys("Space Space Space Space Space").hold("Space", 0.4);
    assert!(text(&h).contains("from you often"));
}

#[test]
fn waiting_reveals_the_text_so_one_press_moves_on() {
    let mut h = full_screen();
    for _ in 0..TEST_BOXES + TEST_CHOICES {
        h.wait(2.0).keys("f");
    }
    assert_eq!(h.screens(), ["title", "debug_menu"]);
}

#[test]
fn skipping_asks_first() {
    let mut h = full_screen();
    h.keys("d");
    let skip = SkipView::new("Skip scene?".to_owned(), yes_no());
    assert_eq!(view(&h).text.skip, Some(skip));
    // No: the scene goes on.
    h.keys("d");
    assert_eq!(h.top_screen(), "dialogue");
    h.keys("f f");
    let speaking = view(&h).speaking().map(|f| f.name.clone());
    assert_eq!(speaking.as_deref(), Some("Test Knight"));
    // Yes: it skips to the reply choice; after that, to the end.
    h.keys("d f");
    assert!(page(&h).contains("Ellery! You came back for us."));
    assert!(view(&h).text.choices.is_some());
    h.keys("f d f");
    assert_eq!(h.screens(), ["title", "debug_menu"]);
}

#[test]
fn holding_confirm_fast_forwards() {
    let mut normal = full_screen();
    normal.keys("f f f f f f").wait(0.4);
    let mut fast = full_screen();
    // The press that moves on to the knight's long line stays held.
    fast.keys("f f f f f").hold("f", 0.4);
    assert!(text(&fast).contains("from you often"));
    assert!(!text(&normal).contains("from you often"));
}

/// 0727: the press that turns the page, held a moment (a tap), reveals no
/// more of the next line than a press let go at once.
#[test]
fn a_tap_does_not_fast_forward() {
    let mut quick = full_screen();
    // The same time on the line: the release is one frame of it.
    quick.keys("f f f f f f").wait(0.11 - 1.0 / 60.0);
    let mut tap = full_screen();
    tap.keys("f f f f f").hold("f", 0.11);
    assert_eq!(text(&quick), "Than ne");
    assert_eq!(text(&tap), text(&quick));
}

/// The narration that opens the test scene, fully shown, under the caption.
#[test]
fn narration_snapshot() {
    let mut h = full_screen();
    h.keys("f");
    assert_snapshot!(h.snapshot());
}

/// `test.dlg` directs its first narration and the lord's first line. The
/// words are on screen and the directions aren't (0752); the snapshots above
/// and below hold those same screens.
#[test]
fn a_direction_is_not_shown() {
    let mut h = full_screen();
    h.keys("f");
    assert_eq!(page(&h), "The rain had not stopped for three days.");
    let mut said_the_directed_line = false;
    while h.top_screen() == "dialogue" {
        said_the_directed_line |= page(&h) == "Better late than... well.";
        let screen = h.snapshot();
        for direction in ["slowly", "tired", "warmly", "teasing"] {
            assert!(!screen.contains(direction), "{screen}");
        }
        h.keys("f");
    }
    assert!(said_the_directed_line);

    // The dialogue log neither.
    let mut h = full_screen();
    h.keys("f f f f f f");
    h.keys("b");
    let log = h.snapshot();
    assert!(log.contains("The rain had not stopped"), "{log}");
    assert!(!log.contains("slowly"), "{log}");
    assert!(!log.contains("teasing"), "{log}");
}

/// The lord's first line, part-way through its reveal.
#[test]
fn mid_reveal_snapshot() {
    let mut h = full_screen();
    h.keys("f f f f").wait(0.1);
    assert_eq!(text(&h), "Better l");
    assert_snapshot!(h.snapshot());
}

/// The knight's first line, fully shown, with the `▼`.
#[test]
fn fully_revealed_snapshot() {
    let mut h = full_screen();
    h.keys("f f f");
    assert_snapshot!(h.snapshot());
}

/// The lord answering, over the Quick Battle map.
#[test]
fn overlay_on_the_battle_map_snapshot() {
    let mut h = over_the_map();
    h.keys("f f f f f");
    assert_snapshot!(h.snapshot());
}

/// Reading on plays nothing; the skip prompt sounds like a menu (0425).
#[test]
fn only_the_skip_prompt_makes_sounds() {
    let mut h = full_screen();
    h.clear_audio().keys("f f Space");
    assert!(h.sounds().is_empty(), "{:?}", h.sounds());
    // Back opens the prompt, back again closes it, then yes skips.
    h.keys("d");
    assert_eq!(h.sounds(), ["menu_select"]);
    h.clear_audio().keys("d");
    assert_eq!(h.sounds(), ["menu_cancel"]);
    h.clear_audio().keys("d f");
    assert_eq!(h.sounds(), ["menu_select", "menu_select"]);
    // Skipping stopped at the reply choice; picking one sounds too.
    h.clear_audio().keys("f");
    assert_eq!(h.sounds(), ["menu_select"]);
    h.keys("d f");
    assert_eq!(h.top_screen(), "debug_menu");
}

/// Presses to reach the test scene's reply choice: two per text box
/// before it.
const TO_THE_CHOICE: usize = 2 * 8;

/// At the test scene's reply choice.
fn at_the_choice() -> Harness {
    let mut h = full_screen();
    for _ in 0..TO_THE_CHOICE {
        h.keys("f");
    }
    h
}

/// The three-reply choice of the test scene, with the default lead's name
/// in the archer's line.
#[test]
fn three_reply_choice_snapshot() {
    let h = at_the_choice();
    assert!(page(&h).contains("Ellery! You came back for us."));
    let replies = view(&h).text.choices.map(|c| c.items.len());
    assert_eq!(replies, Some(3));
    assert_snapshot!(h.snapshot());
}

#[test]
fn the_cursor_keys_pick_a_reply() {
    let mut h = at_the_choice();
    h.clear_audio().keys("Down Down Up");
    assert_eq!(h.sounds(), ["menu_move"; 3]);
    h.keys("f");
    assert_eq!(
        h.sounds(),
        ["menu_move", "menu_move", "menu_move", "menu_select"]
    );
    h.keys("f");
    assert!(text(&h).contains("I carry my own arrows, thank you."));
}

#[test]
fn skipping_stops_at_the_choice() {
    let mut h = full_screen();
    h.keys("d f");
    assert_eq!(h.top_screen(), "dialogue");
    assert!(page(&h).contains("Ellery! You came back for us."));
    // Pick the blunt reply, then skip the rest.
    h.keys("Up f d f");
    assert_eq!(h.screens(), ["title", "debug_menu"]);
}

/// A two-reply choice, with a female lead named by the player speaking.
#[test]
fn two_reply_choice_snapshot() {
    let say = |who: &str, text: &str| Step::Say {
        direction: None,
        speaker: CharacterId(who.into()),
        expression: None,
        text: text.into(),
        line: trpg_content::LineId::default(),
    };
    let place = |side, who: &str| Step::Place {
        side,
        character: CharacterId(who.into()),
        expression: "neutral".into(),
    };
    let reply = |tone: &str, text: &str, reaction| {
        ChoiceOption::new(tone, text, vec![say("test_knight", reaction)])
    };
    let scene = Scene::new(
        "two",
        vec![
            place(Side::Left, "lead"),
            place(Side::Right, "test_knight"),
            say("lead", "Where is {their} sword?"),
            say("test_knight", "{lead}, will you lead the charge?"),
            Step::Choice {
                options: vec![
                    reply("earnest", "I will. Stay close.", "Always."),
                    reply("wry", "Someone has to.", "Ha."),
                ],
            },
        ],
    );
    let lead = LeadProfile::new("Isolde", LeadGender::Female);
    let mut h = Harness::with_screen(Box::new(DialogueScreen::new(
        &scene,
        lead,
        trpg_content::load_embedded().map_or_default(|c| c.names),
        &Present::Everyone,
    )));
    h.keys("f f f f");
    assert!(text(&h).contains("Isolde, will you lead the charge?"));
    assert_snapshot!(h.snapshot());
}

// --- Music (0710) -----------------------------------------------------------

/// A game playing a scene with these lines: narration `One.` to `Four.`,
/// with `@music village` before `Two.`, `@music talk_calm` before `Three.`
/// and nothing after it.
fn music_scene() -> Harness {
    let narrate = |text: &str| Step::Narrate {
        direction: None,
        text: text.into(),
        line: trpg_content::LineId::default(),
    };
    let music = |cue: &str| Step::Music(MusicLine::Cue(cue.into()));
    let scene = Scene::new(
        "music",
        vec![
            narrate("One."),
            music("village"),
            narrate("Two."),
            music("talk_calm"),
            narrate("Three."),
            narrate("Four."),
        ],
    );
    let content = trpg_content::load_embedded();
    assert!(content.is_ok());
    let names = content.map_or_default(|c| c.names);
    Harness::with_screen(Box::new(DialogueScreen::new(
        &scene,
        LeadProfile::new("Ellery", LeadGender::Male),
        names,
        &Present::Everyone,
    )))
}

/// The music requests of the run so far.
fn music_requests(h: &Harness) -> Vec<AudioRequest> {
    let music = |r: &AudioRequest| !matches!(r, AudioRequest::PlaySound { .. });
    h.audio_requests().into_iter().filter(music).collect()
}

fn play_music(cue: &str) -> AudioRequest {
    AudioRequest::play_music(cue, None)
}

/// `@music` mid-scene asks for the music when the scene reaches that line,
/// not before, and the track starts.
#[test]
fn music_changes_when_the_scene_reaches_its_line() {
    let mut h = music_scene();
    h.wait(0.5);
    assert_eq!(text(&h), "One.");
    assert_eq!(music_requests(&h), []);
    h.keys("f").wait(0.5);
    assert_eq!(text(&h), "Two.");
    assert_eq!(music_requests(&h), [play_music("village")]);
    h.keys("f").wait(0.5);
    assert_eq!(text(&h), "Three.");
    assert_eq!(
        music_requests(&h),
        [play_music("village"), play_music("talk_calm")]
    );
    // Reading on asks for nothing more, and the mood track is what plays
    // once the village one has faded out.
    h.keys("f").wait(2.0);
    assert_eq!(text(&h), "Four.");
    assert_eq!(
        music_requests(&h),
        [play_music("village"), play_music("talk_calm")]
    );
    assert_eq!(h.game().music().current(), Some("talk_calm"));
    assert_eq!(h.music_clock().map(|c| c.cue.as_str()), Some("talk_calm"));
}

/// Skipping a scene with two `@music` lines asks only for the last, so the
/// music is the same as after watching it.
#[test]
fn skipping_asks_for_the_last_music_only() {
    let mut h = music_scene();
    h.keys("d f");
    assert_eq!(music_requests(&h), [play_music("talk_calm")]);
    let started: Vec<&str> = h
        .music_commands()
        .iter()
        .filter_map(|c| match c {
            MusicCommand::Start { cue, .. } => Some(cue.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(started, ["talk_calm"]);
    // The scene is over; its music plays on.
    assert_eq!(h.top_screen(), "");
    assert_eq!(h.game().music().current(), Some("talk_calm"));
}

/// The engine's yes-or-no keys line (engine#2347): each key's name in a
/// key span.
fn yes_no() -> shuyi_ui::text::StyledText {
    let mut keys = shuyi_ui::text::StyledText::new();
    keys.push_key("f")
        .push_plain(" yes / ")
        .push_key("d")
        .push_plain(" no");
    keys
}
