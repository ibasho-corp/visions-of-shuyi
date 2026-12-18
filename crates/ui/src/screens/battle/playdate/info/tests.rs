//! The Playdate's info screen: its pages, in cells. What it says is tested
//! on its view (`battle/turn_tests.rs`, `art_tests.rs`).

use trpg_core::UnitId;

use super::*;
use crate::input::Action;
use crate::map_view::playdate::tests::SCREEN;
use crate::screens::battle::info::{self as logic, turn_page};
use crate::screens::battle::playdate::tests::ctx;
use crate::screens::battle::testing::skirmish;
use crate::screens::battle::view::{InfoEffectView, InfoRankView, InfoSpellView};
use crate::screens::playdate::tests::{blank, c as ink, cell, row};
use crate::words::Words;

/// The info screen of the skirmish's unit `id` on page `page`, changed by
/// `change`.
fn view(id: u32, page: u8, change: impl FnOnce(&mut InfoView)) -> InfoView {
    let state = skirmish(&ctx(), 20);
    let unit = state.unit(UnitId(id)).unwrap();
    let mut v = logic::view((&state, Words::ENGLISH), unit);
    v.page = page;
    change(&mut v);
    v
}

/// `v`'s rows, painted over the screen.
fn rows(v: &InfoView) -> Vec<String> {
    let mut buf = blank();
    paint(&ctx(), v, SCREEN, &mut buf);
    (0..15).map(|y| row(&buf, y)).collect()
}

/// `v` painted over the screen.
fn painted(v: &InfoView) -> GlyphBuffer {
    let mut buf = blank();
    paint(&ctx(), v, SCREEN, &mut buf);
    buf
}

/// A blank row inside the window.
const BLANK: &str = "║                                                ║";

#[test]
fn the_first_page_is_the_unit_its_stats_and_its_effects() {
    assert_eq!(
        rows(&view(1, 0, |_| {})),
        [
            "╔═ Test Lord ════════════════════════════════════╗",
            "║ Exile  Lv 1                                    ║",
            "║ HP 19/19   ██████████                          ║",
            "║ EXP 0                                          ║",
            "║ Mov 5  foot                                    ║",
            BLANK,
            "║ Stats                                          ║",
            "║ Str   6   Spd   7                              ║",
            "║ Mag   1   Def   6                              ║",
            "║ Dex   7   Res   5                              ║",
            BLANK,
            BLANK,
            BLANK,
            BLANK,
            "╚═══════════════════ ◀ 1/4 ▶ ════════════════════╝",
        ]
    );
    // A timed effect beside the stats, and the stat it raises the bar.
    let v = view(1, 0, |v| {
        v.stats[0].value = 8;
        v.stats[0].changed = true;
        v.effects = vec![InfoEffectView {
            name: "Rally".into(),
            mods: "Str +2".into(),
            until: "until your next turn".into(),
        }];
    });
    let shown = rows(&v);
    assert_eq!(
        shown[6],
        "║ Stats                   Effects                ║"
    );
    assert_eq!(
        shown[7],
        "║ Str   8   Spd   7       Rally                  ║"
    );
    assert_eq!(
        shown[8],
        "║ Mag   1   Def   6       Str +2                 ║"
    );
    assert_eq!(
        shown[9],
        "║ Dex   7   Res   5       until your next turn   ║"
    );
    let buf = painted(&v);
    let lit = cell(&buf, 8, 7);
    assert_eq!(
        (lit.glyph, lit.fg, lit.bg),
        ('8', ink("panel_bg"), ink("text"))
    );
    assert_eq!(cell(&buf, 8, 8).bg, ink("panel_bg"));
}

#[test]
fn the_second_page_is_the_weapons_and_the_gear() {
    let shown = rows(&view(1, 1, |_| {}));
    assert_eq!(
        shown,
        [
            "╔═ Test Lord ════════════════════════════════════╗",
            "║ Weapons                                        ║",
            "║ E Iron Sword                             20/20 ║",
            "║   Mt 5  Hit 90  Crit 0  Rng 1  Wt 2            ║",
            "║   Steel Sword                            25/25 ║",
            "║   Mt 8  Hit 75  Crit 0  Rng 1  Wt 4            ║",
            "║   --                                           ║",
            BLANK,
            BLANK,
            "║ Armor                   Accessory              ║",
            "║   Leather Vest            --                   ║",
            "║   Def +2  Res +2                               ║",
            BLANK,
            BLANK,
            "╚═══════════════════ ◀ 2/4 ▶ ════════════════════╝",
        ]
    );
}

/// Ticket 0489: the third page is each weapon kind, its rank and its
/// trait on a row, then the affinities.
#[test]
fn the_third_page_is_the_ranks_with_their_traits_and_the_affinities() {
    let shown = rows(&view(1, 2, |v| {
        v.affinities = vec![("Fire".into(), "Weak".into())];
        v.ranks.push(InfoRankView {
            kind: "Spear".into(),
            rank: "E".into(),
            trait_: Some("×2 vs Mounted".into()),
        });
    }));
    assert_eq!(
        shown[..7],
        [
            "╔═ Test Lord ════════════════════════════════════╗",
            "║ Weapon ranks                                   ║",
            "║   Sword    D follow-up ×6/5                    ║",
            "║   Spear    E ×2 vs Mounted                     ║",
            BLANK,
            "║ Affinities                                     ║",
            "║   Fire Weak                                    ║",
        ]
    );
    assert_eq!(
        shown[14],
        "╚═══════════════════ ◀ 3/4 ▶ ════════════════════╝"
    );
    insta::assert_snapshot!(shown.join(
        "
"
    ));
    // None: dashes, and no affinities heading.
    let none = rows(&view(1, 2, |v| v.ranks.clear()));
    assert_eq!(
        none[2],
        "║   --                                           ║"
    );
    assert_eq!(none[4], BLANK);
    // No ranks but affinities: the affinities under the dashes, a row
    // between.
    let none = rows(&view(1, 2, |v| {
        v.ranks.clear();
        v.affinities = vec![("Fire".into(), "Weak".into())];
    }));
    assert_eq!(none[3], BLANK);
    assert_eq!(
        none[4],
        "║ Affinities                                     ║"
    );
}

/// 1441: the unit's element after the ranks and a blank row, then the
/// affinities.
#[test]
fn the_third_page_shows_the_units_element_before_the_affinities() {
    let shown = rows(&view(1, 2, |v| {
        v.element = Some(crate::screens::battle::view::ElementLineView {
            element: trpg_core::Element::Fire,
            label: "Element".into(),
            name: "Fire".into(),
        });
        v.affinities = vec![("Fire".into(), "Weak".into())];
    }));
    assert_eq!(shown[3], BLANK);
    assert_eq!(
        shown[4],
        "║ Element Fire                                   ║"
    );
    assert_eq!(
        shown[5],
        "║ Affinities                                     ║"
    );
}

#[test]
fn the_last_page_is_the_skills_then_the_spells_two_to_a_row_cut_at_the_frame() {
    let v = view(1, 3, |v| {
        let skill = v.skills[0].clone();
        v.skills = vec![skill; 3];
        v.spells = (1..=6)
            .map(|i| InfoSpellView {
                name: format!("Spell {i}"),
                equipped: i == 1,
                left: 2,
                uses: 3,
            })
            .collect();
    });
    let shown = rows(&v);
    assert_eq!(
        shown[1],
        "║ Skills                                         ║"
    );
    assert_eq!(
        shown[2],
        "║ A Inspire                                  2/2 ║"
    );
    assert_eq!(
        shown[3],
        "║   ally r2: +10 hit +10 avo                     ║"
    );
    assert_eq!(shown[8], BLANK);
    assert_eq!(
        shown[9],
        "║ Spells                                         ║"
    );
    assert_eq!(
        shown[10],
        "║ E Spell 1          2/3    Spell 2          2/3 ║"
    );
    assert_eq!(
        shown[12],
        "║   Spell 5          2/3    Spell 6          2/3 ║"
    );
    assert_eq!(shown[13], BLANK);
    // A fourth skill pushes the last spells past the frame: they are left
    // out, and nothing is painted over it.
    let more = view(1, 3, |w| {
        w.skills = vec![v.skills[0].clone(); 4];
        w.spells.clone_from(&v.spells);
    });
    let shown = rows(&more);
    assert_eq!(
        shown[13],
        "║   Spell 3          2/3    Spell 4          2/3 ║"
    );
    assert_eq!(
        shown[14],
        "╚═══════════════════ ◀ 4/4 ▶ ════════════════════╝"
    );
}

#[test]
fn an_enemy_has_its_own_name_in_the_frame_and_dashes_for_what_it_lacks() {
    let shown = rows(&view(4, 3, |_| {}));
    assert_eq!(
        shown[0],
        "╔═ Brigand ══════════════════════════════════════╗"
    );
    assert_eq!(
        shown[2],
        "║   --                                           ║"
    );
    assert_eq!(
        shown[4],
        "║ Spells                                         ║"
    );
    assert_eq!(shown[5], shown[2]);
}

#[test]
fn a_page_past_the_last_shows_the_last() {
    assert_eq!(rows(&view(1, 9, |_| {})), rows(&view(1, PAGES - 1, |_| {})));
}

#[test]
fn left_and_right_turn_the_pages_wrapping_and_one_page_never_turns() {
    assert_eq!(turn_page(Action::CursorRight, 0, 3), Some(1));
    assert_eq!(turn_page(Action::CursorRight, 2, 3), Some(0));
    assert_eq!(turn_page(Action::CursorLeft, 0, 3), Some(2));
    assert_eq!(turn_page(Action::CursorLeft, 2, 3), Some(1));
    assert_eq!(turn_page(Action::CursorDown, 0, 3), None);
    assert_eq!(turn_page(Action::CursorRight, 0, 1), None);
    // A page past the end turns from the last.
    assert_eq!(turn_page(Action::CursorLeft, 7, 3), Some(1));
}

#[test]
fn long_names_are_cut_where_their_column_or_their_numbers_start() {
    let long = |what: &str| format!("{what} {}", "x".repeat(60));
    let v = |page| {
        view(1, page, |v| {
            if let Some(Some(w)) = v.weapons.first_mut() {
                w.name = long("Sword");
            }
            v.armour.item = Some((long("Vest"), long("Def")));
            v.ranks[0].kind = long("Sword");
            v.ranks[0].trait_ = Some(long("follow-up"));
            v.affinities = vec![(long("Fire"), "Weak".into())];
            v.skills[0].name = long("Inspire");
            v.skills[0].effect = long("ally");
            let spell = |name: &str| InfoSpellView {
                name: long(name),
                equipped: false,
                left: 2,
                uses: 3,
            };
            v.spells = vec![spell("Fire"), spell("Ice")];
        })
    };
    let x = |n: usize| "x".repeat(n);
    let arms = rows(&v(1));
    // The name up to a cell before its uses (38 cells, the last `…`).
    assert_eq!(arms[2], format!("║ E Sword {}… 20/20 ║", x(31)));
    // Gear, ranks and affinities: 20 cells each, in their half.
    assert_eq!(
        arms[10],
        format!("║   Vest {}…    --{}║", x(14), " ".repeat(19))
    );
    assert_eq!(arms[11], format!("║   Def {}…{}║", x(15), " ".repeat(25)));
    // A kind up to a cell before its rank; its trait to the frame.
    let ranks = rows(&v(2));
    assert_eq!(ranks[2], format!("║   Sword x… D follow-up {}… ║", x(22)));
    assert_eq!(ranks[5], format!("║   Fire {}… ║", x(38)));
    let rest = rows(&v(3));
    // A skill's name up to a cell before its cost; its effect to the frame.
    assert_eq!(rest[2], format!("║ A Inspire {}… 2/2 ║", x(31)));
    assert_eq!(rest[3], format!("║   ally {}… ║", x(38)));
    // A spell's name up to a cell before its uses, in its half.
    let spells = format!("║   Fire {}… 2/3    Ice {}… 2/3 ║", x(10), x(11));
    assert_eq!(rest[6], spells);
}
