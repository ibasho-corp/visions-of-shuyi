use trpg_content::CreditEntry;

use super::*;
use crate::audio::AudioRequest;
use crate::screen::tests::ctx;

pub(super) fn entry(group: CreditGroup, title: &str) -> CreditEntry {
    CreditEntry::new(
        group,
        title,
        "Ann",
        "CC0-1.0",
        format!("https://example.org/{title}"),
    )
}

/// A context whose credits are `entries`.
pub(super) fn ctx_with(entries: Vec<CreditEntry>) -> Ctx {
    let mut c = ctx();
    c.game.content.credits = Credits::new(entries);
    c
}

/// The rows of [`long_list`] more than fit: how far it scrolls.
const MORE: usize = 61 - LIST_H;

/// `n` rows' or steps' time, at `secs` each.
fn secs(n: usize, secs: f32) -> f32 {
    f32::from(u16::try_from(n).unwrap()) * secs
}

fn texts(s: &CreditsScreen) -> Vec<&str> {
    s.rows.iter().map(|(_, t)| t.as_str()).collect()
}

pub(super) fn input(actions: &[Action]) -> FrameInput {
    FrameInput::new(actions.to_vec(), 0.0, vec![])
}

/// The sounds an update with `actions` plays, as cue names.
fn sounds_of(s: &mut CreditsScreen, c: &mut Ctx, actions: &[Action]) -> Vec<String> {
    s.update(c, &input(actions));
    c.audio
        .take()
        .iter()
        .filter(|r| matches!(r, AudioRequest::PlaySound { .. }))
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect()
}

/// The tests (and the game flow) reach the screen through `as_any`.
#[test]
fn it_can_be_found_by_its_type() {
    let s = CreditsScreen::new(&ctx());
    let any = Screen::as_any(&s).expect("opts into as_any");
    assert!(any.downcast_ref::<CreditsScreen>().is_some());
}

#[test]
fn rows_group_the_entries_under_headings() {
    use CreditRowKind::{Detail, Entry, Heading};
    let c = ctx_with(vec![
        entry(CreditGroup::Music, "One"),
        entry(CreditGroup::Music, "Two"),
        entry(CreditGroup::Fonts, "Font"),
    ]);
    let s = CreditsScreen::new(&c);
    assert_eq!(
        texts(&s),
        [
            "Music",
            "",
            "\"One\" by Ann",
            "CC0-1.0 · https://example.org/One",
            "",
            "\"Two\" by Ann",
            "CC0-1.0 · https://example.org/Two",
            "",
            "Fonts",
            "",
            "\"Font\" by Ann",
            "CC0-1.0 · https://example.org/Font",
        ]
    );
    let kinds: Vec<CreditRowKind> = s.rows.iter().map(|&(k, _)| k).collect();
    assert_eq!(
        kinds,
        [
            Heading, Heading, Entry, Detail, Entry, Entry, Detail, Entry, Heading, Heading, Entry,
            Detail
        ]
    );
    assert_eq!(
        CreditsScreen::new(&ctx_with(vec![])).rows,
        [] as [(crate::screens::credits::CreditRowKind, String); 0]
    );
}

#[test]
fn every_group_has_its_heading() {
    let c = ctx();
    let headings: Vec<&str> = CreditGroup::ALL
        .iter()
        .map(|&g| c.text(heading(g)))
        .collect();
    assert_eq!(
        headings,
        ["Music", "Sound effects", "Art", "Fonts", "Software"]
    );
}

/// 20 entries: 2 + 20 × 3 − 1 = 61 rows, [`MORE`] more than fit.
pub(super) fn long_list() -> Ctx {
    ctx_with(
        (0..20)
            .map(|i| entry(CreditGroup::Music, &format!("Track{i:02}")))
            .collect(),
    )
}

#[test]
fn scrolling_moves_a_row_at_a_time_and_stops_at_the_ends() {
    use Action::{CursorDown, CursorUp};
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    assert_eq!(s.rows.len(), 61);
    assert_eq!((s.top, s.max_top()), (0, MORE));
    assert!(!s.more_above() && s.more_below());
    // Already at the top: nothing moves, no sound.
    assert_eq!(
        sounds_of(&mut s, &mut c, &[CursorUp]),
        [] as [std::string::String; 0]
    );
    assert_eq!(s.top, 0);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[CursorDown, CursorDown]),
        ["menu_move"; 2]
    );
    assert_eq!(s.top, 2);
    assert!(s.more_above() && s.more_below());
    assert_eq!(sounds_of(&mut s, &mut c, &[CursorUp]), ["menu_move"]);
    assert_eq!(s.top, 1);
    s.update(&mut c, &input(&[CursorDown; MORE - 2]));
    assert_eq!(s.top, MORE - 1);
    assert!(s.more_below());
    c.audio.take();
    // The last step down, then the bottom: no further, no sound.
    assert_eq!(
        sounds_of(&mut s, &mut c, &[CursorDown, CursorDown, CursorDown]),
        ["menu_move"]
    );
    assert_eq!(s.top, MORE);
    assert!(s.more_above() && !s.more_below());
}

#[test]
fn a_short_list_does_not_scroll() {
    let mut c = ctx_with(vec![entry(CreditGroup::Fonts, "Font")]);
    let mut s = CreditsScreen::new(&c);
    assert!(!s.more_above() && !s.more_below());
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::CursorDown]),
        [] as [std::string::String; 0]
    );
    assert_eq!(s.top, 0);
    let view = s.view(&c);
    assert!(!view.more_above && !view.more_below);
    // A list of exactly the rows that fit doesn't scroll either: 2 +
    // n × 3 − 1 rows, and one more for each of the first entries whose
    // title takes two.
    let (n, two) = ((LIST_H - 1) / 3, (LIST_H - 1) % 3);
    let long = "word ".repeat(width(CreditRowKind::Entry) / 5 + 1);
    let fits = ctx_with(
        (0..n)
            .map(|i| {
                let title = if i < two { &long } else { "Track" };
                let mut e = entry(CreditGroup::Music, &format!("{title} {i}"));
                e.source = format!("https://example.org/{i}");
                e
            })
            .collect(),
    );
    let s = CreditsScreen::new(&fits);
    assert_eq!(s.rows.len(), LIST_H);
    assert!(!s.more_below());
}

#[test]
fn cancel_closes_with_the_cancel_sound_and_other_actions_do_nothing() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    assert_eq!(s.name(), "credits");
    assert!(!s.is_overlay());
    let others = [Action::CursorLeft, Action::CursorRight, Action::Info];
    assert_eq!(
        sounds_of(&mut s, &mut c, &others),
        [] as [std::string::String; 0]
    );
    assert!(s.is_rolling());
    assert_eq!(s.top, 0);
    // Actions after Cancel are dropped.
    let actions = [Action::CursorDown, Action::Cancel, Action::CursorDown];
    assert_eq!(format!("{:?}", s.update(&mut c, &input(&actions))), "Pop");
    assert_eq!(s.top, 1);
    let sounds: Vec<String> = c
        .audio
        .take()
        .iter()
        .filter_map(|r| r.cue().map(str::to_owned))
        .collect();
    assert_eq!(sounds, ["menu_move", "menu_cancel"]);
}

#[test]
fn help_names_the_layout_keys_and_what_confirm_does() {
    let mut c = ctx();
    let mut s = CreditsScreen::new(&c);
    assert_eq!(s.help(&c).plain(), "arrows scroll · f pause · d back");
    s.update(&mut c, &input(&[Action::Confirm]));
    assert_eq!(s.help(&c).plain(), "arrows scroll · f auto-scroll · d back");
    c.use_layout(crate::input::LEFT_HANDED);
    assert_eq!(
        s.help(&c).plain(),
        "w\u{a0}a\u{a0}s\u{a0}d scroll · j auto-scroll · k back"
    );
}

/// An update with no actions after `dt` seconds.
fn pass(s: &mut CreditsScreen, c: &mut Ctx, dt: f32) {
    s.update(c, &FrameInput::new(vec![], dt, vec![]));
}

#[test]
fn the_list_rolls_a_row_every_half_second_after_a_rest() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    assert!(s.is_rolling());
    pass(&mut s, &mut c, 1.5);
    assert_eq!(s.top, 0, "resting at the top");
    pass(&mut s, &mut c, 0.5);
    assert_eq!(s.top, 1, "the rest is over at exactly 2 s");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 2);
    // A long frame rolls every row it covers.
    pass(&mut s, &mut c, 2.0);
    assert_eq!(s.top, 6);
    // Rolling is silent (only the music was asked for).
    let sounds = c.audio.take();
    assert!(
        sounds
            .iter()
            .all(|r| !matches!(r, AudioRequest::PlaySound { .. })),
        "{sounds:?}"
    );
    // A frame time that isn't a number changes nothing.
    pass(&mut s, &mut c, f32::NAN);
    pass(&mut s, &mut c, f32::INFINITY);
    assert_eq!(s.top, 6);
    pass(&mut s, &mut c, 0.5);
    assert_eq!(s.top, 7);
}

#[test]
fn at_the_bottom_the_list_rests_then_starts_again_from_the_top() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    // 2 s rest, then a row every half second: the last lands at 2 s and
    // all but one of them.
    pass(&mut s, &mut c, 2.0 + secs(MORE - 1, 0.5) - 0.25);
    assert_eq!(s.top, MORE - 1);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, MORE);
    assert!(!s.more_below());
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, MORE, "resting at the bottom");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 0, "back to the top after 2 s");
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, 0, "resting at the top again");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
}

#[test]
fn a_frame_rolls_at_most_once_round_the_list() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 2.0);
    assert_eq!(s.top, 1);
    // From row 1 with half a second to go, once round the list is the
    // rows down, the jump to the top (after a rest), and row 1 again
    // (after another), due this long from now. A frame a quarter second
    // longer does exactly that.
    let round = secs(MORE - 1, 0.5) + 2.0 + 2.0;
    pass(&mut s, &mut c, round + 0.25);
    assert_eq!(s.top, 1);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 2, "the next row was a quarter second away");

    // A frame that reaches past those steps (here, to the moment the
    // next is due) puts the list back at the top, resting.
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 2.0);
    pass(&mut s, &mut c, round + 0.5);
    assert_eq!(s.top, 0);
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, 0, "resting");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);

    // So does a frame time far too large to count rows by.
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 5.0);
    assert_eq!(s.top, 7);
    pass(&mut s, &mut c, 1.0e30);
    assert_eq!(s.top, 0);
    pass(&mut s, &mut c, 1.75);
    assert_eq!(s.top, 0, "resting");
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 1);
}

#[test]
fn a_list_that_fits_does_not_roll() {
    let mut c = ctx_with(vec![entry(CreditGroup::Fonts, "Font")]);
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 60.0);
    assert_eq!(s.top, 0);
    assert!((s.wait - REST_SECS).abs() < f32::EPSILON);
}

#[test]
fn confirm_stops_the_rolling_and_starts_it_again() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 3.0);
    assert_eq!(s.top, 3);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::Confirm]),
        ["menu_select"]
    );
    assert!(!s.is_rolling());
    pass(&mut s, &mut c, 10.0);
    assert_eq!(s.top, 3, "stopped");
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::Confirm]),
        ["menu_select"]
    );
    assert!(s.is_rolling());
    // It goes on from where it is, half a second later.
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 3);
    pass(&mut s, &mut c, 0.25);
    assert_eq!(s.top, 4);
}

#[test]
fn scrolling_by_hand_stops_the_rolling() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    pass(&mut s, &mut c, 3.0);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::CursorUp]),
        ["menu_move"]
    );
    assert_eq!(s.top, 2);
    assert!(!s.is_rolling());
    pass(&mut s, &mut c, 10.0);
    assert_eq!(s.top, 2);
    // Down stops it too, and so does Up with nowhere to go.
    let mut s = CreditsScreen::new(&c);
    s.update(&mut c, &input(&[Action::CursorDown]));
    assert_eq!((s.top, s.is_rolling()), (1, false));
    c.audio.take();
    let mut s = CreditsScreen::new(&c);
    assert_eq!(
        sounds_of(&mut s, &mut c, &[Action::CursorUp]),
        [] as [std::string::String; 0]
    );
    assert_eq!((s.top, s.is_rolling()), (0, false));
    // The frame's time passes before its keys: the row that was due
    // rolls, then Down scrolls one more.
    let mut s = CreditsScreen::new(&c);
    s.update(
        &mut c,
        &FrameInput::new(vec![Action::CursorDown], 2.0, vec![]),
    );
    assert_eq!(s.top, 2);
}

#[test]
fn the_screen_asks_for_the_title_music_once() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    let music = |c: &mut Ctx| -> Vec<String> {
        c.audio
            .take()
            .iter()
            .filter(|r| !matches!(r, AudioRequest::PlaySound { .. }))
            .map(|r| r.cue().unwrap_or("-").to_owned())
            .collect()
    };
    pass(&mut s, &mut c, 0.0);
    assert_eq!(music(&mut c), [TITLE_MUSIC]);
    pass(&mut s, &mut c, 1.0);
    s.update(&mut c, &input(&[Action::Confirm, Action::CursorDown]));
    assert_eq!(music(&mut c), [] as [std::string::String; 0]);
}

/// The real list: every entry's four parts are on a row.
#[test]
fn the_games_credits_show_title_author_license_and_link() {
    let c = ctx();
    let s = CreditsScreen::new(&c);
    // Joined, so a wrapped line reads on.
    let all = texts(&s).join(" ");
    assert!(c.game.content.credits.entries.len() > 30);
    for e in &c.game.content.credits.entries {
        assert!(all.contains(&format!("\"{}\" by {}", e.title, e.author)));
        // The link may be wrapped; its start follows the license.
        let start: String = e.source.chars().take(40).collect();
        assert!(
            all.contains(&format!("{}{SEPARATOR}{start}", e.license)),
            "{e:?}"
        );
    }
    assert_eq!(texts(&s)[0], "Music");
    assert!(texts(&s).contains(&"Sound effects"));
    assert!(texts(&s).contains(&"Fonts"));
    assert!(!texts(&s).contains(&"Software"), "hidden for now");
    // No bought art in a gate: the free campfire (ticket 0922), the
    // dialogue portraits' CC0 frame (1381) and the menus' CC0 hand (1382)
    // are the Art section's works.
    let art = c.game.content.credits.in_group(CreditGroup::Art).count();
    assert_eq!(art, 3);
    assert!(texts(&s).contains(&"Art"));
}

/// The voices are credited, as AI-generated and by their tools, after the
/// art and only when the game found clips (ticket 0722).
#[test]
fn the_voices_are_credited_only_when_there_are_clips() {
    let mut c = ctx_with(vec![
        entry(CreditGroup::Art, "Pics"),
        entry(CreditGroup::Fonts, "Font"),
    ]);
    let without = CreditsScreen::new(&c);
    assert!(!texts(&without).contains(&"Voices"));
    assert!(!texts(&without).join(" ").contains("Qwen3-TTS"));
    let (manifest, _) = crate::screen::tests::test_voices(&c, &[0]);
    c.set_voice_manifest(&manifest);
    assert!(c.has_voices());
    let with = CreditsScreen::new(&c);
    let rows = texts(&with);
    let at = |text: &str| rows.iter().position(|r| *r == text).expect(text);
    assert!(at("\"Pics\" by Ann") < at("Voices") && at("Voices") < at("Fonts"));
    assert_eq!(
        rows[at("Voices")..at("Fonts")],
        [
            "Voices",
            "",
            "Voices generated with AI: Qwen3-TTS, Chatterbox.",
            "We hope to replace these with a human cast.",
            "",
            "\"Qwen3-TTS\" by the Qwen team, Alibaba Cloud",
            "Apache-2.0 · https://github.com/QwenLM/Qwen3-TTS",
            "",
            "\"Chatterbox\" by Resemble AI",
            "MIT · https://github.com/resemble-ai/chatterbox",
            "",
        ]
    );
    // With no art (a build without the bought files), still after where
    // it would be.
    let mut plain = ctx_with(vec![entry(CreditGroup::Fonts, "Font")]);
    plain.set_voice_manifest(&manifest);
    assert_eq!(texts(&CreditsScreen::new(&plain))[0], "Voices");
}

#[test]
fn long_lines_wrap_to_the_width_of_their_kind() {
    // A title longer than a row holds, and a link longer than two.
    let mut long = entry(
        CreditGroup::Music,
        &"word ".repeat(width(CreditRowKind::Entry) / 5 + 2),
    );
    let link = "x".repeat(width(CreditRowKind::Detail));
    long.source = format!("https://example.org/{link}");
    let c = ctx_with(vec![long]);
    let s = CreditsScreen::new(&c);
    // The title wraps at a space; the link is cut at the edge.
    assert_eq!(s.rows.len(), 2 + 2 + 3);
    for (kind, text) in &s.rows {
        assert!(text.chars().count() <= width(*kind), "{text:?}");
    }
    assert_eq!(s.rows[4].1, "CC0-1.0 ·");
    assert_eq!(s.rows[5].1.chars().count(), width(CreditRowKind::Detail));
}

/// The first frame of a long list: its first rows, a screenful of them,
/// with more below.
#[test]
fn the_view_is_a_screenful_of_rows_from_the_top() {
    let c = long_list();
    let s = CreditsScreen::new(&c);
    let view = s.view(&c);
    assert_eq!(view.title, "Credits");
    assert_eq!(view.rows.len(), LIST_H);
    let shown: Vec<_> = view
        .rows
        .iter()
        .take(5)
        .map(|r| (r.kind, r.text.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            (CreditRowKind::Heading, "Music"),
            (CreditRowKind::Heading, ""),
            (CreditRowKind::Entry, "\"Track00\" by Ann"),
            (
                CreditRowKind::Detail,
                "CC0-1.0 · https://example.org/Track00"
            ),
            (CreditRowKind::Entry, ""),
        ]
    );
    // A screenful of rows: the last second line shown is entry k's.
    let k = (LIST_H - 4) / 3;
    assert_eq!(
        view.rows[3 + 3 * k].text,
        format!("CC0-1.0 · https://example.org/Track{k:02}")
    );
    assert!(!view.more_above && view.more_below);
    assert_eq!(view.help, s.help(&c));
}

#[test]
fn the_view_scrolls_with_the_list_and_says_where_it_goes_on() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    s.update(&mut c, &input(&[Action::CursorDown; 3]));
    let view = s.view(&c);
    assert_eq!(view.rows[0].text, "CC0-1.0 · https://example.org/Track00");
    assert!(view.more_above && view.more_below);
    s.update(&mut c, &input(&[Action::CursorDown; 40]));
    let view = s.view(&c);
    assert_eq!(view.rows.len(), LIST_H);
    assert_eq!(
        view.rows.last().unwrap().text,
        "CC0-1.0 · https://example.org/Track19"
    );
    assert!(view.more_above && !view.more_below);
}

#[test]
fn a_list_that_fits_is_all_in_the_view() {
    let c = ctx_with(vec![entry(CreditGroup::Fonts, "Font")]);
    let view = CreditsScreen::new(&c).view(&c);
    assert_eq!(view.rows.len(), 4);
    assert!(!view.more_above && !view.more_below);
}

#[test]
fn the_view_help_follows_the_rolling() {
    let mut c = ctx();
    let mut s = CreditsScreen::new(&c);
    assert_eq!(s.view(&c).help.plain(), "arrows scroll · f pause · d back");
    s.update(&mut c, &input(&[Action::Confirm]));
    assert_eq!(
        s.view(&c).help.plain(),
        "arrows scroll · f auto-scroll · d back"
    );
}

#[test]
fn credits_declares_its_actions() {
    let screen = CreditsScreen::new(&crate::screen::tests::ctx());
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::CREDITS);
}

/// Ticket 0257: the help line names its keys, each key in a key span, in the order
/// `key_name` names them.
#[test]
fn the_help_line_holds_its_keys_in_order() {
    use crate::widgets::help::{key_spans, spans_of};
    let c = ctx();
    let s = CreditsScreen::new(&c);
    let want = spans_of(c.help_keys(), &["Cursor", "Confirm", "Cancel"]);
    assert_eq!(key_spans(&s.view(&c).help), want);
}
