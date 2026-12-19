//! The battle screen skin's tests: where things are painted and in which
//! colours. What is shown is tested on the view (`battle/tests.rs`,
//! `battle/view_tests.rs`).

use trpg_core::{Faction, Outcome, Phase};

use super::*;
use crate::color::tests::game_palette;
use crate::input::Action;
use crate::screen::Screen;
use crate::screen::tests::ctx;
use crate::screens::battle::BattleScreen;
use crate::screens::battle::testing::{SMALL_ORIGIN, quick, render, step};
use crate::screens::battle::tests::{knight_in_forest, lord_menu};
use crate::screens::battle::view::{
    BannerView, ElementLineView, MenuHeader, MessageView, ObjectiveLine, ObjectiveView,
    PanelCellView, PanelPreviewView, PanelUnitView, TerrainView, TogglesView, UsesView,
};
use crate::widgets::AskView;

const NARROW: shuyi_assets::font::CellWidths = shuyi_assets::font::CellWidths::NARROW;

/// The glyphs of row `y` from column `from`, `n` of them.
fn cells(buf: &GlyphBuffer, y: i32, from: i32, n: i32) -> String {
    (from..from + n)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect()
}

/// The text of row `y` of the side panel, inside its border, trimmed.
fn panel_row(buf: &GlyphBuffer, y: i32) -> String {
    cells(buf, y, SIDE_PANEL.x + 1, SIDE_PANEL.w - 2)
        .trim()
        .to_owned()
}

/// Row `y`, trimmed.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    cells(buf, y, 0, i32::from(buf.width())).trim().to_owned()
}

/// `view` of `s` changed by `change`, painted.
fn painted(s: &BattleScreen, change: impl FnOnce(&mut BattleView)) -> GlyphBuffer {
    let c = ctx();
    let mut view = s.view(&c);
    change(&mut view);
    let mut buf = render(s, &c);
    paint(&c, &view, &mut buf);
    buf
}

#[test]
fn menus_go_right_of_the_tile_unless_they_would_leave_the_view() {
    // A glyph tile: two cells wide, one high.
    let beside = |(x, y), size| menu_origin(Rect::new(x, y, 2, 1), size);
    // The first item (under the top border) level with the tile.
    assert_eq!(beside((10, 4), (10, 4)), (13, 3));
    // Too far right (past the map view's right edge): left of the tile.
    let w = MAP_VIEW.w;
    assert_eq!(beside((w - 10, 4), (10, 4)), (w - 21, 3));
    assert_eq!(beside((w - 13, 4), (10, 4)), (w - 10, 3));
    // Too low or high: moved to fit; never off the left edge.
    let low = MAP_VIEW.y + MAP_VIEW.h - 1;
    assert_eq!(beside((10, low), (10, 4)), (13, low - 3));
    // Too wide for either side: below the tile, or above it when there is
    // no room below, never over it; kept inside the view's right edge.
    let (x, wide) = (w / 2 + 1, w / 2 + 4);
    assert_eq!(beside((x, 15), (wide, 4)), (w - wide, 16));
    assert_eq!(beside((2, 0), (MAP_VIEW.w, 4)), (0, 1));
    let area = MAP_VIEW;
    let bottom = area.y + area.h - 1;
    assert_eq!(beside((x, bottom), (wide, 4)), (w - wide, bottom - 4));
    // Room neither below nor above: today's place.
    assert_eq!(beside((2, 3), (MAP_VIEW.w, area.h)), (0, 0));
    // A bigger tile (another skin's): right of all of it, level with
    // its top row.
    assert_eq!(menu_origin(Rect::new(10, 4, 4, 2), (10, 4)), (15, 3));
    assert_eq!(
        menu_origin(Rect::new(w - 12, 4, 4, 2), (10, 4)),
        (w - 23, 3)
    );
}

/// A menu that keeps clear of an area skill's reach goes beside the whole
/// reach (ticket 0492): right of it, or left of it at the view's right
/// edge.
#[test]
fn a_menu_goes_beside_the_reach_it_keeps_clear_of() {
    // Inspire's radius-2 diamond around the glyph tile at (x, 10).
    let reach = |x: i32| {
        let near = (-2..=2_i32).flat_map(|dx| (-2..=2_i32).map(move |dy| (dx, dy)));
        near.filter(|&(dx, dy)| dx.abs() + dy.abs() <= 2 && (dx, dy) != (0, 0))
            .map(move |(dx, dy)| Rect::new(x + 2 * dx, 10 + dy, 2, 1))
    };
    let tile = Rect::new(20, 10, 2, 1);
    let anchor = beside_all(tile, reach(20));
    assert_eq!(anchor, Rect::new(16, 8, 10, 5));
    // Right of the reach, its first item level with the reach's top row.
    assert_eq!(menu_origin(anchor, (10, 4)), (27, 7));
    // No reach: beside the tile, as every menu.
    assert_eq!(beside_all(tile, []), tile);
    // At the view's right edge (the map's): left of the reach.
    let x = MAP_VIEW.w - 6;
    let edge = beside_all(Rect::new(x, 10, 2, 1), reach(x));
    assert_eq!(edge, Rect::new(x - 4, 8, 10, 5));
    assert_eq!(edge.x + edge.w, MAP_VIEW.w);
    assert_eq!(menu_origin(edge, (10, 4)), (x - 15, 7));
}

#[test]
fn the_menu_is_painted_one_cell_right_of_its_units_tile() {
    let mut c = ctx();
    let s = lord_menu(&mut c);
    let buf = render(&s, &c);
    // The lord stands at (5, 5), two cells a tile right of the camera's
    // left column; its first item is level with its tile.
    let (left, top) = (2 * (5 - SMALL_ORIGIN.x) + 3, 5 - SMALL_ORIGIN.y);
    assert_eq!(cells(&buf, top - 1, left, 10), "┌────────┐");
    assert_eq!(cells(&buf, top, left, 10), "│ Attack │");
    assert_eq!(cells(&buf, top + 1, left, 10), "│ Arts   │");
    assert_eq!(cells(&buf, top + 2, left, 10), "│ Skill  │");
    assert_eq!(cells(&buf, top + 3, left, 10), "│ Item   │");
    assert_eq!(cells(&buf, top + 4, left, 10), "│ Equip  │");
    assert_eq!(cells(&buf, top + 5, left, 10), "│ Wait   │");
    let p = &c.palette;
    assert_eq!(buf.get(left + 2, top).unwrap().fg, p.get(UiColor::TextDim));
    assert_eq!(
        buf.get(left + 2, top + 5).unwrap().bg,
        p.get(UiColor::PanelBorderFocus)
    );
    // The panel shows the lord.
    assert_eq!(panel_row(&buf, 5), "Test Lord");
}

#[test]
fn a_menus_header_is_painted_in_its_top_border() {
    let mut c = ctx();
    let s = lord_menu(&mut c);
    let spent = |spent: bool| {
        painted(&s, |v| {
            let menu = v.menu.as_mut().unwrap();
            menu.header = Some(MenuHeader {
                name: "Iron Sword".to_owned(),
                uses: Some(super::super::view::UsesView {
                    text: "0/20".to_owned(),
                    spent,
                }),
                icon: None,
            });
        })
    };
    let buf = spent(false);
    // The menu's top border, as the one beside the lord at (5, 5).
    let (left, top) = (2 * (5 - SMALL_ORIGIN.x) + 3, 4 - SMALL_ORIGIN.y);
    assert_eq!(cells(&buf, top, left, 18), "┌─ Iron Sword 0/20");
    let p = &c.palette;
    let fg = |buf: &GlyphBuffer, dx| buf.get(left + dx, top).unwrap().fg;
    assert_eq!(fg(&buf, 3), p.get(UiColor::TextHighlight));
    assert_eq!(fg(&buf, 14), p.get(UiColor::Text));
    assert_eq!(fg(&spent(true), 14), p.get(UiColor::HpLow));
}

#[test]
fn the_panel_is_double_bordered_while_a_unit_is_selected() {
    let mut c = ctx();
    let mut s = quick();
    assert_eq!(render(&s, &c).get(SIDE_PANEL.x, 0).unwrap().glyph, '┌');
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(render(&s, &c).get(SIDE_PANEL.x, 0).unwrap().glyph, '╔');
}

#[test]
fn the_panel_paints_the_terrain_then_the_unit() {
    let c = ctx();
    let s = knight_in_forest();
    let buf = render(&s, &c);
    let rows: Vec<String> = (1..10).map(|y| panel_row(&buf, y)).collect();
    assert_eq!(rows[0], "Forest");
    assert_eq!(rows[1], "DEF +1  AVO +20");
    assert_eq!(rows[2], "");
    assert_eq!(rows[4], "Test Knight");
    assert_eq!(rows[5], "Guard  Lv 1");
    assert!(rows[6].starts_with("HP 9/20"), "{}", rows[6]);
    assert_eq!(rows[7], "Player");
    // At 9/20 of max HP: 5 of 10 cells, `hp_mid`.
    let bar = cells(&buf, UNIT_ROW + 2, HP_BAR_X, HP_BAR_CELLS);
    assert_eq!(bar, "█████░░░░░");
    let p = &c.palette;
    let at = |x, y| buf.get(x, y).unwrap().fg;
    assert_eq!(at(HP_BAR_X, UNIT_ROW + 2), p.get(UiColor::HpMid));
    assert_eq!(at(TEXT_X, TERRAIN_ROW), p.get(UiColor::TextHighlight));
    assert_eq!(at(TEXT_X, UNIT_ROW), p.get(UiColor::Player));
    assert_eq!(at(TEXT_X, UNIT_ROW + 3), p.get(UiColor::TextDim));
}

#[test]
fn the_panel_cuts_long_lines_and_names_an_enemy_in_its_colour() {
    let c = ctx();
    let p = game_palette();
    let mut buf = render(&quick(), &c);
    let panel = PanelView {
        selected: false,
        terrain: Some(TerrainView {
            name: "A".repeat(40),
            bonuses: "DEF +0  AVO +0".to_owned(),
            heals: Some("Heals 20% HP".to_owned()),
        }),
        unit: Some(PanelUnitView {
            name: "B".repeat(40),
            faction: Faction::Enemy,
            class_level: "Brigand  Lv 2".to_owned(),
            hp_name: "HP".to_owned(),
            hp: 20,
            max: 20,
            faction_name: "Enemy".to_owned(),
            ..ellery_panel(true)
        }),
        gold: "Gold 0".to_owned(),
        preview: None,
    };
    paint_panel(&c, &panel, &mut buf);
    assert_eq!(panel_row(&buf, TERRAIN_ROW), "A".repeat(TEXT_W));
    assert_eq!(panel_row(&buf, TERRAIN_ROW + 2), "Heals 20% HP");
    assert_eq!(panel_row(&buf, UNIT_ROW), "B".repeat(TEXT_W));
    assert_eq!(buf.get(TEXT_X, UNIT_ROW).unwrap().fg, p.get(UiColor::Enemy));
    // Full HP: a whole bar.
    let bar = cells(&buf, UNIT_ROW + 2, HP_BAR_X, HP_BAR_CELLS);
    assert_eq!(bar, "██████████");
}

/// Ellery on Chapter 1's start, as `look-and-feel.md` *Side panel* shows
/// her; `armed`: her Iron Sword in hand, or nothing.
fn ellery_panel(armed: bool) -> PanelUnitView {
    let cells = |pairs: &[(&str, &str)]| -> Vec<PanelCellView> {
        pairs
            .iter()
            .map(|&(name, value)| PanelCellView {
                name: name.to_owned(),
                value: value.to_owned(),
                changed: false,
            })
            .collect()
    };
    let (atk, hit, crit) = if armed {
        ("13", "104", "3")
    } else {
        ("--", "--", "--")
    };
    PanelUnitView {
        element: None,
        name: "Ellery".to_owned(),
        faction: Faction::Player,
        class_level: "Exile  Lv 1".to_owned(),
        hp_name: "HP".to_owned(),
        hp: 19,
        max: 19,
        hp_then: None,
        faction_name: "Player".to_owned(),
        stats: cells(&[
            ("Str", "8"),
            ("Mag", "1"),
            ("Dex", "7"),
            ("Spd", "7"),
            ("Def", "6"),
            ("Res", "5"),
            ("Mov", "5"),
        ]),
        weapon: armed.then(|| MenuHeader {
            name: "Iron Sword".to_owned(),
            uses: Some(UsesView {
                text: "20/20".to_owned(),
                spent: false,
            }),
            icon: None,
        }),
        no_weapon: "--".to_owned(),
        combat: cells(&[
            ("Atk", atk),
            ("Hit", hit),
            ("Crit", crit),
            ("Avo", "14"),
            ("AS", "5"),
        ]),
    }
}

/// The side panel painted over `quick` with `unit` under the cursor.
fn panel_with(unit: PanelUnitView) -> GlyphBuffer {
    panel_aimed(unit, None)
}

/// [`panel_with`], with `preview` of what is aimed at the top (1286).
fn panel_aimed(unit: PanelUnitView, preview: Option<PanelPreviewView>) -> GlyphBuffer {
    let c = ctx();
    let mut buf = render(&quick(), &c);
    let panel = PanelView {
        selected: false,
        terrain: Some(TerrainView {
            name: "Road".to_owned(),
            bonuses: "DEF +0  AVO +0".to_owned(),
            heals: None,
        }),
        unit: Some(unit),
        gold: "Gold 0".to_owned(),
        preview,
    };
    paint_panel(&c, &panel, &mut buf);
    buf
}

/// The side panel's rows, from the terrain to the gold, trimmed.
fn panel_text(buf: &GlyphBuffer) -> String {
    (TERRAIN_ROW..=GOLD_ROW)
        .map(|y| panel_row(buf, y))
        .collect::<Vec<_>>()
        .join(
            "
",
        )
        .trim_end()
        .to_owned()
}

#[test]
fn the_panel_paints_the_stats_weapon_and_combat_numbers_as_designed() {
    let buf = panel_with(ellery_panel(true));
    let rows: Vec<_> = (STATS_ROW..STATS_ROW + 9)
        .map(|y| panel_row(&buf, y))
        .collect();
    // `look-and-feel.md` *Side panel*, line for line.
    assert_eq!(
        rows,
        [
            "Str   8     Mag   1",
            "Dex   7     Spd   7",
            "Def   6     Res   5",
            "Mov   5",
            "",
            "Iron Sword        20/20",
            "Atk  13     Hit 104",
            "Crit  3     Avo  14",
            "AS    5",
        ]
    );
    assert_eq!(panel_row(&buf, UNIT_ROW + 4), "");
    // Names dim, numbers lit.
    let p = game_palette();
    let fg = |x: i32, y: i32| buf.get(x, y).unwrap().fg;
    assert_eq!(fg(TEXT_X, STATS_ROW), p.get(UiColor::TextDim));
    assert_eq!(fg(TEXT_X + 6, STATS_ROW), p.get(UiColor::Text));
    assert_eq!(
        fg(TEXT_X + PANEL_CELL_GAP, STATS_ROW + 6),
        p.get(UiColor::TextDim)
    );
    assert_eq!(
        fg(TEXT_X + PANEL_CELL_GAP + 6, STATS_ROW + 6),
        p.get(UiColor::Text)
    );
}

#[test]
fn a_long_weapon_name_is_cut_a_space_before_its_uses() {
    let mut unit = ellery_panel(true);
    if let Some(w) = unit.weapon.as_mut() {
        w.name = "W".repeat(30);
    }
    let buf = panel_with(unit);
    // 23 columns: 17 of the name, a space, `20/20`.
    assert_eq!(
        panel_row(&buf, STATS_ROW + 5),
        format!("{} 20/20", "W".repeat(17))
    );
}

#[test]
fn a_raised_stat_and_spent_uses_have_their_colours() {
    let mut unit = ellery_panel(true);
    unit.stats[4].changed = true;
    if let Some(uses) = unit.weapon.as_mut().and_then(|w| w.uses.as_mut()) {
        uses.text = "0/20".to_owned();
        uses.spent = true;
    }
    let buf = panel_with(unit);
    let p = game_palette();
    let fg = |x: i32, y: i32| buf.get(x, y).unwrap().fg;
    assert_eq!(fg(TEXT_X + 6, STATS_ROW + 2), p.get(UiColor::Effect));
    assert_eq!(fg(TEXT_X + 22, STATS_ROW + 5), p.get(UiColor::HpLow));
}

#[test]
fn panel_snapshots_an_ally_an_enemy_and_a_unit_with_nothing_in_hand() {
    let brigand = PanelUnitView {
        name: "Brigand".to_owned(),
        faction: Faction::Enemy,
        class_level: "Brigand  Lv 1".to_owned(),
        hp: 20,
        max: 20,
        faction_name: "Enemy".to_owned(),
        weapon: Some(MenuHeader {
            name: "Iron Axe".to_owned(),
            uses: Some(UsesView {
                text: "20/20".to_owned(),
                spent: false,
            }),
            icon: None,
        }),
        combat: ellery_panel(true)
            .combat
            .into_iter()
            .zip(["14", "79", "1", "8", "-1"])
            .map(|(cell, value)| PanelCellView {
                value: value.to_owned(),
                ..cell
            })
            .collect(),
        ..ellery_panel(true)
    };
    insta::assert_snapshot!("panel_ally", panel_text(&panel_with(ellery_panel(true))));
    insta::assert_snapshot!("panel_enemy", panel_text(&panel_with(brigand)));
    insta::assert_snapshot!(
        "panel_unarmed",
        panel_text(&panel_with(ellery_panel(false)))
    );
}

#[test]
fn panel_text_fits_inside_the_border() {
    assert_eq!(
        TEXT_X + i32::try_from(TEXT_W).unwrap(),
        SIDE_PANEL.x + SIDE_PANEL.w - 2
    );
    // The bar ends well inside the border (the panel's last column, 113).
    assert_eq!(HP_BAR_X + HP_BAR_CELLS, SIDE_PANEL.x + 23);
}

#[test]
fn the_notes_box_keeps_off_the_noted_units_rows() {
    // A box of 8 rows is centred in the view, on rows `mid..mid + 8`.
    let h = MAP_VIEW.h;
    let mid = (h - 8) / 2;
    assert_eq!(centred_top(8), mid);
    assert_eq!(box_top(8, &[]), mid);
    assert_eq!(
        box_top(8, &[mid - 1, mid + 8]),
        mid,
        "just above and below it"
    );
    // Covered: the top (rows 1..9), unless a unit is there too; then
    // the bottom (the 8 rows over the last).
    let low = h - 9;
    assert_eq!(box_top(8, &[mid]), 1);
    assert_eq!(box_top(8, &[mid + 7, 9, 0]), 1);
    assert_eq!(box_top(8, &[mid + 7, 1]), low);
    assert_eq!(box_top(8, &[mid, 8]), low);
    assert_eq!(box_top(8, &[mid + 4, 8, low - 1, h - 1]), low);
    // Nowhere is clear: centred.
    assert_eq!(box_top(8, &[mid + 4, 8, low]), mid);
    assert_eq!(box_top(8, &[mid + 4, 5, low + 7]), mid);
}

#[test]
fn banners_take_their_phases_colour_and_are_centred_on_the_map() {
    let kinds = [Phase::Player, Phase::Enemy, Phase::Other]
        .map(|phase| banner_color(BannerKind::Phase { phase, turn: 1 }));
    assert_eq!(kinds, [UiColor::Player, UiColor::Enemy, UiColor::Ally]);
    let won = BannerKind::Outcome(Outcome::Victory);
    assert_eq!(banner_color(won), UiColor::TextHighlight);
    let lost = BannerKind::Outcome(Outcome::Defeat);
    assert_eq!(banner_color(lost), UiColor::HpLow);
    let c = ctx();
    let buf = painted(&quick(), |v| {
        v.banner = Some(BannerView {
            kind: lost,
            title: "DEFEAT".to_owned(),
            subtitle: String::new(),
            lines: Vec::new(),
        });
    });
    // A 24 × 6 box in the middle of the map view.
    assert_eq!((BANNER_W, BANNER_H), (24, 6));
    let (x, y) = ((MAP_VIEW.w - BANNER_W) / 2, (MAP_VIEW.h - BANNER_H) / 2);
    assert_eq!(buf.get(x, y).unwrap().glyph, '╔');
    assert_eq!(cells(&buf, y + 2, x, BANNER_W), "║        DEFEAT        ║");
    assert_eq!(
        buf.get(x + 9, y + 2).unwrap().fg,
        c.palette.get(UiColor::HpLow)
    );
}

#[test]
fn heal_numbers_are_high_and_burns_low() {
    assert_eq!(popup_color(PopupKind::Heal), UiColor::HpHigh);
    assert_eq!(popup_color(PopupKind::Burn), UiColor::HpLow);
}

#[test]
fn a_question_is_a_box_in_the_middle_of_the_map_its_answers_dim() {
    let c = ctx();
    let buf = painted(&quick(), |v| {
        v.dialog = Some(DialogView::Question({
            let mut q = AskView::new("End the turn?", Vec::new());
            q.keys = Some("yes / no".into());
            q
        }));
    });
    // 13 cells of text plus a blank and a border each side; 2 lines plus
    // two blank rows and the borders: centred on the map view.
    let (width, height) = (17, 6);
    let (left, top) = ((MAP_VIEW.w - width) / 2, (MAP_VIEW.h - height) / 2);
    let border = format!("╔{}╗", "═".repeat(15));
    assert_eq!(cells(&buf, top, left, width), border);
    assert_eq!(cells(&buf, top + 2, left, width), "║ End the turn? ║");
    let fg = |row| buf.get(left + 2, row).unwrap().fg;
    assert_eq!(fg(top + 2), c.palette.get(UiColor::Text));
    assert_eq!(fg(top + 3), c.palette.get(UiColor::TextDim));
}

#[test]
fn the_objective_page_has_its_title_in_the_border_and_a_dim_notes_heading() {
    let c = ctx();
    let buf = painted(&quick(), |v| {
        v.dialog = Some(DialogView::Objective(ObjectiveView {
            title: "OBJECTIVE".to_owned(),
            lines: vec![ObjectiveLine {
                label: "Win:".to_owned(),
                text: "Rout the enemy".to_owned(),
            }],
            village: None,
            turn: "Turn 1".to_owned(),
            notes: Some(NotesView {
                title: "Notes".to_owned(),
                lines: vec!["• A note.".to_owned()],
            }),
        }));
    });
    let top = (0..MAP_VIEW.h)
        .find(|&y| row(&buf, y).contains(" OBJECTIVE "))
        .unwrap();
    let rows: Vec<String> = (top + 2..top + 7).map(|y| row(&buf, y)).collect();
    assert!(rows[0].contains("║ Win: Rout the enemy"), "{}", rows[0]);
    assert!(rows[1].contains("║ Turn 1"), "{}", rows[1]);
    assert!(rows[3].contains("║ Notes"), "{}", rows[3]);
    assert!(rows[4].contains("║ • A note."), "{}", rows[4]);
    let x = (0..MAP_VIEW.w)
        .find(|&x| buf.get(x, top + 5).unwrap().glyph == 'N')
        .unwrap();
    let p = &c.palette;
    assert_eq!(buf.get(x, top + 5).unwrap().fg, p.get(UiColor::TextDim));
    assert_eq!(buf.get(x, top).unwrap().fg, p.get(UiColor::TextHighlight));
}

/// The quick battle's view painted with `toggles`, `message`, the help
/// `the help` and the debug hint.
fn bar(toggles: Option<TogglesView>, message: Option<MessageView>) -> GlyphBuffer {
    painted(&quick(), |v| {
        v.toggles = toggles;
        v.message = message;
        v.help = "the help".into();
        v.debug_hint = Some(crate::screens::test_debug_hint());
    })
}

#[test]
fn the_toggles_row_has_danger_zone_at_the_left_and_auto_end_in_its_column() {
    let c = ctx();
    let toggles = TogglesView::new("zoom · danger".into(), "auto".into(), 30, &NARROW);
    let buf = bar(Some(toggles), None);
    let row = cells(&buf, HELP_BAR.y, 0, HELP_BAR.w);
    assert_eq!(row.find("zoom · danger"), Some(1), "{row}");
    let auto = row.find("auto").map(|at| row[..at].chars().count());
    assert_eq!(auto, Some(31), "{row}");
    let help = cells(&buf, HELP_ROW, 0, HELP_BAR.w);
    assert!(help.starts_with(" the help "), "{help}");
    assert!(help.ends_with(" F2 debug "), "{help}");
    let p = &c.palette;
    assert_eq!(buf.get(1, HELP_BAR.y).unwrap().fg, p.get(UiColor::TextDim));
    assert_eq!(buf.get(31, HELP_BAR.y).unwrap().fg, p.get(UiColor::TextDim));
    assert_eq!(buf.get(1, HELP_ROW).unwrap().fg, p.get(UiColor::TextDim));
}

#[test]
fn a_preview_line_is_at_the_left_of_the_toggles_row() {
    let c = ctx();
    let said = MessageView {
        text: "Forest → Burning".to_owned(),
        kind: MessageKind::Said,
    };
    let buf = bar(None, Some(said));
    let row = cells(&buf, HELP_BAR.y, 0, HELP_BAR.w);
    assert_eq!(row.trim_end(), " Forest → Burning");
    assert_eq!(
        buf.get(1, HELP_BAR.y).unwrap().fg,
        c.palette.get(UiColor::Text)
    );
    // Nothing over the map's bottom row.
    let plain = bar(None, None);
    let above = HELP_BAR.y - 1;
    assert_eq!(cells(&buf, above, 0, 70), cells(&plain, above, 0, 70));
}

#[test]
fn a_note_is_a_strip_over_the_maps_bottom_row() {
    let c = ctx();
    let toggles = TogglesView::new("danger".into(), "auto".into(), 30, &NARROW);
    let note = MessageView::note("Auto-end: ON".to_owned());
    let buf = bar(Some(toggles), Some(note));
    let strip = cells(&buf, HELP_BAR.y - 1, MAP_VIEW.x, MAP_VIEW.w);
    assert_eq!(strip.trim_end(), " Auto-end: ON");
    let p = &c.palette;
    for x in [MAP_VIEW.x, MAP_VIEW.x + MAP_VIEW.w - 1] {
        assert_eq!(
            buf.get(x, HELP_BAR.y - 1).unwrap().bg,
            p.get(UiColor::PanelBg)
        );
    }
    assert_eq!(
        buf.get(1, HELP_BAR.y - 1).unwrap().fg,
        p.get(UiColor::TextHighlight)
    );
    // The toggles stay where they are.
    let row = cells(&buf, HELP_BAR.y, 0, HELP_BAR.w);
    assert!(row.starts_with(" danger "), "{row}");
}

#[test]
fn a_long_warning_wraps_in_a_box_inside_the_map() {
    // Longer than a row of the map holds, shorter than two.
    let text = "Save storage error: localStorage is turned off or blocked in this browser's privacy settings, so this game can't keep its saves or settings until it is allowed";
    let text_w = i32::try_from(text.len()).unwrap();
    assert!((MAP_VIEW.w..2 * (MAP_VIEW.w - 4)).contains(&text_w));
    let buf = bar(None, Some(MessageView::warning(text.to_owned())));
    // The box's bottom border is on the map's bottom row, its left on the
    // map's left edge, and nothing passes the map's right edge.
    let bottom = HELP_BAR.y - 1;
    assert_eq!(buf.get(MAP_VIEW.x, bottom).unwrap().glyph, '└');
    let rows: Vec<String> = (bottom - 3..=bottom)
        .map(|y| cells(&buf, y, MAP_VIEW.x, MAP_VIEW.w))
        .collect();
    assert!(rows[0].starts_with('┌'), "{rows:?}");
    let words: String = rows[1..3]
        .iter()
        .map(|r| r.trim_matches(|ch| ch == '│' || ch == ' '))
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(words.split_whitespace().collect::<Vec<_>>().join(" "), text);
    assert!(rows[0].trim_end().ends_with('┐'), "{rows:?}");
    assert!(rows[1].trim_end().ends_with('│'), "{rows:?}");
}

#[test]
fn the_screens_draw_paints_its_view() {
    let c = ctx();
    let s = knight_in_forest();
    let mut drawn = render(&s, &c);
    s.draw(&c, &mut drawn);
    let mut buf = render(&s, &c);
    paint(&c, &s.view(&c), &mut buf);
    assert_eq!(drawn.to_snapshot(&c.palette), buf.to_snapshot(&c.palette));
}

/// The objective banner (0481) with `lines`, each `(label, text)`.
fn objective_banner(lines: &[(&str, &str)]) -> BannerView {
    BannerView {
        kind: BannerKind::Objective,
        title: "OBJECTIVE".to_owned(),
        subtitle: String::new(),
        lines: lines
            .iter()
            .map(|&(label, text)| ObjectiveLine {
                label: label.to_owned(),
                text: text.to_owned(),
            })
            .collect(),
    }
}

/// A battle like Chapter 1's (win, and the lead's fall) and one like
/// Chapter 2's (its village too, and the bonus).
pub(crate) const OBJECTIVES: [&[(&str, &str)]; 2] = [
    &[("Win:", "Defeat Harl Coster"), ("Lose:", "Ellery falls")],
    &[
        ("Win:", "Defeat Silas Hendry"),
        ("Lose:", "3 of 5 houses burn"),
        ("or", "Ellery falls"),
        ("Bonus:", "Save 4 or 5 houses for rewards"),
    ],
];

/// Acceptance (0481): the objective banner, its labels in a column in the
/// highlight colour, its texts lined up after them.
#[test]
fn the_objective_banner_snapshot() {
    let ctx = ctx();
    for (i, lines) in OBJECTIVES.into_iter().enumerate() {
        let buf = painted(&quick(), |v| v.banner = Some(objective_banner(lines)));
        insta::assert_snapshot!(
            format!("objective_banner_{i}"),
            crate::harness::snapshot_of(&buf, MAP_VIEW, &ctx.palette)
        );
        let (width, height) =
            objective_banner_size("OBJECTIVE", &objective_banner(lines).lines, &NARROW);
        let (left, top) = (
            MAP_VIEW.x + (MAP_VIEW.w - width) / 2,
            MAP_VIEW.y + (MAP_VIEW.h - height) / 2,
        );
        assert_eq!(buf.get(left, top).unwrap().glyph, '╔');
        let palette = &ctx.palette;
        assert_eq!(
            buf.get(left + 3, top + 4).unwrap().fg,
            palette.get(UiColor::TextHighlight)
        );
        assert_eq!(
            buf.get(left + 3, top + 5).unwrap().fg,
            palette.get(UiColor::TextHighlight)
        );
        assert_eq!(
            buf.get(left + 9, top + 4).unwrap().fg,
            palette.get(UiColor::Text)
        );
        assert_eq!(cells(&buf, top + 5, left + 3, 6), "Lose: ");
    }
}

#[test]
fn a_short_warning_is_a_box_of_three_rows() {
    let buf = bar(None, Some(MessageView::warning("No room".to_owned())));
    let bottom = HELP_BAR.y - 1;
    assert_eq!(buf.get(MAP_VIEW.x, bottom - 2).unwrap().glyph, '┌');
    assert_eq!(cells(&buf, bottom - 1, MAP_VIEW.x, 11), "│ No room │");
    assert_eq!(buf.get(MAP_VIEW.x, bottom).unwrap().glyph, '└');
}

#[test]
fn a_note_wider_than_the_map_wraps_onto_a_second_row_above() {
    // One character more than a row of the map holds (its width less 2).
    let half = usize::try_from((MAP_VIEW.w - 2) / 2).unwrap();
    let (a, b) = ("a".repeat(half), "b".repeat(half));
    let text = format!("{a} {b}");
    assert_eq!(i32::try_from(text.len()).unwrap(), MAP_VIEW.w - 1);
    let buf = bar(None, Some(MessageView::note(text)));
    let row = |y| cells(&buf, y, MAP_VIEW.x, MAP_VIEW.w);
    assert_eq!(row(HELP_BAR.y - 2).trim_end(), format!(" {a}"));
    assert_eq!(row(HELP_BAR.y - 1).trim_end(), format!(" {b}"));
    // A note as long as a row holds fits on one row.
    let text = format!("{a} {}", "b".repeat(half - 1));
    let buf = bar(None, Some(MessageView::note(text.clone())));
    let one = cells(&buf, HELP_BAR.y - 1, MAP_VIEW.x, MAP_VIEW.w);
    assert_eq!(one.trim_end(), format!(" {text}"));
}

#[test]
fn a_long_aimed_preview_wraps_inside_the_panel_over_the_tile_and_unit() {
    let c = ctx();
    let text = "Shove on Brigand Captain of the Northern Hills (8 → 7 uses, 20 → 19)";
    let preview = PanelPreviewView {
        title: "Shove".to_owned(),
        text: text.to_owned(),
    };
    let buf = panel_aimed(ellery_panel(true), Some(preview));
    let lines = wrap_words(text, TEXT_W, &shuyi_assets::font::CellWidths::NARROW);
    assert!(lines.len() > 2, "{lines:?}");
    // Every line inside the text width, the words all there in order.
    let rows: Vec<String> = (0..lines.len())
        .map(|i| panel_row(&buf, TERRAIN_ROW + 1 + to_i32(i)))
        .collect();
    assert!(rows.iter().all(|r| r.chars().count() <= TEXT_W), "{rows:?}");
    assert_eq!(rows.join(" "), text);
    // Nothing reaches the border or the blank column before it.
    let border = c.palette.get(UiColor::PanelBorder);
    for y in SIDE_PANEL.y + 1..SIDE_PANEL.y + SIDE_PANEL.h - 1 {
        let gap = cells(&buf, y, TEXT_X + to_i32(TEXT_W), 1);
        assert_eq!(gap, " ", "row {y}");
        let edge = buf.get(SIDE_PANEL.x + SIDE_PANEL.w - 1, y).unwrap();
        assert_eq!(edge.fg, border, "row {y}");
    }
    insta::assert_snapshot!("panel_long_preview", panel_text(&buf));
}

/// Ticket 1460: in the picture look the aimed preview's block starts under
/// the side panel's top border there, a row down, the terrain under it.
#[test]
fn the_picture_looks_aimed_preview_comes_down_with_the_panel() {
    let c = crate::frames::tests::framed_ctx();
    let at = crate::screens::battle::layout::SIDE_PANEL_FRAMED;
    let mut buf = render(&quick(), &c);
    let panel = PanelView {
        selected: false,
        terrain: Some(TerrainView {
            name: "Road".to_owned(),
            bonuses: "DEF +0  AVO +0".to_owned(),
            heals: None,
        }),
        unit: None,
        gold: "Gold 0".to_owned(),
        preview: Some(PanelPreviewView {
            title: "Shove".to_owned(),
            text: "Pushes".to_owned(),
        }),
    };
    paint_panel(&c, &panel, &mut buf);
    assert_eq!(panel_row(&buf, at.y + 1), "Shove");
    assert_eq!(panel_row(&buf, at.y + 2), "Pushes");
    assert_eq!(panel_row(&buf, at.y + 4), "Road");
}

#[test]
fn a_heal_aimed_at_the_unit_shows_the_change_on_its_hp_line() {
    let p = game_palette();
    let hurt = PanelUnitView {
        hp: 6,
        max: 19,
        hp_then: Some(16),
        ..ellery_panel(true)
    };
    let buf = panel_with(hurt);
    let hp_row = UNIT_ROW + 2;
    assert!(panel_row(&buf, hp_row).starts_with("HP 6 → 16/19"));
    let lit = buf.get(TEXT_X, hp_row).unwrap().fg;
    assert_eq!(lit, p.get(UiColor::TextHighlight));
    // The bar after the line, showing the HP the heal leaves, inside the
    // panel's text width.
    let bar_x = TEXT_X + to_i32("HP 6 → 16/19 ".chars().count());
    // 16 of 19 HP: 8 of its 10 cells full, the rest drained.
    let bar = cells(&buf, hp_row, bar_x, HP_BAR_CELLS);
    assert!(bar.starts_with("████████"), "{bar}");
    assert!(!bar.ends_with('█'), "{bar}");
    let after = cells(&buf, hp_row, bar_x + HP_BAR_CELLS, 3);
    assert_eq!(after, "   ");
    assert!(bar_x + HP_BAR_CELLS <= TEXT_X + to_i32(TEXT_W));
}

#[test]
fn a_long_hp_change_line_keeps_its_bar_inside_the_panel() {
    // `HP 999 → 999/999` leaves 9 cells for the bar, not 10.
    let big = PanelUnitView {
        hp: 999,
        max: 999,
        hp_then: Some(999),
        ..ellery_panel(true)
    };
    let buf = panel_with(big);
    let hp_row = UNIT_ROW + 2;
    let line = "HP 999 → 999/999";
    assert_eq!(panel_row(&buf, hp_row), format!("{line} {}", "█".repeat(9)));
    // Not one cell past the text width; the blank column before the
    // border stays blank.
    let edge = TEXT_X + to_i32(TEXT_W);
    assert_eq!(cells(&buf, hp_row, edge - 9, 9), "█".repeat(9));
    assert_eq!(cells(&buf, hp_row, edge, 1), " ");
    // A name so long no cell is left: no bar, and nothing past the line.
    let full = PanelUnitView {
        hp_name: "Hit Points".to_owned(),
        hp: 999,
        max: 9999,
        hp_then: Some(999),
        ..ellery_panel(true)
    };
    let buf = panel_with(full);
    assert_eq!(panel_row(&buf, hp_row), "Hit Points 999 → 999/9999");
    assert_eq!(cells(&buf, hp_row, edge, 1), " ");
}

/// A dialog's box is as wide as its widest line or its title with a cell
/// each side of it, then two columns each side; a wide title counts its
/// cells (ticket 0236).
#[test]
fn a_dialog_box_fits_a_title_wider_than_its_lines() {
    let lines = [(StyledText::from("Hi"), UiColor::Text)];
    assert_eq!(
        dialog_size("Battle notes", &lines, &NARROW),
        (12 + 2 + 4, 5)
    );
    let wide = shuyi_assets::font::CellWidths::wide(['战', '报']);
    assert_eq!(dialog_size("战报", &lines, &wide), (4 + 2 + 4, 5));
    let long = [(
        StyledText::from("A line wider than the title"),
        UiColor::Text,
    )];
    assert_eq!(dialog_size("Notes", &long, &NARROW), (27 + 4, 5));
}

/// The cells of the menu `view` shows, where the skin paints it.
fn menu_cells(ctx: &Ctx, view: &BattleView) -> Rect {
    let menu = view.menu.as_ref().expect("a menu");
    let MenuPlace::Beside(tile) = menu.place else {
        panic!("a menu beside a tile");
    };
    let skin = &ctx.game.map_skin;
    let at = |pos| skin.tile_cells(&view.scene, MAP_VIEW, pos);
    let anchor = menu_anchor(at, menu, tile).unwrap();
    let size = menu::glyph::size(ctx, &menu.menu);
    let (x, y) = menu_origin_in(map_boxes(ctx), anchor, size);
    Rect::new(x, y, size.0, size.1)
}

/// Ticket 1380: in the picture look the side panel wears the panel frame,
/// a unit's menu the menu frame with its header on the title plate, and
/// the map menu its royal-blue frame.
#[test]
fn the_picture_look_frames_the_side_panel_and_the_menus() {
    use crate::frames::tests::{assert_framed, assert_plated, framed_ctx};
    let mut c = framed_ctx();
    let s = quick();
    // A row down and shorter there (1460).
    let panel = crate::screens::battle::layout::SIDE_PANEL_FRAMED;
    assert_framed(&render(&s, &c), "ui/panel.png", panel);
    let s = lord_menu(&mut c);
    let mut view = s.view(&c);
    let cells = menu_cells(&c, &view);
    let mut buf = render(&s, &c);
    assert_framed(&buf, "ui/menu.png", cells);
    assert!(
        buf.sprites()
            .iter()
            .all(|s| s.image.path() != "ui/map_menu.png")
    );
    // A list's header (the Arts list's weapon) sits on the plate.
    view.menu.as_mut().unwrap().header = Some(MenuHeader {
        name: "Iron Sword".into(),
        uses: Some(UsesView {
            text: "20/20".into(),
            spent: false,
        }),
        icon: None,
    });
    paint(&c, &view, &mut buf);
    // `Iron Sword 20/20`: the name and the uses on one plate.
    assert_plated(&buf, Rect::new(cells.x + 3, cells.y, 16, 1));
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Cancel]);
    let view = s.view(&c);
    assert!(view.menu.as_ref().is_some_and(|m| m.map_menu));
    assert_framed(&render(&s, &c), "ui/map_menu.png", menu_cells(&c, &view));
}

/// Ticket 1380: a question and a banner wear the panel frame in the
/// picture look, and the glyph look keeps the lines and no pictures.
#[test]
fn the_picture_look_frames_a_question_and_a_banner() {
    use crate::frames::tests::framed_ctx;
    let c = framed_ctx();
    let s = quick();
    let mut view = s.view(&c);
    view.dialog = Some(DialogView::Question({
        let mut q = AskView::new("End your turn?", Vec::new());
        q.keys = Some("Yes  No".into());
        q
    }));
    let mut buf = render(&s, &c);
    paint(&c, &view, &mut buf);
    let frames = buf
        .sprites()
        .iter()
        .filter(|s| s.image.path() == "ui/panel.png")
        .count();
    // The side panel's and the question's.
    assert!(frames > 8, "{frames} frame sprites");
    let glyphs = ctx();
    let mut buf = render(&s, &glyphs);
    paint(&glyphs, &view, &mut buf);
    assert!(
        buf.sprites()
            .iter()
            .all(|s| !s.image.path().starts_with("ui/"))
    );
}

/// Ticket 1382: in the picture look the unit menu's focused row is on the
/// kit's bar with the hand pointing at it, and the side panel's HP is the
/// kit's gauge, filled green at full HP, with no bar of cells.
#[test]
fn the_picture_look_has_the_cursor_on_the_unit_menu_and_the_hp_gauge() {
    use crate::frames::tests::{assert_cursor_on, framed_ctx, sprites_of};
    let mut c = framed_ctx();
    let s = lord_menu(&mut c);
    let view = s.view(&c);
    let cells = menu_cells(&c, &view);
    let menu = &view.menu.as_ref().unwrap().menu;
    let focus = menu.items.iter().position(|i| i.focused).unwrap();
    let row = cells.y + 1 + i32::try_from(focus - menu.first_shown).unwrap();
    let buf = render(&s, &c);
    assert_cursor_on(&buf, Rect::new(cells.x + 1, row, cells.w - 2, 1));
    // The side panel's gauge: its picture, and a full green fill in its
    // slot (16 pixels in from each end of the 10-cell bar, 4 tall).
    let gauge = sprites_of(&buf, "ui/gauge.png");
    assert!(!gauge.is_empty(), "no gauge");
    let (cw, ch) = buf.spec().cell_px();
    let at = crate::screens::battle::layout::SIDE_PANEL_FRAMED;
    let panel_px = Rect::new(at.x * cw, at.y * ch, at.w * cw, at.h * ch);
    assert!(
        gauge
            .iter()
            .all(|s| panel_px.intersect(&s.dest) == Some(s.dest))
    );
    let left = gauge.iter().map(|s| s.dest.x).min().unwrap();
    let right = gauge.iter().map(|s| s.dest.x + s.dest.w).max().unwrap();
    let green = sprites_of(&buf, "ui/gauge_green.png");
    assert_eq!(green.len(), 1, "{green:?}");
    assert_eq!(
        (green[0].dest.x, green[0].dest.w),
        (left + 16, right - left - 32)
    );
    assert_eq!(green[0].dest.h, 4);
    let rows = i32::from(buf.spec().rows);
    let bar_cells = (0..rows)
        .flat_map(|y| (SIDE_PANEL.x..SIDE_PANEL.x + SIDE_PANEL.w).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            buf.get(x, y)
                .is_some_and(|c| c.glyph == '█' || c.glyph == '░')
        })
        .count();
    assert_eq!(bar_cells, 0, "no HP bar of cells under the gauge");
    // The weapon's icon, then its name two cells on.
    let sword = sprites_of(&buf, "ui/icons/sword.png");
    assert_eq!(sword.len(), 1, "{sword:?}");
    let name_y = sword[0].dest.y / ch;
    let at = |x: i32| buf.get(x, name_y).map_or(' ', |c| c.glyph);
    assert_eq!(
        (at(TEXT_X), at(TEXT_X + 1), at(TEXT_X + 2)),
        (' ', ' ', 'I')
    );
    // The glyph look keeps the bar of cells and no picture.
    let buf = render(&s, &ctx());
    assert!(
        sprites_of(&buf, "ui/gauge.png").is_empty(),
        "no gauge in the glyph look"
    );
    assert!(
        sprites_of(&buf, "ui/hand.png").is_empty(),
        "no hand in the glyph look"
    );
}

/// The line of an element named `name`, Lightning's.
fn lightning_line(name: &str) -> ElementLineView {
    ElementLineView {
        element: trpg_core::Element::Lightning,
        label: "Element".to_owned(),
        name: name.to_owned(),
    }
}

/// 1441: a unit's element after its faction, on the faction's line; 1537:
/// its mark a cell after it, in the glyph look a square of its colour,
/// right after it where only that fits.
#[test]
fn the_panel_shows_a_units_element_after_its_faction() {
    let buf = panel_with(PanelUnitView {
        element: Some(lightning_line("Wind")),
        ..ellery_panel(true)
    });
    let row = panel_row(&buf, UNIT_ROW + 3);
    assert!(row.starts_with("Player  Element Wind ■"), "{row:?}");
    let buf = panel_with(PanelUnitView {
        element: Some(lightning_line("Lightning")),
        ..ellery_panel(true)
    });
    let row = panel_row(&buf, UNIT_ROW + 3);
    assert!(row.starts_with("Player  Element Lightning■"), "{row:?}");
    let x = TEXT_X + i32::try_from("Player  Element Lightning".len()).unwrap();
    let mark = buf.get(x, UNIT_ROW + 3).map(|c| c.fg);
    assert_eq!(mark, ctx().palette.lookup("text_highlight"));
    insta::assert_snapshot!("panel_with_an_element", panel_text(&buf));
    // A long name is cut where the panel's text ends, its border kept,
    // and has no room for the mark.
    let long = Some(lightning_line(&"x".repeat(40)));
    let buf = panel_with(PanelUnitView {
        element: long,
        ..ellery_panel(true)
    });
    let end = TEXT_X + i32::try_from(TEXT_W).unwrap();
    let after = buf.get(end, UNIT_ROW + 3).map(|c| c.glyph);
    assert_ne!(after, Some('x'));
    assert_eq!(buf.get(end - 1, UNIT_ROW + 3).map(|c| c.glyph), Some('x'));
    // A line that fills the text's room: no mark past it, on the border.
    let full = panel_with(PanelUnitView {
        element: Some(lightning_line(&"x".repeat(10))),
        ..ellery_panel(true)
    });
    let edge = |b: &GlyphBuffer| b.get(end, UNIT_ROW + 3).map(|c| c.glyph);
    assert_eq!(edge(&full), edge(&panel_with(ellery_panel(true))));
    assert_eq!(full.get(end - 1, UNIT_ROW + 3).map(|c| c.glyph), Some('x'));
}

/// 1537: the mark of a unit's own element beside its line: its sheet's
/// first frame, 8 px in the cell's middle, while the windows wear
/// pictures and the build has the sheet; otherwise a square glyph in the
/// mark's colour.
#[test]
fn the_element_mark_is_a_sprite_with_pictures_and_a_glyph_without() {
    use crate::console::{ConsoleSizes as _, ConsoleSpec};
    use crate::frames::tests::framed_ctx;
    use crate::glyph_buffer::Item;
    use trpg_core::Element;
    let sprites = |buf: &GlyphBuffer| -> Vec<crate::glyph_buffer::Sprite> {
        let items = buf.items().iter();
        let all = items.filter_map(|i| match i {
            Item::Sprite(s) => Some(*s),
            _ => None,
        });
        all.collect()
    };
    let blank = || {
        let cell = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(1, 2, 3));
        GlyphBuffer::with_spec(ConsoleSpec::PC, cell)
    };
    // Lines: a glyph of Wind's colour on the cell's own background.
    let c = ctx();
    let mut buf = blank();
    paint_element_mark(&c, &mut buf, (10, 5), Element::Wind);
    let cell = *buf.get(10, 5).unwrap();
    assert_eq!(cell.glyph, ELEMENT_MARK_GLYPH);
    assert_eq!(Some(cell.fg), c.palette.lookup("forest"));
    assert_eq!(cell.bg, Rgb::new(1, 2, 3));
    assert_eq!(sprites(&buf), []);
    // No element: nothing.
    let mut none = blank();
    paint_element_mark(&c, &mut none, (10, 5), Element::None);
    assert_eq!(none.get(10, 5).map(|c| c.glyph), Some(' '));
    // Pictures with the marks' sheets (the test sheet): the first frame.
    let mut c = framed_ctx();
    let sheet = "effects/test_states.png";
    let mut source = include_str!("../../../../../../assets/data/bursts.ron").to_owned();
    for id in ["fire", "ice", "lightning", "water", "wind", "oil"] {
        source = source.replace(&format!("effects/marks/{id}.png"), sheet);
    }
    let images = &c.game.content.images;
    let bursts = trpg_content::effect::bursts::from_source("bursts.ron", &source, images);
    c.game.content.effects.bursts = bursts.expect("loads");
    let mut buf = blank();
    paint_element_mark(&c, &mut buf, (10, 5), Element::Fire);
    let drawn = sprites(&buf);
    assert_eq!(drawn.len(), 1);
    // The cell (10, 5) is 8 × 16 px from (80, 80): 8 px from 4 px down.
    assert_eq!(drawn[0].dest, Rect::new(80, 84, 8, 8));
    assert_eq!((drawn[0].src.x, drawn[0].src.w), (0, 16));
    assert_eq!(Some(drawn[0].image), c.game.content.images.id(sheet));
    assert_eq!(buf.get(10, 5).map(|c| c.glyph), Some(' '));
}

/// The trigger layer's guide (1538): a small box at the map's bottom left,
/// just above the bar, its title highlighted over its rows.
#[test]
fn the_layer_guide_is_a_small_box_above_the_bar_at_the_maps_left() {
    use crate::screens::battle::layer::LayerGuideView;
    let mut title = StyledText::new();
    title.push_key("RT").push_plain(" held");
    let mut row = StyledText::new();
    row.push_key("X").push_plain(" Characters' elements");
    let guide = LayerGuideView {
        title,
        rows: vec![row],
    };
    let buf = painted(&quick(), |v| v.layer_guide = Some(guide));
    let rows: Vec<String> = (HELP_BAR.y - 6..HELP_BAR.y)
        .map(|y| cells(&buf, y, MAP_VIEW.x, 30).trim_end().to_owned())
        .collect();
    insta::assert_snapshot!("layer_guide", rows.join("\n"));
    let p = &ctx().palette;
    let at = |x, y| buf.get(MAP_VIEW.x + x, y).unwrap().fg;
    assert_eq!(
        at(5, HELP_BAR.y - 4),
        p.get(UiColor::TextHighlight),
        "the title"
    );
    assert_eq!(at(5, HELP_BAR.y - 3), p.get(UiColor::Text), "a row");
}
