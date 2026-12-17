//! The battle screen and Act 1's battle rules (ticket 0319): an escape
//! map's objective line, its `Escape` entry and its exit area on the map;
//! the forecast against a unit that can't be killed, and that unit drawn
//! down on its tile once beaten; and the enemies left running when a
//! boss falls (0845); a Seize map's point marked on the map (0488).

use insta::assert_snapshot;
use trpg_core::{
    BattleState, Command, Defeat, Faction, GameMode, LeadGender, LeadProfile, Leftovers, Objective,
    Pos, TileRect, UnitAction, UnitId,
};

use super::BattleScreen;
use super::flight::FLEE_S;
use super::map_menu::objective_text;
use super::mode::{MenuEntry, Mode};
use super::testing::{Values, battle_with};
use super::view::ForecastView;
use crate::harness::Harness;
use crate::map_view::scene::range;
use crate::screen::tests::ctx;
use crate::settings::MapZoom;
use crate::words::Words;
use shuyi_ui::grid::scene::RangeName;
use trpg_content::{LangCode, battle_campaign};
use trpg_core::lead::DEFAULT_NAME;

/// The Quick Battle as an escape map whose exit is the lord's own tile
/// (3, 5) and the one right of it.
fn escape() -> BattleState {
    let c = ctx();
    let quick = super::quick_battle(&c.game.content).unwrap_or_else(|e| panic!("{e}"));
    let area = TileRect {
        x: 3,
        y: 5,
        w: 2,
        h: 1,
    };
    let objective = Objective::Escape { area };
    battle_with(&c, quick.map().clone(), quick.units().to_vec(), objective)
}

#[test]
fn the_escape_objective_counts_who_is_out() {
    let mut s = escape();
    let text = |s: &BattleState| objective_text(s, None, Words::ENGLISH);
    assert_eq!(text(&s), "Get everyone to the exit (0/4 out)");
    let out = Command::act(UnitId(1), Pos::new(3, 5), UnitAction::Escape);
    s.apply(&out).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(text(&s), "Get everyone to the exit (1/4 out)");
}

/// An escape map whose battle file names its exit (0324) says where to
/// go, in English and in the test pack; one without keeps `the exit`.
#[test]
fn an_escape_map_names_its_exit() {
    let c = ctx();
    let content = &c.game.content;
    let def = &content.battles["test_escape"];
    let exit = def.place_name.as_deref();
    let lead = LeadProfile::new(DEFAULT_NAME, LeadGender::Male);
    let campaign = battle_campaign(content, def, GameMode::Classic, lead);
    let (s, _) = BattleState::new(campaign.battle_setup(def, &content.tables()));
    assert_eq!(
        objective_text(&s, exit, Words::ENGLISH),
        "Get everyone to the east road (0/3 out)"
    );
    let test = LangCode::new("test").unwrap();
    let words = Words::new(&content.lang, &test);
    assert_eq!(
        objective_text(&s, exit, words),
        "GET EVERYONE TO THE EAST ROAD (0/3 OUT)"
    );
    assert_eq!(
        objective_text(&s, None, words),
        "GET EVERYONE TO THE EXIT (0/3 OUT)"
    );
}

/// Chapter 3's Seize point is named by its battle file (0331): the
/// scriptorium, not its tile's terrain. A test of the content (ADR-0118).
#[test]
fn chapter_3_names_its_seize_point() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let c = ctx();
    let content = &c.game.content;
    let def = &content.battles["ch03"];
    let lead = LeadProfile::new(DEFAULT_NAME, LeadGender::Male);
    let campaign = battle_campaign(content, def, GameMode::Classic, lead);
    let (s, _) = BattleState::new(campaign.battle_setup(def, &content.tables()));
    let place = def.place_name.as_deref();
    assert_eq!(
        objective_text(&s, place, Words::ENGLISH),
        "Seize the scriptorium"
    );
    assert_eq!(objective_text(&s, None, Words::ENGLISH), "Seize the Throne");
}

#[test]
fn the_action_menu_offers_escape_in_the_exit_area_but_never_opens_on_it() {
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(escape())));
    // The lord, staying on its tile of the exit.
    h.keys("f f").wait(0.5);
    let Some(Mode::ActionMenu { menu, .. }) = h.battle().map(BattleScreen::mode) else {
        panic!("no action menu");
    };
    assert!(
        menu.values().contains(&MenuEntry::Escape),
        "{:?}",
        menu.values()
    );
    assert_ne!(menu.value(menu.focus()), Some(&MenuEntry::Escape));
    // Off the exit: no Escape.
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(escape())));
    h.keys("f Up f").wait(0.5);
    let Some(Mode::ActionMenu { menu, .. }) = h.battle().map(BattleScreen::mode) else {
        panic!("no action menu");
    };
    assert!(!menu.values().contains(&MenuEntry::Escape));
}

#[test]
fn the_exit_area_is_on_the_map() {
    let h = Harness::with_screen(Box::new(BattleScreen::new(escape())));
    assert!(h.tints_at(Pos::new(3, 5)).contains(&range::EXIT));
    assert!(h.tints_at(Pos::new(4, 5)).contains(&range::EXIT));
    assert!(!h.tints_at(Pos::new(5, 5)).contains(&range::EXIT));
}

/// The Quick Battle as a Seize map whose point is right of the lord, at
/// (4, 5).
fn seize() -> BattleState {
    let c = ctx();
    let quick = super::quick_battle(&c.game.content).unwrap_or_else(|e| panic!("{e}"));
    let objective = Objective::Seize {
        pos: Pos::new(4, 5),
        by_lord: true,
        turn_limit: None,
    };
    battle_with(&c, quick.map().clone(), quick.units().to_vec(), objective)
}

/// The tiles the battle map tints with `kind`.
fn tinted(h: &Harness, kind: RangeName) -> Vec<Pos> {
    h.map_scene().map_or_default(|s| s.tinted(kind))
}

/// Chapter 3's throne is marked on the map while the prior sits on it
/// (0488). A test of the content (ADR-0118).
#[test]
fn chapter_3_marks_its_seize_point_under_the_boss() {
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let c = ctx();
    let content = &c.game.content;
    let def = &content.battles["ch03"];
    let lead = LeadProfile::new(DEFAULT_NAME, LeadGender::Male);
    let campaign = battle_campaign(content, def, GameMode::Classic, lead);
    let (s, _) = BattleState::new(campaign.battle_setup(def, &content.tables()));
    let throne = Pos::new(16, 3);
    let h = Harness::with_screen(Box::new(BattleScreen::new(s)));
    assert!(h.unit_at(throne).is_some(), "no one on the throne");
    assert!(h.tints_at(throne).contains(&range::SEIZE));
    assert_eq!(tinted(&h, range::SEIZE), [throne]);
}

#[test]
fn a_map_with_another_objective_has_no_seize_point() {
    let quick = super::quick_battle(&ctx().game.content).unwrap_or_else(|e| panic!("{e}"));
    for state in [escape(), quick] {
        let h = Harness::with_screen(Box::new(BattleScreen::new(state)));
        assert_eq!(tinted(&h, range::SEIZE), [] as [Pos; 0]);
    }
}

/// A selected unit's move range lies over the seize point: the point
/// keeps its tint under it, and the range still shows on other tiles.
#[test]
fn the_seize_point_lies_under_the_ranges() {
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(seize())));
    assert_eq!(h.tints_at(Pos::new(4, 5)), [range::SEIZE]);
    h.keys("f");
    assert!(matches!(
        h.battle().map(BattleScreen::mode),
        Some(Mode::Selected(_))
    ));
    let point = h.tints_at(Pos::new(4, 5));
    assert_eq!(point.first(), Some(&range::SEIZE), "{point:?}");
    assert!(point.contains(&range::MOVE), "{point:?}");
    assert_eq!(h.tints_at(Pos::new(3, 4)), [range::MOVE]);
}

/// The attack skirmish (the lord at (6, 2) next to a brigand at (8, 2)
/// with `brigand_hp` HP) with that brigand unkillable or not.
fn skirmish(brigand_hp: i32, defeat: Defeat) -> BattleState {
    let c = ctx();
    let quick = super::quick_battle(&c.game.content).unwrap_or_else(|e| panic!("{e}"));
    let mut units = quick.units().to_vec();
    units[0].pos = Pos::new(6, 2);
    units[2].pos = Pos::new(8, 4);
    units[3].hp = brigand_hp;
    units[3].defeat = defeat;
    battle_with(
        &c,
        quick.map().clone(),
        units,
        Objective::Rout { turn_limit: None },
    )
}

/// The lord at (7, 2) aiming at the brigand.
fn aiming(state: BattleState) -> Harness {
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    h.keys("f Right f").wait(0.5);
    h.keys("f Down");
    h
}

fn forecast(h: &Harness) -> ForecastView {
    let battle = h.battle().expect("a battle");
    battle.view(h.game().ctx()).forecast.expect("a forecast")
}

/// The forecast against a unit that can't be killed is the normal one: its
/// HP reaches 0 (Nick, 0069).
#[test]
fn the_forecast_against_a_unit_that_cant_be_killed_is_the_normal_one() {
    let unkillable = aiming(skirmish(5, Defeat::GoesDown));
    let plain = aiming(skirmish(5, Defeat::Falls));
    assert_eq!(forecast(&unkillable), forecast(&plain));
    assert_snapshot!(unkillable.snapshot());
}

#[test]
fn a_unit_that_cant_be_killed_is_drawn_down_on_its_tile() {
    let mut h = aiming(skirmish(5, Defeat::GoesDown));
    h.keys("f").wait(5.0);
    let s = h.battle().expect("a battle").state();
    assert_eq!(s.down().len(), 1, "{:?}", s.fallen());
    let at = s.down()[0].pos;
    let unit = h.unit_at(at).expect("still drawn");
    assert!(unit.is_down());
    assert_eq!(unit.hp.0, 0);
}

/// The attack skirmish won by felling its brigand at 1 HP (unit 4), the
/// rest fleeing (0845): the lord aiming at it, under map skin `skin`
/// zoomed out, so every unit is in the view.
fn boss_fight(skin: &str) -> Harness {
    let mut state = skirmish(1, Defeat::Falls);
    let objective = Objective::DefeatUnit {
        unit: UnitId(4),
        turn_limit: None,
        leftovers: Leftovers::Flee,
    };
    let c = ctx();
    state = battle_with(&c, state.map().clone(), state.units().to_vec(), objective);
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state)));
    let zoomed_out = h
        .ctx_mut()
        .change_settings(|s| s.game.map_zoom = MapZoom::X2);
    assert_eq!(zoomed_out, Ok(()));
    h.with_map_skin(skin);
    h.keys("f Right f").wait(0.5);
    h.keys("f Down");
    h
}

/// Strikes the brigand, then waits for the leftovers' moment to start,
/// checking that the leftovers are drawn standing until it does.
fn fell_the_boss(h: &mut Harness) -> Vec<(UnitId, Pos)> {
    h.keys("f");
    let fled: Vec<(UnitId, Pos)> = {
        let s = h.battle().expect("a battle").state();
        s.fled().iter().map(|u| (u.id, u.pos)).collect()
    };
    assert_eq!(fled.len(), 3, "the other enemies flee");
    for _ in 0..200 {
        if h.battle().and_then(BattleScreen::flight).is_some() {
            return fled;
        }
        let scene = h.map_scene().expect("a map");
        for &(id, pos) in &fled {
            let unit = scene
                .units
                .iter()
                .find(|u| u.id == id)
                .expect("still drawn");
            assert_eq!((unit.pos, unit.fade), (pos, 0.0));
        }
        h.wait(0.05);
    }
    panic!("the leftovers never left");
}

#[test]
fn the_leftovers_walk_off_and_fade_in_both_skins() {
    for skin in ["glyph", "sprite"] {
        let mut h = boss_fight(skin);
        let fled = fell_the_boss(&mut h);
        h.wait(0.6 * FLEE_S);
        let scene = h.map_scene().expect("a map");
        let (w, ht) = {
            let tiles = &h.battle().expect("a battle").state().map().tiles;
            (i32::from(tiles.width()), i32::from(tiles.height()))
        };
        let to_edge = |p: Pos| p.x.min(w - 1 - p.x).min(p.y).min(ht - 1 - p.y);
        for (id, from) in fled {
            let unit = scene.units.iter().find(|u| u.id == id).expect("leaving");
            assert!(unit.fade > 0.0 && unit.fade < 1.0, "{skin}: {unit:?}");
            assert!(
                to_edge(unit.pos) < to_edge(from) || unit.between_tiles() || to_edge(from) == 0,
                "{skin}: {id:?} from {from:?}: {unit:?}"
            );
        }
        // Gone, and the victory banner up.
        h.wait(FLEE_S);
        let battle = h.battle().expect("a battle");
        assert!(battle.flight().is_none(), "{skin}");
        assert!(battle.banner().is_some(), "{skin}");
        let scene = h.map_scene().expect("a map");
        assert!(
            scene.units.iter().all(|u| u.faction != Faction::Enemy),
            "{skin}"
        );
    }
}

#[test]
fn confirm_skips_the_leftovers_leaving() {
    let mut h = boss_fight("glyph");
    fell_the_boss(&mut h);
    h.keys("f");
    let battle = h.battle().expect("a battle");
    assert!(battle.flight().is_none());
    assert!(battle.banner().is_some());
}

#[test]
fn the_leftovers_leaving() {
    let mut h = boss_fight("glyph");
    fell_the_boss(&mut h);
    h.wait(0.4 * FLEE_S);
    assert_snapshot!(h.snapshot_of(crate::screens::battle::layout::MAP_VIEW));
}

/// The attack skirmish once its unkillable brigand is down, the cursor on
/// it; and where it lies.
fn brigand_down() -> (Harness, Pos) {
    let mut h = aiming(skirmish(5, Defeat::GoesDown));
    h.keys("f").wait(5.0);
    let s = h.battle_mut().expect("a battle");
    let at = s.state().down()[0].pos;
    s.cursor.jump(at);
    (h, at)
}

/// The side panel shows a downed unit under the cursor, as playback does
/// (0472), and so do the Playdate's corner pop-ups.
#[test]
fn a_downed_unit_under_the_cursor_shows_in_the_side_panel() {
    let (h, at) = brigand_down();
    let s = h.battle().expect("a battle");
    assert_eq!(s.hovered(), None, "commands don't see it");
    assert_eq!(s.looked_at().map(|u| u.pos), Some(at));
    let unit = s.view(h.game().ctx()).panel.and_then(|p| p.unit);
    let unit = unit.expect("the panel shows it");
    assert_eq!(unit.name, "Brigand");
    assert_eq!(unit.hp, 0);
    assert_snapshot!(h.snapshot());
    let mut pd = crate::map_view::playdate::tests::pd_ctx();
    pd.console = <crate::ConsoleSpec as crate::ConsoleSizes>::PLAYDATE;
    let panel = s.view(&pd).panel.expect("browsing");
    assert_eq!(panel.unit.map(|u| u.name).as_deref(), Some("Brigand"));
}

/// Confirm on a downed unit does what it does on an empty tile: it opens
/// the map menu, picking nothing.
#[test]
fn a_downed_unit_cant_be_picked() {
    let (mut h, _) = brigand_down();
    h.keys("f");
    let mode = h.battle().map(BattleScreen::mode);
    assert!(matches!(mode, Some(Mode::MapMenu { .. })), "{mode:?}");
}
