//! The battle screen's own tests.

use insta::assert_snapshot;

use trpg_core::{BattleMap, Grid, Objective, Phase, Unit};

use super::testing::{
    BIG, SMALL_ORIGIN, VIEW_TILES, battle, big_map, frame, quick, step, vaulted, wait,
};
use super::view::{MenuPlace, PanelUnitView, PanelView, TerrainView};
use super::*;
use crate::audio::CURSOR_MOVE;
use crate::color::{Rgb, UiColor};
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::Cell;
use crate::harness::Harness;
use crate::map_view::CursorStyle;
use crate::screen::tests::ctx;

/// `help` with the spaces that line its end-turn hint up (0445) read as
/// the separator they stand for, so a test can name the hints in order.
pub(super) fn unpadded(help: &str) -> String {
    match help.split_once("   ") {
        Some((start, end)) => format!("{start} · {}", end.trim_start()),
        None => help.to_owned(),
    }
}

/// `screen` drawn over a buffer of stale cells, so a cell it leaves
/// alone shows (re-exported by `testing`: `mod.rs` names no cell).
pub(crate) fn render(screen: &BattleScreen, c: &Ctx) -> GlyphBuffer {
    let stale = Cell::new('x', Rgb::new(1, 2, 3), Rgb::new(1, 2, 3));
    let mut buf = GlyphBuffer::with_spec(ConsoleSpec::PC, stale);
    screen.draw(c, &mut buf);
    buf
}

#[test]
fn quick_battle_state() {
    let state = quick_battle(&ctx().game.content).unwrap();
    assert_eq!(state.map().name, "Test Field");
    assert_eq!((state.turn(), state.phase()), (1, Phase::Player));
    assert_eq!(state.objective(), Objective::Rout { turn_limit: None });
    assert_eq!(state.outcome(), None);
    let units = state.units();
    let labels: Vec<(&str, Faction)> = units
        .iter()
        .map(|u| (u.map_label.as_str(), u.faction))
        .collect();
    assert_eq!(
        labels,
        [
            ("Lo", Faction::Player),
            ("Kn", Faction::Player),
            ("Ar", Faction::Player),
            ("Br", Faction::Enemy),
            ("Br", Faction::Enemy),
            ("Ra", Faction::Enemy),
            ("Fr", Faction::Enemy),
            ("Ma", Faction::Player),
        ]
    );
    let ids: Vec<u32> = units.iter().map(|u| u.id.0).collect();
    assert_eq!(ids, [1, 2, 3, 4, 5, 6, 7, 8]);
    for u in units {
        assert!(!u.acted, "{}", u.name);
        assert_eq!(u.hp, u.stats.hp, "{}", u.name);
        assert!(state.map().tiles.in_bounds(u.pos));
    }
    // The caster (0410), numbered after the enemies: Fire from its
    // class, Frost and Heal of its own, all at full uses, Fire equipped.
    let mage = state.unit(UnitId(8)).unwrap();
    assert_eq!(
        (mage.name.as_str(), mage.pos),
        ("Test Mage", Pos::new(3, 6))
    );
    let spells: Vec<(&str, u8)> = mage
        .learned
        .iter()
        .map(|s| (s.0.as_str(), mage.spells.uses_left(s)))
        .collect();
    assert_eq!(spells, [("fire", 10), ("frost", 10), ("heal", 8)]);
    let fire = trpg_core::SpellId::new("fire");
    assert_eq!(mage.loadout.equipped, Some(Equipped::Spell(fire)));
    // The elemental holds its tile.
    let elemental = state.unit(UnitId(7)).unwrap();
    assert_eq!(elemental.class.0, "frost_elemental");
    assert_eq!(elemental.ai, trpg_core::AiBehavior::Stationary);
    assert_eq!(elemental.pos, Pos::new(8, 7));
}

#[test]
fn quick_battle_reports_missing_content() {
    let mut content = ctx().game.content;
    content.battles.clear();
    assert_eq!(
        quick_battle(&content),
        Err("no battle \"quick\"".to_owned())
    );
}

#[test]
fn camera_starts_on_the_first_player_unit() {
    let c = ctx();
    let s = quick();
    // test_small is smaller than the viewport: centred.
    assert_eq!(s.camera().origin, SMALL_ORIGIN);
    assert_eq!(s.state().units().len(), 8);
    let big = big_map();
    let units = s.state().units().to_vec();
    let camera = |units: Vec<Unit>| {
        BattleScreen::new(battle(&c, big.clone(), units))
            .camera()
            .origin
    };
    // Lord at (3, 5): clamped to the top-left.
    assert_eq!(camera(units.clone()), Pos::new(0, 0));
    let mut far = units.clone();
    far[0].pos = Pos::new(BIG.0 - 4, BIG.1 - 10);
    assert_eq!(camera(far), Pos::new(22, 10));
    let mut enemies_only = units;
    enemies_only.retain(|u| u.faction != Faction::Player);
    // Centred on the map's centre.
    assert_eq!(camera(enemies_only), Pos::new(11, 5));
}

#[test]
fn cancel_opens_the_map_menu_and_nothing_pops() {
    let mut s = quick();
    let mut c = ctx();
    let step = |s: &mut BattleScreen, c: &mut Ctx, a: &[Action]| {
        format!(
            "{:?}",
            s.update(c, &FrameInput::new(a.to_vec(), 0.0, vec![]))
        )
    };
    assert_eq!(s.name(), "battle");
    assert!(!s.is_overlay());
    assert_eq!(step(&mut s, &mut c, &[]), "None");
    // Select the lord, then cancel the selection: still here.
    assert_eq!(step(&mut s, &mut c, &[Action::Confirm]), "None");
    assert_eq!(step(&mut s, &mut c, &[Action::Cancel]), "None");
    assert_eq!(s.mode(), &Mode::default());
    // Browsing: Cancel opens the map menu, and Cancel again closes it.
    assert_eq!(step(&mut s, &mut c, &[Action::Cancel]), "None");
    assert!(matches!(s.mode(), Mode::MapMenu { .. }), "{:?}", s.mode());
    assert_eq!(step(&mut s, &mut c, &[Action::Cancel]), "None");
    assert_eq!(s.mode(), &Mode::default());
}

#[test]
fn help_depends_on_what_is_hovered() {
    let mut c = ctx();
    let mut state = quick_battle(&c.game.content).unwrap();
    // The archer waits where it stands.
    wait(&mut state, 2);
    let mut s = BattleScreen::new(state);
    // On the lord, ready to act.
    assert_eq!(
        unpadded(&s.help(&c)),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // On the archer, who has acted, and on an enemy.
    s.cursor.jump(Pos::new(2, 4));
    assert_eq!(
        unpadded(&s.help(&c)),
        "arrows move · e info · s next unit · r rewind · d menu · Space end turn"
    );
    s.cursor.jump(Pos::new(8, 2));
    assert_eq!(
        unpadded(&s.help(&c)),
        "arrows move · f range · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // An enemy's range shown: Cancel hides it.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(
        unpadded(&s.help(&c)),
        "arrows move · f range · e info · s next unit · r rewind · d hide range · Space end turn"
    );
    step(&mut s, &mut c, &[Action::Cancel]);
    // On an empty tile.
    s.cursor.jump(Pos::new(0, 0));
    assert_eq!(
        unpadded(&s.help(&c)),
        "arrows move · f menu · s next unit · r rewind · d menu · Space end turn"
    );
    c.use_layout(crate::input::LEFT_HANDED);
    assert_eq!(
        unpadded(&s.help(&c)),
        "w\u{a0}a\u{a0}s\u{a0}d move · j menu · l next unit · u rewind · k menu · Space end turn"
    );
    s.cursor.jump(Pos::new(3, 5));
    assert_eq!(
        unpadded(&s.help(&c)),
        "j select · i info · l next unit · u rewind · k menu · Space end turn"
    );
}

#[test]
fn help_shows_not_mapped_for_an_action_with_no_key() {
    let mut c = ctx();
    let s = quick();
    let mut keys = c.layout_bindings(crate::input::RIGHT_HANDED);
    keys.clear(Action::Info, 0);
    c.set_layout_bindings(crate::input::RIGHT_HANDED, keys)
        .unwrap();
    assert_eq!(
        unpadded(&s.help(&c)),
        "f select · !\u{a0}not\u{a0}mapped info · s next unit · r rewind · d menu · Space end turn"
    );
}

#[test]
fn cursor_starts_on_the_first_player_lord() {
    let c = ctx();
    let s = quick();
    assert_eq!(s.cursor(), Cursor::new(Pos::new(3, 5)));
    // The lord listed after another player unit: still the lord.
    let mut units = s.state().units().to_vec();
    units.swap(0, 1);
    let map = s.state().map().clone();
    let s2 = BattleScreen::new(battle(&c, map.clone(), units.clone()));
    assert_eq!(s2.cursor().pos, Pos::new(3, 5));
    // No lord: the first player unit.
    for u in &mut units {
        u.is_lord = false;
    }
    let s3 = BattleScreen::new(battle(&c, map.clone(), units.clone()));
    assert_eq!(s3.cursor().pos, Pos::new(4, 6));
    // No player unit: the map's centre (test_small is 14 × 8).
    units.retain(|u| u.faction != Faction::Player);
    let s4 = BattleScreen::new(battle(&c, map, units));
    assert_eq!(s4.cursor().pos, Pos::new(7, 4));
}

#[test]
fn cursor_moves_one_tile_per_step_and_stays_on_the_map() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::CursorRight; 3]);
    assert_eq!(s.cursor().pos, Pos::new(6, 5));
    step(&mut s, &mut c, &[Action::CursorDown, Action::CursorLeft]);
    assert_eq!(s.cursor().pos, Pos::new(5, 6));
    step(&mut s, &mut c, &[Action::CursorUp; 20]);
    assert_eq!(s.cursor().pos, Pos::new(5, 0));
    step(&mut s, &mut c, &[Action::CursorLeft; 20]);
    assert_eq!(s.cursor().pos, Pos::new(0, 0));
    step(&mut s, &mut c, &[Action::CursorDown; 20]);
    step(&mut s, &mut c, &[Action::CursorRight; 20]);
    assert_eq!(s.cursor().pos, Pos::new(13, 7));
    // Other keys don't move it; the small map stays centred.
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::Info, Action::DangerZone],
    );
    assert_eq!(s.cursor().pos, Pos::new(13, 7));
    assert_eq!(s.camera().origin, SMALL_ORIGIN);
}

#[test]
fn cursor_pulses_with_frame_time() {
    let mut c = ctx();
    c.idle_motion = crate::screen::IdleMotion::On;
    let mut s = quick();
    s.update(&mut c, &FrameInput::new(vec![], 0.5, vec![]));
    assert!((s.cursor().brightness() - cursor::BLINK_MIN).abs() < 1e-6);
    // The map shows it on the lord at (3, 5), dimmed; a fresh battle's
    // at full brightness.
    let shown = |s: &BattleScreen| s.scene(&c).cursor.map(|v| (v.pos, v.brightness));
    assert_eq!(shown(&s), Some((Pos::new(3, 5), cursor::BLINK_MIN)));
    assert_eq!(shown(&quick()), Some((Pos::new(3, 5), 1.0)));
}

#[test]
fn next_and_prev_unit_cycle_ready_units_in_reading_order() {
    let mut c = ctx();
    let mut s = quick();
    // Ready, in reading order: the archer (2, 4), the lord (3, 5), the
    // mage (3, 6) and the knight (4, 6).
    assert_eq!(
        s.ready_units(),
        [
            Pos::new(2, 4),
            Pos::new(3, 5),
            Pos::new(3, 6),
            Pos::new(4, 6)
        ]
    );
    let mut visit = |a: Action| {
        step(&mut s, &mut c, &[a]);
        s.cursor().pos
    };
    assert_eq!(visit(Action::NextUnit), Pos::new(3, 6));
    assert_eq!(visit(Action::NextUnit), Pos::new(4, 6));
    assert_eq!(visit(Action::NextUnit), Pos::new(2, 4));
    assert_eq!(visit(Action::NextUnit), Pos::new(3, 5));
    assert_eq!(visit(Action::PrevUnit), Pos::new(2, 4));
    assert_eq!(visit(Action::PrevUnit), Pos::new(4, 6));
    assert_eq!(visit(Action::PrevUnit), Pos::new(3, 6));
    assert_eq!(visit(Action::PrevUnit), Pos::new(3, 5));
    // From a tile between them, in reading order.
    assert_eq!(visit(Action::CursorRight), Pos::new(4, 5));
    assert_eq!(visit(Action::NextUnit), Pos::new(3, 6));
    assert_eq!(visit(Action::NextUnit), Pos::new(4, 6));
    assert_eq!(visit(Action::CursorUp), Pos::new(4, 5));
    assert_eq!(visit(Action::PrevUnit), Pos::new(3, 5));
    // Below every ready unit: next wraps to the first.
    for _ in 0..5 {
        visit(Action::CursorDown);
    }
    assert_eq!(visit(Action::NextUnit), Pos::new(2, 4));
}

#[test]
fn cycling_does_nothing_without_ready_units_and_scrolls_the_camera() {
    let c = ctx();
    let mut ctx_ = ctx();
    let mut units = quick_battle(&c.game.content).unwrap().units().to_vec();
    for u in &mut units {
        u.acted = u.faction == Faction::Player;
    }
    let map = big_map();
    let mut s = BattleScreen::new(battle(&c, map.clone(), units.clone()));
    step(&mut s, &mut ctx_, &[Action::NextUnit, Action::PrevUnit]);
    assert_eq!(s.cursor().pos, Pos::new(3, 5));
    // A ready unit far away: the camera follows the jump.
    units[1].acted = false;
    let far = Pos::new(BIG.0 - 4, BIG.1 - 5);
    units[1].pos = far;
    let mut s = BattleScreen::new(battle(&c, map, units));
    // (Past the mage, the one unit between the lord and it.)
    step(&mut s, &mut ctx_, &[Action::NextUnit, Action::NextUnit]);
    assert_eq!(s.cursor().pos, far);
    // Scrolled just enough to keep it 3 tiles from the edges.
    assert_eq!(s.camera().origin, Pos::new(22, 9));
}

/// The Quick Battle's units on a plain bigger than the view ([`BIG`]), in
/// the harness.
fn big_battle_harness() -> Harness {
    let c = ctx();
    let units = quick_battle(&c.game.content).unwrap().units().to_vec();
    let map = big_map();
    Harness::with_screen(Box::new(BattleScreen::new(battle(&c, map, units))))
}

/// Where the cursor is in the map view, as tiles right of and below
/// its top-left tile.
fn cursor_in_view(h: &Harness) -> (i32, i32) {
    let scene = h.map_scene().expect("no battle");
    let pos = scene.cursor_tile().expect("no cursor on the map");
    scene.offset(pos).expect("the cursor is in the view")
}

/// Holding a cursor key ticks once per tile moved, and not at the
/// map's edge (ticket 0425).
#[test]
fn held_cursor_ticks_once_per_tile() {
    let ticks = |h: &Harness| h.sounds().iter().filter(|c| *c == CURSOR_MOVE).count();
    let mut h = big_battle_harness();
    // The lord at (3, 5); the camera scrolls as the cursor goes right.
    h.hold("Right", 1.0);
    let right = ticks(&h);
    assert!(right > 5, "{right} ticks: the key should repeat");
    assert_eq!(h.sounds().len(), right, "{:?}", h.sounds());
    // Held left for much longer than it takes to reach x = 0: one tick
    // per tile back, none once at the edge.
    h.clear_audio().hold("Left", 6.0);
    assert_eq!(ticks(&h), right + 3);
    assert_eq!(cursor_in_view(&h).0, 0, "at the left edge");
    h.clear_audio().keys("Left Up Up Up Up Up Up");
    assert_eq!(ticks(&h), 5, "only the five steps up to y = 0");
    // Next unit jumps: one tick.
    h.clear_audio().keys("s");
    assert_eq!(h.sounds(), [CURSOR_MOVE]);
}

#[test]
fn harness_keys_move_the_cursor() {
    let mut h = big_battle_harness();
    // The lord at (3, 5), camera at the top-left.
    assert_eq!(cursor_in_view(&h), (3, 5));
    h.keys("Right Right Right");
    assert_eq!(cursor_in_view(&h), (6, 5));
    h.keys("Down Left");
    assert_eq!(cursor_in_view(&h), (5, 6));
}

#[test]
fn harness_hold_repeats_with_the_keymap_timing_and_scrolls() {
    let c = ctx();
    let repeat = c.game.content.keymap.repeat;
    let (delay, interval) = (repeat.delay_ms, repeat.interval_ms);
    let moves = |ms: u32| i32::try_from(1 + 1 + (ms - delay) / interval).unwrap();
    let mut h = big_battle_harness();
    h.hold("Right", 1.2);
    // 1 press + repeats at 300 ms, then every 55 ms: 18 tiles, to x = 21.
    assert_eq!(moves(1200), 18);
    assert_eq!(cursor_in_view(&h), (3 + 18, 5));
    h.hold("Right", 2.5);
    // x = 63, past the view's right margin: the camera keeps it 3 tiles
    // from the right edge.
    let x = 3 + moves(1200) + moves(2500);
    let view_w = h.map_scene().unwrap().size.0;
    assert_eq!(view_w, VIEW_TILES.0);
    let origin = x - (view_w - 1 - Camera::MARGIN);
    assert!(origin > 0, "{origin}");
    assert_eq!(cursor_in_view(&h), (x - origin, 5));
    // Far right, then back: the cursor stops at the edge and the
    // camera shows the map's last columns, then scrolls back.
    h.hold("Right", 3.0).hold("Down", 4.0);
    assert_eq!(cursor_in_view(&h), (VIEW_TILES.0 - 1, VIEW_TILES.1 - 1));
    h.hold("Left", 5.0).hold("Up", 4.0);
    assert_eq!(cursor_in_view(&h), (0, 0));
}

/// The Quick Battle with the knight wounded (9/20 HP) and moved into
/// the forest at (1, 5).
pub(super) fn knight_in_forest() -> BattleScreen {
    let c = ctx();
    let state = quick_battle(&c.game.content).unwrap();
    let mut units = state.units().to_vec();
    units[1].pos = Pos::new(1, 5);
    units[1].hp = units[1].stats.hp * 9 / 20;
    let mut s = BattleScreen::new(battle(&c, state.map().clone(), units));
    s.cursor.jump(Pos::new(1, 5));
    s
}

/// The side panel `s` shows.
fn panel(s: &BattleScreen, c: &Ctx) -> PanelView {
    s.view(c).panel.expect("the panel")
}

#[test]
fn panel_shows_the_terrain_and_unit_under_the_cursor() {
    let c = ctx();
    let s = knight_in_forest();
    let knight = s.hovered().unwrap().clone();
    let shown = panel(&s, &c);
    assert!(!shown.selected);
    assert_eq!(
        shown.terrain,
        Some(TerrainView {
            name: "Forest".to_owned(),
            bonuses: "DEF +1  AVO +20".to_owned(),
            heals: None,
        })
    );
    let unit = shown.unit.unwrap();
    assert_eq!(
        (
            unit.name.as_str(),
            unit.faction,
            unit.class_level.as_str(),
            unit.hp_name.as_str(),
            unit.faction_name.as_str(),
        ),
        (
            "Test Knight",
            Faction::Player,
            "Guard  Lv 1",
            "HP",
            "Player"
        )
    );
    assert_eq!((unit.hp, unit.max), (knight.hp, knight.stats.hp));
    assert_eq!((knight.hp, knight.stats.hp), (9, 20));
    // Nothing is aimed: no preview, no HP change (1286).
    assert_eq!((shown.preview, unit.hp_then), (None, None));
    // An enemy: its faction.
    let mut s = s;
    s.cursor.jump(Pos::new(8, 2));
    let enemy = panel(&s, &c).unit.unwrap();
    assert_eq!(
        (enemy.faction, enemy.faction_name.as_str()),
        (Faction::Enemy, "Enemy")
    );
}

/// The knight of [`knight_in_forest`] in a Leather Vest (Def +2, Res +2),
/// with `equipped` in hand.
fn knight_in_a_vest(equipped: bool) -> BattleScreen {
    let c = ctx();
    let state = quick_battle(&c.game.content).unwrap();
    let mut units = state.units().to_vec();
    units[1].pos = Pos::new(1, 5);
    units[1].loadout.armour = Some(trpg_core::ItemId::new("leather_vest"));
    if !equipped {
        units[1].loadout.weapons = Default::default();
        units[1].loadout.equipped = None;
    }
    let mut s = BattleScreen::new(battle(&c, state.map().clone(), units));
    s.cursor.jump(Pos::new(1, 5));
    s
}

/// The panel's stats of the unit under the cursor, by name, as numbers.
fn panel_stats(unit: &PanelUnitView) -> Vec<(String, StatValue)> {
    unit.stats
        .iter()
        .map(|cell| (cell.name.clone(), cell.value.parse().unwrap()))
        .collect()
}

#[test]
fn the_panel_shows_the_stats_unit_info_shows_with_gear() {
    let c = ctx();
    for pos in [Pos::new(1, 5), Pos::new(8, 2)] {
        let mut s = knight_in_a_vest(true);
        s.cursor.jump(pos);
        let hovered = s.hovered().unwrap().clone();
        let shown = panel(&s, &c).unit.unwrap();
        let info = info::view((&s.state, Words::ENGLISH), &hovered);
        let mut expected: Vec<_> = info
            .stats
            .iter()
            .map(|st| (st.name.clone(), st.value))
            .collect();
        expected.push(("Mov".to_owned(), info.mov));
        assert_eq!(panel_stats(&shown), expected, "at {pos:?}");
        // The combat numbers are the stat card's.
        let n = s.state.stat_card(&hovered).unwrap().numbers;
        let combat: Vec<_> = shown
            .combat
            .iter()
            .map(|c| (c.name.as_str(), c.value.clone()))
            .collect();
        let num = |v: Option<StatValue>| v.unwrap().to_string();
        assert_eq!(
            combat,
            [
                ("Atk", num(n.atk)),
                ("Hit", num(n.hit)),
                ("Crit", num(n.crit)),
                ("Avo", n.avoid.to_string()),
                ("AS", n.attack_speed.to_string()),
            ],
            "at {pos:?}"
        );
        assert!(shown.weapon.is_some(), "at {pos:?}");
    }
    // The vest counts: Def and Res +2, on the panel and on unit info.
    let s = knight_in_a_vest(true);
    let knight = s.hovered().unwrap().clone();
    let shown = panel_stats(&panel(&s, &c).unit.unwrap());
    assert!(
        shown.contains(&("Def".to_owned(), knight.stats.def + 2)),
        "{shown:?}"
    );
    assert!(
        shown.contains(&("Res".to_owned(), knight.stats.res + 2)),
        "{shown:?}"
    );
    let info = info::view((&s.state, Words::ENGLISH), &knight);
    let def = info.stats.iter().find(|st| st.name == "Def").unwrap();
    assert_eq!((def.value, def.changed), (knight.stats.def + 2, false));
}

#[test]
fn a_unit_with_nothing_in_hand_shows_dashes_for_its_attack() {
    let c = ctx();
    let shown = panel(&knight_in_a_vest(false), &c).unit.unwrap();
    assert_eq!(shown.weapon, None);
    assert_eq!(shown.no_weapon, "--");
    let values: Vec<_> = shown.combat.iter().map(|c| c.value.as_str()).collect();
    assert_eq!(&values[..3], ["--", "--", "--"]);
    assert!(
        values[3..].iter().all(|v| v.parse::<StatValue>().is_ok()),
        "{values:?}"
    );
}

#[test]
fn panel_shows_healing_terrain_and_whole_names() {
    let mut c = ctx();
    let s = knight_in_forest();
    let mut rules = c.game.content.terrain.rules.clone();
    let forest = c.game.content.terrain.display.id_of("forest").unwrap();
    rules.terrains[usize::from(forest.0)].heal_percent = 20;
    rules.terrains[usize::from(forest.0)].name = "A".repeat(40);
    c.game.content.terrain.rules = rules;
    let mut units = s.state().units().to_vec();
    units[1].name = "B".repeat(40);
    let mut s2 = BattleScreen::new(battle(&c, s.state().map().clone(), units));
    s2.cursor.jump(Pos::new(1, 5));
    let shown = panel(&s2, &c);
    let terrain = shown.terrain.unwrap();
    // Whole: the skin cuts what doesn't fit.
    assert_eq!(terrain.name, "A".repeat(40));
    assert_eq!(terrain.heals.as_deref(), Some("Heals 20% HP"));
    assert_eq!(shown.unit.unwrap().name, "B".repeat(40));
}

/// Hovering the wounded knight, standing in a forest.
#[test]
fn hover_unit_on_forest_snapshot() {
    let c = ctx();
    assert_snapshot!(layout::snap(
        &render(&knight_in_forest(), &c),
        &c,
        layout::SIDE_PANEL
    ));
}

/// Hovering an empty plain: terrain only.
#[test]
fn hover_empty_plain_snapshot() {
    let c = ctx();
    let mut s = quick();
    s.cursor.jump(Pos::new(6, 5));
    let shown = panel(&s, &c);
    assert_eq!(shown.terrain.map(|t| t.name).as_deref(), Some("Plain"));
    assert_eq!(shown.unit, None);
    assert_snapshot!(layout::snap(&render(&s, &c), &c, layout::SIDE_PANEL));
}

#[test]
fn draw_covers_the_whole_buffer() {
    let c = ctx();
    let buf = render(&quick(), &c);
    let stale = Rgb::new(1, 2, 3);
    for y in 0..i32::from(ConsoleSpec::PC.rows) {
        for x in 0..i32::from(ConsoleSpec::PC.cols) {
            let cell = buf.get(x, y).unwrap();
            assert!(cell.fg != stale && cell.bg != stale, "({x}, {y})");
        }
    }
}

#[test]
fn terrain_tiles_use_their_two_glyphs_and_colours() {
    let c = ctx();
    let s = quick();
    let buf = render(&s, &c);
    let p = &c.palette;
    // Tile (0, 0) is sea, drawn two cells a tile right of the camera's
    // left column and a row a tile down.
    let (x0, y0) = (-2 * SMALL_ORIGIN.x, -SMALL_ORIGIN.y);
    let display = &c.game.content.terrain.display;
    let sea = display.get(display.id_of("sea").unwrap()).unwrap();
    let cell = |x| *buf.get(x, y0).unwrap();
    for x in [x0, x0 + 1] {
        assert_eq!(cell(x).glyph, sea.glyphs[usize::try_from(x - x0).unwrap()]);
        assert_eq!(Some(cell(x).fg), p.lookup(&sea.fg));
        assert_eq!(Some(cell(x).bg), p.lookup(&sea.bg));
    }
    // Left of the map: blank.
    assert_eq!(
        cell(x0 - 1),
        Cell::new(' ', p.get(UiColor::Text), p.get(UiColor::Black))
    );
}

/// A map of stripes bigger than the view ([`BIG`]), a unit in the
/// bottom-right corner and the cursor and camera moved there.
#[test]
fn large_map_scrolled_to_bottom_right_snapshot() {
    let c = ctx();
    let display = &c.game.content.terrain.display;
    let ids = ["plain", "forest", "road", "water", "mountain"].map(|t| display.id_of(t).unwrap());
    let (w, h) = (
        BIG.0.cast_unsigned() as usize,
        BIG.1.cast_unsigned() as usize,
    );
    let cells = (0..h)
        .flat_map(|y: usize| (0..w).map(move |x: usize| ids[(x / 3 + y / 2) % ids.len()]))
        .collect();
    let corner = Pos::new(BIG.0 - 1, BIG.1 - 1);
    let mut units = quick_battle(&c.game.content).unwrap().units().to_vec();
    // The camera starts on the lord at (3, 5), top-left.
    units[5].pos = corner;
    let cornered = units[5].id;
    units[3].pos = Pos::new(30, 12);
    units[4].pos = Pos::new(28, 9); // Above the viewport: not drawn.
    let side = |n: i32| u16::try_from(n).unwrap();
    let grid = Grid::from_cells(side(BIG.0), side(BIG.1), cells).unwrap();
    let map = BattleMap::new("Stripes", grid);
    let mut s = BattleScreen::new(battle(&c, map, units));
    assert_eq!(s.camera().origin, Pos::new(0, 0));
    s.cursor.jump(corner);
    s.follow(corner);
    assert_eq!(s.camera().origin, Pos::new(22, 10));
    // The corner unit sits in the viewport's last tile.
    let scene = s.scene(&c);
    assert_eq!(scene.size, VIEW_TILES);
    let last = (VIEW_TILES.0 - 1, VIEW_TILES.1 - 1);
    assert_eq!(scene.offset(corner), Some(last));
    assert_eq!(scene.unit_at(corner).map(|u| u.id), Some(cornered));
    assert_snapshot!(layout::snap(&render(&s, &c), &c, layout::MAP_VIEW));
}

/// The Quick Battle with the lord selected and walked two tiles right to
/// (5, 5), its action menu open.
pub(super) fn lord_menu(c: &mut Ctx) -> BattleScreen {
    let mut s = quick();
    step(
        &mut s,
        c,
        &[Action::Confirm, Action::CursorRight, Action::CursorRight],
    );
    step(&mut s, c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Moving { .. }), "{:?}", s.mode());
    frame(&mut s, c, &[], 1.0, false);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

#[test]
fn select_move_and_wait_ends_the_units_action() {
    let mut c = ctx();
    let mut s = lord_menu(&mut c);
    step(&mut s, &mut c, &[Action::Confirm]);
    let lord = &s.state().units()[0];
    assert_eq!((lord.pos, lord.acted), (Pos::new(5, 5), true));
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(s.cursor().pos, Pos::new(5, 5));
    // No longer ready: not selectable, and cycling skips it.
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(
        s.ready_units(),
        [Pos::new(2, 4), Pos::new(3, 6), Pos::new(4, 6)]
    );
}

#[test]
fn cancelling_from_the_menu_and_the_selection_leaves_the_battle_unchanged() {
    let mut c = ctx();
    let before = quick().state().clone();
    let mut s = lord_menu(&mut c);
    // The lord is drawn at (5, 5), but the battle hasn't changed.
    assert_eq!(s.hovered().map(|u| u.id), Some(UnitId(1)));
    assert_eq!(s.state(), &before);
    step(&mut s, &mut c, &[Action::Cancel]);
    let Mode::Selected(sel) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(sel.path, [Pos::new(3, 5), Pos::new(4, 5), Pos::new(5, 5)]);
    assert_eq!(s.hovered(), None, "drawn back at its own tile");
    assert_eq!(s.state(), &before);
    step(&mut s, &mut c, &[Action::Cancel]);
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(s.cursor().pos, Pos::new(3, 5));
    assert_eq!(s.state(), &before);
}

#[test]
fn a_held_confirm_skips_the_walk() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm]);
    step(&mut s, &mut c, &[Action::CursorRight; 2]);
    // The press starts the walk; still held after 0.2 s, it skips.
    frame(&mut s, &mut c, &[Action::Confirm], 0.0, true);
    frame(&mut s, &mut c, &[], mode::HOLD_SKIP_S / 2.0, true);
    assert!(matches!(s.mode(), Mode::Moving { .. }));
    frame(&mut s, &mut c, &[], mode::HOLD_SKIP_S / 2.0, true);
    assert!(matches!(s.mode(), Mode::ActionMenu { .. }));
}

#[test]
fn keys_do_only_what_the_mode_allows() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorRight]);
    // Selected: cycling does nothing.
    step(&mut s, &mut c, &[Action::NextUnit, Action::PrevUnit]);
    assert_eq!(s.cursor().pos, Pos::new(4, 5));
    // In the menu, cursor keys move its focus, not the cursor.
    let mut s = lord_menu(&mut c);
    step(
        &mut s,
        &mut c,
        &[Action::CursorUp, Action::CursorLeft, Action::NextUnit],
    );
    assert_eq!(s.cursor().pos, Pos::new(5, 5));
    // While walking, too.
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorRight]);
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorDown]);
    assert_eq!(s.cursor().pos, Pos::new(4, 5));
}

#[test]
fn selecting_shows_ranges_and_marks_the_panel() {
    let mut c = ctx();
    let mut s = quick();
    assert!(!panel(&s, &c).selected);
    assert_eq!(
        s.scene(&c).tints_at(Pos::new(6, 5)),
        [] as [shuyi_ui::grid::RangeName; 0]
    );
    step(&mut s, &mut c, &[Action::Confirm]);
    let scene = s.scene(&c);
    // The cursor stays on the lord, as corner marks.
    let cursor = scene.cursor.unwrap();
    let lord = Pos::new(3, 5);
    assert_eq!((cursor.pos, cursor.style), (lord, CursorStyle::Corners));
    // (6, 5), reachable, is in the move range.
    assert_eq!(scene.tints_at(Pos::new(6, 5)), [range::MOVE]);
    let Mode::Selected(sel) = s.mode() else {
        panic!()
    };
    let attack = sel.attack.iter().next().unwrap();
    assert_eq!(scene.tints_at(attack), [range::ATTACK]);
    // The panel is marked while a unit is selected.
    assert!(panel(&s, &c).selected);
    // No path yet: only the lord's own tile.
    assert_eq!(scene.path, [lord]);
}

#[test]
fn the_path_ends_in_an_arrowhead_with_no_cursor_frame_there() {
    let mut c = ctx();
    let mut s = quick();
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::CursorRight, Action::CursorRight],
    );
    // The path from the lord ends on the fort at (5, 5) (each skin
    // draws its end its own way: the glyph skin an arrowhead): no
    // cursor there, and the lord still on its tile.
    let scene = s.scene(&c);
    let (lord, fort) = (Pos::new(3, 5), Pos::new(5, 5));
    assert_eq!(scene.path, [lord, Pos::new(4, 5), fort]);
    assert_eq!(scene.cursor, None);
    assert_eq!(scene.unit_at(lord).map(|u| u.label.as_str()), Some("Lo"));
    assert_eq!(scene.unit_at(fort), None);
    let fort_id = c.game.content.terrain.display.id_of("fort");
    assert_eq!(scene.terrain_at(fort), fort_id);
    // On to the map's right edge, past the lord's reach (Mov 5): the
    // path, through the fort (cost 2), stops at (7, 5), and the cursor
    // shows its corner marks.
    step(&mut s, &mut c, &[Action::CursorRight; 8]);
    assert_eq!(s.cursor().pos, Pos::new(13, 5));
    let Mode::Selected(sel) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(sel.dest(), Pos::new(7, 5));
    assert_eq!(s.scene(&c).cursor_tile(), Some(Pos::new(13, 5)));
}

#[test]
fn the_menu_opens_beside_the_unit_drawn_at_its_new_tile() {
    let mut c = ctx();
    let s = lord_menu(&mut c);
    let view = s.view(&c);
    // The lord at (5, 5); its old tile is empty.
    let scene = &view.scene;
    let lord = scene.unit_at(Pos::new(5, 5));
    assert_eq!(lord.map(|u| u.label.as_str()), Some("Lo"));
    assert_eq!(scene.unit_at(Pos::new(3, 5)), None);
    // The menu beside the lord's new tile: `Attack`, `Arts` and `Item`
    // disabled, `Skill`, `Equip`, `Wait` (focused).
    let menu = view.menu.unwrap();
    assert_eq!(menu.place, MenuPlace::Beside(Pos::new(5, 5)));
    assert_eq!(menu.header, None);
    let items: Vec<_> = menu
        .menu
        .items
        .iter()
        .map(|i| {
            (
                crate::widgets::menu::english(&i.label),
                i.enabled,
                i.focused,
            )
        })
        .collect();
    let items: Vec<(&str, bool, bool)> =
        items.iter().map(|(l, e, f)| (l.as_str(), *e, *f)).collect();
    assert_eq!(
        items,
        [
            ("Attack", false, false),
            ("Arts", false, false),
            ("Skill", true, false),
            ("Item", false, false),
            ("Equip", true, false),
            ("Wait", true, true),
        ]
    );
    // No cursor, no ranges, the panel shows the lord.
    assert_eq!(scene.cursor, None);
    assert_eq!(scene.ranges, [] as [shuyi_ui::grid::RangeLayer; 0]);
    let unit = view.panel.and_then(|p| p.unit).unwrap();
    assert_eq!(unit.name, "Test Lord");
}

/// 1307: with the lord selected, the help names the unit Info opens,
/// `unit info` when its name would not fit the help row.
#[test]
fn the_info_hint_names_the_unit_or_says_unit_info() {
    let c = ctx();
    let named = |len: usize| {
        let quick = quick();
        let mut units = quick.state().units().to_vec();
        let lord = units.iter_mut().find(|u| u.id == UnitId(1)).unwrap();
        lord.name = "B".repeat(len);
        let at = lord.pos;
        let mut s = BattleScreen::new(battle(&c, quick.state().map().clone(), units));
        s.cursor.jump(at);
        let mut c = ctx();
        step(&mut s, &mut c, &[Action::Confirm]);
        s.help(&c)
    };
    let line = "arrows move · f move here · d cancel · e ";
    assert_eq!(named(40), format!("{line}{}'s info", "B".repeat(40)));
    // A name as wide as the screen never fits.
    let wide = usize::try_from(crate::console::PC_COLS).unwrap();
    assert_eq!(named(wide), format!("{line}unit info"));
}

/// 1307: the name is shown exactly while the line fits the help row (from
/// cell 1, the row's last cell kept clear), less the debug hint and the
/// cell before it when debug tools are on.
#[test]
fn the_info_hint_keeps_the_name_up_to_the_help_rows_room() {
    for debug in [false, true] {
        let mut c = ctx();
        c.debug_tools = debug;
        let hint = crate::screens::debug_hint(&c).map_or(0, |h| h.width(&frame_widths(&c)) + 1);
        assert_eq!(hint > 0, debug);
        let room = usize::try_from(layout::HELP_BAR.w - 1).unwrap() - hint;
        let help = |len: usize| {
            let mut c = ctx();
            c.debug_tools = debug;
            let quick = quick();
            let mut units = quick.state().units().to_vec();
            let lord = units.iter_mut().find(|u| u.id == UnitId(1)).unwrap();
            lord.name = "B".repeat(len);
            let at = lord.pos;
            let mut s = BattleScreen::new(battle(&c, quick.state().map().clone(), units));
            s.cursor.jump(at);
            step(&mut s, &mut c, &[Action::Confirm]);
            let width = s.help_styled(&c).width(&frame_widths(&c));
            (s.help(&c).ends_with("'s info"), width)
        };
        let longest = (1..room).take_while(|&len| help(len).0).last().unwrap();
        assert_eq!(help(longest), (true, room), "debug tools {debug}");
        assert!(!help(longest + 1).0, "debug tools {debug}");
    }
}

#[test]
fn help_follows_the_mode() {
    let mut c = ctx();
    let mut s = quick();
    step(&mut s, &mut c, &[Action::Confirm]);
    // On the unit: its own tile is a legal end.
    assert_eq!(
        s.help(&c),
        "arrows move · f move here · d cancel · e Test Lord's info"
    );
    step(&mut s, &mut c, &[Action::CursorRight, Action::CursorDown]);
    // On the knight: can't stop there.
    assert_eq!(s.help(&c), "arrows move · d cancel · e Test Knight's info");
    step(&mut s, &mut c, &[Action::CursorUp, Action::CursorRight]);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.help(&c), "f skip");
    frame(&mut s, &mut c, &[], 1.0, false);
    assert_eq!(
        s.help(&c),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    c.use_layout(crate::input::LEFT_HANDED);
    assert_eq!(
        s.help(&c),
        "w\u{a0}a\u{a0}s\u{a0}d choose · j confirm · k back · i Test Lord's info"
    );
}

#[test]
fn an_enemys_threat_area_is_tinted_until_hidden() {
    let mut c = ctx();
    let mut s = quick();
    let brigand = Pos::new(8, 2);
    s.cursor.jump(brigand);
    assert_eq!(
        s.scene(&c).tints_at(brigand),
        [] as [shuyi_ui::grid::RangeName; 0]
    );
    step(&mut s, &mut c, &[Action::Confirm]);
    // The brigand's tile and one it can reach.
    let shown = s.scene(&c);
    for pos in [brigand, Pos::new(8, 7)] {
        assert_eq!(shown.tints_at(pos), [range::ATTACK], "{pos:?}");
    }
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(
        s.scene(&c).tints_at(brigand),
        [] as [shuyi_ui::grid::RangeName; 0]
    );
}

#[test]
fn a_pending_move_after_an_attack_is_chosen_on_the_map() {
    let mut c = ctx();
    let state = vaulted(&c);
    let tiles = state.move_after_tiles();
    let mut s = BattleScreen::new(state);
    let Mode::MoveAfter { unit, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(*unit, UnitId(3));
    // Its tiles are in a move range.
    assert_eq!(s.scene(&c).tints_at(tiles[0]), [range::MOVE]);
    assert_eq!(
        quick().scene(&c).tints_at(tiles[0]),
        [] as [shuyi_ui::grid::RangeName; 0]
    );
    s.cursor.jump(Pos::new(8, 4));
    assert_eq!(s.help(&c), "arrows move · f stay");
    s.cursor.jump(tiles[0]);
    assert_eq!(s.help(&c), "arrows move · f move here");
    s.cursor.jump(Pos::new(0, 0));
    assert_eq!(s.help(&c), "arrows move");
    // Cancel doesn't leave; Confirm on a tile moves there.
    step(&mut s, &mut c, &[Action::Cancel]);
    assert!(matches!(s.mode(), Mode::MoveAfter { .. }));
    s.cursor.jump(tiles[0]);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.mode(), &Mode::default());
    let archer = s.state().unit(UnitId(3)).unwrap();
    assert_eq!((archer.pos, archer.acted), (tiles[0], true));
}

#[test]
fn battle_declares_its_actions() {
    let screen = quick();
    crate::screens::actions::assert_declares(&screen, crate::screens::actions::BATTLE);
}

/// Ticket 1245: a command the rules haven't returned from (a panic) is
/// the screen's `applying`, and the crash report's record ends with it.
#[test]
fn a_command_being_applied_is_in_the_crash_record() {
    let mut s = quick();
    assert_eq!(s.applying(), None);
    s.applying = Some(Command::EndPhase);
    assert_eq!(s.applying(), Some(&Command::EndPhase));
    let h = Harness::with_screen(Box::new(s));
    let text = crate::crash::crash_record(h.game()).unwrap();
    let record: crate::crash::BattleRecord = ron::from_str(&text).unwrap();
    assert_eq!(record.applying, Some(Command::EndPhase));
    assert_eq!(record.commands(), [Command::EndPhase]);
}

/// The battle keeps the player's language with its cell widths, English
/// too, from its first frame, and the one the player switches to after:
/// its lists pad their columns in the cells that language's text takes
/// (ticket 0263).
#[test]
fn the_battle_keeps_the_languages_cell_widths_and_follows_a_switch() {
    let mut c = ctx();
    let mut s = BattleScreen::new(quick_battle(&c.game.content).unwrap());
    assert!(!s.language.has_widths());
    step(&mut s, &mut c, &[]);
    assert_eq!(s.language, c.language());
    assert_eq!(s.language.words().widths(), c.widths());
    // The player picks another language: the next frame keeps that one.
    c.lang = trpg_content::LangCode::new(trpg_content::lang::TEST).unwrap();
    step(&mut s, &mut c, &[]);
    assert!(!s.language.words().is_english());
    assert_eq!(s.language, c.language());
}
