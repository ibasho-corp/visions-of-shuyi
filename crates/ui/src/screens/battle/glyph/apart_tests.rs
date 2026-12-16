//! Ticket 1460's guard over the battle screen in the picture look
//! (`frames::guard`): its windows' frames and title plates lie whole on
//! the screen and keep off each other, but for a window opened over
//! others. The states are the ones the look tests stage: the map and the
//! side panel, a unit's menu beside every tile, the map menu, the
//! forecast, unit info, the boxes over the map (a question, the objective
//! page, the notes, a warning), the tip and lesson boxes, the banners and
//! the level-up.

use super::*;
use crate::frames::guard_tests::{Over, assert_apart};
use crate::frames::tests::framed_ctx;
use crate::input::Action;
use crate::screens::battle::BattleScreen;
use crate::screens::battle::layout::{MAP_BOXES_FRAMED, SIDE_PANEL_FRAMED};
use crate::screens::battle::testing::{frame, quick, render, skirmish, step};
use crate::screens::battle::view::{
    BannerView, MessageView, NotesView, ObjectiveLine, ObjectiveView, ProgressView,
};
use crate::tips::view::{FaceView, LessonItemView, TipView};
use crate::widgets::AskView;
use trpg_core::{Outcome, Pos};

/// `s` in the picture look with its view changed by `change`.
fn painted(c: &Ctx, s: &BattleScreen, change: impl FnOnce(&mut BattleView)) -> GlyphBuffer {
    let mut view = s.view(c);
    change(&mut view);
    let mut buf = render(s, c);
    paint(c, &view, &mut buf);
    buf
}

/// A paragraph long enough to fill a box's width and wrap.
fn long_line() -> String {
    "Every word of this line runs on and on past any box's room. ".repeat(3)
}

/// Ticket 1460: the side panel stands a row down and a row shorter, so
/// its frame clears the help bar, and the map's boxes keep to the room
/// that leaves them.
#[test]
fn the_picture_look_keeps_the_side_panel_off_the_help_bar() {
    let c = framed_ctx();
    assert_eq!(
        SIDE_PANEL_FRAMED,
        Rect::new(MAP_VIEW.w, 1, 30, MAP_VIEW.h - 2)
    );
    assert_eq!(
        MAP_BOXES_FRAMED,
        Rect::new(1, 1, MAP_VIEW.w - 3, MAP_VIEW.h - 2)
    );
    assert_eq!(side_panel(&c), SIDE_PANEL_FRAMED);
    assert_eq!(map_boxes(&c), MAP_BOXES_FRAMED);
    let glyphs = crate::screen::tests::ctx();
    assert_eq!(side_panel(&glyphs), SIDE_PANEL);
    assert_eq!(map_boxes(&glyphs), MAP_VIEW);
    assert_apart(&render(&quick(), &c), &[]);
    // The panel's rows came down with it: the terrain under its top
    // border, the gold over its bottom one.
    let buf = render(&quick(), &c);
    let at = SIDE_PANEL_FRAMED;
    let row = |y: i32| -> String {
        (at.x + 1..at.x + at.w - 1)
            .map(|x| buf.get(x, y).unwrap().glyph)
            .collect::<String>()
            .trim()
            .to_owned()
    };
    assert_eq!(row(at.y + 1), "Plain");
    assert!(
        row(at.y + at.h - 2).starts_with("Gold"),
        "{}",
        row(at.y + at.h - 2)
    );
}

/// Ticket 1460: a unit's menu beside any tile of the map keeps its frame
/// off the side panel's and the screen's edges.
#[test]
fn a_menu_beside_any_tile_keeps_apart() {
    let mut c = framed_ctx();
    let s = crate::screens::battle::tests::lord_menu(&mut c);
    let mut seen = 0;
    for y in 0..20 {
        for x in 0..40 {
            let buf = painted(&c, &s, |v| {
                if let Some(m) = v.menu.as_mut() {
                    m.place = MenuPlace::Beside(Pos::new(x, y));
                }
            });
            if crate::frames::tests::sprites_of(&buf, "ui/menu.png").is_empty() {
                continue;
            }
            seen += 1;
            assert_apart(&buf, &[]);
        }
    }
    assert!(seen > 100, "{seen} tiles in view");
    // The map menu.
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Cancel]);
    assert_apart(&render(&s, &c), &[]);
}

/// Ticket 1460: the forecast stands where the side panel does, its title's
/// plate whole on the screen; unit info covers the map and the panel.
#[test]
fn the_forecast_and_unit_info_keep_apart() {
    let mut c = framed_ctx();
    let mut s = BattleScreen::new(skirmish(&c, 20));
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::CursorRight, Action::Confirm],
    );
    frame(&mut s, &mut c, &[], 0.5, false);
    step(&mut s, &mut c, &[Action::Confirm]);
    let view = s.view(&c);
    assert!(view.forecast.is_some(), "{:?}", s.mode());
    assert_apart(&render(&s, &c), &[]);
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Info]);
    assert!(s.view(&c).info.is_some());
    let info = crate::screens::battle::glyph::info::info_box(&c);
    assert_apart(&render(&s, &c), &[(info, Over::UnitInfo)]);
}

/// Ticket 1460: the boxes over the map (a question, the objective page
/// with its notes, the notes box, a warning) keep off the side panel and
/// the help bar.
#[test]
fn the_boxes_over_the_map_keep_apart() {
    let c = framed_ctx();
    let s = quick();
    let question = painted(&c, &s, |v| {
        let mut q = AskView::new(&long_line()[..60], Vec::new());
        q.keys = Some("yes / no".into());
        v.dialog = Some(DialogView::Question(q));
    });
    assert_apart(&question, &[]);
    let notes = NotesView {
        title: "Notes".to_owned(),
        lines: vec!["• A note.".to_owned(); 3],
    };
    let objective = painted(&c, &s, |v| {
        v.dialog = Some(DialogView::Objective(ObjectiveView {
            title: "OBJECTIVE".to_owned(),
            lines: vec![ObjectiveLine {
                label: "Win:".to_owned(),
                text: "Rout the enemy".to_owned(),
            }],
            village: None,
            turn: "Turn 1".to_owned(),
            notes: Some(notes.clone()),
        }));
    });
    assert_apart(&objective, &[]);
    let beside_units = painted(&c, &s, |v| {
        v.notes = Some(notes);
        v.noted = vec![Pos::new(5, 5)];
    });
    assert_apart(&beside_units, &[]);
    let warned = painted(&c, &s, |v| {
        v.message = Some(MessageView::warning(long_line()));
    });
    assert_apart(&warned, &[]);
}

/// Ticket 1460: the guide's tip and the lesson boxes, as wide as the map
/// lets them, against its top and its bottom, keep off the side panel
/// and the screen's top, their titles' plates whole.
#[test]
fn the_tip_and_lesson_boxes_keep_apart() {
    let c = framed_ctx();
    let s = quick();
    let face = FaceView {
        portrait: "lord".into(),
        expression: "neutral".into(),
    };
    let tip = painted(&c, &s, |v| {
        v.tip = Some(TipView {
            title: "Vix".into(),
            face: Some(face.clone()),
            heading: "Head".into(),
            lines: vec![long_line()],
            how: Vec::new(),
            close: "x".into(),
            picture: None,
            tucked: None,
        });
    });
    assert_apart(&tip, &[]);
    for clear_of in [Pos::new(0, 0), Pos::new(0, 12)] {
        let lesson = painted(&c, &s, |v| {
            v.lesson = Some(crate::tips::LessonView {
                title: "Vix".into(),
                face: Some(face.clone()),
                heading: "Head".into(),
                lines: vec![long_line()],
                items: vec![LessonItemView {
                    label: "Move it".into(),
                    done: false,
                }],
                progress: "0 of 1 done".into(),
                clear_of,
                picture: None,
                tucked: None,
            });
        });
        assert_apart(&lesson, &[]);
    }
}

/// Ticket 1460: the phase and objective banners and the level-up keep off
/// the side panel.
#[test]
fn the_banners_and_the_level_up_keep_apart() {
    let c = framed_ctx();
    let s = quick();
    let banner = |kind, lines: Vec<ObjectiveLine>| BannerView {
        kind,
        title: "OBJECTIVE".to_owned(),
        subtitle: "Turn 1".to_owned(),
        lines,
    };
    let lines = vec![
        ObjectiveLine {
            label: "Win:".to_owned(),
            text: "Defeat Silas Hendry".to_owned(),
        },
        ObjectiveLine {
            label: "Bonus:".to_owned(),
            text: "Save 4 or 5 houses for rewards".to_owned(),
        },
    ];
    let shown = [
        banner(BannerKind::Outcome(Outcome::Victory), Vec::new()),
        banner(BannerKind::Objective, lines),
    ];
    for b in shown {
        assert_apart(&painted(&c, &s, |v| v.banner = Some(b)), &[]);
    }
    let gains = painted(&c, &s, |v| {
        v.progress = Some(ProgressView::Gains(
            crate::screens::battle::view::GainsView {
                face: None,
                placeholder: "portrait".into(),
                banner: "LEVEL UP!".into(),
                name: "Test Lord".into(),
                line: "Exile Lv 2".into(),
                stats: Vec::new(),
            },
        ));
    });
    assert_apart(&gains, &[]);
}
