use trpg_content::CreditGroup;

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::input::Action;
use crate::screen::{Screen, tests::ctx};
use crate::screens::credits::tests::{ctx_with, entry, input, long_list};
use crate::screens::credits::{CreditRowView, CreditsScreen, LIST_H, width};

fn draw(s: &CreditsScreen, c: &Ctx) -> GlyphBuffer {
    let stale = Cell::new(
        'x',
        c.palette.get(UiColor::Enemy),
        c.palette.get(UiColor::Enemy),
    );
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    s.draw(c, &mut buf);
    buf
}

/// The column of the scroll marks, as a row's text's index.
fn mark_col() -> usize {
    usize::try_from(TEXT_END_X + 1).unwrap()
}

/// The help line's row: the console's last.
const HELP_ROW: i32 = crate::console::PC_ROWS - 1;

fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect()
}

/// The screen's wrapping widths are what the panel holds, and the list it
/// shows fills the panel.
#[test]
fn the_panel_fits_what_the_screen_wraps_to() {
    assert_eq!(HEADING_X, PANEL.x + 2);
    for kind in [
        CreditRowKind::Heading,
        CreditRowKind::Entry,
        CreditRowKind::Detail,
    ] {
        let room = usize::try_from(TEXT_END_X - x(kind) + 1).unwrap();
        assert_eq!(width(kind), room, "{kind:?}");
    }
    assert_eq!(usize::try_from(ROWS).unwrap(), LIST_H);
    // A blank row under the last one, then the border.
    assert_eq!(LIST_Y + ROWS + 1, PANEL.y + PANEL.h - 1);
}

#[test]
fn long_lines_stay_inside_the_panel() {
    // A title longer than a row holds, and a link too.
    let words = usize::try_from(PANEL.w / 4).unwrap();
    let mut long = entry(CreditGroup::Music, &"word ".repeat(words));
    let xs = "x".repeat(usize::try_from(PANEL.w + 30).unwrap());
    long.source = format!("https://example.org/{xs}");
    let c = ctx_with(vec![long]);
    let s = CreditsScreen::new(&c);
    // Nothing is drawn on or past the panel's border, or in the scroll
    // marks' column.
    let buf = draw(&s, &c);
    let mark = mark_col();
    for y in LIST_Y..LIST_Y + 7 {
        let line = row(&buf, y);
        assert_eq!(line.chars().nth(mark), Some(' '), "{line}");
        assert_eq!(line.chars().nth(mark + 1), Some(' '), "{line}");
        assert_eq!(line.chars().nth(mark + 2), Some('│'), "{line}");
    }
    assert_eq!(row(&buf, LIST_Y + 5).chars().nth(mark - 1), Some('x'));
}

#[test]
fn a_short_list_draws_no_scroll_marks() {
    let c = ctx_with(vec![entry(CreditGroup::Fonts, "Font")]);
    let buf = draw(&CreditsScreen::new(&c), &c);
    let all: String = (0..i32::from(ConsoleSpec::PC.rows))
        .map(|y| row(&buf, y))
        .collect();
    assert!(!all.contains(MORE_ABOVE) && !all.contains(MORE_BELOW));
}

#[test]
fn draws_the_rows_from_the_top_one_with_scroll_marks() {
    let mut c = long_list();
    let mut s = CreditsScreen::new(&c);
    let buf = draw(&s, &c);
    assert!(row(&buf, 1).starts_with("  ┌─ Credits ─"));
    assert!(row(&buf, 3).starts_with("  │ Music "));
    assert!(row(&buf, 5).starts_with("  │   \"Track00\" by Ann "));
    assert!(row(&buf, 6).starts_with("  │     CC0-1.0 · https://example.org/Track00 "));
    // A screenful of rows: the last second line shown is entry k's (an
    // entry is three rows from the list's third), and the "more below"
    // mark is on the last row, at the right.
    let (last, mark) = (LIST_Y + ROWS - 1, mark_col());
    let k = (last - LIST_Y - 3) / 3;
    let detail = format!("  │     CC0-1.0 · https://example.org/Track{k:02} ");
    assert!(row(&buf, LIST_Y + 3 + 3 * k).starts_with(&detail));
    assert_eq!(row(&buf, last).chars().nth(mark), Some(MORE_BELOW));
    assert_eq!(row(&buf, 3).chars().nth(mark), Some(' '));
    // The row above the bottom border stays blank.
    assert_eq!(row(&buf, last + 1).replace(' ', ""), "││");
    assert!(row(&buf, last + 2).starts_with("  └─"));
    assert_eq!(row(&buf, HELP_ROW).trim(), s.help(&c).plain());

    s.update(&mut c, &input(&[Action::CursorDown; 3]));
    let buf = draw(&s, &c);
    assert!(row(&buf, 3).starts_with("  │     CC0-1.0 · https://example.org/Track00 "));
    assert_eq!(row(&buf, 3).chars().nth(mark), Some(MORE_ABOVE));
    assert_eq!(row(&buf, last).chars().nth(mark), Some(MORE_BELOW));

    s.update(&mut c, &input(&[Action::CursorDown; 40]));
    let buf = draw(&s, &c);
    assert!(row(&buf, last).starts_with("  │     CC0-1.0 · https://example.org/Track19 "));
    assert_eq!(row(&buf, last).chars().nth(mark), Some(' '));
    assert_eq!(row(&buf, 3).chars().nth(mark), Some(MORE_ABOVE));
}

#[test]
fn rows_are_coloured_by_kind() {
    let c = long_list();
    let buf = draw(&CreditsScreen::new(&c), &c);
    let fg = |x, y| buf.get(x, y).map(|cell| cell.fg);
    let p = |u| Some(c.palette.get(u));
    assert_eq!(fg(HEADING_X + 1, 1), p(UiColor::TextHighlight));
    assert_eq!(fg(HEADING_X, 3), p(UiColor::PanelBorderFocus));
    assert_eq!(fg(ENTRY_X, 5), p(UiColor::Text));
    assert_eq!(fg(DETAIL_X, 6), p(UiColor::TextDim));
    assert_eq!(fg(TEXT_END_X + 1, LIST_Y + ROWS - 1), p(UiColor::TextDim));
    let row: String = (0..buf.width())
        .filter_map(|x| buf.get(i32::from(x), HELP_ROW).map(|cell| cell.glyph))
        .collect();
    let scroll = row.find("scroll").expect("the help line");
    let at = i32::try_from(row[..scroll].chars().count()).unwrap_or(0);
    assert_eq!(fg(at, HELP_ROW), p(UiColor::TextDim));
}

/// The skin needs nothing but the view: a hand-made one paints.
#[test]
fn a_hand_made_view_paints() {
    let c = ctx();
    let view = CreditsView {
        title: "Credits".to_owned(),
        rows: vec![CreditRowView {
            kind: CreditRowKind::Heading,
            text: "Music".to_owned(),
        }],
        more_above: false,
        more_below: false,
        help: "help".into(),
    };
    let mut buf = draw(&CreditsScreen::new(&c), &c);
    paint(&c, &view, &mut buf);
    assert!(row(&buf, LIST_Y).contains("Music"));
    assert!(!row(&buf, LIST_Y + 1).contains("Track"));
    assert_eq!(row(&buf, HELP_ROW).trim(), "help");
}

/// The picture look frames the panel, its title on the plate (1381).
#[test]
fn the_picture_look_frames_the_panel_its_title_on_the_plate() {
    use crate::frames::tests::{assert_framed, assert_plated, bought_frames};
    let mut c = long_list();
    c.game.content.frames = bought_frames();
    let buf = draw(&CreditsScreen::new(&c), &c);
    assert_framed(&buf, "ui/panel.png", PANEL);
    crate::frames::guard_tests::assert_apart(&buf, &[]);
    let title = buf.text_cells("Credits");
    assert_plated(&buf, Rect::new(PANEL.x + 3, PANEL.y, title, 1));
}
