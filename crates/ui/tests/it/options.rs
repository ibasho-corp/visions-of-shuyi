//! Scripted tests of the Options screen through the real game (ticket
//! 0805): opened from the title and from the map menu; every setting
//! changes what the game does and is saved; the layout switches from it;
//! a Classic campaign switches to Casual, one way, at Preparations only;
//! the campaign's tutorial level changes there and in a battle (0838).
//!
//! Rows, top to bottom: Text speed, Animation speed, Combat animations,
//! Enemy phase speed, Auto-end turn, Fullscreen, Cursor, (Map look and Map
//! zoom, with the bought pictures), Threat arrows, Range look, Intro, Open towns on
//! arrival, Colors, Music volume,
//! Sound volume, Voices, Voice volume, Voice on hover in the log, Layout, Key bindings, (Game mode and Tutorial, with a
//! campaign), Reset tips, Restore defaults. `key_bindings_screen.rs` opens the Key bindings
//! row.
//!
//! What a row shows is read from the screen's view (`OptionsScreen::view`:
//! plain data), not from the glyphs a skin painted; the snapshots pin the
//! glyph look.

use crate::support::title;
use insta::assert_snapshot;
use shuyi_ui::audio::loudness::linear;
use trpg_content::Theme;
use trpg_core::{GameMode, TutorialLevel};
use trpg_ui::ShuyiCtx;
use trpg_ui::audio::Gain;
use trpg_ui::audio::groups::{MUSIC, SFX, VOICE};
use trpg_ui::color::UiColor;
use trpg_ui::harness::{FRAME_DT, Harness};
use trpg_ui::input::{Action, Chord};
use trpg_ui::input::{LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::map_view::{CursorStyle, GAME_TILESET, TEST_UNITS_TILESET, default_skin};
use trpg_ui::screen::Ctx;
use trpg_ui::screens::options::{LeaveChoice, OptionsScreen, Row, ValueView};
use trpg_ui::settings::{AnimSpeed, EnemyPhaseSpeed, MapLook, Settings, TextSpeed};
use trpg_ui::storage::Storage;
use trpg_ui::tips::TIPS_SEEN_KEY;

/// From the first row down to each row.
const TO_AUTO_END: &str = "Down Down Down Down";
const TO_FULLSCREEN: &str = "Down Down Down Down Down";
const TO_CURSOR: &str = "Down Down Down Down Down Down";
const TO_THEME: &str = "Down Down Down Down Down Down Down Down Down Down Down Down Down";
const TO_MUSIC: &str = "Down Down Down Down Down Down Down Down Down Down Down Down Down Down";
// Past the Ambience volume (1332), Unseen enemies (1278) and
// Characters' elements (1537).
const TO_LAYOUT: &str = "Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down Down";

/// Leaves Options with its changes kept: Cancel asks, the cursor starts on
/// Back, two left is Keep (ticket 0839).
const KEEP: &str = "d Left Left f";

/// Options, from the title: two rows under New Game (past Quick Battle).
fn options() -> Harness {
    let mut h = title();
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    h
}

/// From Options with changes, kept, back at the title (still on its
/// Options item), the Quick
/// Battle (its Preparations: Left wraps to `Fight!`) with its objective's
/// and `PLAYER PHASE` banners closed.
fn into_quick_battle(h: &mut Harness) {
    h.keys(KEEP).keys("Up f Left f f f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
}

/// The Quick Battle, then Options from its map menu (Units, Objective,
/// Guides, Options).
fn options_in_battle() -> Harness {
    let mut h = title();
    h.to_quick_battle().dismiss_battle_start();
    h.keys("d Down Down Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    h
}

/// The Quick Battle's Preparations, then Options from its tabs (Loadouts,
/// Pack, Shop, Options).
fn options_at_preparations() -> Harness {
    let mut h = title();
    h.keys("Down f Right Right Right f");
    assert_eq!(
        h.screens(),
        ["title", "game_flow", "preparations", "options"]
    );
    h
}

/// What `row` of the Options screen on the stack shows beside its name.
fn value(h: &Harness, row: Row) -> ValueView {
    let screen = h.game().screen::<OptionsScreen>();
    let view = screen
        .unwrap_or_else(|| panic!("no options screen"))
        .view(h.game().ctx());
    let shown = view.row(row).map(|r| r.value.clone());
    shown.unwrap_or_else(|| panic!("no {row:?} row"))
}

/// A value in words that left and right change.
fn setting(text: &str) -> ValueView {
    ValueView::Text {
        text: text.to_owned(),
        adjustable: true,
    }
}

fn settings(h: &Harness) -> Settings {
    h.game().ctx().settings().clone()
}

/// The next launch with what this one saved.
fn relaunch(h: Harness) -> Harness {
    let mut h = Harness::with_storage(h.into_storage());
    h.wait(FRAME_DT);
    h
}

fn shows(h: &Harness, text: &str) -> bool {
    let buf = h.game().buffer();
    (0..trpg_ui::console::PC_ROWS).any(|y| {
        (0..trpg_ui::console::PC_COLS)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect::<String>()
            .contains(text)
    })
}

fn mode(h: &Harness) -> Option<GameMode> {
    h.flow()
        .and_then(|f| f.campaign_now(h.game().ctx()))
        .map(|c| c.mode)
}

/// The tutorial level of the flow's campaign.
fn tutorial(h: &Harness) -> Option<TutorialLevel> {
    h.flow()
        .and_then(|f| f.campaign_now(h.game().ctx()))
        .map(|c| c.tutorial)
}

/// The tip the battle on the stack shows, if any.
fn tip(h: &Harness) -> Option<trpg_content::TipTrigger> {
    h.battle()
        .and_then(trpg_ui::screens::battle::BattleScreen::shown_tip)
}

#[test]
fn the_title_opens_options_and_cancel_closes_it() {
    let mut h = title();
    let before = h.snapshot();
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(settings(&h), Settings::default().with_layout(RIGHT_HANDED));
    // No campaign: no Game mode row.
    assert!(!shows(&h, "Game mode"));
    // The options list's one look snapshot (1290): every other test here
    // reads the view, or crops to what it changed.
    assert_snapshot!(h.snapshot());
    h.keys("d");
    assert_eq!(h.screens(), ["title"]);
    // The title is as it was, still on Options.
    h.keys("Up Up");
    assert_eq!(h.snapshot(), before);
    // Escape closes it too.
    h.keys("Down Down f Escape");
    assert_eq!(h.screens(), ["title"]);
}

#[test]
fn the_map_menu_opens_options_over_the_battle() {
    let mut h = options_in_battle();
    // The Quick Battle is a Classic campaign: its mode shows.
    assert!(shows(&h, "Game mode"));
    assert!(shows(&h, "Classic"));
    h.keys("d");
    // Back in the map menu, still on Options.
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert!(shows(&h, "Restart Battle"));
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
}

/// The glyphs on screen that aren't blank.
fn glyphs_shown(h: &Harness) -> usize {
    let snap = h.snapshot();
    let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
    glyphs.chars().filter(|c| !c.is_whitespace()).count()
}

/// Acceptance: the text speed changes how fast a dialogue box fills.
#[test]
fn text_speed_changes_how_fast_dialogue_appears() {
    // `keys` on the Text speed row, then the debug menu's test scene for a
    // tenth of a second.
    let shown_at = |keys: &str, speed: TextSpeed| {
        let mut h = options();
        h.keys(keys);
        assert_eq!(settings(&h).text_speed, speed);
        let leave = if keys.is_empty() { "d" } else { KEEP };
        h.keys(leave).keys("F2 Down Down f").wait(0.1);
        assert_eq!(h.top_screen(), "dialogue");
        glyphs_shown(&h)
    };
    let slow = shown_at("Left", TextSpeed::Slow);
    let normal = shown_at("", TextSpeed::Normal);
    let fast = shown_at("Right", TextSpeed::Fast);
    let instant = shown_at("Right Right", TextSpeed::Instant);
    assert!(slow < normal && normal < fast, "{slow} {normal} {fast}");
    assert!(fast < instant, "{fast} {instant}");
    // Instant shows the whole box: more time adds nothing.
    let mut h = options();
    h.keys("Right Right").keys(KEEP).keys("F2 Down Down f");
    let at_once = glyphs_shown(&h);
    h.wait(0.5);
    assert!(glyphs_shown(&h) <= at_once + 1, "only the prompt to go on");
}

/// Acceptance: the speeds and the combat animations switch are the
/// settings the battle reads (`screens/battle/settings_tests.rs` times
/// them).
#[test]
fn the_battle_speed_rows_set_their_settings() {
    let mut h = options();
    h.keys("Down Right");
    assert_eq!(settings(&h).game.anim_speed, AnimSpeed::Fast);
    h.keys("Down Left");
    assert!(!settings(&h).game.combat_animations);
    h.keys("Down Right");
    assert_eq!(settings(&h).game.enemy_phase_speed, EnemyPhaseSpeed::Fast);
    assert!(shows(&h, "Combat animations"));
    h.keys(KEEP);
    let h = relaunch(h);
    let saved = settings(&h);
    assert_eq!(saved.game.anim_speed, AnimSpeed::Fast);
    assert_eq!(saved.game.enemy_phase_speed, EnemyPhaseSpeed::Fast);
    assert!(!saved.game.combat_animations);
    assert!((saved.game.battle_speed(true) - 4.0).abs() < f32::EPSILON);
}

/// Acceptance: auto-end set in Options is on in battle; the battle's
/// Auto-end key flips the same setting, and that is saved too.
#[test]
fn auto_end_is_one_setting_in_options_and_in_battle() {
    let mut h = options();
    h.keys(TO_AUTO_END).keys("Right");
    assert!(settings(&h).game.auto_end_turn);
    into_quick_battle(&mut h);
    assert!(shows(&h, "auto-end: ON"));
    h.keys("Shift+Space");
    assert!(shows(&h, "auto-end: OFF"));
    assert!(!settings(&h).game.auto_end_turn);
    // Options over the battle shows it off, and turns it on again.
    h.keys("d Down Down Down f").keys(TO_AUTO_END);
    assert_eq!(value(&h, Row::AutoEnd), setting("Off"));
    h.keys("f").keys(KEEP).keys("d");
    assert!(shows(&h, "auto-end: ON"));
    let h = relaunch(h);
    assert!(settings(&h).game.auto_end_turn);
}

/// Acceptance: the Fullscreen row tells `app` to fill the screen.
#[test]
fn fullscreen_is_asked_of_the_app_and_saved() {
    let mut h = options();
    assert!(!h.fullscreen());
    h.keys(TO_FULLSCREEN).keys("Right");
    assert!(h.fullscreen());
    h.keys(KEEP);
    let mut h = relaunch(h);
    assert!(h.fullscreen(), "from the first frame of the next launch");
    h.keys("Down Down f").keys(TO_FULLSCREEN).keys("Left");
    assert!(!h.fullscreen());
}

/// Acceptance: the Cursor row changes the battle cursor.
#[test]
fn the_cursor_row_changes_the_battle_cursor() {
    let style = |h: &Harness| h.map_scene().and_then(|s| s.cursor).map(|c| c.style);
    let mut h = options();
    h.keys(TO_CURSOR).keys("Right");
    assert!(shows(&h, "Large corners"));
    into_quick_battle(&mut h);
    assert_eq!(style(&h), Some(CursorStyle::LargeCorners));
    // Changed over the battle, it shows as soon as the battle is back.
    h.keys("d Down Down Down f").keys(TO_CURSOR).keys("Right");
    assert!(shows(&h, "Tile glow"));
    h.keys(KEEP).keys("d");
    assert_eq!(style(&h), Some(CursorStyle::TileGlow));
    let mut h = relaunch(h);
    h.to_quick_battle().dismiss_battle_start();
    assert_eq!(style(&h), Some(CursorStyle::TileGlow));
}

/// The gains the last frame played the music and the sounds at.
fn heard(h: &Harness) -> (Gain, Gain) {
    (h.gain(MUSIC), h.gain(SFX))
}

/// The gains of a music and a sound volume: each number that percent of
/// full (ticket 0882).
fn at(music: u8, sound: u8) -> (Gain, Gain) {
    (linear(music), linear(sound))
}

/// Acceptance: the volumes change what `app` is told to play at, 0
/// silences, and they persist across a restart. Nick: 0 to 100, a slider
/// and a box for the exact number.
#[test]
fn volumes_reach_the_mixer_and_persist() {
    let mut h = options();
    // The defaults: 100 of 100 each, the top (Nick, 0879).
    assert_eq!(heard(&h), at(100, 100));
    // The slider: five at a time.
    h.keys(TO_MUSIC).keys("Left Left Left");
    assert_eq!(heard(&h), at(85, 100));
    let slider = ValueView::Volume {
        level: 85,
        max: 100,
    };
    assert_eq!(value(&h, Row::MusicVolume), slider);
    // The box: Confirm, the number, Enter.
    h.keys("f");
    assert!(shows(&h, "Enter done · Backspace delete · Escape cancel"));
    h.type_text("7");
    let typed = ValueView::NumberBox {
        digits: "7".to_owned(),
        typing: true,
    };
    assert_eq!(value(&h, Row::MusicVolume), typed);
    // The game's keys do nothing while it is open; nothing changes yet.
    h.keys("Down d");
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(heard(&h), at(85, 100));
    h.keys("Enter");
    assert_eq!(heard(&h), at(7, 100));
    assert_eq!(settings(&h).volumes.get(MUSIC), Some(7));
    // 0 is silent, by the box or by the slider (which stops there).
    h.keys("f").type_text("0").keys("Enter");
    assert_eq!(heard(&h), (Gain::SILENT, Gain::FULL));
    h.keys("Left");
    assert_eq!(settings(&h).volumes.get(MUSIC), Some(0));
    // Escape leaves the volume as it was.
    h.keys("f").type_text("55").keys("Escape");
    assert_eq!(settings(&h).volumes.get(MUSIC), Some(0));
    assert_eq!(h.screens(), ["title", "options"]);
    // The sound volume, down a step, up to its loudest and no further.
    h.keys("Down Left Right Right");
    assert_eq!(heard(&h), (Gain::SILENT, Gain::FULL));
    assert_eq!(h.game().ctx().volume(SFX), 100);
    // Each step that changed it ticks (at the new volume); the second
    // Right changed nothing.
    h.clear_audio().keys("Left Right Right");
    assert_eq!(h.sounds(), ["menu_move", "menu_move"]);
    h.keys(KEEP);
    let h = relaunch(h);
    assert_eq!(heard(&h), (Gain::SILENT, Gain::FULL));
}

/// Acceptance: the layout switches from Options, both ways, as often as
/// the player likes; the new keys work at once and persist.
#[test]
fn the_layout_switches_from_options_both_ways_and_persists() {
    let layout = |h: &Harness| h.game().ctx().layout();
    let mut h = options();
    h.keys(TO_LAYOUT);
    assert!(shows(&h, "Right-handed"));
    h.keys("f");
    assert_eq!(h.screens(), ["title", "options", "layout_picker"]);
    // The layout in use is focused, and Cancel backs out unchanged.
    assert!(shows(&h, "► Right-handed"));
    assert!(shows(&h, "d back"));
    h.keys("d");
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(layout(&h), Some(RIGHT_HANDED));
    // Left-handed: its keys work at once (`f` and the arrows don't).
    h.keys("f Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(layout(&h), Some(LEFT_HANDED));
    assert!(shows(&h, "Left-handed"));
    assert!(shows(&h, "w a s d move · j open · k back"));
    h.keys("f Up d");
    assert_eq!(h.screens(), ["title", "options"]);
    // And back, with the left-handed keys: the picker opens on
    // Left-handed, one up is Right-handed.
    h.keys("j");
    assert!(shows(&h, "► Left-handed"));
    h.keys("w j");
    assert_eq!(layout(&h), Some(RIGHT_HANDED));
    assert!(shows(&h, "arrows move · f open · d back"));
    // And once more.
    h.keys("f Down f");
    assert_eq!(layout(&h), Some(LEFT_HANDED));
    h.keys("k");
    assert_eq!(h.screens(), ["title"]);
    let mut h = relaunch(h);
    assert_eq!(h.screens(), ["title"], "no picker: the layout was saved");
    assert_eq!(layout(&h), Some(LEFT_HANDED));
    h.keys("j");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
}

/// Acceptance: switching layout loads that layout's own custom keys.
#[test]
fn switching_layout_loads_that_layouts_own_keys() {
    let chord = |s: &str| Chord::parse(s).unwrap_or_else(|e| panic!("{e}"));
    let mut h = title();
    // Left-handed has `h` as a second Confirm key; right-handed has `g`.
    let mut left = h.game().ctx().layout_bindings(LEFT_HANDED);
    assert_eq!(left.bind(Action::Confirm, 1, chord("h")), Ok(None));
    let mut right = h.game().ctx().layout_bindings(RIGHT_HANDED);
    assert_eq!(right.bind(Action::Confirm, 1, chord("g")), Ok(None));
    let ctx = h.ctx_mut();
    assert_eq!(ctx.set_layout_bindings(LEFT_HANDED, left), Ok(()));
    assert_eq!(ctx.set_layout_bindings(RIGHT_HANDED, right), Ok(()));
    h.keys("Down Down g");
    assert_eq!(h.screens(), ["title", "options"]);
    // `h` does nothing right-handed.
    h.keys(TO_LAYOUT).keys("h");
    assert_eq!(h.screens(), ["title", "options"]);
    h.keys("g Down g");
    assert_eq!(h.game().ctx().layout(), Some(LEFT_HANDED));
    // Now `h` confirms (the Layout row opens the picker) and `g` doesn't.
    h.keys("g");
    assert_eq!(h.screens(), ["title", "options"]);
    h.keys("h");
    assert_eq!(h.screens(), ["title", "options", "layout_picker"]);
    // Back to right-handed: its `g` is back.
    h.keys("w h g");
    assert_eq!(h.game().ctx().layout(), Some(RIGHT_HANDED));
    assert_eq!(h.screens(), ["title", "options", "layout_picker"]);
}

/// Acceptance: Classic switches to Casual after a confirm; Casual never
/// offers Classic. Nick: not in the middle of a battle, but at
/// Preparations, which is also where Restart Battle goes back to.
#[test]
fn classic_switches_to_casual_at_preparations_and_never_back() {
    let mut h = options_in_battle();
    assert_eq!(mode(&h), Some(GameMode::Classic));
    // Game mode is four rows up from the first (past Restore defaults,
    // Reset tips and Tutorial). In the battle it only shows the mode.
    h.keys("Up Up Up Up");
    assert!(shows(&h, "Classic") && !shows(&h, "switch to Casual"));
    h.keys("f");
    assert!(!shows(&h, "Switch to Casual?"));
    assert!(shows(
        &h,
        "The game mode can be changed at Preparations, before a battle"
    ));
    h.keys("d");
    assert_eq!(mode(&h), Some(GameMode::Classic));
    // The map menu is still open on Options: Restart Battle is two down,
    // and goes back to Preparations. Its Options tab is three to the right.
    h.keys("Down Down f f");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    h.keys("Right Right Right f Up Up Up Up");
    assert_eq!(
        h.screens(),
        ["title", "game_flow", "preparations", "options"]
    );
    assert!(shows(&h, "f switch to Casual"));
    h.keys("f");
    assert!(shows(&h, "Switch to Casual? This can't be undone."));
    assert!(shows(&h, "f yes / d no"));
    // No: still Classic, still in Options.
    h.keys("d");
    assert_eq!(
        h.screens(),
        ["title", "game_flow", "preparations", "options"]
    );
    assert!(shows(&h, "Classic"));
    // Yes.
    h.keys("f f");
    assert!(shows(&h, "Game mode is now Casual"));
    assert!(!shows(&h, "Classic"));
    // Casual offers nothing: Confirm does nothing, and the help says so.
    assert!(!shows(&h, "switch to Casual"));
    h.keys("f");
    assert!(!shows(&h, "Switch to Casual?"));
    // Back at Preparations the campaign is Casual, and so is the battle
    // once `Fight!` (the next tab) starts it.
    h.keys("d");
    assert_eq!(mode(&h), Some(GameMode::Casual));
    h.keys("Right f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let battle = h.battle().map(|b| b.state().mode());
    assert_eq!(battle, Some(GameMode::Casual));
    // Options in the battle: Casual, and no message about Preparations.
    h.keys("f f d Down Down Down f Up Up Up Up f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    assert!(shows(&h, "Casual") && !shows(&h, "Preparations"));
    assert_eq!(mode(&h), Some(GameMode::Casual));
}

/// The switch made at a fresh battle's Preparations reaches that battle.
#[test]
fn a_switch_at_the_first_preparations_starts_the_battle_in_casual() {
    let mut h = options_at_preparations();
    assert!(shows(&h, "Game mode") && shows(&h, "Classic"));
    h.keys("Up Up Up Up f f d Right f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(mode(&h), Some(GameMode::Casual));
    let battle = h.battle().map(|b| b.state().mode());
    assert_eq!(battle, Some(GameMode::Casual));
}

/// A campaign started in Casual never offers Classic, and the title's
/// Options has no Game mode row once the campaign is left.
#[test]
fn a_casual_campaign_shows_its_mode_and_the_title_shows_none() {
    let mut h = title();
    // New Game, Casual, Not familiar, the default lead; skip the intro scene; close the
    // battle notes and the banners.
    h.keys("f Down f f Up f");
    // The chapter's title card (0812).
    h.keys("f");
    assert_eq!(h.top_screen(), "dialogue");
    // The scene skipped, the lead's first element (1441), the notes and
    // the banners.
    h.keys("d f f f f f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(mode(&h), Some(GameMode::Casual));
    h.keys("d Down Down Down f Up Up Up Up");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    assert!(shows(&h, "Game mode") && shows(&h, "Casual"));
    h.keys("f");
    assert!(!shows(&h, "Switch to Casual?"));
    // Suspend (the next row of the map menu) back to the title.
    h.keys("d Down f f");
    assert_eq!(h.screens(), ["title"]);
    h.wait(FRAME_DT);
    assert_eq!(h.game().ctx().game.campaign_mode, None);
}

/// Ticket 0838: at Preparations the `Tutorial` row (three rows up from
/// the first, past Restore defaults and Reset tips) sets the campaign's
/// level; set to None and kept, the battle's start tip doesn't show.
#[test]
fn the_tutorial_set_to_none_at_preparations_stops_the_tips() {
    let mut h = title();
    h.with_tips().keys("Down f Right Right Right f");
    assert_eq!(
        h.screens(),
        ["title", "game_flow", "preparations", "options"]
    );
    assert_eq!(tutorial(&h), Some(TutorialLevel::Full));
    h.keys("Up Up Up");
    assert_eq!(value(&h, Row::Tutorial), setting("Full"));
    h.keys("Right Right");
    assert_eq!(value(&h, Row::Tutorial), setting("None"));
    h.keys(KEEP);
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    assert_eq!(tutorial(&h), Some(TutorialLevel::None));
    // `Fight!` (the next tab), then the `PLAYER PHASE` banner closed: at
    // Full the start tip would show now.
    h.keys("Right f f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.wait(1.0);
    assert_eq!(tip(&h), None);
    assert!(!shows(&h, "Your move"));
}

/// Discard on leaving puts the level back, in the battle as at
/// Preparations; the title's Options has no `Tutorial` row.
#[test]
fn a_discarded_tutorial_level_goes_back_and_the_title_has_no_row() {
    let mut h = options_in_battle();
    h.keys("Up Up Up Right");
    assert_eq!(value(&h, Row::Tutorial), setting("Short"));
    // Cancel asks, on Back; one left is Discard.
    h.keys("d Left f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.wait(FRAME_DT);
    assert_eq!(
        h.game().ctx().game.campaign_tutorial,
        Some(TutorialLevel::Full)
    );
    assert_eq!(tutorial(&h), Some(TutorialLevel::Full));
    let h = options();
    let view = h
        .game()
        .screen::<OptionsScreen>()
        .map(|s| s.view(h.game().ctx()));
    assert_eq!(view.and_then(|v| v.row(Row::Tutorial).cloned()), None);
}

/// The level set in a battle is in the campaign's next save: suspended
/// and continued in the next launch, the campaign is still at None.
#[test]
fn the_tutorial_level_set_in_a_battle_is_saved() {
    let mut h = options_in_battle();
    h.keys("Up Up Up Right Right").keys(KEEP);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.wait(FRAME_DT);
    assert_eq!(tutorial(&h), Some(TutorialLevel::None));
    // The map menu is still open on Options: Suspend is the next row.
    h.keys("Down f f");
    assert_eq!(h.screens(), ["title"]);
    let saved = h.game().ctx().storage.read(trpg_ui::save::SUSPEND_KEY);
    let saved = saved.ok().flatten().unwrap_or_default();
    assert!(saved.contains("tutorial:r#None"), "{saved}");
    let mut h = relaunch(h);
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(tutorial(&h), Some(TutorialLevel::None));
    assert_eq!(
        h.game().ctx().game.campaign_tutorial,
        Some(TutorialLevel::None)
    );
}

#[test]
fn reset_tips_forgets_the_tips_seen() {
    let mut h = title();
    h.ctx_mut().storage.write(TIPS_SEEN_KEY, "first_move").ok();
    // Reset tips is two rows up from the first.
    h.keys("Down Down f Up Up");
    assert!(shows(&h, "f reset"));
    // Nick: it asks first.
    h.keys("f");
    assert!(shows(&h, "Show every tip again?"));
    assert!(
        h.game()
            .ctx()
            .storage
            .read(TIPS_SEEN_KEY)
            .unwrap()
            .is_some()
    );
    h.keys("f");
    assert!(shows(&h, "Tips will show again"));
    assert_eq!(h.game().ctx().storage.read(TIPS_SEEN_KEY), Ok(None));
}

#[test]
fn restore_defaults_asks_first_and_keeps_the_layout_and_the_keys() {
    let chord = |s: &str| Chord::parse(s).unwrap_or_else(|e| panic!("{e}"));
    let mut h = options();
    let mut keys = h.game().ctx().layout_bindings(RIGHT_HANDED);
    assert_eq!(keys.bind(Action::Confirm, 1, chord("g")), Ok(None));
    let ctx = h.ctx_mut();
    assert_eq!(ctx.set_layout_bindings(RIGHT_HANDED, keys.clone()), Ok(()));
    // Text speed, animation speed and (six rows on) the music volume.
    h.keys("Right Down Right").keys(TO_CURSOR).keys("Left");
    let changed = settings(&h);
    assert_ne!(changed, Settings::default().with_layout(RIGHT_HANDED));
    // Restore defaults is the last row: round from Music volume's
    // neighbour by going up from the first.
    h.keys("Up Up Up Up Up Up Up Up f");
    assert!(
        shows(&h, "Restore every option to its default?"),
        "{}",
        h.snapshot()
    );
    h.keys("d");
    assert_eq!(settings(&h), changed);
    h.keys("f f");
    assert!(shows(&h, "Defaults restored"));
    assert_eq!(settings(&h), Settings::default().with_layout(RIGHT_HANDED));
    // The volumes are back at Nick's start, the top (0879).
    assert_eq!(heard(&h), at(100, 100));
    assert_eq!(h.gain(VOICE), linear(100));
    // Custom keys are reset on the Key bindings screen, not here.
    assert_eq!(h.game().ctx().layout_bindings(RIGHT_HANDED), keys);
    h.keys(KEEP);
    let h = relaunch(h);
    assert_eq!(settings(&h), Settings::default().with_layout(RIGHT_HANDED));
}

/// A layout picked before the settings held it (its own storage key) is
/// still the layout on the next launch.
#[test]
fn a_layout_saved_by_an_older_build_is_kept() {
    let mut storage = trpg_ui::MemoryStorage::new();
    trpg_ui::Storage::write(&mut storage, "layout", "LeftHanded").ok();
    let mut h = Harness::with_storage(Box::new(storage));
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(h.game().ctx().layout(), Some(LEFT_HANDED));
    // Changing an option (kept on leaving: two left of Back, left-handed)
    // keeps it.
    h.keys("s s j d k a a j");
    let h = relaunch(h);
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(settings(&h).layout(), Some(LEFT_HANDED));
    assert_eq!(settings(&h).text_speed, TextSpeed::Fast);
}

#[test]
fn every_glyph_drawn_is_in_the_font() {
    let font = trpg_content::font::load().unwrap_or_default();
    let mut h = options_in_battle();
    for script in ["", TO_MUSIC, "Up Up Up Up f"] {
        h.keys(script);
        let snap = h.snapshot();
        let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
        for g in glyphs.chars().filter(|&c| c != '\n') {
            assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
        }
    }
}

/// The help line fits its row on every controller too (button names are
/// longer than keys).
#[test]
fn the_help_line_fits_on_every_pad() {
    use trpg_ui::input::PadKind;
    for kind in [
        PadKind::Xbox,
        PadKind::PlayStation,
        PadKind::Nintendo,
        PadKind::default(),
    ] {
        let mut h = options_at_preparations();
        h.use_pad(kind);
        // Onto Game mode, whose hint is the longest.
        h.pad("DpadUp DpadUp DpadUp DpadUp");
        let help = h
            .snapshot_whole()
            .lines()
            .nth(usize::try_from(trpg_ui::console::PC_ROWS - 1).unwrap_or(0))
            .unwrap_or("")
            .trim()
            .to_owned();
        assert!(help.contains("switch to Casual"), "{kind:?}: {help}");
        assert!(help.contains("back"), "{kind:?}: {help}");
        assert!(help.chars().count() <= 100, "{kind:?}: {help}");
    }
}

/// A launch of a build that has the pictures: the generated test
/// tileset stands in for the bought art's (`GAME_TILESET`). `storage` is
/// the last launch's, if any.
pub(crate) fn launch_with_pictures(storage: Option<Box<dyn Storage>>) -> Harness {
    let mut ctx = Ctx::embedded().unwrap_or_else(|e| panic!("content: {e}"));
    ctx.debug_tools = true;
    let mut tileset = ctx.game.content.tilesets[TEST_UNITS_TILESET].clone();
    GAME_TILESET.clone_into(&mut tileset.id);
    ctx.game
        .content
        .tilesets
        .insert(GAME_TILESET.to_owned(), tileset);
    ctx.game.map_skin = default_skin(&ctx.game.content);
    let ctx = match storage {
        Some(storage) => ctx.with_storage(storage),
        None => ctx,
    };
    let mut h = Harness::from_game(trpg_ui::game::start(ctx.with_layout(RIGHT_HANDED)));
    h.wait(FRAME_DT);
    h
}

/// Ticket 0824: with pictures, Map look is a row; changing it swaps the
/// map's skin at once, is saved, and is still there after a restart.
#[test]
fn map_look_swaps_the_skin_at_once_and_is_remembered() {
    let mut h = launch_with_pictures(None);
    assert_eq!(h.game().ctx().game.map_skin.name(), "sprite_units");
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    h.keys(TO_CURSOR);
    h.keys("Down");
    assert_eq!(value(&h, Row::MapLook), setting("Pictures"));
    h.keys("Right");
    assert_eq!(value(&h, Row::MapLook), setting("Glyphs"));
    assert_eq!(settings(&h).game.map_look, MapLook::Glyphs);
    assert_eq!(h.game().ctx().game.map_skin.name(), "glyph");
    h.keys(KEEP);

    let mut h = launch_with_pictures(Some(h.into_storage()));
    assert_eq!(settings(&h).game.map_look, MapLook::Glyphs);
    assert_eq!(h.game().ctx().game.map_skin.name(), "glyph");
    h.keys("Down Down f");
    h.keys(&format!("{TO_CURSOR} Down Left"));
    assert_eq!(h.game().ctx().game.map_skin.name(), "sprite_units");
}

/// Restore defaults puts the look back to Pictures, and the skin with it.
#[test]
fn restoring_defaults_brings_the_pictures_back() {
    let mut h = launch_with_pictures(None);
    h.ctx_mut()
        .change_settings(|s| s.game.map_look = MapLook::Glyphs)
        .unwrap();
    assert_eq!(h.game().ctx().game.map_skin.name(), "glyph");
    h.keys("Down Down f");
    h.keys("Up f f");
    assert_eq!(settings(&h).game.map_look, MapLook::Pictures);
    assert_eq!(h.game().ctx().game.map_skin.name(), "sprite_units");
}

/// Without the bought files there is no row, and whatever was saved, the
/// map is glyphs.
#[test]
fn without_pictures_there_is_no_row_and_the_map_is_glyphs() {
    let mut h = title();
    h.ctx_mut()
        .change_settings(|s| s.game.map_look = MapLook::Pictures)
        .unwrap();
    h.keys("Down Down f");
    let view = h
        .game()
        .screen::<OptionsScreen>()
        .unwrap()
        .view(h.game().ctx());
    assert!(view.row(Row::MapLook).is_none());
    assert!(!shows(&h, "Map look"));
    assert_eq!(h.game().ctx().game.map_skin.name(), "glyph");
}

/// Ticket 0806: Colors steps through the four themes, rebuilds the
/// palette at once, is saved, and is still there after a restart.
#[test]
fn colors_swap_the_palette_at_once_and_are_remembered() {
    let mut h = title();
    let palette = |h: &Harness| h.game().ctx().palette.clone();
    let earthy = palette(&h);
    assert_eq!(settings(&h).theme, Theme::Earthy);
    h.keys("Down Down f");
    h.keys(TO_THEME);
    assert_eq!(value(&h, Row::Theme), setting("Earthy painterly"));

    let mut seen = vec![earthy.clone()];
    for (key, theme, name) in [
        ("Right", Theme::Parchment, "War-table parchment"),
        ("Right", Theme::Moonlit, "Moonlit"),
        ("Left Left Left", Theme::Painterly, "Rich & painterly"),
    ] {
        h.keys(key);
        assert_eq!(settings(&h).theme, theme);
        assert_eq!(value(&h, Row::Theme), setting(name));
        let now = palette(&h);
        assert!(!seen.contains(&now), "{theme:?} repeats a palette");
        let def = &h.game().ctx().game.content.themes[&theme];
        assert_eq!(now.get(UiColor::Text), def.get("text").unwrap().into());
        seen.push(now);
    }
    // Parchment is the light one: its console background is light.
    let black = |t: Theme| h.game().ctx().game.content.themes[&t].get("black").unwrap();
    assert!(black(Theme::Parchment).iter().all(|&c| c >= 0xc0));
    assert!(black(Theme::Moonlit).iter().all(|&c| c < 0x20));

    h.keys("Right Right");
    assert_eq!(settings(&h).theme, Theme::Parchment);
    h.keys(KEEP);
    let h = relaunch(h);
    assert_eq!(settings(&h).theme, Theme::Parchment);
    assert_ne!(palette(&h), earthy);
    assert_eq!(
        palette(&h).get(UiColor::Black),
        h.game().ctx().game.content.themes[&Theme::Parchment]
            .get("black")
            .unwrap()
            .into()
    );
}

/// Restore defaults puts the colors back to Earthy painterly.
#[test]
fn restoring_defaults_brings_the_earthy_colors_back() {
    let mut h = title();
    h.ctx_mut()
        .change_settings(|s| s.theme = Theme::Moonlit)
        .unwrap();
    let moonlit = h.game().ctx().palette.clone();
    h.keys("Down Down f");
    h.keys("Up f f");
    assert_eq!(settings(&h).theme, Theme::Earthy);
    assert_ne!(h.game().ctx().palette, moonlit);
    assert_eq!(
        h.game().ctx().palette.get(UiColor::Black).to_hex(),
        "#000000"
    );
}

/// What the settings record in storage holds, if anything.
fn stored(h: &Harness) -> Option<String> {
    let key = trpg_ui::settings::SETTINGS_KEY;
    h.game().ctx().storage.read(key).ok().flatten()
}

/// Ticket 0839: from wherever Options opens (`open`, leaving it back on
/// `under`), a change shows at once; leaving asks, on Back; Back stays,
/// Discard puts everything back (volumes and fullscreen too) and saves
/// nothing, Keep saves.
fn leaving_asks_and_each_answer_does_its_part(open: fn() -> Harness, under: &[&str]) {
    let mut options: Vec<&str> = under.to_vec();
    options.push("options");
    let mut h = open();
    let (before, saved_before) = (settings(&h), stored(&h));
    // Text speed, fullscreen and the music volume.
    h.keys("Right").keys("Down Down Down Down Down Right");
    h.keys("Down Down Down Down Down Down Down Down Down Left");
    assert!(h.fullscreen());
    assert_eq!(h.gain(MUSIC), linear(95));
    assert_eq!(stored(&h), saved_before, "nothing saved yet");
    // Leaving asks, on Back.
    h.keys("d");
    assert_eq!(h.screens(), options);
    let screen = h.game().screen::<OptionsScreen>();
    let view = screen.map(|s| s.view(h.game().ctx()));
    let focused = view.and_then(|v| v.leaving?.focused());
    assert_eq!(focused, Some(LeaveChoice::Back));
    assert!(shows(&h, "Keep these changes?"));
    assert!(shows(&h, "arrows choose · f pick · d back"));
    // Back stays, with the changes.
    h.keys("f");
    assert_eq!(h.screens(), options);
    assert_eq!(settings(&h).text_speed, TextSpeed::Fast);
    // Discard: every value back, nothing saved.
    h.keys("d Left f");
    assert_eq!(h.screens(), under);
    assert_eq!(settings(&h), before);
    assert!(!h.fullscreen());
    assert_eq!(h.gain(MUSIC), linear(100));
    assert_eq!(stored(&h), saved_before);
    // Again, and Keep: saved.
    h.keys("f Right d Left Left f");
    assert_eq!(h.screens(), under);
    assert_eq!(settings(&h).text_speed, TextSpeed::Fast);
    let kept = stored(&h).and_then(|text| Settings::from_ron(&text).ok());
    assert_eq!(kept.map(|s| s.text_speed), Some(TextSpeed::Fast));
    // Nothing changed: leaving asks nothing.
    h.keys("f d");
    assert_eq!(h.screens(), under);
}

#[test]
fn leaving_options_from_the_title_asks_whether_to_keep_the_changes() {
    leaving_asks_and_each_answer_does_its_part(options, &["title"]);
}

#[test]
fn leaving_options_from_the_map_menu_asks_whether_to_keep_the_changes() {
    leaving_asks_and_each_answer_does_its_part(
        options_in_battle,
        &["title", "game_flow", "battle"],
    );
}

#[test]
fn leaving_options_at_preparations_asks_whether_to_keep_the_changes() {
    leaving_asks_and_each_answer_does_its_part(
        options_at_preparations,
        &["title", "game_flow", "preparations"],
    );
}

/// The question's look.
#[test]
fn the_question_on_leaving_with_changes() {
    let mut h = options();
    h.keys("Right d");
    // The question's box alone, centred over the list (1290).
    let question = trpg_ui::glyph_buffer::Rect::new(
        (trpg_ui::console::PC_COLS - 31) / 2,
        (trpg_ui::console::PC_ROWS - 6) / 2,
        31,
        6,
    );
    assert_snapshot!(h.snapshot_of(question));
}

/// A kept change is there after a restart; a discarded one isn't.
#[test]
fn only_kept_changes_are_there_after_a_restart() {
    let mut h = options();
    h.keys("Right d Left f");
    let mut h = relaunch(h);
    assert_eq!(settings(&h).text_speed, TextSpeed::Normal);
    h.keys("Down Down f Right").keys(KEEP);
    let h = relaunch(h);
    assert_eq!(settings(&h).text_speed, TextSpeed::Fast);
}

/// Options from the Quick Battle's map menu in a build with the
/// pictures: every row the PC shows (Map look and Map zoom, Game mode and
/// Tutorial).
fn options_in_battle_with_pictures() -> Harness {
    let mut h = launch_with_pictures(None);
    h.to_quick_battle().dismiss_battle_start();
    h.keys("d Down Down Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "options"]);
    h
}

/// The screen's text rows above the help line (the last row), and the
/// help line.
fn screen_lines(h: &Harness) -> (Vec<String>, String) {
    let mut lines: Vec<String> = h.snapshot_whole().lines().map(str::to_owned).collect();
    let last = usize::try_from(trpg_ui::console::PC_ROWS - 1).unwrap_or(0);
    let help = lines.get(last).cloned().unwrap_or_default();
    lines.truncate(last);
    (lines, help)
}

/// Ticket 1301: with the pictures' rows the focused row is always on the
/// screen, all the way down and round again. On the 160 × 45 console
/// (ticket 0267) the whole list fits: it never needs to scroll.
#[test]
fn with_pictures_the_focused_row_is_always_on_screen() {
    let mut h = options_in_battle_with_pictures();
    let view = h
        .game()
        .screen::<OptionsScreen>()
        .unwrap()
        .view(h.game().ctx());
    assert!(view.row(Row::MapLook).is_some() && view.row(Row::MapZoom).is_some());
    assert!(view.row(Row::GameMode).is_some() && view.row(Row::Tutorial).is_some());
    let count = view.rows.len();
    let mut scrolled = false;
    for _ in 0..=count {
        let view = h
            .game()
            .screen::<OptionsScreen>()
            .unwrap()
            .view(h.game().ctx());
        // Its whole label: a focused value's arrow never covers the end
        // of a long one (ticket 1302).
        let label = view.focused().map_or_default(|r| r.label.clone());
        let (lines, help) = screen_lines(&h);
        assert!(
            lines.iter().any(|l| l.contains(&label)),
            "{label} not shown:
{}",
            lines.join(
                "
"
            )
        );
        assert!(help.contains("back"), "{help}");
        scrolled |= lines.iter().any(|l| l.contains('▲') || l.contains('▼'));
        h.keys("Down");
    }
    assert!(!scrolled, "the list fits the 45 rows");
}

/// Ticket 1301: with the pictures' rows, a message still shows under the
/// panel, and the help line is clear: the game mode's in a battle, and
/// Reset tips'.
#[test]
fn with_pictures_the_messages_show_above_the_help_line() {
    let mut h = options_in_battle_with_pictures();
    // Game mode is four rows up from the first.
    h.keys("Up Up Up Up f");
    let (lines, help) = screen_lines(&h);
    let message = "The game mode can be changed at Preparations, before a battle";
    assert!(lines.iter().any(|l| l.contains(message)), "{lines:#?}");
    assert!(help.contains("back"), "{help}");
    assert!(lines.iter().any(|l| l.contains("Game mode")));

    // Reset tips is two rows up from the first.
    h.keys("Down Down f f");
    let (lines, help) = screen_lines(&h);
    assert!(
        lines.iter().any(|l| l.contains("Tips will show again")),
        "{lines:#?}"
    );
    assert!(help.contains("back"), "{help}");
}
