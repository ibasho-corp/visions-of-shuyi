//! Tests of the talk and characters shots (ticket 0818), on the test
//! cinematic (`assets-test/cinematics/test.ron`): from 6 s, boxes 6 and 7
//! of the test scene for two seconds each ("It's always about you.",
//! "{lead}! You came back for us."); from 10 s, the lead, the test lord
//! and the test knight crossing from the right for six seconds.

use proptest::prelude::*;
use trpg_content::{LangCode, Present, Side};
use trpg_core::CharacterId;

use super::faces::{FACE_SPACING, FaceLook, faces, first_x};
use super::talk::{HOLD_SHARE, boxes, talk_at};
use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::input::Action;
use crate::screen::tests::ctx;
use crate::screen::{FrameInput, Screen};
use crate::screens::dialogue::DialogueScreen;
use crate::screens::dialogue::glyph::{FRAME, TEXT_BOX};
use crate::settings::TextSpeed;

const SCREEN: Rect = crate::console::PC_SCREEN;

fn player(ctx: &Ctx) -> CinematicPlayer {
    CinematicPlayer::new(ctx, "test", None).unwrap()
}

fn mara() -> LeadProfile {
    LeadProfile::new("Mara", LeadGender::Female)
}

/// `player`'s frame at `t`, over a stale buffer.
fn draw(ctx: &Ctx, player: &CinematicPlayer, t: f32) -> GlyphBuffer {
    let p = &ctx.palette;
    let stale = Cell::new('x', p.get(UiColor::Enemy), p.get(UiColor::PanelBg));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    player.draw(ctx, t, 1.0, &mut buf);
    buf
}

/// Row `y` of `buf` as text.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).unwrap().glyph)
        .collect()
}

/// The first text row of `buf`'s text box, without the box's border.
fn text_row(buf: &GlyphBuffer) -> String {
    let row = row(buf, TEXT_BOX.y + 2);
    row.trim_matches(|c: char| c == '│' || c == ' ').to_owned()
}

fn with_speed(speed: TextSpeed) -> Ctx {
    let mut ctx = ctx();
    ctx.change_settings(|s| s.text_speed = speed).unwrap();
    ctx
}

#[test]
fn each_box_types_out_then_holds_for_its_share_of_the_shot() {
    // Two boxes over four seconds at 60 characters a second: two seconds
    // each, of which the last third always shows the whole text.
    let at = |seconds: f32| talk_at(seconds / 4.0, 4.0, &[22, 31], Some(60.0));
    assert_eq!(at(0.0), Some((0, 0)));
    assert_eq!(at(0.01), Some((0, 0)));
    assert_eq!(at(0.11), Some((0, 6)));
    assert_eq!(at(0.21), Some((0, 12)));
    assert_eq!(at(0.36), Some((0, 21)));
    // Typed out after 22 / 60 s; held until the box changes.
    assert_eq!(at(0.38), Some((0, 22)));
    assert_eq!(at(1.0), Some((0, 22)));
    assert_eq!(at(1.99), Some((0, 22)));
    assert_eq!(at(2.0), Some((1, 0)));
    assert_eq!(at(2.26), Some((1, 15)));
    assert_eq!(at(2.51), Some((1, 30)));
    assert_eq!(at(2.53), Some((1, 31)));
    assert_eq!(at(3.99), Some((1, 31)));
    // The very end is still the last box.
    assert_eq!(at(4.0), Some((1, 31)));
    // Slower text types slower.
    let slow = |seconds: f32| talk_at(seconds / 4.0, 4.0, &[22, 31], Some(30.0));
    assert_eq!(slow(0.21), Some((0, 6)));
    assert_eq!(slow(0.72), Some((0, 21)));
    assert_eq!(slow(0.75), Some((0, 22)));
    // Instant text is all there from the box's first moment.
    let instant = |seconds: f32| talk_at(seconds / 4.0, 4.0, &[22, 31], None);
    assert_eq!(instant(0.0), Some((0, 22)));
    assert_eq!(instant(2.0), Some((1, 31)));
}

#[test]
fn a_long_box_types_faster_to_be_whole_for_the_last_third() {
    assert!((HOLD_SHARE - 1.0 / 3.0).abs() < f32::EPSILON);
    // One box of 200 characters in three seconds: at 60 a second it would
    // take 3.3 s, so it types in the first two (100 a second).
    let at = |seconds: f32| talk_at(seconds / 3.0, 3.0, &[200], Some(60.0));
    assert_eq!(at(0.0), Some((0, 0)));
    assert_eq!(at(0.505), Some((0, 50)));
    assert_eq!(at(1.005), Some((0, 100)));
    assert_eq!(at(1.985), Some((0, 198)));
    assert_eq!(at(2.0), Some((0, 200)));
    assert_eq!(at(2.5), Some((0, 200)));
    // A box that types in time anyway keeps the player's speed: 90
    // characters at 60 a second, not at the 45 that would fill two seconds.
    let short = |seconds: f32| talk_at(seconds / 3.0, 3.0, &[90], Some(60.0));
    assert_eq!(short(1.005), Some((0, 60)));
    assert_eq!(short(1.6), Some((0, 90)));
}

#[test]
fn talk_timing_never_divides_by_nothing() {
    assert_eq!(talk_at(0.5, 4.0, &[], Some(60.0)), None);
    assert_eq!(talk_at(0.5, 4.0, &[], None), None);
    // A progress that isn't one counts as the start; one past an end, as
    // that end.
    assert_eq!(talk_at(f32::NAN, 4.0, &[9, 9], Some(60.0)), Some((0, 0)));
    assert_eq!(talk_at(-1.0, 4.0, &[9, 9], Some(60.0)), Some((0, 0)));
    assert_eq!(talk_at(7.0, 4.0, &[9, 9], Some(60.0)), Some((1, 9)));
    // A shot of no time, or of a time that isn't one: the text is whole.
    for shot_s in [0.0, -3.0, f32::NAN] {
        assert_eq!(talk_at(0.0, shot_s, &[9], Some(60.0)), Some((0, 9)));
    }
    // A speed that isn't one types at the pace that fills the time.
    for speed in [0.0, -5.0, f32::NAN] {
        let at = talk_at(0.25, 4.0, &[80], Some(speed));
        assert_eq!(at, Some((0, 30)), "{speed}");
    }
    // An empty box is whole at once.
    assert_eq!(talk_at(0.0, 4.0, &[0, 5], Some(60.0)), Some((0, 0)));
}

proptest! {
    #[test]
    fn typed_text_never_passes_its_box_and_never_shrinks_within_one(
        lens in prop::collection::vec(0usize..300, 1..6),
        shot_s in 0.1f32..60.0,
        speed in prop::option::of(1f32..500.0),
        a in 0f32..=1.0,
        b in 0f32..=1.0,
    ) {
        let (early, late) = if a <= b { (a, b) } else { (b, a) };
        let (i, shown) = talk_at(early, shot_s, &lens, speed).unwrap();
        let (j, later) = talk_at(late, shot_s, &lens, speed).unwrap();
        prop_assert!(i < lens.len() && j < lens.len());
        prop_assert!(shown <= lens[i] && later <= lens[j]);
        // Boxes come in order; within one, the text only grows.
        prop_assert!(i <= j);
        if i == j {
            prop_assert!(shown <= later);
        }
        // The last third of a box's share shows it whole.
        #[allow(clippy::cast_precision_loss)]
        let held = (i as f32 + 1.0 - HOLD_SHARE * 0.99) / lens.len() as f32;
        if held < 1.0 {
            let (k, whole) = talk_at(held, shot_s, &lens, speed).unwrap();
            prop_assert_eq!((k, whole), (i, lens[i]));
        }
    }

    #[test]
    fn faces_cross_one_way_at_one_spacing(
        count in 0usize..9,
        a in 0f32..=1.0,
        b in 0f32..=1.0,
        width in 20i32..200,
    ) {
        let (early, late) = if a <= b { (a, b) } else { (b, a) };
        let (x0, step) = first_x(early, count, Side::Right, width, FaceLook::GLYPH);
        let (x1, _) = first_x(late, count, Side::Right, width, FaceLook::GLYPH);
        prop_assert_eq!(step, FACE_SPACING);
        prop_assert!(x1 <= x0 && x0 <= width);
        // From the left it is the mirror picture.
        let (m0, back) = first_x(early, count, Side::Left, width, FaceLook::GLYPH);
        prop_assert_eq!(back, -FACE_SPACING);
        prop_assert_eq!(m0 + FRAME.0, width - x0);
    }
}

#[test]
fn the_boxes_of_a_talk_shot_are_the_scenes_as_the_lead_reads_them() {
    let ctx = ctx();
    let scene = &ctx.game.content.dialogue.scenes["test"];
    let got = boxes(&ctx, scene, &mara(), 6, 2);
    let lines: Vec<_> = got.iter().map(|b| b.lines().to_vec()).collect();
    assert_eq!(
        lines,
        [["It's always about you."], ["Mara! You came back for us."]]
    );
    assert_eq!((got[0].chars(), got[1].chars()), (22, 27));
    // The first boxes: narration under the caption, before anyone is up.
    let opening = boxes(&ctx, scene, &mara(), 0, 2);
    assert_eq!(
        opening[0].lines(),
        ["The rain had not stopped for three days."]
    );
    assert_eq!(opening[1].lines(), ["You're late."]);
    // It stops at the reply choice, and at the scene's end.
    assert_eq!(boxes(&ctx, scene, &mara(), 6, 9).len(), 2);
    assert_eq!(boxes(&ctx, scene, &mara(), 8, 3), []);
    assert_eq!(boxes(&ctx, scene, &mara(), usize::MAX, 3), []);
    assert_eq!(boxes(&ctx, scene, &mara(), 3, 0), []);
    let intro = &ctx.game.content.dialogue.scenes["test_intro"];
    let all = boxes(&ctx, intro, &mara(), 0, 99);
    assert!(!all.is_empty() && all.len() < 99);
    // In the player's language.
    let mut other = crate::screen::tests::ctx();
    other.lang = LangCode::new("test").unwrap();
    let told = boxes(&other, scene, &mara(), 7, 1);
    assert_eq!(told[0].lines(), ["Mara! YOU CAME BACK FOR US."]);
}

#[test]
fn a_narration_box_is_drawn_as_the_dialogue_screen_draws_narration() {
    let ctx = ctx();
    let scene = &ctx.game.content.dialogue.scenes["test"];
    let narration = &boxes(&ctx, scene, &mara(), 0, 1)[0];
    let p = &ctx.palette;
    let blank = Cell::new(' ', p.get(UiColor::Text), p.get(UiColor::Black));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    narration.draw(&ctx, &mara(), 12, &mut buf);
    // Under the caption; one line of narration is dim, on the first row
    // of the text box from the speech column.
    assert_eq!(row(&buf, 0).trim(), "Village of Heth, dusk");
    let typed = row(&buf, TEXT_BOX.y + 2);
    assert_eq!(typed.chars().position(|c| c == 'T'), Some(4));
    assert_eq!(text_row(&buf), "The rain had");
    let fg = buf.get(4, TEXT_BOX.y + 2).unwrap().fg;
    assert_eq!(fg, p.get(UiColor::TextDim));
    // Nobody is up yet: the plates' row, over the text box, is empty.
    assert_eq!(buf.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
    assert_eq!(row(&buf, TEXT_BOX.y - 2).trim(), "");
}

#[test]
fn a_talk_shot_shows_the_box_and_the_text_typed_so_far() {
    let ctx = ctx();
    let player = player(&ctx);
    let talk = player.talk_boxes(1).unwrap();
    assert_eq!(talk.len(), 2);
    assert_eq!(talk[1].lines(), ["Ellery! You came back for us."]);
    assert!(player.talk_boxes(0).is_none() && player.talk_boxes(9).is_none());
    let shown = |ctx: &Ctx, t: f32| match player.frame(ctx, t, SCREEN) {
        Frame::Talk { index, shown } => (index, shown),
        other => panic!("{t}: {other:?}"),
    };
    // Two seconds a box, at the player's text speed.
    assert_eq!(shown(&ctx, 6.0), (0, 0));
    assert_eq!(shown(&ctx, 6.21), (0, 12));
    assert_eq!(shown(&ctx, 7.5), (0, 22));
    assert_eq!(shown(&ctx, 8.0), (1, 0));
    assert_eq!(shown(&ctx, 8.26), (1, 15));
    assert_eq!(shown(&ctx, 9.9), (1, 29));
    assert_eq!(shown(&with_speed(TextSpeed::Slow), 6.21), (0, 6));
    assert_eq!(shown(&with_speed(TextSpeed::Instant), 6.0), (0, 22));
    // A round later, the same.
    assert_eq!(shown(&ctx, 26.21), (0, 12));
    // The text on screen is as much as that.
    let text = |t: f32| text_row(&draw(&ctx, &player, t));
    assert_eq!(text(6.0), "");
    assert_eq!(text(6.21), "It's always");
    assert_eq!(text(7.5), "It's always about you.");
    assert_eq!(text(8.26), "Ellery! You cam");
    assert_eq!(text(9.9), "Ellery! You came back for us.");
}

#[test]
fn a_talk_shot_looks_like_the_dialogue_screen_without_what_waits_for_a_key() {
    // Instant text: every Confirm is the next box.
    let mut ctx = with_speed(TextSpeed::Instant);
    let scene = ctx.game.content.dialogue.scenes["test"].clone();
    let lead = ctx.game.lead.clone();
    let mut screen = DialogueScreen::told(&ctx, &scene, lead.clone(), &Present::Everyone);
    let confirm = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    let player = CinematicPlayer::new(&ctx, "test", Some(lead)).unwrap();
    // The first frame shows the first box whole.
    screen.update(&mut ctx, &FrameInput::new(vec![], 0.0, vec![]));
    for _ in 0..6 {
        screen.update(&mut ctx, &confirm);
    }
    for t in [7.0, 9.0] {
        let mut expected = draw(&ctx, &player, 0.0);
        screen.draw(&ctx, &mut expected);
        let got = draw(&ctx, &player, t);
        // The dialogue screen's `▼` and the key that goes on, at the
        // right of the text box's last row, are not in the shot.
        let right = TEXT_BOX.x + TEXT_BOX.w;
        let last = TEXT_BOX.y + TEXT_BOX.h - 2;
        let marker = |x: i32, y: i32| y == last && (right - 20..right - 2).contains(&x);
        let blank = got.get(4, last).copied();
        for y in 0..i32::from(ConsoleSpec::PC.rows) {
            for x in 0..i32::from(ConsoleSpec::PC.cols) {
                if marker(x, y) {
                    assert_eq!(got.get(x, y).copied(), blank, "({x}, {y})");
                } else {
                    assert_eq!(got.get(x, y), expected.get(x, y), "{t}: ({x}, {y})");
                }
            }
        }
        assert!(row(&expected, last).contains('▼'));
        assert!(!row(&got, last).contains('▼'));
        assert_eq!(got.sprites(), expected.sprites(), "{t}");
        assert!(got.backdrop().is_none());
        screen.update(&mut ctx, &confirm);
    }
    // The next thing in the scene is the reply choice: the shot ended
    // before it.
    assert!(screen.menu().is_some());
}

#[test]
fn a_talk_shot_shows_the_lead_it_was_given() {
    let ctx = ctx();
    let portrait = |id: &str| ctx.game.content.portraits[id].get("neutral").unwrap().image;
    let shown = |lead: Option<LeadProfile>| {
        let player = CinematicPlayer::new(&ctx, "test", lead).unwrap();
        let buf = draw(&ctx, &player, 9.5);
        let images: Vec<_> = buf.sprites().iter().map(|s| s.image).collect();
        let lead = player.lead().clone();
        (text_row(&buf), row(&buf, TEXT_BOX.y - 2), images, lead)
    };
    // The archer who speaks has no portrait: the lead's is the only one.
    let (text, plates, images, lead) = shown(None);
    assert_eq!(text, "Ellery! You came back for us.");
    assert!(plates.contains("Ellery") && plates.contains("Test Archer"));
    assert_eq!(images, [portrait("lead_m")]);
    assert_eq!(lead, LeadProfile::new("Ellery", LeadGender::Male));
    let (text, plates, images, lead) = shown(Some(mara()));
    assert_eq!(text, "Mara! You came back for us.");
    assert!(plates.contains("Mara") && !plates.contains("Ellery"));
    assert_eq!(images, [portrait("lead_f")]);
    assert_eq!(lead, mara());
}

#[test]
fn a_talk_shot_without_its_scene_or_its_boxes_is_blank() {
    let mut ctx = ctx();
    ctx.game.content.dialogue.scenes.remove("test");
    let player = player(&ctx);
    assert_eq!(player.talk_boxes(1), Some(&[][..]));
    assert_eq!(player.frame(&ctx, 7.0, SCREEN), Frame::Blank);
    let buf = draw(&ctx, &player, 7.0);
    let c = |u| ctx.palette.get(u);
    let blank = Cell::new(' ', c(UiColor::Text), c(UiColor::Black));
    for y in 0..i32::from(ConsoleSpec::PC.rows) {
        for x in 0..i32::from(ConsoleSpec::PC.cols) {
            assert_eq!(buf.get(x, y), Some(&blank), "({x}, {y})");
        }
    }
    assert_eq!(buf.items(), []);
}

#[test]
fn faces_cross_from_just_off_one_edge_to_just_off_the_other() {
    // Three faces on 100 columns: 100 + 2 × 50 + 34 columns to go.
    let right = |p: f32| first_x(p, 3, Side::Right, 100, FaceLook::GLYPH);
    assert_eq!(right(0.0), (100, 50));
    assert_eq!(right(0.5), (-17, 50));
    assert_eq!(right(1.0), (-134, 50));
    // The last face's frame (34 wide) is then just off the left edge.
    assert_eq!(right(1.0).0 + 2 * 50 + FRAME.0, 0);
    // In whole cells: 0.29 of 234 is 67.86 columns gone.
    assert_eq!(right(0.29), (33, 50));
    // From the left, the mirror picture: the others follow on its left.
    let left = |p: f32| first_x(p, 3, Side::Left, 100, FaceLook::GLYPH);
    assert_eq!(left(0.0), (-34, -50));
    assert_eq!(left(0.5), (83, -50));
    assert_eq!(left(1.0), (200, -50));
    assert_eq!(left(1.0).0 - 2 * 50, 100);
    // One face, or none, has only the screen and itself to cross.
    assert_eq!(
        first_x(1.0, 1, Side::Right, 100, FaceLook::GLYPH),
        (-34, 50)
    );
    assert_eq!(
        first_x(1.0, 0, Side::Right, 100, FaceLook::GLYPH),
        (-34, 50)
    );
    assert_eq!(first_x(0.5, 1, Side::Right, 100, FaceLook::GLYPH), (33, 50));
    // A progress that isn't one is the start; past an end, that end.
    assert_eq!(right(f32::NAN), (100, 50));
    assert_eq!(right(-2.0), (100, 50));
    assert_eq!(right(2.0), (-134, 50));
    // A crowd beyond counting doesn't overflow.
    assert_eq!(
        first_x(0.0, usize::MAX, Side::Right, 100, FaceLook::GLYPH),
        (100, 50)
    );
}

#[test]
fn a_face_has_the_short_name_and_the_lead_the_one_given() {
    let mut ctx = ctx();
    // A short form for the test speaker, as the names table gives one
    // with `<id>.first`.
    let table = &mut ctx.game.content.names.names;
    table.insert("test_voice.first".to_owned(), "Voice".to_owned());
    let who: Vec<_> = ["lead", "test_voice", "test_lord", "stranger"]
        .iter()
        .map(|id| CharacterId((*id).to_owned()))
        .collect();
    let named = |lead: &LeadProfile| -> Vec<(String, String)> {
        let faces = faces(&ctx, &who, lead);
        faces.into_iter().map(|f| (f.portrait, f.name)).collect()
    };
    let pair = |portrait: &str, name: &str| (portrait.to_owned(), name.to_owned());
    // "Test Voice" is Voice; a name without a short form is whole; an
    // id the names table lacks is shown as it is.
    assert_eq!(ctx.game.content.names.get("test_voice"), Some("Test Voice"));
    assert_eq!(
        named(&mara()),
        [
            pair("lead_f", "Mara"),
            pair("test_voice", "Voice"),
            pair("test_lord", "Test Lord"),
            pair("stranger", "stranger"),
        ]
    );
    let odo = LeadProfile::new("Odo", LeadGender::Male);
    assert_eq!(named(&odo)[0], pair("lead_m", "Odo"));
    // In the player's language.
    let mut other = crate::screen::tests::ctx();
    other.lang = LangCode::new("test").unwrap();
    let knight = [CharacterId("test_knight".to_owned())];
    assert_eq!(faces(&ctx, &knight, &mara())[0].name, "Test Knight");
    assert_eq!(faces(&other, &knight, &mara())[0].name, "TEST KNIGHT");
}

/// The moment the characters shot has moved its faces `gone` columns, in
/// the middle of that column's time: six seconds from 10 s for the way's
/// columns (the screen's, two faces behind and a frame).
fn when_gone(gone: i32) -> f32 {
    let f = |n: i32| f32::from(i16::try_from(n).unwrap());
    let way = SCREEN.w + 2 * FACE_SPACING + FRAME.0;
    10.0 + 6.0 * (f(gone) + 0.5) / f(way)
}

/// The column of the lead's frame in the middle of the screen.
const MIDDLE_X: i32 = (SCREEN.w - FRAME.0) / 2;

/// When the lead's frame is in the middle of the screen.
fn middle_s() -> f32 {
    when_gone(SCREEN.w - MIDDLE_X)
}

/// The top row of the characters shot's frames, in the middle of the
/// screen's height with the name's row under them.
const FACES_Y: i32 = (SCREEN.h - FRAME.1 - 1) / 2;

/// `x` as a column of a row's text.
fn col(x: i32) -> usize {
    usize::try_from(x).unwrap()
}

#[test]
fn a_characters_shot_moves_its_faces_across_the_screen() {
    let ctx = ctx();
    let player = player(&ctx);
    let names: Vec<_> = player.faces(2).unwrap().iter().map(|f| &f.name).collect();
    assert_eq!(names, ["Ellery", "Test Lord", "Test Knight"]);
    assert!(player.faces(1).is_none() && player.faces(9).is_none());
    let at = |t: f32| match player.frame(&ctx, t, SCREEN) {
        Frame::Characters { x, step } => (x, step),
        other => panic!("{t}: {other:?}"),
    };
    // Six seconds for the screen's 160 columns, two faces behind and a
    // frame: 294 columns, 49 a second.
    assert_eq!(SCREEN.w + 2 * FACE_SPACING + FRAME.0, 294);
    assert_eq!(at(10.0), (SCREEN.w, 50));
    assert_eq!(at(11.0), (SCREEN.w - 49, 50));
    // The lead's frame in the middle of the screen.
    assert_eq!(at(middle_s()), (MIDDLE_X, 50));
    assert_eq!(at(13.0), (SCREEN.w - 147, 50));
    assert_eq!(at(15.999).0, SCREEN.w - 293);
    // On a narrower screen there is less to cross.
    let narrow = player.frame(&ctx, 13.0, Rect::new(0, 0, 60, 32));
    assert_eq!(narrow, Frame::Characters { x: -37, step: 50 });
}

#[test]
fn a_characters_shot_draws_each_face_in_its_frame_over_its_name() {
    let ctx = ctx();
    let player = player(&ctx);
    let image = |id: &str| ctx.game.content.portraits[id].get("neutral").unwrap().image;
    let cell_w = i32::from(ConsoleSpec::PC.cell_w);
    // The lead in the middle of the screen, the lord behind it.
    let (lead, lord) = (MIDDLE_X, MIDDLE_X + FACE_SPACING);
    let buf = draw(&ctx, &player, middle_s());
    // A frame is 18 rows and its name the row under.
    let y = FACES_Y;
    let top = row(&buf, y);
    let frame: String = top.chars().skip(col(lead)).take(34).collect();
    assert_eq!(frame, format!("╔{}╗", "═".repeat(32)));
    assert_eq!(top.chars().nth(col(lord)), Some('╔'));
    assert_eq!(row(&buf, y - 1).trim(), "");
    assert_eq!(row(&buf, y + 17).chars().nth(col(lead)), Some('╚'));
    let plates = row(&buf, y + 18);
    assert_eq!(plates.trim_start().find("Ellery"), Some(0));
    assert_eq!(plates.find("Ellery"), Some(col(lead + (34 - 6) / 2)));
    // The lord's name is the last on the row.
    assert_eq!(plates.find("Test Lord"), Some(col(lord + (34 - 9) / 2)));
    assert!(plates.trim_end().ends_with("Test Lord"), "{plates:?}");
    assert_eq!(row(&buf, y + 19).trim(), "");
    let sprites = buf.sprites();
    let shown: Vec<_> = sprites.iter().map(|s| s.image).collect();
    assert_eq!(shown, [image("lead_m"), image("test_lord")]);
    // Inside the frame's border, looking the way they go (mirrored),
    // at full colour.
    assert_eq!(sprites[0].dest.x, (lead + 1) * cell_w);
    assert_eq!(sprites[1].dest.x, (lord + 1) * cell_w);
    assert!(sprites.iter().all(|s| s.flip_x && s.opacity == 255));
    assert_eq!(sprites[0].clip, sprites[0].dest);
    assert!(buf.backdrop().is_none());
    // Half a second earlier the lord is half in: cut at the screen's edge.
    let early = draw(&ctx, &player, middle_s() - 0.5);
    let early = early.sprites();
    let lord = &early[1];
    assert_eq!(lord.clip.x + lord.clip.w, SCREEN.w * cell_w);
    assert!(lord.clip.w < lord.dest.w);
    // Nothing is left of the frame before, and nothing but black beside.
    let c = |u| ctx.palette.get(u);
    let blank = Cell::new(' ', c(UiColor::Text), c(UiColor::Black));
    assert_eq!(buf.get(0, 0), Some(&blank));
    assert_eq!(buf.get(lead - 1, y + 4), Some(&blank));
    assert_eq!(buf.get(lead + 34, y + 4), Some(&blank));
    // Before anyone is in, the screen is empty; then the lead's frame
    // comes in at the right edge.
    let empty = draw(&ctx, &player, 10.0);
    assert_eq!(empty.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
    assert_eq!(row(&empty, y).trim(), "");
    let entering = draw(&ctx, &player, 10.1);
    assert_eq!(row(&entering, y).trim_start(), "╔═══");
    // The last one out is the knight.
    let leaving = draw(&ctx, &player, 15.5);
    let shown: Vec<_> = leaving.sprites().iter().map(|s| s.image).collect();
    assert_eq!(shown, [image("test_knight")]);
    assert!(row(&leaving, y + 18).contains("Knight"));
}

#[test]
fn a_characters_shot_shows_the_lead_it_was_given_and_comes_from_its_side() {
    let mut ctx = ctx();
    let def = ctx.game.content.cinematics.get_mut("test").unwrap();
    let Shot::Characters { from, .. } = &mut def.shots[2].shot else {
        panic!("not the characters shot");
    };
    *from = Side::Left;
    let player = CinematicPlayer::new(&ctx, "test", Some(mara())).unwrap();
    // The mirror of the frame in the middle is the frame in the middle:
    // the lead is there at the same moment, the lord on its left.
    assert_eq!(
        player.frame(&ctx, middle_s(), SCREEN),
        Frame::Characters {
            x: MIDDLE_X,
            step: -50
        }
    );
    let buf = draw(&ctx, &player, middle_s());
    let image = |id: &str| ctx.game.content.portraits[id].get("neutral").unwrap().image;
    let sprites = buf.sprites();
    let shown: Vec<_> = sprites.iter().map(|s| s.image).collect();
    assert_eq!(shown, [image("lead_f"), image("test_lord")]);
    // Going right, they look right: as the art is.
    assert!(sprites.iter().all(|s| !s.flip_x));
    let plates = row(&buf, FACES_Y + 18);
    assert_eq!(plates.find("Mara"), Some(col(MIDDLE_X + (34 - 4) / 2)));
    // The lord's name is the first on the row.
    let lord = MIDDLE_X - FACE_SPACING;
    assert_eq!(plates.find("Test Lord"), Some(col(lord + (34 - 9) / 2)));
    assert_eq!(plates.trim_start().find("Test Lord"), Some(0));
    // Half a second earlier the lord is half in at the left edge.
    let early = middle_s() - 0.5;
    let Frame::Characters { x, step } = player.frame(&ctx, early, SCREEN) else {
        panic!("not the characters shot");
    };
    let lord = x + step;
    assert!(lord < 0 && lord + FRAME.0 > 0, "{lord}");
    let corner = row(&draw(&ctx, &player, early), FACES_Y);
    assert_eq!(corner.chars().nth(col(lord + FRAME.0 - 1)), Some('╗'));
}

#[test]
fn a_characters_shot_with_nobody_is_blank() {
    let mut ctx = ctx();
    let def = ctx.game.content.cinematics.get_mut("test").unwrap();
    let Shot::Characters { who, .. } = &mut def.shots[2].shot else {
        panic!("not the characters shot");
    };
    who.clear();
    let player = player(&ctx);
    assert_eq!(player.faces(2), Some(&[][..]));
    assert_eq!(player.frame(&ctx, 12.0, SCREEN), Frame::Blank);
    assert_eq!(draw(&ctx, &player, 12.0).items(), []);
}
