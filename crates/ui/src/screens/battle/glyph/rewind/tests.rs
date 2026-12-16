//! Where the rewind screen is painted. What it says is tested on its view
//! (`battle/rewind/tests.rs`, `battle/rewind_tests.rs`).

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::screen::tests::ctx;
use shuyi_platform::prelude::text::CellWidths;

#[test]
fn wrap_keeps_lines_within_the_panel_and_indents_the_rest() {
    let n = CellWidths::NARROW;
    let wrap = |line: &str| wrap(line, &n);
    let lines = wrap("Turn 12 · Test Lord attacked Brigand (2 hits, 14 dmg, defeated)");
    assert_eq!(
        lines,
        [
            "Turn 12 · Test Lord",
            "  attacked Brigand (2",
            "  hits, 14 dmg, defeated)"
        ]
    );
    assert!(lines.iter().all(|l| l.chars().count() <= TEXT_W));
    assert_eq!(wrap("short"), ["short"]);
    // Exactly the panel's width fits on one line.
    let full = format!("{} {}", "a".repeat(12), "b".repeat(TEXT_W - 13));
    assert_eq!(wrap(&full), std::slice::from_ref(&full));
    // A word longer than the panel is cut at its edge (ticket 0237: the
    // engine's wrap), the rest indented.
    let long = "c".repeat(TEXT_W + 4);
    assert_eq!(
        wrap(&long),
        ["c".repeat(TEXT_W), format!("{WRAP_INDENT}cccc")]
    );
}

#[test]
fn wrap_breaks_chinese_between_characters_in_cells() {
    let entry = "第十二回合：测试领主攻击了强盗，造成十四点伤害。";
    let wide = CellWidths::wide(entry.chars());
    let lines = wrap(entry, &wide);
    assert!(lines.len() > 1, "{lines:?}");
    assert!(
        lines
            .iter()
            .all(|l| shuyi_assets::lang::text_width(l, &wide) <= TEXT_W),
        "{lines:?}"
    );
    assert!(
        lines[1..].iter().all(|l| l.starts_with(WRAP_INDENT)),
        "{lines:?}"
    );
    let starts = |l: &String| l.trim_start().chars().next();
    assert!(
        lines
            .iter()
            .all(|l| !matches!(starts(l), Some('，' | '。' | '：')))
    );
}

#[test]
fn first_shown_scrolls_just_enough_to_show_the_focus() {
    let b = |n| vec![String::new(); n];
    let blocks = [b(2), b(2), b(3), b(1)];
    assert_eq!(first_shown(&blocks, 0, 4), 0);
    assert_eq!(first_shown(&blocks, 1, 4), 0);
    assert_eq!(first_shown(&blocks, 2, 4), 2);
    assert_eq!(first_shown(&blocks, 2, 5), 1);
    assert_eq!(first_shown(&blocks, 3, 6), 1);
    assert_eq!(first_shown(&blocks, 3, 4), 2);
    // A block taller than the rows: shown from itself.
    assert_eq!(first_shown(&[b(5)], 0, 4), 0);
    assert_eq!(first_shown(&blocks, 2, 2), 2);
}

#[test]
fn panel_rows() {
    assert_eq!(
        (TITLE_ROW, CHARGES_ROW, LIST_ROW, PROMPT_ROW),
        (1, 2, 4, crate::screens::battle::layout::MAP_VIEW.h - 3)
    );
}

/// A list of `lines` entries `e0`, `e1`… focused on `focus`.
fn view(lines: usize, focus: usize) -> RewindView {
    RewindView {
        title: "Rewind".into(),
        charges: "3 of 3 charges left".into(),
        spent: false,
        entries: (0..lines).map(|i| format!("e{i}")).collect(),
        focus,
        nothing: None,
        prompt: None,
    }
}

/// `view` painted.
fn painted(view: &RewindView) -> GlyphBuffer {
    painted_in(&ctx(), view)
}

fn painted_in(c: &Ctx, view: &RewindView) -> GlyphBuffer {
    let black = c.palette.get(UiColor::Black);
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', black, black));
    paint_list(c, view, &mut buf);
    buf
}

/// Ticket 1380: the rewind list wears the panel frame in the picture look.
#[test]
fn the_picture_look_frames_the_rewind_list() {
    use crate::screens::battle::layout::SIDE_PANEL_FRAMED;
    // Ticket 1460: in the side panel's place, a row down.
    let buf = painted_in(&crate::frames::tests::framed_ctx(), &view(3, 0));
    crate::frames::tests::assert_framed(&buf, "ui/panel.png", SIDE_PANEL_FRAMED);
    crate::frames::guard_tests::assert_apart(&buf, &[]);
    // Ticket 1382: the cursor on the focused entry, the second.
    let buf = painted_in(&crate::frames::tests::framed_ctx(), &view(3, 1));
    let entry = Rect::new(TEXT_X - 1, LIST_ROW + 2, SIDE_PANEL.w - 2, 1);
    crate::frames::tests::assert_cursor_on(&buf, entry);
    // A long list scrolls to its last entry, over the prompt's row; the
    // title and the charges a row down too.
    let c = crate::frames::tests::framed_ctx();
    let top = painted_in(&c, &view(3, 0));
    assert_eq!(row(&top, TITLE_ROW + 1), "Rewind");
    assert_eq!(row(&top, CHARGES_ROW + 1), "3 of 3 charges left");
    let prompt = SIDE_PANEL_FRAMED.y + SIDE_PANEL_FRAMED.h - 3;
    let fit = usize::try_from(prompt - 2 - LIST_ROW).unwrap();
    let n = fit + 20;
    let buf = painted_in(&c, &view(n, n - 1));
    assert_eq!(row(&buf, prompt - 2), format!("e{}", n - 1));
    assert_eq!(row(&buf, LIST_ROW + 1), "e20", "as many as fit");
    // Nothing to rewind: said on the list's first row.
    let mut none = view(0, 0);
    none.nothing = Some("Nothing yet".into());
    assert_eq!(row(&painted_in(&c, &none), LIST_ROW + 1), "Nothing yet");
}

/// Row `y` of the panel of `buf`, inside its border, trimmed.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    (TEXT_X..SIDE_PANEL.x + SIDE_PANEL.w - 1)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect::<String>()
        .trim()
        .to_owned()
}

#[test]
fn a_long_list_fills_the_rows_above_the_prompt_and_scrolls_to_the_focus() {
    // The rows from LIST_ROW to the blank row above the prompt, and 8
    // entries more.
    let fit = usize::try_from(PROMPT_ROW - 1 - LIST_ROW).unwrap();
    let n = fit + 8;
    let buf = painted(&view(n, 0));
    assert_eq!(row(&buf, LIST_ROW), "e0");
    assert_eq!(row(&buf, PROMPT_ROW - 2), format!("e{}", fit - 1));
    assert_eq!(row(&buf, PROMPT_ROW - 1), "");
    assert_eq!(row(&buf, PROMPT_ROW), "");
    let buf = painted(&view(n, n - 1));
    assert_eq!(row(&buf, LIST_ROW), "e8");
    assert_eq!(row(&buf, PROMPT_ROW - 2), format!("e{}", n - 1));
    assert_eq!(row(&buf, PROMPT_ROW - 1), "");
}

#[test]
fn the_title_charges_focus_and_prompt_go_in_their_rows() {
    let c = ctx();
    let p = &c.palette;
    let mut v = view(3, 1);
    v.prompt = Some("Use 1 of 3 charges?".into());
    let buf = painted(&v);
    assert_eq!(row(&buf, TITLE_ROW), "Rewind");
    assert_eq!(row(&buf, CHARGES_ROW), "3 of 3 charges left");
    assert_eq!(row(&buf, PROMPT_ROW), "Use 1 of 3 charges?");
    let fg = |y| buf.get(TEXT_X, y).unwrap().fg;
    assert_eq!(fg(CHARGES_ROW), p.get(UiColor::Text));
    assert_eq!(fg(PROMPT_ROW), p.get(UiColor::TextHighlight));
    // The highlighted entry inverted, across the panel.
    let focused = buf.get(TEXT_X + 10, LIST_ROW + 1).unwrap();
    assert_eq!(focused.bg, p.get(UiColor::PanelBorderFocus));
    let other = buf.get(TEXT_X, LIST_ROW).unwrap();
    assert_eq!(other.bg, p.get(UiColor::PanelBg));
    // No charge left: in the warning colour. Nothing to go back to: said
    // where the list goes, and no list.
    v.spent = true;
    v.entries.clear();
    v.nothing = Some("Nothing to rewind yet".into());
    let buf = painted(&v);
    assert_eq!(
        buf.get(TEXT_X, CHARGES_ROW).unwrap().fg,
        p.get(UiColor::HpLow)
    );
    assert_eq!(row(&buf, LIST_ROW), "Nothing to rewind yet");
    assert_eq!(row(&buf, LIST_ROW + 1), "");
}
