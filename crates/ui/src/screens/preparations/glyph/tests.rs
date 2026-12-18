//! Tests of where the Preparations screen puts what its view says, on the
//! debug Quick Battle (`preparations::tests`) and on views made by hand.

use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::input::Action::{Confirm, CursorDown, CursorUp};
use crate::screen::{Screen, tests::ctx};
use crate::screens::preparations::tests::{screen, update};
use crate::screens::preparations::view::HolderView;
use crate::screens::preparations::{Tab, TabView, UnitRowView};
use crate::widgets::AskView;

/// A buffer full of a colour the screen doesn't use, to see what is left
/// unpainted.
fn stale(c: &Ctx) -> GlyphBuffer {
    let enemy = c.palette.get(UiColor::Enemy);
    GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new('x', enemy, enemy))
}

/// `view` as painted.
fn painted(c: &Ctx, view: &PreparationsView) -> GlyphBuffer {
    let mut buf = stale(c);
    paint(c, view, &mut buf);
    buf
}

/// Row `y` of `buf`.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(buf.width()))
        .map(|x| buf.get(x, y).map_or(' ', |cell| cell.glyph))
        .collect()
}

/// The colours of the cell at (`x`, `y`): text, then background.
fn colours(buf: &GlyphBuffer, x: i32, y: i32) -> (crate::color::Rgb, crate::color::Rgb) {
    let cell = buf.get(x, y).expect("on the console");
    (cell.fg, cell.bg)
}

fn list<Row>(title: &str, rows: Vec<Row>, cursor: usize, state: ListState) -> ListView<Row> {
    // A window as a fresh cursor on `cursor` shows it.
    let first = crate::widgets::ListCursor::new(rows.len())
        .at(cursor)
        .window(LIST_ROWS)
        .start;
    ListView {
        title: title.to_owned(),
        rows,
        first,
        cursor,
        state,
    }
}

fn unit(name: &str, deployed: bool) -> UnitRowView {
    UnitRowView {
        name: name.to_owned(),
        deployed,
    }
}

fn item(name: &str, detail: &str, usable: bool) -> ItemRowView {
    ItemRowView {
        name: name.to_owned(),
        detail: detail.to_owned(),
        usable,
        holder: None,
    }
}

/// A row of `label`'s vest, with the face `portrait` if any.
fn swap(label: &str, portrait: Option<&str>) -> ItemRowView {
    let holder = HolderView {
        character: None,
        portrait: portrait.map(str::to_owned),
        label: label.to_owned(),
    };
    ItemRowView {
        holder: Some(holder),
        ..item("Leather Vest", "from Them", true)
    }
}

/// [`view`] with `rows` in the stock, the cursor on row `cursor`.
fn with_stock(rows: Vec<ItemRowView>, cursor: usize) -> PreparationsView {
    let mut v = view();
    if let PrepBody::Loadouts(LoadoutsView {
        gear: Some(gear), ..
    }) = &mut v.body
    {
        gear.stock = list("Stock: armor", rows, cursor, ListState::Focused);
    }
    v
}

/// A Loadouts tab made by hand: the second of three units chosen, the
/// cursor on its second slot's first stock row.
fn view() -> PreparationsView {
    let units = vec![unit("Ann", true), unit("Bob", true), unit("Cy", false)];
    let slots = vec![
        SlotRowView {
            label: "Weapon".to_owned(),
            item: Some("Iron Sword".to_owned()),
            wear: "20/25".to_owned(),
        },
        SlotRowView {
            label: "Armor".to_owned(),
            item: None,
            wear: String::new(),
        },
    ];
    let stock = vec![
        item("Chain Mail", "×1  Def +3", true),
        item("Iron Plate", "too heavy", false),
    ];
    PreparationsView {
        element: None,
        heading: "Preparations".to_owned(),
        tabs: vec![
            TabView {
                tab: Tab::Loadouts,
                label: "Loadouts".to_owned(),
                shown: true,
            },
            TabView {
                tab: Tab::Fight,
                label: "Fight!".to_owned(),
                shown: false,
            },
        ],
        on_tabs: false,
        body: PrepBody::Loadouts(LoadoutsView {
            units: list("Units", units, 1, ListState::Chosen),
            gear: Some(GearView {
                slots: list("Bob · Guard", slots, 1, ListState::Chosen),
                item_detail: Some("E  Mt 12  Hit 75  Crit 10  Rng 1-2  Wt 12".to_owned()),
                speed: Some("AS 5".to_owned()),
                benched_note: Some("Not in this battle".to_owned()),
                stock: list("Stock: armor", stock, 0, ListState::Focused),
            }),
        }),
        message: Some("No.".to_owned()),
        leave_question: None,
        help: "help".into(),
    }
}

#[test]
fn every_cell_is_painted_on_every_tab() {
    let c = ctx();
    let mut view = view();
    let consumables = |n| {
        let row = ConsumableRowView {
            name: "Potion".to_owned(),
            count: n,
            effect: "Restore 10 HP".to_owned(),
        };
        list("Stock", vec![row], 0, ListState::Idle)
    };
    let bodies = [
        view.body.clone(),
        PrepBody::Pack(PackView {
            spare: consumables(4),
            pack: consumables(12),
        }),
        PrepBody::Options,
        PrepBody::Fight("Units 4".to_owned()),
    ];
    for body in bodies {
        view.body = body;
        let buf = painted(&c, &view);
        let left = (0..i32::from(ConsoleSpec::PC.rows))
            .flat_map(|y| (0..i32::from(ConsoleSpec::PC.cols)).map(move |x| (x, y)))
            .filter(|&(x, y)| buf.get(x, y).is_some_and(|cell| cell.glyph == 'x'))
            .count();
        assert_eq!(left, 0, "{left} stale cells on {:?}", view.body);
    }
}

#[test]
fn the_lists_sit_side_by_side_under_the_tabs() {
    let c = ctx();
    let buf = painted(&c, &view());
    // The tabs 70 columns from the right edge, as on any console, the
    // first one's name a cell in.
    assert_eq!(TABS_X, crate::console::PC_COLS - 70);
    let gap = " ".repeat(usize::try_from(TABS_X + 1 - 14).unwrap());
    assert_eq!(
        row(&buf, 1).trim_end(),
        format!("  Preparations{gap}Loadouts      Fight!")
    );
    let top = row(&buf, 3);
    assert!(top.starts_with("┌─ Units ──────┐┌─ Bob · Guard ─"), "{top}");
    assert!(top[top.find("┐┌─ Stock").unwrap_or(0)..].starts_with("┐┌─ Stock: armor ─"));
    // An empty slot is a dash; the columns line up.
    let first = row(&buf, 4);
    assert!(
        first.starts_with("│ Ann          ││ Weapon     Iron Sword      20/25 "),
        "{first}"
    );
    assert!(first.contains("││ Chain Mail      ×1  Def +3 "), "{first}");
    assert!(first.ends_with(" │"), "{first}");
    let second = row(&buf, 5);
    assert!(
        second.starts_with("│ Bob          ││ Armor      -          "),
        "{second}"
    );
    assert!(second.contains("││ Iron Plate      too heavy "), "{second}");
    // The highlighted item's numbers are one row under the slots, cut at
    // a gap to fit the box; the speed under them, the note two under it.
    assert!(row(&buf, 7).contains("││ E  Mt 12  Hit 75  Crit 10 "));
    assert!(row(&buf, 8).contains("││ Rng 1-2  Wt 12 "));
    assert!(row(&buf, 9).contains("││ AS 5 "));
    assert!(row(&buf, 11).contains("││ Not in this battle "));
    assert_eq!(row(&buf, MESSAGE_ROW).trim(), "No.");
    assert_eq!(row(&buf, crate::console::PC_ROWS - 1).trim(), "help");
}

#[test]
fn a_pack_row_is_the_name_the_count_and_the_effect() {
    let row = ConsumableRowView {
        name: "Potion".to_owned(),
        count: 4,
        effect: "Restore 10 HP".to_owned(),
    };
    let text = "Potion          ×4   Restore 10 HP".to_owned();
    assert_eq!(consumable_row(&row), (text, true));
}

#[test]
fn the_cursors_row_is_a_bar_the_chosen_rows_are_lit_and_the_rest_dim_or_plain() {
    let c = ctx();
    let p = |u| c.palette.get(u);
    let (bg, bar) = (p(UiColor::PanelBg), p(UiColor::PanelBorderFocus));
    let view = view();
    let buf = painted(&c, &view);
    // Units: a plain row, the chosen one, one left out of the battle.
    assert_eq!(colours(&buf, 2, 4), (p(UiColor::Text), bg));
    assert_eq!(colours(&buf, 2, 5), (p(UiColor::TextHighlight), bg));
    assert_eq!(colours(&buf, 2, 6), (p(UiColor::TextDim), bg));
    // Slots: the chosen one.
    assert_eq!(colours(&buf, 18, 4), (p(UiColor::Text), bg));
    assert_eq!(colours(&buf, 18, 5), (p(UiColor::TextHighlight), bg));
    // Stock: the cursor's row is a bar from border to border; the item the
    // unit can't use is dim.
    for x in [53, 54, crate::console::PC_COLS - 2] {
        assert_eq!(colours(&buf, x, 4), (bg, bar), "column {x}");
    }
    assert_eq!(colours(&buf, 54, 5), (p(UiColor::TextDim), bg));
    // Only the list with the cursor has a lit border.
    assert_eq!(colours(&buf, 0, 3).0, p(UiColor::PanelBorder));
    assert_eq!(colours(&buf, 16, 3).0, p(UiColor::PanelBorder));
    assert_eq!(colours(&buf, 52, 3).0, p(UiColor::PanelBorderFocus));
    // The shown tab is lit; it is a bar while the cursor is on the tabs.
    let black = p(UiColor::Black);
    assert_eq!(
        colours(&buf, TABS_X + 1, 1),
        (p(UiColor::TextHighlight), black)
    );
    assert_eq!(colours(&buf, TABS_X + 15, 1), (p(UiColor::Text), black));
    let on_tabs = PreparationsView {
        on_tabs: true,
        ..view
    };
    let buf = painted(&c, &on_tabs);
    assert_eq!(colours(&buf, TABS_X, 1), (bg, bar));
    assert_eq!(colours(&buf, TABS_X + 15, 1), (p(UiColor::Text), black));
    // The bar wins over dim: the cursor on a unit left out of the battle.
    let mut benched = on_tabs;
    if let PrepBody::Loadouts(loadouts) = &mut benched.body {
        loadouts.units.cursor = 2;
        loadouts.units.state = ListState::Focused;
    }
    assert_eq!(colours(&painted(&c, &benched), 2, 6), (bg, bar));
}

#[test]
fn the_leave_question_takes_the_messages_place() {
    let c = ctx();
    let mut view = view();
    view.leave_question = Some(AskView::new("Leave?".to_owned(), Vec::new()));
    let buf = painted(&c, &view);
    // Under the lists' boxes and a gap.
    assert_eq!(MESSAGE_ROW, UNITS_BOX.y + UNITS_BOX.h + 1);
    assert_eq!(row(&buf, MESSAGE_ROW).trim(), "Leave?");
    let at = row(&buf, MESSAGE_ROW).find("Leave?").unwrap_or(0);
    let x = i32::try_from(at).unwrap_or(0);
    let black = c.palette.get(UiColor::Black);
    let lit = c.palette.get(UiColor::TextHighlight);
    assert_eq!(colours(&buf, x, MESSAGE_ROW), (lit, black));
    view.leave_question = None;
    view.message = None;
    assert_eq!(row(&painted(&c, &view), MESSAGE_ROW).trim(), "");
}

/// Row `y` of the screen as drawn.
fn drawn_row(s: &crate::screens::PreparationsScreen, c: &Ctx, y: i32) -> String {
    let black = c.palette.get(UiColor::Black);
    let mut buf = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        Cell::new(' ', black, black),
    );
    s.draw(c, &mut buf);
    row(&buf, y)
}

/// A list longer than its box scrolls to keep the cursor in view and never
/// draws over the box's border.
#[test]
fn a_long_list_scrolls_inside_its_box() {
    let mut c = ctx();
    let mut s = screen(&c);
    let scout = s.prep.bench[0].clone();
    // 7 more than the box shows with the 5 units there are.
    let extras = LIST_ROWS + 7;
    for i in 0..extras {
        let mut extra = scout.clone();
        extra.name = format!("Extra {i}");
        s.prep.bench.push(extra);
    }
    // 4 deployed units, the scout and the extras: Up from the first wraps
    // to the last.
    update(&mut s, &mut c, &[Confirm, CursorUp]);
    let last = format!("Extra {}", extras - 1);
    assert_eq!(s.unit().map(|u| u.name.as_str()), Some(last.as_str()));
    // The box's rows of names between its borders.
    let bottom = UNITS_BOX.y + UNITS_BOX.h - 1;
    assert!(
        drawn_row(&s, &c, 4).starts_with("│ Extra 7"),
        "{}",
        drawn_row(&s, &c, 4)
    );
    assert!(drawn_row(&s, &c, bottom - 1).starts_with(&format!("│ {last}")));
    assert!(drawn_row(&s, &c, bottom).starts_with("└──────────────┘"));
    assert_eq!(drawn_row(&s, &c, bottom + 1).trim(), "");
    // Back at the top, the first rows show again.
    update(&mut s, &mut c, &[CursorDown]);
    assert!(drawn_row(&s, &c, 4).starts_with("│ Test Lord"));
    let at_bottom = format!("│ Extra {}", LIST_ROWS - 6);
    assert!(drawn_row(&s, &c, bottom - 1).starts_with(&at_bottom));
}

/// A swap row with a face is three rows tall: the face at its left, its
/// text on its middle row (0479).
#[test]
fn a_swap_row_starts_with_the_holders_face() {
    let c = ctx();
    let rows = vec![
        item("Chain Mail", "×1  Def +3", true),
        swap("Lo", Some("test_lord")),
        swap("Sc", None),
    ];
    let buf = painted(&c, &with_stock(rows, 0));
    let (cw, ch) = buf.spec().cell_px();
    let at = (STOCK_BOX.x + 2, STOCK_BOX.y + 2);
    let faces: Vec<_> = buf.sprites().iter().map(|s| (s.dest, s.layer)).collect();
    let dest = PxRect::new(at.0 * cw, at.1 * ch, FACE_PX, FACE_PX);
    assert_eq!(faces, [(dest, Layer::Under)]);
    let skip = usize::try_from(STOCK_BOX.x).unwrap();
    let text = |y| row(&buf, y).chars().skip(skip).collect::<String>();
    assert_eq!(text(5).trim_matches('│').trim(), "");
    assert!(text(6).contains("│        Leather Vest"), "{}", text(6));
    // The holder with no face: its map letters on one row, in the
    // player's colour.
    assert!(text(8).starts_with("│ Sc Leather Vest"), "{}", text(8));
    let player = c.palette.get(UiColor::Player);
    assert_eq!(colours(&buf, STOCK_BOX.x + 2, 8).0, player);
    assert_eq!(text(9).trim_matches('│').trim(), "");
}

/// On the cursor's bar the letters take the bar's text colour.
#[test]
fn the_letters_on_the_bar_are_the_bars_colour() {
    let c = ctx();
    let buf = painted(&c, &with_stock(vec![swap("Sc", None)], 0));
    let (fg, bg) = colours(&buf, STOCK_BOX.x + 2, STOCK_BOX.y + 1);
    assert_eq!((fg, bg), colours(&buf, STOCK_BOX.x + 6, STOCK_BOX.y + 1));
    assert_eq!(bg, c.palette.get(UiColor::PanelBorderFocus));
}

/// Rows hidden below show `▼` at the box's bottom right, rows hidden
/// above `▲` at its top right (Nick, 0479).
#[test]
fn arrows_show_rows_hidden_above_and_below() {
    let c = ctx();
    // Rows of three: three more than the box shows.
    let n = usize::try_from((STOCK_BOX.h - 2) / 3 + 3).unwrap();
    let faces = || (0..n).map(|_| swap("Lo", Some("test_lord"))).collect();
    let mark = |buf: &GlyphBuffer, y| buf.get(STOCK_BOX.x + STOCK_BOX.w - 2, y).map(|c| c.glyph);
    let (top, bottom) = (STOCK_BOX.y + 1, STOCK_BOX.y + STOCK_BOX.h - 2);
    let first = painted(&c, &with_stock(faces(), 0));
    assert_eq!(
        (mark(&first, top), mark(&first, bottom)),
        (Some(' '), Some('▼'))
    );
    let middle = painted(&c, &with_stock(faces(), n - 2));
    assert_eq!(
        (mark(&middle, top), mark(&middle, bottom)),
        (Some('▲'), Some('▼'))
    );
    let last = painted(&c, &with_stock(faces(), n - 1));
    assert_eq!(
        (mark(&last, top), mark(&last, bottom)),
        (Some('▲'), Some(' '))
    );
    // A short list has neither.
    let short = painted(&c, &with_stock(vec![swap("Sc", None)], 0));
    assert_eq!(
        (mark(&short, top), mark(&short, bottom)),
        (Some(' '), Some(' '))
    );
}

/// Rows that fill the box exactly all show, the last on its bottom row,
/// with no arrow.
#[test]
fn rows_that_just_fit_all_show() {
    let c = ctx();
    let inner = STOCK_BOX.h - 2;
    let rows = (0..inner)
        .map(|i| item(&format!("Row {i}"), "", true))
        .collect();
    let buf = painted(&c, &with_stock(rows, 0));
    let bottom = STOCK_BOX.y + inner;
    let skip = usize::try_from(STOCK_BOX.x).unwrap();
    let last: String = row(&buf, bottom).chars().skip(skip).collect();
    assert!(last.starts_with(&format!("│ Row {} ", inner - 1)), "{last}");
    let mark = buf
        .get(STOCK_BOX.x + STOCK_BOX.w - 2, bottom)
        .map(|c| c.glyph);
    assert_eq!(mark, Some(' '));
}

#[test]
fn a_face_is_drawn_48_pixels_keeping_its_shape() {
    assert_eq!(face_size((64, 64)), (48, 48));
    assert_eq!(face_size((32, 32)), (48, 48));
    assert_eq!(face_size((64, 32)), (48, 24));
}

/// A list longer than its box shows only the rows that fit, from the
/// view's first row: the bottom border stays whole (1238).
#[test]
fn a_long_list_shows_only_the_rows_that_fit_from_its_first() {
    let c = ctx();
    let mut buf = stale(&c);
    // From the sixth row, with 12 rows more past the box's.
    let n = 5 + LIST_ROWS + 12;
    let rows: Vec<UnitRowView> = (0..n).map(|i| unit(&format!("u{i}"), true)).collect();
    let mut view = list("Units", rows, 20, ListState::Focused);
    view.first = 5;
    paint_list(&c, &mut buf, UNITS_BOX, &view, |u| {
        (u.name.clone(), u.deployed)
    });
    let (top, bottom) = (UNITS_BOX.y + 1, UNITS_BOX.y + UNITS_BOX.h - 1);
    assert!(row(&buf, top).contains("u5 "));
    let last = 5 + LIST_ROWS - 1;
    assert!(row(&buf, bottom - 1).contains(&format!("u{last}")));
    assert!(!row(&buf, bottom - 1).contains(&format!("u{}", last + 1)));
    assert!(!row(&buf, bottom).contains('u'), "nothing over the border");
    assert!(row(&buf, bottom).contains("──"), "the border is whole");
}

/// The picture look frames the lists, each title on its plate (1381; the
/// shop's box is the battle's, framed by 1380); 1460: there the three
/// stand two columns apart, no frame over another's, every row's text
/// whole inside its box.
#[test]
fn the_picture_look_frames_the_lists() {
    let c = crate::frames::tests::framed_ctx();
    let buf = painted(&c, &view());
    let [units, slots, stock] = LOADOUT_BOXES_FRAMED;
    crate::frames::tests::assert_framed(&buf, "ui/panel.png", units);
    crate::frames::tests::assert_framed(&buf, "ui/panel.png", slots);
    crate::frames::tests::assert_framed(&buf, "ui/panel.png", stock);
    crate::frames::guard_tests::assert_apart(&buf, &[]);
    // Ticket 1382: the one cursor is on the focused list's row (the
    // stock's first), none on the chosen lists' rows.
    let row = Rect::new(stock.x + 1, stock.y + 1, stock.w - 2, 1);
    crate::frames::tests::assert_cursor_on(&buf, row);
    // The rows as the glyph look has them, each in its own box.
    let glyphs = painted(&crate::screen::tests::ctx(), &view());
    let text = |buf: &GlyphBuffer, b: Rect, y: i32| -> String {
        (b.x + 1..b.x + b.w - 1)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect::<String>()
            .trim()
            .to_owned()
    };
    let lines = [(units, UNITS_BOX), (slots, SLOTS_BOX), (stock, STOCK_BOX)];
    for (framed, lines_box) in lines {
        for y in framed.y + 1..framed.y + framed.h - 1 {
            assert_eq!(
                text(&buf, framed, y),
                text(&glyphs, lines_box, y),
                "row {y}"
            );
        }
    }
}
