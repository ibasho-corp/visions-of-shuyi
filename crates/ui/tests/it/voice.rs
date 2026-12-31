//! Voice clips through the Harness (ticket 0238, ADR-0046): a line is
//! asked for only when it has a clip that may be played and voices are on.
//! No game screen plays a voice yet (0720), so the "Voice test" debug tool
//! stands in for one. The voices' settings and their Options rows (0826)
//! are here too, and that New Game asks nothing about them (1771).

use shuyi_ui::audio::loudness::{linear, loudness};
use trpg_content::{LineId, Variant};
use trpg_core::{GameMode, SaveFile};
use trpg_ui::AudioRequest;
use trpg_ui::ShuyiCtx;
use trpg_ui::audio::Gain;
use trpg_ui::audio::groups::{MASTER, MUSIC, VOICE};
use trpg_ui::debug::TEST_SCENE;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::save::{self, slot_key};
use trpg_ui::screens::options::{Row, shown_rows};
use trpg_ui::settings::LogVoice;

/// `(id, text)` of the test scene's first four lines, none of which has a
/// token.
fn lines(h: &Harness) -> Vec<(LineId, String)> {
    let scene = &h.game().ctx().game.content.dialogue.scenes[TEST_SCENE];
    let lines = scene.lines();
    let pair = |l: &trpg_content::dialogue::Line| (l.id.clone(), l.text.to_owned());
    lines.iter().take(4).map(pair).collect()
}

/// A manifest with one clip per `(line, spoken)`.
pub(crate) fn manifest(clips: &[(&LineId, &str)]) -> String {
    let clip = |(line, spoken): &(&LineId, &str)| {
        format!(
            "(line: \"{line}\", spoken: \"{spoken}\", voice: \"v\", \
             made_by: Generated(tool: \"t\", model: \"m\", date: \"2026-10-03\")),\n"
        )
    };
    format!(
        "(clips: [\n{}])",
        clips.iter().map(clip).collect::<String>()
    )
}

/// The debug menu with "Voice test" focused (the last tool but four).
fn on_voice_test() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.keys("F2 Up Up Up Up Up Up");
    assert_eq!(h.top_screen(), "debug_menu");
    h
}

fn play(line: &LineId) -> AudioRequest {
    AudioRequest::play_voice(line.clone(), Variant::None)
}

/// The voice requests of the run so far.
fn voice_requests(h: &Harness) -> Vec<AudioRequest> {
    let voice = |r: &AudioRequest| !matches!(r, AudioRequest::PlaySound { .. });
    h.audio_requests().into_iter().filter(voice).collect()
}

/// Acceptance: a line with a clip queues `PlayVoice`; a line without one,
/// with a stale one, or with voices off, queues nothing.
#[test]
fn only_lines_with_a_playable_clip_are_asked_for() {
    let mut h = on_voice_test();
    let lines = lines(&h);
    // No manifest: the tool has nothing to say.
    h.clear_audio().keys("f");
    assert_eq!(h.voices(), [] as [std::string::String; 0]);
    // The first line has a clip, the second a stale one, the third none,
    // the fourth a clip.
    let source = manifest(&[
        (&lines[0].0, &lines[0].1),
        (&lines[1].0, "What it said before a rewrite."),
        (&lines[3].0, &lines[3].1),
    ]);
    h.ctx_mut().set_voice_manifest(&source);
    assert_eq!(h.ctx_mut().take_warnings(), [] as [std::string::String; 0]);
    h.clear_audio().keys("f");
    let preload = AudioRequest::PreloadVoices {
        lines: vec![
            (lines[0].0.clone(), Variant::None),
            (lines[3].0.clone(), Variant::None),
        ],
    };
    assert_eq!(voice_requests(&h), [preload, play(&lines[0].0)]);
    h.clear_audio().keys("f");
    assert_eq!(voice_requests(&h), [play(&lines[3].0)]);
    assert_eq!(h.voices(), [lines[3].0.to_string()]);
    // Asked for directly, as a screen would: the stale and the missing
    // clip stay silent.
    h.clear_audio();
    for (line, _) in &lines {
        h.ctx_mut().play_voice(line);
    }
    h.wait(0.0);
    assert_eq!(h.voices(), [lines[0].0.to_string(), lines[3].0.to_string()]);
    // Voices off: nothing at all.
    h.ctx_mut().change_settings(|s| s.voices = false).unwrap();
    h.wait(0.0).clear_audio().keys("f");
    h.ctx_mut().play_voice(&lines[0].0);
    h.wait(0.0);
    assert_eq!(
        voice_requests(&h),
        [] as [shuyi_ui::audio::AudioRequest<trpg_content::Variant>; 0]
    );
    assert_eq!(h.sounds(), ["menu_select"]);
}

#[test]
fn stop_voice_reaches_the_frame_output() {
    let mut h = on_voice_test();
    h.clear_audio();
    h.ctx_mut().stop_voice();
    h.wait(0.0);
    assert_eq!(voice_requests(&h), [AudioRequest::StopVoice]);
    assert!(
        h.music_commands().is_empty(),
        "voices leave the music alone"
    );
}

/// Each frame carries the voice volume setting for `app` (ticket 0826),
/// that percent of full (ticket 0882): 0 is silent.
#[test]
fn frames_carry_the_voice_volume() {
    for (setting, gain) in [(50, linear(50)), (0, Gain::SILENT), (100, Gain::FULL)] {
        let mut ctx = trpg_ui::Ctx::embedded().unwrap();
        ctx.change_settings(|s| s.volumes.set(VOICE, setting))
            .unwrap();
        let mut game = trpg_ui::game::start(ctx);
        let out = game.frame(&[], 0.0).gains.voice();
        assert_eq!(out, gain, "{setting}");
    }
}

/// Acceptance (0882): a music volume is that percent of full, through the
/// game's own frames: 20 plays at 20% (819 of 4096, within a unit), 1 at
/// 1%, 100 at full and 0 silent, and a saved version 4 profile at 20
/// loads at 20 and plays at 20%.
#[test]
fn a_music_volume_plays_at_that_percent_of_full() {
    let music_at = |ctx: trpg_ui::Ctx| trpg_ui::game::start(ctx).frame(&[], 0.0).gains.group(MUSIC);
    for v in 0..=100_u8 {
        let mut ctx = trpg_ui::Ctx::embedded().unwrap();
        ctx.change_settings(|s| {
            s.volumes.set(MASTER, 100);
            s.volumes.set(MUSIC, v);
        })
        .unwrap();
        let want = u32::from(v) * u32::from(Gain::UNIT);
        let got = u32::from(music_at(ctx).get()) * 100;
        assert!(got.abs_diff(want) <= 100, "music {v}: {got} against {want}");
    }
    let named = [(20, 819), (1, 41), (100, Gain::UNIT), (0, 0)];
    for (v, units) in named {
        let mut ctx = trpg_ui::Ctx::embedded().unwrap();
        ctx.change_settings(|s| s.volumes.set(MUSIC, v)).unwrap();
        assert_eq!(music_at(ctx), Gain::new(units), "music {v}");
    }
    let saved = r#"Settings(version: 4, volumes: {"music": 20})"#;
    let settings = trpg_ui::settings::Settings::from_ron(saved).unwrap();
    assert_eq!(settings.volumes.get(MUSIC), Some(20));
    let mut ctx = trpg_ui::Ctx::embedded().unwrap();
    ctx.change_settings(|s| *s = settings).unwrap();
    assert_eq!(music_at(ctx), Gain::new(819));
}

/// The test scene's first line has a clip: what a build with a `voice/`
/// folder hands over at launch.
fn with_a_voice(h: &mut Harness) -> LineId {
    let lines = lines(h);
    let source = manifest(&[(&lines[0].0, &lines[0].1)]);
    h.ctx_mut().set_voice_manifest(&source);
    lines[0].0.clone()
}

/// Acceptance (1771): New Game goes from the familiarity question to the
/// lead and back, with voice clips and without; the voices stay on.
#[test]
fn the_new_game_never_asks_about_voices() {
    for clips in [false, true] {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        if clips {
            with_a_voice(&mut h);
        }
        assert_eq!(h.game().ctx().has_voices(), clips);
        // New Game, Classic, "Not familiar".
        h.keys("f f f");
        assert_eq!(h.screens(), ["title", "game_flow", "lead_select"]);
        h.keys("d");
        assert_eq!(h.screens(), ["title", "game_flow", "familiarity"]);
        h.keys("f");
        assert_eq!(h.top_screen(), "lead_select");
        assert!(h.game().ctx().settings().voices);
    }
}

/// Options from the title with a voice clip found, focused on `row`, and
/// the clip's line.
fn options_on(row: Row) -> (Harness, LineId) {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let line = with_a_voice(&mut h);
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    let rows = shown_rows(h.game().ctx());
    let at = rows.iter().position(|&r| r == row);
    let at = at.unwrap_or_else(|| panic!("no {row:?} row in {rows:?}"));
    h.keys(&vec!["Down"; at].join(" "));
    (h, line)
}

/// Acceptance (0826): the Voices row turns voices off (stopping the clip
/// playing; none is asked for after) and on; the voice volume changes
/// what `app` plays at, 0 silent; the log's row turns hover voices off;
/// all three survive a restart.
#[test]
fn the_voice_rows_switch_set_the_volume_and_persist() {
    let (mut h, line) = options_on(Row::Voices);
    // Nick's start, the top (0879).
    assert_eq!(h.gain(VOICE), linear(100));
    // Off: the voice playing stops, and nothing plays.
    h.ctx_mut().play_voice(&line);
    h.wait(0.0).clear_audio().keys("Left");
    assert!(!h.game().ctx().settings().voices);
    assert_eq!(voice_requests(&h), [AudioRequest::StopVoice]);
    h.clear_audio();
    h.ctx_mut().play_voice(&line);
    h.wait(0.0);
    assert_eq!(voice_requests(&h), [] as [AudioRequest; 0]);
    // The volume: the slider, then 0 by the box.
    h.keys("Down Left Left");
    assert_eq!(h.gain(VOICE), linear(90));
    h.keys("f").type_text("0").keys("Enter");
    assert_eq!(h.gain(VOICE), Gain::SILENT);
    // Voice on hover in the log, under the volume: off.
    h.keys("Down Left");
    assert_eq!(h.game().ctx().settings().game.log_voice, LogVoice::Off);
    // Kept (Cancel asks, two left is Keep), then a restart.
    h.keys("d Left Left f");
    let mut h = Harness::with_storage(h.into_storage());
    h.wait(trpg_ui::harness::FRAME_DT);
    let s = h.game().ctx().settings().clone();
    assert_eq!(
        (s.voices, s.volumes.get(VOICE), s.game.log_voice),
        (false, Some(0), LogVoice::Off)
    );
    assert_eq!(h.gain(VOICE), Gain::SILENT);
}

/// How far the music dips under a voice: `audio.ron`'s `ducks` rule
/// (ticket 0865), 6 dB on the engine's decibel curve, which a dip keeps
/// while the volumes are straight percentages (0882).
const DUCK_TO: u8 = 90;

/// The music volume these tests set: not full, so the dip is seen to be
/// a fraction of the player's own volume.
const MUSIC_VOLUME: u8 = 70;

/// The debug menu's Voice test, with the test scene's first line voiced,
/// each clip `seconds` long, the music at [`MUSIC_VOLUME`] and the master
/// volume full; then `settings` changed. Returns the voiced line.
fn ducking_setup(
    seconds: f32,
    settings: impl FnOnce(&mut trpg_ui::settings::Settings),
) -> (Harness, LineId) {
    let mut h = on_voice_test();
    let line = with_a_voice(&mut h);
    h.voice_length(seconds);
    let changed = h.ctx_mut().change_settings(|s| {
        s.volumes.set(MUSIC, MUSIC_VOLUME);
        s.volumes.set(MASTER, 100);
        settings(s);
    });
    assert!(changed.is_ok(), "{changed:?}");
    h.wait(0.0);
    assert_eq!(h.gain(MUSIC), linear(MUSIC_VOLUME), "full before");
    (h, line)
}

/// Acceptance (0865): the music's gain goes down to `loudness(to)` of the
/// player's volume while a voiced line plays (over `attack_ms`), stays
/// there, and comes back over `release_ms` after the line ends.
#[test]
fn the_music_dips_under_a_voiced_line_and_comes_back() {
    let (mut h, line) = ducking_setup(1.0, |_| {});
    let full = linear(MUSIC_VOLUME);
    let ducked = full.times(loudness(DUCK_TO));
    h.ctx_mut().play_voice(&line);
    h.wait(0.0);
    assert_eq!(h.voices(), [line.to_string()]);
    // Past the 150 ms attack, and still while the line plays.
    h.wait(0.3);
    assert_eq!(h.gain(MUSIC), ducked);
    h.wait(0.5);
    assert_eq!(h.gain(MUSIC), ducked, "down while the line plays");
    // The line ended at 1 s: partway back during the 600 ms release.
    h.wait(0.5);
    let back = h.gain(MUSIC);
    assert!(ducked < back && back < full, "{back:?}");
    // Past the release: full again.
    h.wait(0.5);
    assert_eq!(h.gain(MUSIC), full);
}

/// Acceptance (1332): a place's sound bed dips under a voiced line by the
/// music's numbers: at the music's volume, its gain is the music's at
/// every frame, down, held and back.
#[test]
fn the_ambience_dips_under_a_voiced_line_as_the_music_does() {
    use trpg_content::ambience::AMBIENCE;
    let (mut h, line) = ducking_setup(1.0, |s| s.volumes.set(AMBIENCE, MUSIC_VOLUME));
    assert_eq!(h.gain(AMBIENCE), linear(MUSIC_VOLUME));
    h.ctx_mut().play_voice(&line);
    let mut dipped = false;
    for _ in 0..150 {
        h.frame(&[], trpg_ui::harness::FRAME_DT);
        assert_eq!(h.gain(AMBIENCE), h.gain(MUSIC));
        dipped |= h.gain(AMBIENCE) < linear(MUSIC_VOLUME);
    }
    assert!(dipped, "it went down under the line");
    assert_eq!(h.gain(AMBIENCE), linear(MUSIC_VOLUME), "and came back");
}

/// The music's gain at every frame of two seconds after the test line is
/// asked for.
fn music_gains_after_asking(h: &mut Harness, line: &LineId) -> Vec<Gain> {
    h.ctx_mut().play_voice(line);
    (0..120)
        .map(|_| h.frame(&[], trpg_ui::harness::FRAME_DT).gain(MUSIC))
        .collect()
}

/// Acceptance (0865): with voices off, the line is never played and the
/// music never moves.
#[test]
fn with_voices_off_the_music_doesnt_dip() {
    let (mut h, line) = ducking_setup(1.0, |s| s.voices = false);
    let gains = music_gains_after_asking(&mut h, &line);
    assert_eq!(h.voices(), [] as [String; 0]);
    assert!(
        gains.iter().all(|&g| g == linear(MUSIC_VOLUME)),
        "{gains:?}"
    );
}

/// Acceptance (0865): a voice the player turned down to 0 plays, but
/// lowers nothing.
#[test]
fn with_the_voice_volume_at_0_the_music_doesnt_dip() {
    let (mut h, line) = ducking_setup(1.0, |s| s.volumes.set(VOICE, 0));
    let gains = music_gains_after_asking(&mut h, &line);
    assert_eq!(h.voices(), [line.to_string()], "the clip still plays");
    assert!(
        gains.iter().all(|&g| g == linear(MUSIC_VOLUME)),
        "{gains:?}"
    );
}

/// Acceptance (0865): a line with no clip plays nothing and lowers nothing.
#[test]
fn a_line_with_no_clip_doesnt_dip_the_music() {
    let (mut h, _) = ducking_setup(1.0, |_| {});
    let unvoiced = lines(&h)[2].0.clone();
    let gains = music_gains_after_asking(&mut h, &unvoiced);
    assert_eq!(h.voices(), [] as [String; 0]);
    assert!(
        gains.iter().all(|&g| g == linear(MUSIC_VOLUME)),
        "{gains:?}"
    );
}

// ---- A scene's first lines kept before it starts (1293) --------------------

/// Puts scene `id` in `ctx`'s content as plain narration, one line per
/// text, and returns its lines.
pub(crate) fn plain_scene(
    ctx: &mut trpg_ui::Ctx,
    id: &str,
    texts: &[&str],
) -> Vec<(LineId, String)> {
    let mut source = format!("@scene {id}\n");
    for t in texts {
        source.push_str("> ");
        source.push_str(t);
        source.push('\n');
    }
    source.push_str("@end\n");
    let (parsed, errors) = trpg_content::dialogue::parse_dlg("t.dlg", &source);
    assert_eq!(errors, []);
    let scene = parsed.into_iter().next().map(|p| p.scene);
    let scene = scene.unwrap_or_else(|| panic!("no scene in {source}"));
    let lines = scene.lines();
    let lines = lines.iter().map(|l| (l.id.clone(), l.text.to_owned()));
    let lines = lines.collect();
    ctx.game.content.dialogue.scenes.insert(id.into(), scene);
    lines
}

/// The test chapter's intro (4 lines) and a chapter `test2` after it, its
/// intro `test_two` (4 lines), every line with a clip; the two intros'
/// line ids.
fn two_voiced_chapters(ctx: &mut trpg_ui::Ctx) -> (Vec<LineId>, Vec<LineId>) {
    let one = plain_scene(ctx, "test_intro", &["One.", "Two.", "Three.", "Four."]);
    let two = plain_scene(ctx, "test_two", &["Five.", "Six.", "Seven.", "Eight."]);
    let chapters = &mut ctx.game.content.chapters;
    let mut next = chapters["test"].clone();
    next.id = "test2".into();
    next.intro_scenes = vec!["test_two".into()];
    next.next = None;
    chapters.insert("test2".into(), next);
    if let Some(test) = chapters.get_mut("test") {
        test.next = Some("test2".into());
    }
    let clips: Vec<_> = one
        .iter()
        .chain(&two)
        .map(|(l, t)| (l, t.as_str()))
        .collect();
    ctx.set_voice_manifest(&manifest(&clips));
    assert_eq!(ctx.take_warnings(), [] as [String; 0]);
    let ids = |lines: Vec<(LineId, String)>| lines.into_iter().map(|(l, _)| l).collect();
    (ids(one), ids(two))
}

pub(crate) fn keep(lines: &[LineId]) -> AudioRequest {
    let lines = lines.iter().map(|l| (l.clone(), Variant::None)).collect();
    AudioRequest::KeepVoices { lines }
}

/// The sets kept so far, in order.
pub(crate) fn kept(h: &Harness) -> Vec<AudioRequest> {
    let keeps = h.audio_requests().into_iter();
    keeps
        .filter(|r| matches!(r, AudioRequest::KeepVoices { .. }))
        .collect()
}

/// The last set kept before `line` was first asked for, and whether it
/// was asked for at all.
pub(crate) fn kept_before_playing(h: &Harness, line: &LineId) -> Option<AudioRequest> {
    let requests = h.audio_requests();
    let at = requests.iter().position(|r| *r == play(line))?;
    requests[..at]
        .iter()
        .rfind(|r| matches!(r, AudioRequest::KeepVoices { .. }))
        .cloned()
}

/// Acceptance (1293): the title keeps New Game's opening scene's first 3
/// lines, and they are still kept, through the questions and the lead,
/// when the scene asks for its first.
#[test]
fn the_opening_scenes_first_line_is_kept_before_its_box_asks_for_it() {
    let mut intro = Vec::new();
    let mut h = Harness::with_layout_and(RIGHT_HANDED, |ctx| {
        intro = two_voiced_chapters(ctx).0;
    });
    h.wait(0.0);
    assert_eq!(kept(&h), [keep(&intro[..3])]);
    // New Game, Classic, "Not familiar", a lead, then the chapter's title
    // card (0812).
    h.keys("f f f Up f");
    assert_eq!(h.top_screen(), "chapter_card");
    h.keys("f");
    assert_eq!(h.top_screen(), "dialogue");
    assert_eq!(
        kept_before_playing(&h, &intro[0]),
        Some(keep(&intro[..3])),
        "{:?}",
        h.audio_requests()
    );
}

/// Acceptance (1293): the Load Game list keeps New Game's and each save's
/// first lines; loading a save narrows the set to its scene's, before its
/// box asks for the first.
#[test]
fn the_load_list_keeps_each_saves_first_lines_and_a_pick_narrows_them() {
    let mut lines = (Vec::new(), Vec::new());
    let mut h = Harness::with_layout_and(RIGHT_HANDED, |ctx| {
        lines = two_voiced_chapters(ctx);
        let content = &ctx.game.content;
        let campaign =
            trpg_content::new_campaign(content, GameMode::Classic, ctx.game.lead.clone());
        let file = SaveFile::chapter_cleared(campaign);
        save::write(&mut ctx.storage, &slot_key(1), &file).unwrap();
    });
    let (one, two) = lines;
    h.wait(0.0).clear_audio();
    // Load Game.
    h.keys("Down f");
    h.wait(0.0);
    assert_eq!(h.top_screen(), "save_slots");
    let both: Vec<LineId> = one[..3].iter().chain(&two[..3]).cloned().collect();
    assert_eq!(kept(&h), [keep(&both)]);
    // Its slot, then the next chapter's title card (0812): the set is
    // the save's alone from there.
    h.clear_audio().keys("f");
    assert_eq!(h.top_screen(), "chapter_card");
    assert_eq!(kept(&h), [keep(&two[..3])]);
    h.keys("f");
    assert_eq!(h.top_screen(), "dialogue");
    assert_eq!(kept_before_playing(&h, &two[0]), Some(keep(&two[..3])));
}
