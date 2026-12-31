//! This game's rows on the engine's options screen: which show, what
//! each changes and shows, and what the rows that do something do. The
//! screen itself (the focus, the volume box, leaving) is tested in the
//! engine, on its toy game.

use super::*;
use crate::audio::AudioRequest;
use crate::audio::groups::{MUSIC, SFX, VOICE};
use crate::input::{Action, LEFT_HANDED};
use crate::screen::tests::ctx;
use crate::screen::{FrameInput, ShuyiCtx};
use crate::settings::SETTINGS_KEY;
use crate::storage::{FaultyStorage, Storage};
use crate::tips::{TIPS_SEEN_KEY, TipsSeen};
use shuyi_platform::prelude::Screen;
use trpg_content::ambience::AMBIENCE;

fn press(s: &mut OptionsScreen, c: &mut Ctx, actions: &[Action]) -> String {
    let input = FrameInput::new(actions.to_vec(), 0.0, vec![]);
    format!("{:?}", s.update(c, &input))
}

/// The screen focused on `row`.
fn on(row: Row) -> OptionsScreen {
    screen().focused_on(row.key())
}

/// The focused row.
fn focus(s: &OptionsScreen, c: &Ctx) -> Row {
    Row::from_key(s.focus(c)).unwrap()
}

/// The sounds asked for since the last call.
fn sounds(c: &mut Ctx) -> Vec<String> {
    let cue = |r: AudioRequest| r.cue().map(str::to_owned);
    c.audio.take().into_iter().filter_map(cue).collect()
}

/// Every row the PC can show: all but [`PLAYDATE_ONLY`].
fn pc_rows() -> Vec<Row> {
    Row::ALL
        .into_iter()
        .filter(|r| !PLAYDATE_ONLY.contains(r))
        .collect()
}

/// The voices' rows, shown only with voice clips.
const VOICE_ROWS: [Row; 3] = [Row::Voices, Row::VoiceVolume, Row::LogVoice];

/// `c` with a voice clip found.
fn with_voices(mut c: Ctx) -> Ctx {
    let (manifest, _) = crate::screen::tests::test_voices(&c, &[0]);
    c.set_voice_manifest(&manifest);
    assert!(c.has_voices());
    c
}

fn saved(c: &Ctx) -> Settings {
    let text = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    Settings::from_ron(&text).unwrap()
}

/// Whether the settings in use aren't the ones saved: a change on the
/// screen is saved only when kept on leaving (ticket 0839).
fn unsaved(c: &Ctx) -> bool {
    let text = c.storage.read(SETTINGS_KEY).unwrap();
    text.map(|t| Settings::from_ron(&t).unwrap()).as_ref() != Some(c.settings())
}

#[test]
fn game_mode_and_tutorial_show_only_with_a_campaign() {
    let mut c = with_voices(ctx());
    let rows = shown_rows(&c);
    assert_eq!(rows.len(), Row::ALL.len() - 7);
    assert!(VOICE_ROWS.iter().all(|r| rows.contains(r)));
    assert!(!rows.contains(&Row::GameMode) && !rows.contains(&Row::Tutorial));
    c.game.campaign_mode = Some(GameMode::Casual);
    c.game.campaign_tutorial = Some(TutorialLevel::Full);
    let without_pictures: Vec<Row> = pc_rows()
        .into_iter()
        .filter(|&r| r != Row::MapLook && r != Row::MapZoom && r != Row::WindowLook)
        // No pictures, no cloud shadows to keep off the units (1550).
        .filter(|&r| r != Row::CloudShade)
        .collect();
    assert_eq!(shown_rows(&c), without_pictures);
    // Map zoom shows under a skin that can zoom (a debug tool's), even
    // without the game's pictures; not under one that can't.
    let with_zoom: Vec<Row> = pc_rows()
        .into_iter()
        .filter(|&r| r != Row::MapLook && r != Row::WindowLook && r != Row::CloudShade)
        .collect();
    c.set_map_skin(crate::map_view::skin_named(&c.game.content, "sprite").unwrap());
    assert_eq!(shown_rows(&c), with_zoom);
    c.set_map_skin(crate::map_view::skin_named(&c.game.content, "sprite_units").unwrap());
    assert_eq!(shown_rows(&c), without_pictures);
    // Map look and Map zoom show when the game has pictures.
    let mut tileset = c.game.content.tilesets["test_units"].clone();
    tileset.id = crate::map_view::GAME_TILESET.to_owned();
    c.game.content.tilesets.insert(tileset.id.clone(), tileset);
    let without_frames: Vec<Row> = pc_rows()
        .into_iter()
        .filter(|&r| r != Row::WindowLook)
        .collect();
    assert_eq!(shown_rows(&c), without_frames);
    // Window look shows when the game has the windows' pictures (1380).
    c.game.content.frames = crate::frames::tests::bought_frames();
    assert_eq!(shown_rows(&c), pc_rows());
}

/// Ticket 1771: the three voice rows show only when voice clips were found,
/// in their places above `Auto-advance`, which always shows on the PC; none
/// of the four on the Playdate, clips or not.
#[test]
fn the_voice_rows_show_only_with_voice_clips() {
    let silent = ctx();
    let without = shown_rows(&silent);
    assert!(
        !without.iter().any(|r| VOICE_ROWS.contains(r)),
        "{without:?}"
    );
    assert!(without.contains(&Row::AutoAdvance));
    let mut c = with_voices(silent);
    let with = shown_rows(&c);
    let at = with.iter().position(|&r| r == Row::Voices).unwrap();
    assert_eq!(with[at..at + 3], VOICE_ROWS);
    assert_eq!(with[at + 3], Row::AutoAdvance);
    let rest: Vec<Row> = with
        .into_iter()
        .filter(|r| !VOICE_ROWS.contains(r))
        .collect();
    assert_eq!(rest, without);
    c.use_playdate_skins();
    let playdate = shown_rows(&c);
    assert!(!playdate.iter().any(|r| VOICE_ROWS.contains(r)));
    assert!(!playdate.contains(&Row::AutoAdvance));
}

/// Ticket 1045: with no keyboard there is no layout to pick; on the
/// Playdate's skins the window, the colour theme and the map's look and
/// zoom go too, even with the game's pictures. The PC keeps every row.
#[test]
fn the_playdate_leaves_out_the_rows_that_mean_nothing_there() {
    let mut c = with_voices(ctx());
    c.game.campaign_mode = Some(GameMode::Casual);
    c.game.campaign_tutorial = Some(TutorialLevel::Full);
    let mut tileset = c.game.content.tilesets["test_units"].clone();
    tileset.id = crate::map_view::GAME_TILESET.to_owned();
    c.game.content.tilesets.insert(tileset.id.clone(), tileset);
    c.game.content.frames = crate::frames::tests::bought_frames();
    assert_eq!(shown_rows(&c), pc_rows());
    c.platform.keyboard = Keyboard::Absent;
    let no_layout: Vec<Row> = pc_rows()
        .into_iter()
        .filter(|&r| r != Row::Layout)
        .collect();
    assert_eq!(shown_rows(&c), no_layout);
    c.platform.windowed = false;
    c.use_playdate_skins();
    let playdate = [
        Row::TextSpeed,
        Row::AnimSpeed,
        Row::CombatAnimations,
        Row::EnemyPhaseSpeed,
        Row::AutoEnd,
        Row::Cursor,
        Row::ThreatArrows,
        Row::RangeStyle,
        Row::UnseenEnemies,
        Row::PortraitStyle,
        Row::Intro,
        Row::MusicVolume,
        Row::SoundVolume,
        Row::Language,
        Row::KeyBindings,
        Row::GameMode,
        Row::Tutorial,
        Row::ResetTips,
        Row::RestoreDefaults,
    ];
    assert_eq!(shown_rows(&c), playdate);
    let view = screen().view(&c);
    let keys: Vec<_> = view.rows.iter().map(|r| r.key).collect();
    assert_eq!(keys, playdate.map(Row::key));
    // The Playdate's skins with a keyboard (a test's): its layout shows.
    c.platform.keyboard = Keyboard::Present;
    assert!(shown_rows(&c).contains(&Row::Layout));
    assert!(!shown_rows(&c).contains(&Row::Theme));
}

/// Ticket 0926: `Open towns on arrival` shows only when the game has a
/// world map (the Chapter 1 demo has none), and never on the Playdate.
#[test]
fn the_towns_row_shows_only_with_a_world_map() {
    let mut c = ctx();
    assert!(!c.game.content.worldmaps.is_empty());
    assert!(shown_rows(&c).contains(&Row::Towns));
    c.game.content.worldmaps.clear();
    assert!(!shown_rows(&c).contains(&Row::Towns));
    let mut c = ctx();
    c.use_playdate_skins();
    assert!(!shown_rows(&c).contains(&Row::Towns));
}

/// Ticket 1042: on the Playdate `Portrait style` steps through the four
/// styles, Dots first, and the PC never shows it.
#[test]
fn the_portrait_style_row_steps_through_the_styles_on_the_playdate() {
    let mut c = ctx();
    assert!(!shown_rows(&c).contains(&Row::PortraitStyle));
    c.use_playdate_skins();
    let mut s = on(Row::PortraitStyle);
    assert_eq!(focus(&s, &c), Row::PortraitStyle);
    let shown = |c: &Ctx| match value(c, Row::PortraitStyle) {
        ValueView::Text { text, .. } => text,
        other => panic!("{other:?}"),
    };
    let mut seen = vec![shown(&c)];
    for _ in 1..PortraitStyle::ALL.len() {
        press(&mut s, &mut c, &[Action::CursorRight]);
        seen.push(shown(&c));
    }
    assert_eq!(seen, ["Dots", "Dots and lines", "Flat", "Bold"]);
    assert_eq!(c.settings().game.portrait_style, PortraitStyle::Bold);
    assert!(unsaved(&c));
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!(c.settings().game.portrait_style, PortraitStyle::Flat);
}

/// Ticket 0444: while pictures paint the whole map the cursor never
/// glows, so the row doesn't offer `Tile glow`; a player who had picked it
/// is shown `Corners` and steps on from there. On glyphs it is back.
#[test]
fn the_cursor_row_offers_no_tile_glow_while_the_map_is_pictures() {
    use crate::map_view::{MapSkin, skin_named};

    let value = |c: &Ctx, row| match value(c, row) {
        ValueView::Text { text, adjustable } => {
            format!("{text}{}", if adjustable { "*" } else { "" })
        }
        other => panic!("{other:?}"),
    };
    let mut c = ctx();
    c.change_settings(|s| s.game.cursor_style = CursorStyle::TileGlow)
        .unwrap();
    assert_eq!(value(&c, Row::Cursor), "Tile glow*");
    c.set_map_skin(skin_named(&c.game.content, "sprite").unwrap());
    assert_eq!(value(&c, Row::Cursor), "Corners*");
    assert_eq!(c.settings().game.cursor_style, CursorStyle::TileGlow);
    let mut s = on(Row::Cursor);
    let styles: Vec<_> = (0..3)
        .map(|_| {
            press(&mut s, &mut c, &[Action::Confirm]);
            c.settings().game.cursor_style
        })
        .collect();
    let (corners, large) = (CursorStyle::Corners, CursorStyle::LargeCorners);
    assert_eq!(styles, [large, corners, large]);
    assert_eq!(value(&c, Row::Cursor), "Large corners*");
    // Left and Right stop at the ends.
    press(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!(c.settings().game.cursor_style, large);
    press(&mut s, &mut c, &[Action::CursorLeft, Action::CursorLeft]);
    assert_eq!(c.settings().game.cursor_style, corners);
    // Unit pictures on glyph terrain, and glyphs: the glow is offered.
    let glyphs: MapSkin = MapSkin::glyph();
    for skin in [skin_named(&c.game.content, "sprite_units").unwrap(), glyphs] {
        c.set_map_skin(skin);
        c.change_settings(|s| s.game.cursor_style = large).unwrap();
        press(&mut s, &mut c, &[Action::Confirm]);
        assert_eq!(c.settings().game.cursor_style, CursorStyle::TileGlow);
        assert_eq!(value(&c, Row::Cursor), "Tile glow*");
    }
}

#[test]
fn every_setting_row_changes_its_own_setting() {
    let mut c = with_voices(ctx());
    // With the game's pictures, so Map look and Map zoom are rows too.
    let mut tileset = c.game.content.tilesets["test_units"].clone();
    tileset.id = crate::map_view::GAME_TILESET.to_owned();
    c.game.content.tilesets.insert(tileset.id.clone(), tileset);
    // And the windows' pictures, so Window look is a row too.
    c.game.content.frames = crate::frames::tests::bought_frames();
    // The tutorial level is the campaign's, not a setting (below).
    let rows = pc_rows()
        .into_iter()
        .filter(|&r| r.is_setting() && r != Row::Tutorial);
    for row in rows {
        let before = c.settings().clone();
        // Right, or left for a setting already at its last value.
        press(&mut on(row), &mut c, &[Action::CursorRight]);
        if *c.settings() == before {
            press(&mut on(row), &mut c, &[Action::CursorLeft]);
        }
        let s = c.settings().clone();
        let changed = [
            (Row::TextSpeed, s.text_speed != before.text_speed),
            (Row::AnimSpeed, s.game.anim_speed != before.game.anim_speed),
            (
                Row::CombatAnimations,
                s.game.combat_animations != before.game.combat_animations,
            ),
            (
                Row::EnemyPhaseSpeed,
                s.game.enemy_phase_speed != before.game.enemy_phase_speed,
            ),
            (
                Row::AutoEnd,
                s.game.auto_end_turn != before.game.auto_end_turn,
            ),
            (Row::Fullscreen, s.fullscreen != before.fullscreen),
            (Row::Cursor, s.game.cursor_style != before.game.cursor_style),
            (Row::MapLook, s.game.map_look != before.game.map_look),
            (
                Row::WindowLook,
                s.game.window_look != before.game.window_look,
            ),
            (Row::MapZoom, s.game.map_zoom != before.game.map_zoom),
            (
                Row::ThreatArrows,
                s.game.threat_arrows != before.game.threat_arrows,
            ),
            (
                Row::RangeStyle,
                s.game.range_style != before.game.range_style,
            ),
            (
                Row::UnseenEnemies,
                s.game.unseen_enemies != before.game.unseen_enemies,
            ),
            (
                Row::CloudShade,
                s.game.cloud_shade != before.game.cloud_shade,
            ),
            (
                Row::PortraitStyle,
                s.game.portrait_style != before.game.portrait_style,
            ),
            (Row::Intro, s.game.intro != before.game.intro),
            (Row::Towns, s.game.towns != before.game.towns),
            (Row::Theme, s.theme != before.theme),
            (
                Row::MusicVolume,
                s.volumes.get(MUSIC) != before.volumes.get(MUSIC),
            ),
            (
                Row::SoundVolume,
                s.volumes.get(SFX) != before.volumes.get(SFX),
            ),
            (
                Row::AmbienceVolume,
                s.volumes.get(AMBIENCE) != before.volumes.get(AMBIENCE),
            ),
            (Row::Voices, s.voices != before.voices),
            (
                Row::VoiceVolume,
                s.volumes.get(VOICE) != before.volumes.get(VOICE),
            ),
            (Row::LogVoice, s.game.log_voice != before.game.log_voice),
            (
                Row::AutoAdvance,
                s.game.auto_advance != before.game.auto_advance,
            ),
            (Row::Language, s.language != before.language),
        ];
        let rows: Vec<Row> = changed.iter().filter(|c| c.1).map(|c| c.0).collect();
        assert_eq!(rows, [row]);
        assert!(unsaved(&c));
    }
}

#[test]
fn rows_show_their_values() {
    let mut c = ctx();
    // What each row shows, as the view says it: the words, or `<level>`
    // for a volume, and `*` if left and right change it.
    let value = |c: &Ctx, row| match value(c, row) {
        ValueView::None => String::new(),
        ValueView::Text { text, adjustable } => {
            format!("{text}{}", if adjustable { "*" } else { "" })
        }
        ValueView::Volume { level, max } => format!("<{level}/{max}>"),
        ValueView::NumberBox { .. } => "box".to_owned(),
        other => panic!("a value this test doesn't know: {other:?}"),
    };
    let shown: Vec<String> = Row::ALL.iter().map(|&r| value(&c, r)).collect();
    assert_eq!(
        shown,
        [
            "Normal*",
            "Normal*",
            "On*",
            "Normal*",
            "Off*",
            "Off*",
            "Corners*",
            "Pictures*",
            "Pictures*",
            "4×*",
            "Arcs*",
            "Slab*",
            "Eyes*",
            "On*",
            "Dots*",
            "On*",
            "On*",
            "Earthy painterly*",
            // Nick's start, the top (0879); the ambience 10 under (1332).
            "<100/100>",
            "<100/100>",
            "<90/100>",
            "On*",
            "<100/100>",
            "On*",
            "Off*",
            "English*",
            "Right-handed",
            "",
            "",
            "",
            "",
            ""
        ]
    );
    c.change_settings(|s| {
        s.game.cursor_style = CursorStyle::LargeCorners;
        s.volumes.set(MUSIC, 0);
        s.volumes.set(SFX, 100);
        s.volumes.set(AMBIENCE, 40);
        s.game.auto_end_turn = true;
        s.game.anim_speed = AnimSpeed::Fast;
        s.game.enemy_phase_speed = EnemyPhaseSpeed::Fast;
        s.game.map_look = MapLook::Glyphs;
        s.game.window_look = crate::WindowLook::Glyphs;
        s.game.map_zoom = MapZoom::X2;
        s.game.threat_arrows = crate::ThreatArrows::Straight;
        s.game.range_style = crate::RangeStyle::Still;
        s.game.unseen_enemies = crate::UnseenEnemies::RedGlow;
        s.theme = Theme::ALL[2];
    })
    .unwrap();
    c.game.campaign_mode = Some(GameMode::Classic);
    c.use_layout(LEFT_HANDED);
    assert_eq!(value(&c, Row::Cursor), "Large corners*");
    assert_eq!(value(&c, Row::MusicVolume), "<0/100>");
    assert_eq!(value(&c, Row::SoundVolume), "<100/100>");
    assert_eq!(value(&c, Row::AmbienceVolume), "<40/100>");
    assert_eq!(value(&c, Row::AutoEnd), "On*");
    // Each named setting shows the value it has, not its default.
    let named = |key: &str| format!("{}*", c.text(key));
    assert_eq!(value(&c, Row::AnimSpeed), named(AnimSpeed::Fast.key()));
    let fast = EnemyPhaseSpeed::Fast.key();
    assert_eq!(value(&c, Row::EnemyPhaseSpeed), named(fast));
    assert_eq!(value(&c, Row::MapLook), named(MapLook::Glyphs.key()));
    let glyphs = crate::WindowLook::Glyphs.key();
    assert_eq!(value(&c, Row::WindowLook), named(glyphs));
    assert_eq!(value(&c, Row::MapZoom), "2×*");
    assert_eq!(value(&c, Row::ThreatArrows), "Straight*");
    assert_eq!(value(&c, Row::RangeStyle), "Still*");
    assert_eq!(value(&c, Row::UnseenEnemies), "Red glow*");
    assert_eq!(value(&c, Row::Theme), named(Theme::ALL[2].key()));
    assert_eq!(value(&c, Row::GameMode), "Classic");
    assert_eq!(value(&c, Row::Layout), "Left-handed");
    assert_eq!(c.text(cursor_key(CursorStyle::TileGlow)), "Tile glow");
    c.game.campaign_mode = Some(GameMode::Casual);
    assert_eq!(value(&c, Row::GameMode), "Casual");
    for (level, shown) in [
        (TutorialLevel::Full, "Full*"),
        (TutorialLevel::Short, "Short*"),
        (TutorialLevel::None, "None*"),
    ] {
        c.game.campaign_tutorial = Some(level);
        assert_eq!(value(&c, Row::Tutorial), shown);
    }
}

/// Ticket 0838: the campaign's tutorial level is a value row. It changes
/// at once, and like any row is kept or put back on leaving.
#[test]
fn the_tutorial_row_steps_the_level_and_leaving_keeps_or_discards_it() {
    let mut c = ctx();
    c.game.campaign_mode = Some(GameMode::Classic);
    c.game.campaign_tutorial = Some(TutorialLevel::Full);
    let mut s = on(Row::Tutorial);
    assert_eq!(s.help(&c).plain(), "arrows move · f change · d back");
    // Left stops at Full; right steps to Short, then None, and stops.
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::Full));
    assert_eq!(sounds(&mut c), [] as [std::string::String; 0]);
    assert!(!s.changed(&c));
    press(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::Short));
    assert_eq!(sounds(&mut c), ["menu_move"]);
    assert!(s.changed(&c));
    press(&mut s, &mut c, &[Action::CursorRight, Action::CursorRight]);
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::None));
    // Confirm goes round, like the other value rows.
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::Full));
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::Short));
    // No setting changed, but leaving still asks. Discard puts it back.
    press(&mut s, &mut c, &[Action::Cancel]);
    assert_eq!(s.leaving(), Some(LeaveChoice::Back));
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "Pop");
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::Full));
    // Keep keeps it.
    let mut s = on(Row::Tutorial);
    press(&mut s, &mut c, &[Action::CursorRight, Action::CursorRight]);
    press(&mut s, &mut c, &[Action::Cancel]);
    let keep = [Action::CursorLeft, Action::CursorLeft, Action::Confirm];
    assert_eq!(press(&mut s, &mut c, &keep), "Pop");
    assert_eq!(c.game.campaign_tutorial, Some(TutorialLevel::None));
}

/// Ticket 0844: the Intro row flips the setting, Keep saves it (it then
/// survives a restart: it reads back from storage) and Discard puts it back.
#[test]
fn the_intro_row_is_kept_or_discarded_on_leaving() {
    let mut c = ctx();
    let mut s = on(Row::Intro);
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert!(!c.settings().game.intro);
    assert_eq!(value_text(&c), "Off");
    // Discard (Back is the default; one left is Discard).
    press(&mut s, &mut c, &[Action::Cancel]);
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "Pop");
    assert!(c.settings().game.intro);
    // Keep.
    let mut s = on(Row::Intro);
    press(&mut s, &mut c, &[Action::CursorLeft]);
    press(&mut s, &mut c, &[Action::Cancel]);
    let keep = [Action::CursorLeft, Action::CursorLeft, Action::Confirm];
    assert_eq!(press(&mut s, &mut c, &keep), "Pop");
    assert!(!c.settings().game.intro);
    assert!(!saved(&c).game.intro);
}

/// What the Intro row shows.
fn value_text(c: &Ctx) -> String {
    match value(c, Row::Intro) {
        ValueView::Text { text, .. } => text,
        other => panic!("{other:?}"),
    }
}

#[test]
fn layout_and_key_bindings_open_their_screens() {
    let mut c = ctx();
    assert_eq!(
        press(&mut on(Row::Layout), &mut c, &[Action::Confirm]),
        "Push(layout_picker)"
    );
    assert_eq!(
        press(&mut on(Row::KeyBindings), &mut c, &[Action::Confirm]),
        "Push(key_bindings)"
    );
    assert_eq!(sounds(&mut c), ["menu_select", "menu_select"]);
    // Left and right do nothing on them (Game mode shows with a campaign).
    c.game.campaign_mode = Some(GameMode::Classic);
    let before = c.settings().clone();
    for row in [Row::Layout, Row::KeyBindings, Row::GameMode, Row::ResetTips] {
        let keys = [Action::CursorLeft, Action::CursorRight];
        assert_eq!(press(&mut on(row), &mut c, &keys), "None");
    }
    assert_eq!(*c.settings(), before);
    assert_eq!(sounds(&mut c), [] as [std::string::String; 0]);
}

#[test]
fn classic_switches_to_casual_after_a_confirm_and_never_back() {
    let mut c = ctx();
    c.game.campaign_mode = Some(GameMode::Classic);
    c.game.mode_switch = ModeSwitch::Open;
    let mut s = on(Row::GameMode);
    assert_eq!(
        s.help(&c).plain(),
        "arrows move · f switch to Casual · d back"
    );
    press(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    // The key that asked isn't the answer.
    assert_eq!(s.asking(), Some(Question::SwitchToCasual.key()));
    assert_eq!(c.game.campaign_mode, Some(GameMode::Classic));
    assert_eq!(s.help(&c).plain(), "f yes · d no");
    // Nothing but the answers does anything.
    press(&mut s, &mut c, &[Action::CursorDown, Action::CursorRight]);
    assert_eq!((focus(&s, &c), s.asking().is_some()), (Row::GameMode, true));
    // No: still Classic.
    assert_eq!(press(&mut s, &mut c, &[Action::Cancel]), "None");
    assert_eq!((s.asking(), s.message()), (None, None));
    assert_eq!(c.game.campaign_mode, Some(GameMode::Classic));
    // Yes.
    press(&mut s, &mut c, &[Action::Confirm]);
    sounds(&mut c);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(c.game.campaign_mode, Some(GameMode::Casual));
    assert_eq!(s.message(), Some(CASUAL_MESSAGE));
    assert_eq!(sounds(&mut c), ["menu_select"]);
    // Casual offers nothing.
    assert_eq!(s.help(&c).plain(), "arrows move · d back");
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.asking(), None);
    assert_eq!(c.game.campaign_mode, Some(GameMode::Casual));
    assert_eq!(sounds(&mut c), ["menu_cancel"]);
}

/// Nick: not in the middle of a battle, only at Preparations.
#[test]
fn classic_cant_switch_where_the_switch_is_closed() {
    let mut c = ctx();
    c.game.campaign_mode = Some(GameMode::Classic);
    let mut s = on(Row::GameMode);
    assert_eq!(s.help(&c).plain(), "arrows move · d back");
    press(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_eq!(s.asking(), None);
    assert_eq!(c.game.campaign_mode, Some(GameMode::Classic));
    assert_eq!(s.message(), Some(MODE_AT_PREP_MESSAGE));
    assert_eq!(sounds(&mut c), ["menu_cancel", "menu_cancel"]);
    // A Casual campaign gets no such message: there is nothing to switch.
    c.game.campaign_mode = Some(GameMode::Casual);
    c.game.mode_switch = ModeSwitch::Open;
    let mut s = on(Row::GameMode);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!((s.asking(), s.message()), (None, None));
}

#[test]
fn reset_tips_forgets_the_tips_seen() {
    let mut c = ctx();
    let mut seen = TipsSeen::default();
    seen.mark("first_move", &mut c.storage);
    assert!(TipsSeen::load(&c.storage).contains("first_move"));
    let mut s = on(Row::ResetTips);
    assert_eq!(s.help(&c).plain(), "arrows move · f reset · d back");
    // Nick: it asks first.
    press(&mut s, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_eq!(s.asking(), Some(Question::ResetTips.key()));
    assert!(TipsSeen::load(&c.storage).contains("first_move"));
    press(&mut s, &mut c, &[Action::Cancel]);
    assert_eq!((s.asking(), s.message()), (None, None));
    assert!(TipsSeen::load(&c.storage).contains("first_move"));
    press(&mut s, &mut c, &[Action::Confirm]);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(c.storage.read(TIPS_SEEN_KEY), Ok(None));
    assert_eq!(s.message(), Some(TIPS_RESET_MESSAGE));
    // Moving on clears the message.
    press(&mut s, &mut c, &[Action::CursorDown]);
    assert_eq!(s.message(), None);
}

/// Resetting the tips where the storage can't be written says so. (A
/// change that can't be kept is the engine's
/// `a_failed_save_keeps_the_change_says_so_and_stays`.)
#[test]
fn a_tips_reset_that_cant_be_saved_says_so() {
    let mut c = ctx().with_storage(Box::new(
        FaultyStorage::new()
            .failing_writes()
            .failing_deletes()
            .with_error("full"),
    ));
    let mut s = on(Row::ResetTips);
    press(&mut s, &mut c, &[Action::Confirm]);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.message(), Some(NOT_SAVED_MESSAGE));
}

/// Ticket 0825: the Language row, starting the group of Layout and Key
/// bindings, lists every language by its own
/// name, the test pack (machine-made, offered with debug tools) with its
/// note. Choosing it changes every screen's text at once, the title's
/// included; kept, it survives a restart.
#[test]
fn the_language_row_changes_every_screen_and_survives_a_restart() {
    use crate::harness::Harness;
    let mut h = Harness::with_screen(Box::new(on(Row::Language)));
    let c = h.game().ctx();
    let rows = shown_rows(c);
    let at = rows.iter().position(|&r| r == Row::Language).unwrap();
    assert_eq!(rows[at + 1], Row::Layout);
    let names = crate::screens::language_list::names(c);
    assert_eq!(names, ["English", "TEST (MACHINE TRANSLATION)"]);
    assert_eq!(value(c, Row::Language).text(), Some("English"));
    h.keys("Right");
    let c = h.game().ctx();
    assert_eq!(c.lang.as_str(), "test");
    assert_eq!(c.text("title.new_game"), "NEW GAME");
    let title = crate::screens::TitleScreen::new(c);
    assert!(
        Harness::with_screen(Box::new(title))
            .snapshot()
            .contains("NEW GAME")
    );
    assert!(h.snapshot().contains("LANGUAGE"), "{}", h.snapshot());
    // Kept on leaving: Back is the default, two lefts are Keep.
    h.keys("Escape Left Left f");
    let h = Harness::with_storage(h.into_storage());
    assert_eq!(h.game().ctx().lang.as_str(), "test");
    assert!(h.snapshot().contains("NEW GAME"), "{}", h.snapshot());
}

/// Discard puts the language back, as every row's change.
#[test]
fn discarding_puts_the_language_back() {
    let mut c = ctx();
    c.debug_tools = true;
    let mut s = on(Row::Language);
    press(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!(c.lang.as_str(), "test");
    press(&mut s, &mut c, &[Action::Cancel]);
    press(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "Pop");
    assert_eq!(c.settings().language, None);
    assert_eq!(c.lang.as_str(), "en");
}
