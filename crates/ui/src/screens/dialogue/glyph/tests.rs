//! Tests of the dialogue screen's glyph look: where the portraits, names,
//! text, replies and the skip question go, the colours, and how the text
//! box grows. What the screen shows is tested on its view in
//! `../tests.rs`.

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::Sprite;
use crate::portrait::dim_opacity;
use crate::screen::tests::ctx;
use crate::screens::dialogue::log::LogView;
use crate::screens::dialogue::view::{OpeningView, SkipView, TextView, WaitView};
use crate::widgets::menu::{MenuItemView, MenuView};

/// The text box `text` is painted in, and its first text row.
fn text_box(text: &TextView) -> (Rect, i32) {
    text_box::glyph::box_rect(BOX_PLACE, text)
}

/// Row of the name plates: the one under the portrait frames.
const PLATE_Y: i32 = FRAME_Y + FRAME.1;

fn face(portrait: &str, name: &str) -> FaceView {
    FaceView {
        portrait: portrait.to_owned(),
        expression: "neutral".to_owned(),
        name: name.to_owned(),
    }
}

/// A page of `lines`, all shown, waiting for nothing.
fn text(lines: &[&str]) -> TextView {
    let lines: Vec<String> = lines.iter().map(|&l| l.to_owned()).collect();
    let shown = lines.iter().map(|l| l.chars().count()).sum();
    TextView::new(lines, shown)
}

/// A page of narration, `lines`, all shown.
fn narration(lines: &[&str]) -> TextView {
    let mut view = text(lines);
    view.narration = true;
    view
}

/// `lines`, all shown, asking `replies`.
fn asking(lines: &[&str], replies: MenuView) -> TextView {
    let mut view = text(lines);
    view.choices = Some(replies);
    view
}

/// Lord on the left saying `Hi.` to the knight on the right.
fn two_speakers() -> DialogueView {
    DialogueView {
        overlay: false,
        place: None,
        place_map: None,
        opening: None,
        bright: None,
        caption: None,
        left: Some(face("test_lord", "Test Lord")),
        right: Some(face("test_knight", "Test Knight")),
        speaker: Some(Side::Left),
        text: text(&["Hi."]),
        log: None,
    }
}

/// Replies labelled `labels`, the `focus`th focused.
fn replies(labels: &[&str], focus: usize) -> MenuView {
    let item = |(i, &label): (usize, &&str)| {
        let mut item = MenuItemView::new(label.into());
        item.focused = i == focus;
        item
    };
    MenuView::new(labels.iter().enumerate().map(item).collect())
}

/// `view` painted over the PC console's screen of `x`s.
fn painted(view: &DialogueView) -> GlyphBuffer {
    let c = ctx();
    let p = &c.palette;
    let mut buf = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        Cell::new('x', p.get(UiColor::Text), p.get(UiColor::Black)),
    );
    paint(&c, view, &mut buf);
    buf
}

fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect()
}

fn glyph(buf: &GlyphBuffer, x: i32, y: i32) -> Option<char> {
    buf.get(x, y).map(|c| c.glyph)
}

#[test]
fn speaker_frame_is_double_and_bright() {
    let c = ctx();
    let mut view = two_speakers();
    let buf = painted(&view);
    assert_eq!(glyph(&buf, LEFT_X, FRAME_Y), Some('╔'));
    assert_eq!(glyph(&buf, RIGHT_X, FRAME_Y), Some('┌'));
    assert_eq!(
        buf.get(LEFT_X, FRAME_Y).map(|c| c.fg),
        Some(c.palette.get(UiColor::PanelBorderFocus))
    );
    assert!(row(&buf, PLATE_Y).contains("Test Lord"));
    assert!(row(&buf, PLATE_Y).contains("Test Knight"));
    // The speaker's name is on the text box's top border.
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌── Test Lord ─"));
    // Now the knight speaks: the frames swap.
    view.speaker = Some(Side::Right);
    let buf = painted(&view);
    assert_eq!(glyph(&buf, LEFT_X, FRAME_Y), Some('┌'));
    assert_eq!(glyph(&buf, RIGHT_X, FRAME_Y), Some('╔'));
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌── Test Knight ─"));
}

/// The text box's bottom border is on the screen's last row, so in full
/// screen it sits near the bottom (0763), and the plates still stand one
/// row above it.
#[test]
fn the_text_box_sits_on_the_last_row() {
    let buf = painted(&two_speakers());
    let last = i32::from(buf.height()) - 1;
    assert!(row(&buf, last).starts_with('└'), "{}", row(&buf, last));
    assert!(row(&buf, last).ends_with('┘'), "{}", row(&buf, last));
    assert!(row(&buf, last - 1).starts_with('│'));
    assert_eq!(PLATE_Y + 2, TEXT_BOX.y);
    assert_eq!(row(&buf, PLATE_Y + 1).trim(), "");
}

/// The sprite of the portrait in the frame at column `x`.
fn portrait_sprite(buf: &GlyphBuffer, x: i32) -> Option<Sprite> {
    let left = (x + 1) * i32::from(ConsoleSpec::PC.cell_w);
    let inside = |s: &Sprite| (left..left + 256).contains(&s.dest.x);
    buf.sprites().into_iter().find(inside)
}

#[test]
fn the_speaker_is_bright_and_the_listener_dimmed_and_mirrored() {
    let buf = painted(&two_speakers());
    assert_eq!(buf.sprites().len(), 2);
    // The placeholders are 32×32: 8× fills the 256×256 px inside the frame.
    let top = (FRAME_Y + 1) * i32::from(ConsoleSpec::PC.cell_h);
    let listener = portrait_sprite(&buf, RIGHT_X).unwrap();
    assert_eq!(listener.image.path(), "portraits/test_knight/neutral.png");
    assert_eq!(listener.dest, Rect::new((RIGHT_X + 1) * 8, top, 256, 256));
    assert_eq!(listener.clip, listener.dest);
    assert!(listener.flip_x);
    assert_eq!(listener.opacity, dim_opacity(LISTENER_DIM));
    assert!(listener.opacity < 255);
    let speaker = portrait_sprite(&buf, LEFT_X).unwrap();
    assert_eq!(speaker.image.path(), "portraits/test_lord/neutral.png");
    assert_eq!(speaker.dest, Rect::new((LEFT_X + 1) * 8, top, 256, 256));
    assert!(!speaker.flip_x);
    assert_eq!(speaker.opacity, 255);
}

#[test]
fn the_portrait_is_the_one_the_view_names() {
    let mut view = two_speakers();
    view.left = Some(face("lead_f", "Isolde"));
    let buf = painted(&view);
    assert!(row(&buf, PLATE_Y).contains("Isolde"));
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌── Isolde ─"));
    let sprite = portrait_sprite(&buf, LEFT_X).unwrap();
    assert_eq!(sprite.image.path(), "portraits/lead_f/neutral.png");
    assert_eq!((sprite.opacity, sprite.flip_x), (255, false));
}

#[test]
fn narration_dims_both_and_starts_at_the_speech_column() {
    let c = ctx();
    let view = DialogueView {
        speaker: None,
        text: narration(&["Rain."]),
        ..two_speakers()
    };
    let buf = painted(&view);
    assert_eq!(glyph(&buf, LEFT_X, FRAME_Y), Some('┌'));
    assert_eq!(glyph(&buf, RIGHT_X, FRAME_Y), Some('┌'));
    // No name on the border; one line, at the speech column of the first row.
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌────"));
    let first = row(&buf, TEXT_Y);
    let x = first.find("Rain.").map(|b| first[..b].chars().count());
    assert_eq!(x, Some(TEXT_X as usize));
    assert_eq!(
        buf.get(TEXT_X, TEXT_Y).map(|c| c.fg),
        Some(c.palette.get(UiColor::TextDim))
    );
}

#[test]
fn two_lines_of_narration_start_at_the_top() {
    let (a, b) = ("a".repeat(60), "b".repeat(60));
    let view = DialogueView {
        speaker: None,
        text: narration(&[&a, &b]),
        ..two_speakers()
    };
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y).contains(&a));
    assert!(row(&buf, TEXT_Y + 1).contains(&b));
}

#[test]
fn only_the_revealed_text_is_shown() {
    let view = DialogueView {
        text: TextView::new(vec!["Hello".to_owned(), "there, knight.".to_owned()], 8),
        ..two_speakers()
    };
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y).starts_with("│   Hello  "));
    assert!(row(&buf, TEXT_Y + 1).starts_with("│   the  "));
}

#[test]
fn an_empty_side_draws_nothing() {
    let c = ctx();
    let view = DialogueView {
        right: None,
        ..two_speakers()
    };
    let buf = painted(&view);
    let black = c.palette.get(UiColor::Black);
    for y in 0..=PLATE_Y {
        for x in RIGHT_X..RIGHT_X + FRAME.0 {
            assert_eq!(buf.get(x, y).map(|c| (c.glyph, c.bg)), Some((' ', black)));
        }
    }
}

#[test]
fn the_overlay_leaves_the_rest_of_the_screen() {
    let view = DialogueView {
        overlay: true,
        ..two_speakers()
    };
    let buf = painted(&view);
    // Between the frames the screen below shows, darkened; the text box
    // covers the bottom rows (the battle's key help).
    let c = ctx();
    let below = c.palette.get(UiColor::Text).scale(PLACE_BRIGHTNESS);
    for (x, y) in [(50, 5), (50, 20), (50, PLATE_Y + 1)] {
        let cell = buf.get(x, y).map(|c| (c.glyph, c.fg));
        assert_eq!(cell, Some(('x', below)), "cell {x},{y}");
    }
    for y in TEXT_BOX.y..crate::console::PC_ROWS {
        assert!(!row(&buf, y).contains('x'), "row {y}");
    }
    let full = painted(&two_speakers());
    assert_eq!(glyph(&full, 50, 5), Some(' '));
    // The talk itself is at full brightness.
    let lit = c.palette.get(UiColor::PanelBorderFocus);
    assert_eq!(buf.get(LEFT_X, FRAME_Y).map(|c| c.fg), Some(lit));
    assert_eq!(portrait_sprite(&buf, LEFT_X).map(|s| s.opacity), Some(255));
}

/// The test map `test_small` as the screen's place: the whole map fits the
/// glyph look's screen, in its middle.
fn small_place(c: &Ctx) -> crate::map_view::MapScene {
    let place = crate::map_view::Place::of_map(&c.game.content.maps["test_small"]);
    let view = c.game.map_skin.view_tiles(crate::console::PC_SCREEN);
    place.scene(trpg_core::Pos::new(7, 4), view)
}

#[test]
fn the_place_is_painted_by_the_map_skin_darkened_under_the_talk() {
    let c = ctx();
    assert_eq!(c.game.map_skin.name(), "glyph");
    let scene = small_place(&c);
    let view = DialogueView {
        place: Some(scene.clone()),
        caption: Some("The green".to_owned()),
        ..two_speakers()
    };
    let buf = painted(&view);
    // The place, as the map skin paints it, then darkened: wherever the
    // talk leaves it showing (between the frames, around the box).
    let black = c.palette.get(UiColor::Black);
    let empty = Cell::new(' ', c.palette.get(UiColor::Text), black);
    let mut place = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        empty,
    );
    c.game
        .map_skin
        .paint(&c, &scene, place.bounds(), &mut place);
    place.fade(PLACE_BRIGHTNESS);
    // The 14 × 8-tile map, centred: its top-left tile's cell, two a tile.
    let (mx, my) = (-2 * scene.origin.x, -scene.origin.y);
    let points = [
        (mx + 4, my + 2),
        (mx + 14, my + 8),
        (mx + 24, 3),
        (mx, my + 4),
    ];
    for (x, y) in points {
        assert_eq!(buf.get(x, y), place.get(x, y), "cell {x},{y}");
        assert_ne!(glyph(&buf, x, y), Some('x'), "cell {x},{y}");
    }
    // A map tile there, not the black around the map.
    assert_ne!(
        buf.get(mx + 4, my + 2).map(|c| c.bg),
        Some(black.scale(PLACE_BRIGHTNESS))
    );
    // The place covers the whole screen, between the plates and the box
    // too.
    let between = (mx + 14, PLATE_Y + 1);
    assert_eq!(
        buf.get(between.0, between.1),
        place.get(between.0, between.1)
    );
    // Portraits, plates, box and caption go on top at full brightness.
    let lit = c.palette.get(UiColor::PanelBorderFocus);
    assert_eq!(buf.get(LEFT_X, FRAME_Y).map(|c| c.fg), Some(lit));
    assert_eq!(portrait_sprite(&buf, LEFT_X).map(|s| s.opacity), Some(255));
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌── Test Lord ─"));
    assert!(row(&buf, 0).contains(" The green "));
    let caption_x = row(&buf, 0).find("The green").unwrap_or(0);
    let caption_fg = buf
        .get(i32::try_from(caption_x).unwrap_or(0), 0)
        .map(|c| c.fg);
    assert_eq!(caption_fg, Some(c.palette.get(UiColor::TextHighlight)));
    // An overlay with a place shows the place, not the screen below.
    let over = painted(&DialogueView {
        overlay: true,
        ..view
    });
    assert_eq!(over.get(mx + 4, my + 2), place.get(mx + 4, my + 2));
    assert_eq!(
        over.get(between.0, between.1),
        place.get(between.0, between.1)
    );
}

/// While an opening plays (0734) the place shows bright under the caption
/// alone, and darkens to the talk's brightness as it ends.
#[test]
fn an_opening_shows_the_place_bright_then_darkening_without_the_talk() {
    let c = ctx();
    let scene = small_place(&c);
    let at = |darkened| {
        painted(&DialogueView {
            place: Some(scene.clone()),
            opening: Some(OpeningView { darkened }),
            caption: Some("The green".to_owned()),
            ..two_speakers()
        })
    };
    let black = c.palette.get(UiColor::Black);
    let mut place = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        Cell::new(' ', c.palette.get(UiColor::Text), black),
    );
    c.game
        .map_skin
        .paint(&c, &scene, place.bounds(), &mut place);
    let bright = at(0.0);
    // The place as the map skin paints it, where the frames and the text
    // box would be too: no portraits, plates or box.
    for (x, y) in [
        (40, 14),
        (LEFT_X + 5, FRAME_Y + 5),
        (50, TEXT_BOX.y),
        (80, 25),
    ] {
        assert_eq!(bright.get(x, y), place.get(x, y), "cell {x},{y}");
    }
    assert!(portrait_sprite(&bright, LEFT_X).is_none());
    assert!(row(&bright, 0).contains(" The green "));
    // Half way through darkening, then as dark as behind the talk.
    let mut half = place.clone();
    half.fade(1.0 - (1.0 - PLACE_BRIGHTNESS) / 2.0);
    assert_eq!(at(0.5).get(40, 14), half.get(40, 14));
    place.fade(PLACE_BRIGHTNESS);
    assert_eq!(at(1.0).get(40, 14), place.get(40, 14));
}

/// A place whose `@place` line asks for its own brightness (0738) is
/// darkened to it behind the talk, and an opening on it darkens to it.
#[test]
fn a_place_may_be_darkened_less_than_the_rest() {
    let c = ctx();
    let scene = small_place(&c);
    let black = c.palette.get(UiColor::Black);
    let mut place = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        Cell::new(' ', c.palette.get(UiColor::Text), black),
    );
    c.game
        .map_skin
        .paint(&c, &scene, place.bounds(), &mut place);
    place.fade(0.6);
    let view = DialogueView {
        place: Some(scene),
        bright: Some(0.6),
        ..two_speakers()
    };
    assert_eq!(painted(&view).get(40, 14), place.get(40, 14));
    let darkened = DialogueView {
        opening: Some(OpeningView { darkened: 1.0 }),
        ..view
    };
    assert_eq!(painted(&darkened).get(40, 14), place.get(40, 14));
}

#[test]
fn a_waiting_page_shows_its_key_and_the_blinking_arrow() {
    let arrow_row = TEXT_BOX.y + TEXT_BOX.h - 2;
    assert_eq!(
        row(&painted(&two_speakers()), arrow_row).trim_matches(['│', ' ']),
        ""
    );
    let mut view = two_speakers();
    view.text.waiting = Some(WaitView::new("f", true));
    assert!(row(&painted(&view), arrow_row).ends_with(" f ▼  │"));
    // The arrow out, the key stays.
    if let Some(waiting) = &mut view.text.waiting {
        waiting.marker = false;
    }
    assert!(row(&painted(&view), arrow_row).ends_with(" f    │"));
    // The log's hint, three cells before the key.
    if let Some(waiting) = &mut view.text.waiting {
        waiting.log_hint = Some("b log".into());
    }
    assert!(row(&painted(&view), arrow_row).ends_with(" b log   f    │"));
}

#[test]
fn the_caption_is_top_centre() {
    let view = DialogueView {
        caption: Some("Heth".to_owned()),
        ..two_speakers()
    };
    let buf = painted(&view);
    assert_eq!(row(&buf, 0).trim(), "Heth");
    let middle = (crate::console::PC_COLS - 4) / 2;
    assert_eq!(
        row(&buf, 0).find("Heth"),
        Some(middle.cast_unsigned() as usize)
    );
}

#[test]
fn a_character_without_a_portrait_gets_an_empty_frame() {
    let view = DialogueView {
        left: None,
        right: Some(face("test_archer", "Test Archer")),
        speaker: Some(Side::Right),
        ..two_speakers()
    };
    let buf = painted(&view);
    assert_eq!(glyph(&buf, RIGHT_X, FRAME_Y), Some('╔'));
    let inside: String = row(&buf, FRAME_Y + 8)
        .chars()
        .skip(usize::try_from(RIGHT_X + 1).unwrap())
        .take(32)
        .collect();
    assert_eq!(inside.trim(), "");
    assert!(row(&buf, PLATE_Y).contains("Test Archer"));
}

#[test]
fn the_skip_question_replaces_the_text() {
    let c = ctx();
    let mut view = two_speakers();
    view.text.skip = Some(SkipView::new(
        "Skip scene?".to_owned(),
        "f yes / d no".to_owned(),
    ));
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y).starts_with("│   Skip scene?  "));
    assert!(row(&buf, TEXT_Y + 1).starts_with("│   f yes / d no  "));
    assert!(!row(&buf, TEXT_Y).contains("Hi."));
    assert_eq!(
        buf.get(TEXT_X, TEXT_Y + 1).map(|c| c.fg),
        Some(c.palette.get(UiColor::TextDim))
    );
    // The speaker's name stays on the border.
    assert!(row(&buf, TEXT_BOX.y).starts_with("┌── Test Lord ─"));
}

#[test]
fn a_choice_lists_its_replies_under_the_question() {
    let c = ctx();
    let mut view = DialogueView {
        speaker: Some(Side::Right),
        ..two_speakers()
    };
    view.text = asking(&["Ready?"], replies(&["Yes.", "He knows."], 0));
    // The question, a blank row, then the replies, the focused one
    // marked; this fits the usual box, so it doesn't grow.
    assert_eq!(text_box(&view.text), (TEXT_BOX, TEXT_Y));
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y).starts_with("│   Ready?  "));
    assert_eq!(row(&buf, TEXT_Y + 1).trim_matches(['│', ' ']), "");
    assert!(row(&buf, TEXT_Y + 2).starts_with("│   > Yes.  "));
    assert!(row(&buf, TEXT_Y + 3).starts_with("│     He knows.  "));
    assert_eq!(
        buf.get(TEXT_X, TEXT_Y + 2).map(|c| c.fg),
        Some(c.palette.get(UiColor::TextHighlight))
    );
    assert_eq!(
        buf.get(TEXT_X, TEXT_Y + 3).map(|c| c.fg),
        Some(c.palette.get(UiColor::Text))
    );
    // The portraits' name plates stay clear.
    assert!(row(&buf, PLATE_Y).contains("Test Lord"));
    // The focus marker follows the view's focus.
    view.text.choices = Some(replies(&["Yes.", "He knows."], 1));
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y + 2).starts_with("│     Yes.  "));
    assert!(row(&buf, TEXT_Y + 3).starts_with("│   > He knows.  "));
}

/// A long question and three replies: the box grows upward, its bottom
/// staying put.
#[test]
fn the_text_box_grows_to_fit_the_replies() {
    let line = "word ".repeat(18);
    let mut view = DialogueView {
        speaker: Some(Side::Right),
        ..two_speakers()
    };
    view.text = asking(
        &[line.trim(), line.trim(), line.trim()],
        replies(&["A.", "B.", "C."], 0),
    );
    // 3 question rows, a blank one and 3 replies: 7 rows from 8 rows
    // over the bottom.
    let rows = crate::console::PC_ROWS;
    let (rect, text_y) = text_box(&view.text);
    assert_eq!(text_y, rows - 8);
    let grown = Rect::new(0, rows - 10, crate::console::PC_COLS, 10);
    assert_eq!(rect, grown);
    let buf = painted(&view);
    assert!(row(&buf, rows - 10).starts_with("┌── Test Knight ─"));
    assert!(row(&buf, rows - 8).starts_with("│   word word"));
    assert!(row(&buf, rows - 2).starts_with("│     C.  "));
    assert!(row(&buf, rows - 1).starts_with("└──"));
}

/// Replies with no line before them get no blank row above them.
#[test]
fn replies_without_a_question_start_at_the_top() {
    let mut view = two_speakers();
    view.text = asking(&[], replies(&["A.", "B.", "C.", "D."], 0));
    assert_eq!(text_box(&view.text), (TEXT_BOX, TEXT_Y));
    let buf = painted(&view);
    assert!(row(&buf, TEXT_Y).starts_with("│   > A.  "));
    assert!(row(&buf, TEXT_Y + 3).starts_with("│     D.  "));
}

/// The open log is painted instead of the scene, as its own skin paints
/// it.
#[test]
fn the_open_log_covers_the_scene() {
    let c = ctx();
    let log = LogView {
        title: "Log".to_owned(),
        rows: vec![],
        back_to_latest: None,
        help: "help keys".into(),
    };
    let view = DialogueView {
        log: Some(log.clone()),
        ..two_speakers()
    };
    let got = painted(&view);
    let mut expected = painted(&two_speakers());
    log::glyph::paint(&c, &log, &mut expected);
    for y in 0..32 {
        assert_eq!(row(&got, y), row(&expected, y), "row {y}");
    }
    assert_eq!(got.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
}

/// `view` painted on the PC's console in the picture look (1381).
fn painted_framed(view: &DialogueView) -> (GlyphBuffer, Ctx) {
    let c = crate::frames::tests::framed_ctx();
    let p = &c.palette;
    let blank = Cell::new(' ', p.get(UiColor::Text), p.get(UiColor::Black));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, blank);
    paint(&c, view, &mut buf);
    (buf, c)
}

/// The portrait frames' parts as a window at scale 2 draws them, in
/// screen pixels.
fn portrait_parts(buf: &GlyphBuffer) -> Vec<Sprite> {
    buf.sprites()
        .into_iter()
        .filter(|s| s.image.path() == "ui/portrait.png")
        .flat_map(|s| s.on_screen(2))
        .collect()
}

/// The picture look frames the text box in `Panel_G` with the speaker on
/// the title plate, and each portrait in Dragon Regalia at 1.5x, a row
/// higher, its frame clear of the text box (1381).
#[test]
fn the_picture_look_frames_the_box_and_the_portraits() {
    use crate::frames::tests::{assert_framed, assert_plated, sprites_of};
    let view = two_speakers();
    let (buf, _) = painted_framed(&view);
    let (rect, _) = text_box(&view.text);
    assert_framed(&buf, "ui/dialogue.png", rect);
    // 1460: no frame or plate over another's.
    crate::frames::guard_tests::assert_apart(&buf, &[]);
    // The speaker three cells in, a space before the name.
    let lord = buf.text_cells("Test Lord");
    assert_plated(&buf, Rect::new(rect.x + 4, rect.y, lord, 1));
    // 1.5x: a 34 × 38 corner is 51 × 57 console pixels, 102 × 114 on a
    // window at scale 2.
    let parts = portrait_parts(&buf);
    let corner = parts
        .iter()
        .find(|s| (s.src.x, s.src.y) == (0, 0))
        .expect("a top-left corner");
    assert_eq!((corner.dest.w, corner.dest.h), (102, 114));
    // Both frames, a row and 4 pixels higher than in the glyph look
    // (1460), clear of the caption's row above them and of the speaker's
    // plate, 8 pixels over the text box's top row.
    let (_, ch) = buf.spec().cell_px();
    let plate_top = rect.y * ch - 8;
    let frame = sprites_of(&buf, "ui/portrait.png");
    let top = frame.iter().map(|s| s.clip.y).min().unwrap();
    let bottom = frame.iter().map(|s| s.clip.y + s.clip.h).max().unwrap();
    // The frame's 18 rows and a 43-pixel border above and below.
    let framed_top = FRAMED_Y * ch - 43 - FRAMED_LIFT;
    assert_eq!((top, bottom), (framed_top, framed_top + FRAME.1 * ch + 86));
    assert!(
        top > ch && bottom < plate_top,
        "{top}..{bottom}, the plate at {plate_top}"
    );
    // On screen too: each half-step piece is laid out from its frame's
    // place, lifted with it.
    let on_top = parts.iter().map(|s| s.clip.y).min().unwrap();
    assert_eq!(on_top, top * 2);
    let laid = parts.iter().map(|s| s.dest.y).min().unwrap();
    assert_eq!(laid, top * 2, "the pieces laid out from the lifted frame");
    // The portrait with them, its cells (the frame's fill) where they were.
    let face = buf
        .sprites()
        .into_iter()
        .find(|s| s.image.path().contains("test_lord"))
        .expect("the lord's portrait");
    assert_eq!(face.dest.y, (FRAMED_Y + 1) * ch - FRAMED_LIFT);
    assert!(parts.iter().any(|s| s.clip.x < 400) && parts.iter().any(|s| s.clip.x > 1200));
    assert_eq!(FRAMED_Y, crate::console::PC_ROWS - 28);
    // Each name on a plate in its frame's band under the portrait.
    let plate_row = FRAMED_Y + FRAME.1;
    for (name, x) in [("Test Lord", LEFT_X), ("Test Knight", RIGHT_X)] {
        let cells = buf.text_cells(name);
        let at = x + (FRAME.0 - cells - 2) / 2 + 1;
        assert_plated(&buf, Rect::new(at, plate_row, cells, 1));
    }
    // The glyph look keeps its rows.
    let lines = painted(&view);
    assert_eq!(glyph(&lines, LEFT_X, FRAME_Y), Some('╔'));
}

/// Every language pack's longest name, and the longest name a player can
/// give the lead, fits its plate between the caps: inside its portrait's
/// frame and inside the text box (1381; Nick: *"ensure the names fit
/// inside the nameplates"*).
#[test]
fn every_packs_longest_name_fits_its_plates() {
    let c = crate::frames::tests::framed_ctx();
    let content = &c.game.content;
    let widths = shuyi_assets::font::CellWidths::NARROW;
    let mut longest = vec!["W".repeat(trpg_core::lead::MAX_NAME_LEN)];
    // English, the names table's own, then every pack's.
    let packs = content
        .lang
        .codes()
        .map(|code| crate::words::Words::new(&content.lang, code));
    for words in core::iter::once(crate::words::Words::ENGLISH).chain(packs) {
        let name = content
            .names
            .names
            .keys()
            .map(|id| words.name(&content.names, id))
            .max_by_key(|n| shuyi_assets::lang::text_width(n, &widths))
            .expect("names");
        longest.push(name.to_owned());
    }
    assert!(
        longest.len() >= 3,
        "the lead, English and the test pack: {longest:?}"
    );
    for name in &longest {
        let mut view = two_speakers();
        view.left = Some(face("test_lord", name));
        let (buf, _) = painted_framed(&view);
        let (cw, _) = buf.spec().cell_px();
        let bodies: Vec<_> = buf
            .sprites()
            .into_iter()
            .filter(|s| s.image.path() == "ui/plate.png" && s.src.w == 1)
            .collect();
        let cells = buf.text_cells(name);
        // The portrait's plate: its body holds the whole name, and the plate
        // with its caps lies within the frame (the window and its outset).
        let name_px = cells * cw;
        let portrait = bodies
            .iter()
            .find(|b| b.dest.y > 300)
            .unwrap_or_else(|| panic!("no plate under {name}"));
        assert!(portrait.dest.w >= name_px, "{name}: body {portrait:?}");
        let outer = (LEFT_X * cw - 43).max(0)..=(LEFT_X + FRAME.0) * cw + 43;
        assert!(
            outer.contains(&(portrait.dest.x - 16)),
            "{name}: {portrait:?}"
        );
        assert!(
            outer.contains(&(portrait.dest.x + portrait.dest.w + 16)),
            "{name}: {portrait:?}"
        );
        // The speaker's plate in the text box's top border.
        let speaker = bodies
            .iter()
            .find(|b| b.dest.y > 380)
            .unwrap_or_else(|| panic!("no speaker plate for {name}"));
        assert!(speaker.dest.w >= name_px, "{name}: {speaker:?}");
        assert!(speaker.dest.x + speaker.dest.w + 16 <= TEXT_BOX.w * cw);
        // And the name shows whole on both rows.
        assert!(
            row(&buf, FRAMED_Y + FRAME.1).contains(name.as_str()),
            "{name}"
        );
        assert!(row(&buf, TEXT_BOX.y).contains(name.as_str()), "{name}");
        crate::frames::guard_tests::assert_apart(&buf, &[]);
    }
}
