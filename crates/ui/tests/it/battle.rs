//! Scripted tests of the battle screen through the real game (ADR-0007
//! layer 4), reached from the title screen's debug Quick Battle item.

use crate::support::{self, skip_scenes};
use insta::assert_snapshot;
use trpg_content::{Theme, TipTrigger};
use trpg_core::{Faction, Phase, Pos, Trigger, TriggerWhen};
use trpg_ui::audio::AudioRequest;
use trpg_ui::harness::{FRAME_DT, Harness};
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::map_view::range;
use trpg_ui::screens::BattleScreen;
use trpg_ui::screens::battle::layout::{MAP_VIEW, SIDE_PANEL};

/// At the title with the right-handed layout, then Quick Battle, still
/// under its objective's banner (0481).
fn quick_battle_objective() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.to_quick_battle();
    h
}

/// [`quick_battle_objective`], the objective's banner closed: under turn
/// 1's `PLAYER PHASE` banner.
fn quick_battle_banner() -> Harness {
    let mut h = quick_battle_objective();
    h.keys("f");
    h
}

/// A battle opens on its objective's banner (ticket 0481): only Confirm
/// does anything while it is up, and it never closes by itself.
#[test]
fn quick_battle_opens_on_its_objective_until_confirmed() {
    let mut h = quick_battle_objective();
    assert!(banner(&h).contains("OBJECTIVE"));
    assert!(banner(&h).contains("Rout the enemy"));
    assert_eq!(help(&h), "f continue");
    h.keys("Right d Space");
    h.wait(5.0);
    assert!(banner(&h).contains("OBJECTIVE"));
    assert!(!banner(&h).contains("PHASE"));
    h.keys("f");
    assert!(!banner(&h).contains("OBJECTIVE"));
    assert!(banner(&h).contains("PLAYER PHASE"));
    assert_eq!(h.cursor_tile(), Some(LORD));
}

/// After its objective, a battle shows turn 1's `PLAYER PHASE` banner
/// (ticket 0435): only Confirm does anything while it is up, and it closes
/// by itself after a second.
#[test]
fn quick_battle_opens_on_the_player_phase_banner() {
    let mut h = quick_battle_banner();
    assert!(banner(&h).contains("PLAYER PHASE"));
    assert!(banner(&h).contains("Turn 1"));
    assert_eq!(help(&h), "f skip");
    // Other keys do nothing: no menu opens, and the cursor stays on the
    // lord at (3, 5).
    h.keys("Right d Space");
    assert!(banner(&h).contains("PLAYER PHASE"));
    let browsing = "f select · e info · s next unit · r rewind · d menu · Space end turn";
    // Confirm closes it, and does nothing else: the lord isn't selected.
    h.keys("f");
    assert!(!banner(&h).contains("PHASE"));
    assert_eq!(help(&h), browsing);
    assert_eq!(h.cursor_tile(), Some(LORD));
    // Left alone, it is gone after a second.
    let mut h = quick_battle_banner();
    h.wait(0.5);
    assert!(banner(&h).contains("PLAYER PHASE"));
    h.wait(0.6);
    assert!(!banner(&h).contains("PHASE"));
    assert_eq!(help(&h), browsing);
    assert_eq!(h.cursor_tile(), Some(LORD));
}

/// The Quick Battle screen at the start of the battle, its `PLAYER PHASE`
/// banner just closed: `test_small.map`
/// centred in the viewport, four ready player units and three enemies, all
/// at full HP, the cursor on the lord, the side panel showing the lord and
/// its tile (its help bar is `key_caps`' look test).
#[test]
fn quick_battle_renders() {
    let h = Harness::quick_battle();
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // The whole screen but its help bar, whose look is `key_caps`' (1290).
    assert_snapshot!(h.snapshot());
}

/// The Quick Battle in each colour theme (ticket 0806): the same frame,
/// with every colour still a palette name, and cells in the theme's
/// colours.
#[test]
fn quick_battle_in_every_theme() {
    for theme in Theme::ALL {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.ctx_mut().change_settings(|s| s.theme = theme).unwrap();
        h.to_quick_battle().dismiss_battle_start();
        let snapshot = h.snapshot();
        let legend = snapshot.split("--- overlays ---").next().unwrap_or("");
        assert!(!legend.contains('#'), "{theme:?} has a colour with no name");
        // The terrain is painted in this theme's colours.
        let def = &h.game().ctx().game.content.themes[&theme];
        let buf = h.game().buffer();
        let bg = |x, y| buf.get(x, y).map(|c| c.bg.to_hex());
        let grass = trpg_ui::color::Rgb::from(def.get("grass_bg").unwrap()).to_hex();
        assert!(
            (0..trpg_ui::console::PC_ROWS)
                .any(|y| (0..trpg_ui::console::PC_COLS).any(|x| bg(x, y) == Some(grass.clone()))),
            "{theme:?} shows no grass_bg"
        );
        // The whole screen but its help bar: a theme colours all of it (1290).
        insta::with_settings!({snapshot_suffix => format!("{theme:?}")}, {
            assert_snapshot!(snapshot);
        });
    }
}

/// What the Quick Battle's map shows at its start, as data (ADR-0038): the
/// terrain, the units and the cursor on the lord. Moving the cursor one
/// tile off him changes its line and takes the threat's line away, and
/// nothing else.
#[test]
fn quick_battle_map_text() {
    let mut h = Harness::quick_battle();
    let start = h.map_text();
    assert_snapshot!(start);
    // The brigand that could attack the lord (0448).
    let threat = "threat (3,5) from (7,4)";
    assert_eq!(start.lines().last(), Some(threat));
    h.keys("Right");
    let moved = h.map_text();
    assert_eq!(start.lines().count(), moved.lines().count() + 1);
    assert!(!moved.contains("threat"), "{moved}");
    let changed: Vec<(&str, &str)> = start
        .lines()
        .zip(moved.lines())
        .filter(|(a, b)| a != b)
        .collect();
    assert_eq!(changed.len(), 1, "{changed:?}");
    let (was, is) = changed[0];
    assert!(was.starts_with("cursor (3,5) corners "), "{was}");
    assert!(is.starts_with("cursor (4,5) corners "), "{is}");
}

#[test]
fn back_opens_the_map_menu() {
    let mut h = Harness::quick_battle();
    // With the lord selected, back only drops the selection.
    h.keys("f Up d");
    assert_eq!(
        help(&h),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // Browsing: the map menu; back closes it.
    h.keys("d");
    assert_eq!(help(&h), "arrows choose · f confirm · d back");
    h.keys("d");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(
        help(&h),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
}

/// The text of row `y`, trimmed.
fn row(h: &Harness, y: i32) -> String {
    let buf = h.game().buffer();
    (0..trpg_ui::console::PC_COLS)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Whether some row of the screen contains `text`.
fn shows(h: &Harness, text: &str) -> bool {
    (0..trpg_ui::console::PC_ROWS).any(|y| row(h, y).contains(text))
}

/// The banner on screen, read from the battle's view: its big line, the
/// line beneath and the objective's lines; empty with no banner.
fn banner(h: &Harness) -> String {
    let Some(b) = support::battle(h).view(h.game().ctx()).banner else {
        return String::new();
    };
    let lines = b.lines.iter().map(|l| format!("{} {}", l.label, l.text));
    let mut words = vec![b.title, b.subtitle];
    words.extend(lines);
    words.join(" ")
}

/// Lets frames pass with no keys until the banner shows `text` (the
/// enemies act one by one before the player's next phase).
///
/// # Panics
///
/// If it doesn't show within `max` seconds.
fn wait_for_banner(h: &mut Harness, text: &str, max: f32) {
    let mut waited = 0.0;
    while !banner(h).contains(text) {
        assert!(waited < max, "no {text:?} after {max} s:\n{}", h.snapshot());
        h.wait(FRAME_DT);
        waited += FRAME_DT;
    }
}

/// Each player unit in turn (the one under the cursor, then the next ready
/// one) selected, kept where it stands, and told to Wait (no enemy is in
/// reach, so the menu opens on Wait, the mage's too).
fn wait_all(h: &mut Harness, units: usize) {
    for i in 0..units {
        if i > 0 {
            h.keys("s");
        }
        h.keys("f f");
        // The action menu, its unit's Info hint after (1307).
        let menu = "arrows choose · f confirm · d back · e ";
        assert!(help(h).starts_with(menu), "{}", help(h));
        h.keys("f");
    }
}

#[test]
fn a_full_turn_of_waits_ends_with_auto_end_and_starts_turn_two() {
    let mut h = Harness::quick_battle();
    // Auto-end on (off by default): a note over the map says so.
    h.keys("Shift+Space");
    // On the map's last row, over the help bar.
    let note = row(&h, trpg_ui::console::PC_ROWS - 3);
    assert!(note.starts_with("Auto-end: ON"), "{note}");
    wait_all(&mut h, 4);
    // The enemy phase's banner, then the enemies act, then the player's
    // turn 2.
    assert!(banner(&h).contains("ENEMY PHASE"), "{}", h.snapshot());
    assert!(banner(&h).contains("Turn 1"));
    h.wait(1.1);
    assert!(!banner(&h).contains("PHASE"));
    wait_for_banner(&mut h, "PLAYER PHASE", 30.0);
    assert!(banner(&h).contains("Turn 2"));
    h.wait(1.1);
    assert!(!banner(&h).contains("PHASE"));
    // Everyone is ready again, the lord selectable.
    let units = h.map_scene().unwrap().units;
    let ready = units
        .iter()
        .filter(|u| u.faction == Faction::Player && !u.acted);
    assert_eq!(ready.count(), 4);
    assert_eq!(unit(&h, 3, 5), Some(shown("Lo", false)));
    assert_eq!(
        help(&h),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
}

#[test]
fn a_full_turn_of_waits_then_space_ends_the_turn() {
    let mut h = Harness::quick_battle();
    // Auto-end is off by default (ticket 0420).
    let toggles = row(&h, trpg_ui::console::PC_ROWS - 2);
    assert!(toggles.ends_with("Shift+Space auto-end: OFF"), "{toggles}");
    wait_all(&mut h, 4);
    assert!(!banner(&h).contains("PHASE"));
    // Nobody ready: Space ends the turn without asking.
    h.keys("Space");
    assert!(banner(&h).contains("ENEMY PHASE"));
    // Confirm skips each banner.
    h.keys("f");
    assert!(!banner(&h).contains("ENEMY PHASE"));
    wait_for_banner(&mut h, "PLAYER PHASE", 30.0);
    assert!(banner(&h).contains("Turn 2"));
    h.keys("f");
    assert!(!banner(&h).contains("PHASE"));
    assert_eq!(unit(&h, 3, 5), Some(shown("Lo", false)));
}

#[test]
fn space_twice_ends_the_turn_with_units_ready() {
    let mut h = Harness::quick_battle();
    wait_all(&mut h, 1);
    h.keys("Space");
    assert!(h.battle_shows("End turn with 3 units ready?"));
    assert!(h.battle_shows("f yes / d no"));
    // No: back to the map.
    h.keys("d");
    assert!(!h.battle_shows("units ready?"));
    // Double-tap Space.
    h.keys("Space Space");
    assert!(banner(&h).contains("ENEMY PHASE"));
    h.keys("f");
    wait_for_banner(&mut h, "PLAYER PHASE", 30.0);
    h.keys("f");
    assert!(!banner(&h).contains("PHASE"));
    // Turn 2: the objective says so.
    h.keys("d Down f");
    assert!(h.battle_shows("Rout the enemy"));
    assert!(h.battle_shows("Turn 2"));
}

#[test]
fn info_and_danger_zone_keys() {
    let mut h = Harness::quick_battle();
    h.keys("e");
    assert!(h.battle_shows("Weapon ranks"));
    assert!(h.battle_shows("Test Lord"));
    h.keys("s");
    assert!(h.battle_shows("Test Mage"));
    h.keys("d");
    assert!(!h.battle_shows("Weapon ranks"));
    let toggles = |h: &Harness| crate::unpadded(&row(h, trpg_ui::console::PC_ROWS - 2));
    assert_eq!(
        toggles(&h),
        "w danger zone: OFF · Shift+Space auto-end: OFF"
    );
    h.keys("w");
    assert_eq!(toggles(&h), "w danger zone: ON · Shift+Space auto-end: OFF");
}

/// An enemy that never moves (ticket 0450): the danger zone and the range
/// shown when it is picked are only what it reaches from its tile, not
/// what it could reach after walking its Mov. The Quick Battle's raider,
/// made stationary, is the only enemy.
#[test]
fn a_stationary_enemy_threatens_only_from_its_tile() {
    use trpg_core::ai::AiBehavior;
    use trpg_core::lead::{LeadGender, LeadProfile};
    use trpg_core::{BattleState, GameMode, Unit, threat_area, threat_tiles};
    let raider = Pos::new(7, 1);
    let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let def = &content.battles["quick"];
    let lead = LeadProfile::new("Lead", LeadGender::Male);
    let campaign = trpg_content::battle_campaign(&content, def, GameMode::Classic, lead);
    let mut setup = campaign.battle_setup(def, &content.tables());
    let enemy = |u: &Unit| u.faction == Faction::Enemy;
    setup.units.retain(|u| !enemy(u) || u.pos == raider);
    for u in setup.units.iter_mut().filter(|u| enemy(u)) {
        u.ai = AiBehavior::Stationary;
    }
    let state = BattleState::new(setup).0;
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(state.clone())));
    h.dismiss_battle_start();
    let unit = state.units().iter().find(|u| enemy(u)).unwrap();
    let ranges = state.threat_ranges(unit);
    let area = |still: bool| {
        let (map, terrain, classes) = (state.map(), state.terrain(), state.classes());
        let get = if still { threat_tiles } else { threat_area };
        get(map, terrain, classes, state.units(), unit.id, &ranges).unwrap()
    };
    // What it could reach only if it walked.
    let (still, walked) = (area(true), area(false));
    let far: Vec<Pos> = state
        .map()
        .tiles
        .positions()
        .filter(|&t| walked.contains(t) && !still.contains(t))
        .collect();
    assert_ne!(far, []);
    let near = Pos::new(7, 2);
    assert!(still.contains(near));
    h.keys("w");
    for &t in &far {
        assert!(!h.tints_at(t).contains(&range::DANGER), "{t:?}");
    }
    assert!(h.tints_at(near).contains(&range::DANGER));
    // Picked, its range is the same few tiles.
    h.keys("w");
    go(&mut h, raider);
    h.keys("f");
    assert!(h.tints_at(near).contains(&range::ATTACK));
    for &t in &far {
        assert!(!h.tints_at(t).contains(&range::ATTACK), "{t:?}");
    }
}

/// The info screen, the map menu, the end-turn prompt and a banner only
/// draw glyphs the font has.
#[test]
fn new_boxes_draw_only_glyphs_in_the_font() {
    let font = trpg_content::font::load().unwrap_or_default();
    let check = |h: &Harness| {
        let snap = h.snapshot();
        let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
        for g in glyphs.chars().filter(|&c| c != '\n') {
            assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
        }
    };
    let mut h = Harness::quick_battle();
    for keys in ["e", "d d", "f", "d d", "d Down f", "d d Space", "Space"] {
        h.keys(keys);
        check(&h);
    }
    assert!(banner(&h).contains("ENEMY PHASE"));
}

#[test]
fn every_glyph_drawn_is_in_the_font() {
    let font = trpg_content::font::load().unwrap_or_default();
    let snap = Harness::quick_battle().snapshot();
    let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
    for g in glyphs.chars().filter(|&c| c != '\n') {
        assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
    }
}

/// The side panel's rows 1..9, inside the border, trimmed.
fn panel(h: &Harness) -> Vec<String> {
    let buf = h.game().buffer();
    (1..9)
        .map(|y| {
            (SIDE_PANEL.x + 1..SIDE_PANEL.x + SIDE_PANEL.w - 1)
                .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .collect()
}

/// The lord's starting tile.
const LORD: Pos = Pos::new(3, 5);

/// The label of the unit the map shows on `(x, y)`, and whether it has
/// acted; `None` for an empty tile.
fn unit(h: &Harness, x: i32, y: i32) -> Option<(String, bool)> {
    h.unit_at(Pos::new(x, y)).map(|u| (u.label, u.acted))
}

/// A unit shown with `label`, acted or not, for comparing with [`unit`].
fn shown(label: &str, acted: bool) -> (String, bool) {
    (label.to_owned(), acted)
}

#[test]
fn arrows_move_the_cursor_and_the_panel_follows() {
    let mut h = Harness::quick_battle();
    // The cursor on the lord at (3, 5).
    assert_eq!(h.cursor_tile(), Some(LORD));
    assert_eq!(panel(&h)[4], "Test Lord");
    h.keys("Right Right Right");
    assert_eq!(h.cursor_tile(), Some(Pos::new(6, 5)));
    assert_eq!(panel(&h)[0], "Plain");
    assert_eq!(panel(&h)[4], "");
    // Held: stops at the map's right edge (x = 13).
    h.hold("Right", 1.0);
    assert_eq!(h.cursor_tile(), Some(Pos::new(13, 5)));
    assert_eq!(panel(&h)[0], "Plain");
    // Two tiles left is a fort.
    h.keys("Left Left");
    assert_eq!(panel(&h)[0], "Fort");
    assert_eq!(panel(&h)[1], "DEF +2  AVO +20");
}

#[test]
fn next_unit_jumps_between_ready_units() {
    let mut h = Harness::quick_battle();
    // Reading order: archer (2, 4), lord (3, 5), mage (3, 6), knight (4, 6).
    h.keys("s");
    assert_eq!(panel(&h)[4], "Test Mage");
    h.keys("s");
    assert_eq!(panel(&h)[4], "Test Knight");
    h.keys("s");
    assert_eq!(panel(&h)[4], "Test Archer");
    h.keys("s");
    assert_eq!(panel(&h)[4], "Test Lord");
    h.keys("a");
    assert_eq!(panel(&h)[4], "Test Archer");
}

/// The key-help line, read from the battle's view.
/// The text after the battle menu's line `label` (its cost or why it
/// can't be chosen), read from the view; `None` with no such line.
fn suffix(h: &Harness, label: &str) -> Option<String> {
    let menu = h.battle_view()?.menu?.menu;
    let line = menu.items.into_iter().find(|i| match &i.label {
        trpg_ui::widgets::menu::Label::Text(t) => t == label,
        trpg_ui::widgets::menu::Label::Key { .. } => false,
    });
    line?.suffix.map(|(text, _)| text.trim().to_owned())
}

fn help(h: &Harness) -> String {
    crate::unpadded(&support::battle(h).view(h.game().ctx()).help.plain())
}

/// The lord (at (3, 5)) selected, the path steered two tiles right onto
/// the fort at (5, 5).
fn lord_path() -> Harness {
    let mut h = Harness::quick_battle();
    h.keys("f Right Right");
    h
}

/// The lord selected: blue move and red attack ranges, the path from the
/// lord's tile edge to an arrowhead on the fort, no cursor frame there,
/// a double-line panel border.
#[test]
fn selected_unit_with_ranges_and_path_snapshot() {
    let h = lord_path();
    assert_eq!(
        help(&h),
        "arrows move · f move here · d cancel · e Test Lord's info"
    );
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
}

/// The lord walked to the fort, its action menu open beside it.
#[test]
fn action_menu_snapshot() {
    let mut h = lord_path();
    h.keys("f").wait(0.5);
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
}

#[test]
fn select_move_and_wait_dims_the_unit_and_keeps_its_label_case() {
    let mut h = lord_path();
    assert_eq!(unit(&h, 3, 5), Some(shown("Lo", false)));
    h.keys("f").wait(0.5).keys("f");
    // The lord stands on the fort, x + 2, marked as acted (each map skin
    // shows that its own way: the glyph skin dims it), its label as it was.
    assert_eq!(unit(&h, 5, 5), Some(shown("Lo", true)));
    assert_eq!(unit(&h, 3, 5), None);
    assert_eq!(panel(&h)[4], "Test Lord");
    // Browsing again, on a unit that can't act.
    assert_eq!(
        help(&h),
        "arrows move · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // It is no longer selectable.
    h.keys("f");
    assert_eq!(
        help(&h),
        "arrows move · e info · s next unit · r rewind · d menu · Space end turn"
    );
}

/// Info with the lord selected opens its info (ticket 1305); Cancel goes
/// back to the selection as it was: the ranges, the path, the help bar.
#[test]
fn info_with_a_unit_selected_opens_its_info_and_cancel_returns() {
    let mut h = lord_path();
    let selected = h.snapshot_of(MAP_VIEW);
    h.keys("e");
    assert!(h.battle_shows("Weapon ranks"));
    assert!(h.battle_shows("Test Lord"));
    h.keys("d");
    assert!(!h.battle_shows("Weapon ranks"));
    assert_eq!(
        help(&h),
        "arrows move · f move here · d cancel · e Test Lord's info"
    );
    assert_eq!(h.snapshot_of(MAP_VIEW), selected);
    // On the brigand at (7, 4): its info, back to the selection (1307).
    h.keys("Right Right Up");
    assert_eq!(
        help(&h),
        "arrows move · f attack · d cancel · e Brigand's info"
    );
    h.keys("e");
    assert!(h.battle_shows("Weapon ranks"));
    assert!(h.battle_shows("Brigand"));
    assert!(!h.battle_shows("Test Lord"));
    h.keys("d");
    assert_eq!(
        help(&h),
        "arrows move · f attack · d cancel · e Brigand's info"
    );
    h.keys("Down Left Left");
    // In the action menu too, back to the menu.
    h.keys("f").wait(0.5).keys("e");
    assert!(h.battle_shows("Weapon ranks"));
    h.keys("d");
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
}

#[test]
fn cancelling_the_menu_then_the_selection_restores_the_unit() {
    let mut h = Harness::quick_battle();
    // (Select and back: the cursor's pulse restarts, which the banner's
    // time had moved on.)
    h.keys("f d");
    let before = h.snapshot();
    h.keys("f Right Right f").wait(0.5);
    assert_eq!(unit(&h, 5, 5), Some(shown("Lo", false)));
    assert_eq!(unit(&h, 3, 5), None);
    // Back to the steered path: the lord back on its tile.
    h.keys("d");
    assert_eq!(unit(&h, 3, 5), Some(shown("Lo", false)));
    assert_eq!(unit(&h, 5, 5), None);
    assert_eq!(
        help(&h),
        "arrows move · f move here · d cancel · e Test Lord's info"
    );
    // Back to browsing, the cursor on the lord (its pulse restarted, as
    // when the battle opened): the screen exactly as it was.
    h.keys("d");
    assert_eq!(h.cursor_tile(), Some(LORD));
    assert_eq!(
        help(&h),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    assert_eq!(h.snapshot(), before);
}

#[test]
fn confirm_on_an_enemy_toggles_its_range() {
    let mut h = Harness::quick_battle();
    // To the brigand at (8, 2).
    h.keys("Right Right Right Right Right Up Up Up");
    assert_eq!(panel(&h)[4], "Brigand");
    let reach = Pos::new(8, 7);
    assert_eq!(h.tints_at(reach), [] as [trpg_ui::map_view::RangeName; 0]);
    h.keys("f");
    assert_eq!(h.tints_at(reach), [range::ATTACK], "(8, 7) is in its range");
    assert!(
        help(&h).ends_with("d hide range · Space end turn"),
        "{}",
        help(&h)
    );
    h.keys("f");
    assert_eq!(h.tints_at(reach), [] as [trpg_ui::map_view::RangeName; 0]);
    h.keys("f d");
    assert_eq!(h.tints_at(reach), [] as [trpg_ui::map_view::RangeName; 0]);
    assert_eq!(h.top_screen(), "battle");
}

#[test]
fn the_lord_fights_the_near_brigand_on_turn_one() {
    let mut h = Harness::quick_battle();
    // The lord to (6, 4), beside the brigand at (7, 4).
    h.keys("f Right Right Right Up f").wait(0.5);
    // Attack: the forecast against the brigand with the equipped iron
    // sword. Two swords reach: left/right swap between them (0442).
    h.keys("f");
    assert_eq!(panel(&h)[1], "Test Lord     Brigand");
    assert_eq!(
        help(&h),
        "Left/Right swap · Up/Down target · f attack · d back"
    );
    // Attack, then Cancel skips the playback.
    h.keys("f");
    assert_eq!(help(&h), "d skip · hold f fast");
    h.keys("d");
    // The lord's EXP bar; Confirm finishes it and it closes.
    assert_eq!(help(&h), "f skip · hold f fast");
    assert!(h.battle_shows("EXP"));
    h.keys("f");
    // The lord has acted, at (6, 4).
    assert_eq!(unit(&h, 6, 4), Some(shown("Lo", true)));
    assert!(
        help(&h).ends_with("s next unit · r rewind · d menu · Space end turn"),
        "{}",
        help(&h)
    );
}

/// Moves the cursor from where the map shows it to `to` with the arrow keys.
fn go(h: &mut Harness, to: Pos) {
    let Some(at) = h.cursor_tile() else {
        panic!("no cursor on the map");
    };
    let (dx, dy) = (to.x - at.x, to.y - at.y);
    let (x, y) = (
        if dx < 0 { "Left" } else { "Right" },
        if dy < 0 { "Up" } else { "Down" },
    );
    for _ in 0..dx.abs() {
        h.keys(x);
    }
    for _ in 0..dy.abs() {
        h.keys(y);
    }
}

/// Ticket 0442, with the default keys: the lord uses a Combat Art from the
/// arts menu, and the mage casts `Fire + Overcast` from the spell list. A
/// forecast opened by pointing at the enemy has neither: Cancel, then the
/// menu.
#[test]
fn an_art_from_the_arts_menu_and_a_spell_active_from_the_spell_list() {
    use trpg_core::{ArtId, SkillId, SpellId, UnitId};

    let mut h = Harness::quick_battle();
    let state = |h: &Harness| h.battle().unwrap().state().clone();
    let (lord, mage) = (UnitId(1), UnitId(7));
    // The lord points at the brigand at (7, 4): it walks beside it and the
    // forecast opens with the iron sword, and no arts list.
    h.keys("f");
    go(&mut h, Pos::new(7, 4));
    h.keys("f").wait(0.5);
    assert_eq!(panel(&h)[1], "Test Lord     Brigand");
    assert_eq!(
        help(&h),
        "Left/Right swap · Up/Down target · f attack · d back"
    );
    assert!(!h.battle_shows("Guard Break"));
    // Cancel: the action menu, on Attack. Arts is the next line.
    h.keys("d");
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    assert!(h.battle_shows("Arts"));
    h.keys("Down f");
    // The menu's header: the sword and its uses.
    let header = h.battle_view().and_then(|v| v.menu?.header);
    let header = header.map(|h| (h.name, h.uses.map(|u| u.text)));
    assert_eq!(header, Some(("Iron Sword".into(), Some("20/20".into()))));
    assert!(h.battle_shows("Flowing Cut     −2 dur  E"));
    assert!(h.battle_shows("Guard Break     −4 dur  D"));
    // Guard Break: its forecast on the brigand, which can't counter.
    h.keys("Down f");
    assert_eq!(panel(&h)[0], "Guard Break");
    assert_eq!(panel(&h)[1], "Test Lord     Brigand");
    // The uses it spends under the sword (0480).
    assert_eq!(panel(&h)[3], "20 → 16");
    assert!(h.battle_shows("no counter"));
    assert!(!h.battle_shows("Flowing Cut"));
    // Cancel goes back to the arts menu, on Guard Break; Confirm again.
    h.keys("d");
    assert!(h.battle_shows("Flowing Cut     −2 dur  E"));
    h.keys("f f");
    assert_eq!(help(&h), "d skip · hold f fast");
    h.keys("d f");
    let after = state(&h);
    let sword = after.unit(lord).unwrap().loadout.weapon(0).unwrap();
    assert_eq!(sword.durability_left, 16);
    assert!(matches!(
        h.battle().unwrap().history().commands().last(),
        Some(trpg_core::Command::Act {
            action: trpg_core::UnitAction::Attack { art: Some(art), .. },
            ..
        }) if *art == ArtId::new("guard_break")
    ));
    // The mage at (3, 6) points at the brigand too: the forecast of Fire,
    // with nothing to pick Overcast with. Cancel: the menu, on Magic.
    go(&mut h, Pos::new(3, 6));
    h.keys("f");
    go(&mut h, Pos::new(7, 4));
    h.keys("f").wait(0.5);
    assert_eq!(panel(&h)[1], "Test Mage     Brigand");
    assert!(!h.battle_shows("Overcast"));
    h.keys("d");
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Mage's info"
    );
    // Magic: the spell list, with a line for Overcast after each attack
    // spell.
    h.keys("f");
    assert_eq!(suffix(&h, "Fire + Overcast").as_deref(), Some("+1 use"));
    assert_eq!(suffix(&h, "Frost + Overcast").as_deref(), Some("+1 use"));
    h.keys("Down f");
    assert_eq!(panel(&h)[0], "Overcast");
    assert_eq!(panel(&h)[1], "Test Mage     Brigand");
    assert_eq!(help(&h), "arrows next target · f cast · d back");
    h.keys("f");
    assert!(matches!(
        h.battle().unwrap().history().commands().last(),
        Some(trpg_core::Command::Act {
            action: trpg_core::UnitAction::Cast { active: Some(active), .. },
            ..
        }) if *active == SkillId::new("overcast")
    ));
    // The cast and Overcast's extra use.
    let uses = state(&h)
        .unit(mage)
        .unwrap()
        .spells
        .uses_left(&SpellId::new("fire"));
    assert_eq!(uses, 8);
}

#[test]
fn tips_show_when_switched_on() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.with_tips().to_quick_battle();
    // The start tip waits for the objective's and `PLAYER PHASE` banners.
    assert!(banner(&h).contains("OBJECTIVE"));
    assert!(!h.battle_shows("Your move"));
    h.keys("f");
    assert!(banner(&h).contains("PLAYER PHASE"));
    assert!(!h.battle_shows("Your move"));
    h.keys("f");
    assert!(h.battle_shows("Your move"));
    assert_eq!(help(&h), "f close · v hide Vix");
    h.keys("f");
    assert!(!h.battle_shows("Your move"));
}

/// Ticket 0455: the first battle's start tip waits for a scene on its
/// first turn, which plays over the battle once the banner is closed, and
/// shows once the scene ends. The test chapter's battle is given such a
/// scene here (a test scene of the battle triggers; its words don't
/// matter), as Chapter 1 has one, and no battle notes, so its banner
/// comes first.
#[test]
fn the_start_tip_waits_for_the_first_turn_scene() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let battle = h.ctx_mut().game.content.battles.get_mut("test");
    let battle = battle.unwrap_or_else(|| panic!("no test battle"));
    battle.triggers.push(Trigger {
        when: TriggerWhen::TurnStart {
            turn: 1,
            phase: Phase::Player,
        },
        scene: "test_turn_3".into(),
        once: true,
    });
    battle.battle_notes.clear();
    h.with_tips();
    // New Game, Classic, Not familiar, the default lead; the intro scenes
    // skipped.
    h.keys("f f f Up f");
    skip_scenes(&mut h);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert!(banner(&h).contains("OBJECTIVE"));
    h.keys("f");
    assert!(banner(&h).contains("PLAYER PHASE"));
    // Closing the banner starts the scene: no tip under it.
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "dialogue"]);
    h.wait(1.0);
    let tip = |h: &Harness| h.battle().and_then(BattleScreen::shown_tip);
    assert_eq!(tip(&h), None);
    // Cells: the scene is on top, and the battle's view isn't what shows.
    assert!(!shows(&h, "Your move"));
    skip_scenes(&mut h);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(tip(&h), Some(TipTrigger::FirstBattleStart));
    assert!(h.battle_shows("Your move"));
    assert!(h.battle_shows("Vix"));
}

/// The Quick Battle's dialogue triggers (0705): its rogue arrives on the
/// fort in turn 2's enemy phase, and turn 3 starts with a scene, once its
/// banner is closed.
#[test]
fn the_rogue_arrives_and_turn_three_opens_with_a_scene() {
    let mut h = Harness::quick_battle();
    // The fort at (12, 3), empty.
    assert_eq!(unit(&h, 12, 3), None);
    // Turn 1 ends with everyone ready; both banners skipped.
    h.keys("Space Space f");
    wait_for_banner(&mut h, "PLAYER PHASE", 30.0);
    h.keys("f");
    assert!(!banner(&h).contains("PHASE"));
    // Turn 2's enemy phase (the rogue arrives under its banner).
    h.keys("Space Space");
    assert!(banner(&h).contains("ENEMY PHASE"));
    h.keys("f");
    wait_for_banner(&mut h, "PLAYER PHASE", 30.0);
    assert!(banner(&h).contains("Turn 3"));
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    // Closing the banner plays the scene over the map.
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "dialogue"]);
    h.wait(2.0);
    // Cells: the scene's line, over the battle, isn't the battle's view.
    assert!(shows(
        &h,
        "Turn 3. A rogue has slipped into the fort to the east."
    ));
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(
        help(&h),
        "f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    assert_eq!(
        unit(&h, 12, 3).map(|(label, _)| label).as_deref(),
        Some("Ro")
    );
}

/// The music cues the run asked for, in order.
fn music(h: &Harness) -> Vec<String> {
    h.audio_requests()
        .into_iter()
        .filter_map(|r| match r {
            AudioRequest::PlayMusic { cue, .. } => Some(cue),
            _ => None,
        })
        .collect()
}

/// Plays the Quick Battle in `h` through a fight, a rewind, the enemy phase
/// and into turn 2, and checks that nothing asked for music or stopped it
/// after the battle's start.
fn nothing_changes_the_music(h: &mut Harness) {
    let cues = h.audio_requests();
    play_into_turn_two(h);
    let music = |all: Vec<AudioRequest>| -> Vec<AudioRequest> {
        all.into_iter().filter(crate::is_music).collect()
    };
    assert_eq!(music(h.audio_requests()), music(cues));
}

/// Quick Battle (`Pool("skirmish")`) plays one track from the pool, asked
/// for once at the start, and nothing in the battle (combat, rewind, the
/// enemy phase, the next turn) changes it.
#[test]
fn quick_battle_keeps_one_skirmish_track() {
    let content = trpg_content::load_embedded().unwrap();
    let pool = &content.audio.pools["skirmish"];
    let mut h = Harness::quick_battle();
    let cues = music(&h);
    assert_eq!(cues.len(), 2, "{cues:?}");
    assert_eq!(cues[0], "title");
    assert!(pool.contains(&cues[1]), "{cues:?}");
    nothing_changes_the_music(&mut h);
    assert_eq!(music(&h), cues);
}

/// A battle whose file names a cue plays it, asked for once at the start,
/// and keeps it the same way.
#[test]
fn a_battle_keeps_the_cue_its_file_names() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let quick = h.ctx_mut().game.content.battles.get_mut("quick").unwrap();
    quick.music = trpg_core::BattleMusic::Cue("battle_bright".into());
    // The track starts on the Preparations screen and stays on.
    h.keys("Down f");
    assert_eq!(music(&h), ["title", "battle_bright"]);
    h.keys("Left f f");
    assert_eq!(music(&h), ["title", "battle_bright"]);
    nothing_changes_the_music(&mut h);
    assert_eq!(music(&h), ["title", "battle_bright"]);
    // The track started once and was never stopped or started again.
    let starts = h.music_commands().iter().filter(
        |c| matches!(c, trpg_ui::audio::MusicCommand::Start { cue, .. } if cue == "battle_bright"),
    );
    assert_eq!(starts.count(), 1, "{:?}", h.music_commands());
}

/// The lord fights, the fight is rewound, the turn ends through the enemy
/// phase, and turn 2 opens.
fn play_into_turn_two(h: &mut Harness) {
    // The lord attacks the brigand in reach, and the combat plays out.
    h.keys("f Right Right Right Up f")
        .wait(0.5)
        .keys("f")
        .wait(0.5);
    h.keys("f").wait(0.5).keys("f").wait(30.0);
    // Rewind the fight (the hurt lord would fall in the enemy phase), then
    // end the turn through the enemy phase.
    h.keys("r").wait(0.5).keys("f f");
    assert_eq!(
        h.screens(),
        ["title", "game_flow", "battle"],
        "the rewind list closed"
    );
    h.keys("Space Space");
    assert!(banner(h).contains("ENEMY PHASE"), "{}", h.snapshot());
    h.keys("f");
    wait_for_banner(h, "PLAYER PHASE", 30.0);
    h.keys("f");
    assert!(!banner(h).contains("PHASE"));
    h.keys("d Down f");
    assert!(h.battle_shows("Turn 2"));
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
}

/// The move loop's menus sound like every other menu (ticket 0425).
#[test]
fn battle_menus_sound() {
    let mut h = Harness::quick_battle();
    h.clear_audio();
    // Select the lord, keep it where it stands: the action menu opens.
    h.keys("f f");
    assert_eq!(h.sounds(), ["menu_select", "menu_select"]);
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    h.clear_audio().keys("Down d d");
    assert_eq!(h.sounds(), ["menu_move", "menu_cancel", "menu_cancel"]);
    // Browsing: back opens the map menu (opening sounds as select).
    h.clear_audio().keys("d Down d");
    assert_eq!(h.sounds(), ["menu_select", "menu_move", "menu_cancel"]);
    // The info screen: opened, cycled, closed.
    h.clear_audio().keys("e Down e");
    assert_eq!(h.sounds(), ["menu_select", "menu_move", "menu_cancel"]);
    // Confirm on a unit that can't be selected (no threat to show for a
    // player unit that has acted) plays nothing: Wait with the lord first.
    h.clear_audio().keys("f f f");
    assert_eq!(h.sounds(), ["menu_select"; 3]);
    h.clear_audio().keys("f");
    assert!(h.sounds().is_empty(), "{:?}", h.sounds());
}

/// Ticket 0483: in the Quick Battle, selecting the archer, a foot unit
/// beside the test map's river at (2, 3), shows the Wading tip once.
#[test]
fn a_foot_unit_beside_a_river_shows_the_wading_tip_once() {
    let mut h = quick_battle_banner();
    h.with_tips();
    h.keys("f");
    let close = |h: &mut Harness| {
        let mut seen = Vec::new();
        for _ in 0..10 {
            h.wait(0.1);
            let Some(tip) = h.battle().and_then(BattleScreen::shown_tip) else {
                return seen;
            };
            if tip == TipTrigger::FirstWadeInReach {
                assert!(h.battle_shows("Wading"));
                assert!(h.battle_shows("Foot units can wade a river"));
            }
            seen.push(tip);
            h.keys("f");
        }
        panic!("the tips never ran out: {seen:?}");
    };
    close(&mut h);
    h.keys("Left Up");
    assert_eq!(h.cursor_tile(), Some(Pos::new(2, 4)));
    h.keys("f");
    assert!(close(&mut h).contains(&TipTrigger::FirstWadeInReach));
    h.keys("d f");
    assert!(!close(&mut h).contains(&TipTrigger::FirstWadeInReach));
}

/// Ticket 1296: a scene the battle plays over itself has its first line in
/// the last set the game keeps loaded before the line's box asks for its
/// clip (on the web a clip is fetched, and one not loaded in time is
/// skipped). The test chapter's battle is given a turn-1 scene, its line
/// voiced, as Chapter 1's `ch01_first_turn` is.
#[test]
fn a_scene_over_the_battle_has_its_first_line_kept_before_it_plays() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let battle = h.ctx_mut().game.content.battles.get_mut("test");
    let battle = battle.unwrap_or_else(|| panic!("no test battle"));
    battle.triggers.push(Trigger {
        when: TriggerWhen::TurnStart {
            turn: 1,
            phase: Phase::Player,
        },
        scene: "test_turn_3".into(),
        once: true,
    });
    battle.battle_notes.clear();
    let content = &h.game().ctx().game.content;
    let lines = content.dialogue.scenes["test_turn_3"].lines();
    let line = lines[0].id.clone();
    let manifest = format!(
        "(clips: [(line: \"{line}\", spoken: \"{}\", voice: \"v\", made_by: Recorded(actor: \"a\"))])",
        lines[0].text
    );
    h.ctx_mut().set_voice_manifest(&manifest);
    assert_eq!(h.ctx_mut().take_warnings(), [] as [String; 0]);
    // New Game, Classic, Not familiar, voices on, the default lead; the
    // intro scenes skipped; the objective's and turn 1's banners closed.
    h.keys("f f f");
    assert_eq!(h.top_screen(), "voices_question");
    h.keys("f Up f");
    skip_scenes(&mut h);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.keys("f f").wait(0.5);
    assert_eq!(h.screens(), ["title", "game_flow", "battle", "dialogue"]);
    let requests = h.audio_requests();
    let played = requests
        .iter()
        .position(|r| matches!(r, AudioRequest::PlayVoice { line: l, .. } if *l == line));
    let played = played.unwrap_or_else(|| panic!("{line} never asked for: {requests:?}"));
    let last_kept = requests[..played].iter().rev().find_map(|r| match r {
        AudioRequest::KeepVoices { lines } => Some(lines),
        _ => None,
    });
    let last_kept = last_kept.unwrap_or_else(|| panic!("nothing kept: {requests:?}"));
    assert!(
        last_kept.iter().any(|(l, _)| *l == line),
        "{line} not in {last_kept:?}"
    );
}

/// Ticket 1310: a tip whose trigger is a name no file had before shows
/// from the row added for it, with no edit to the content crate's list of
/// names (it keeps none); without the row it never shows.
#[test]
fn a_tip_with_a_new_trigger_name_shows_from_its_row() {
    use trpg_ui::screens::battle::mode::Mode;
    use trpg_ui::screens::battle::triggers::{Row, When};
    let name = TipTrigger::new("TestUnitPickedUp");
    let source = r#"(tips: [(id: "test_picked_up", trigger: TestUnitPickedUp,
        title: "Picked up", text: "A test tip.")])"#;
    let tips = trpg_content::tip::from_source("test.ron", source, None).unwrap();
    // The tips shown until none is left, then after picking the lord up.
    let close_tips = |h: &mut Harness| {
        let mut seen = Vec::new();
        for _ in 0..10 {
            h.wait(0.1);
            let Some(tip) = h.battle().and_then(BattleScreen::shown_tip) else {
                return seen;
            };
            seen.push(tip);
            h.keys("f");
        }
        panic!("the tips never ran out: {seen:?}");
    };
    for with_row in [false, true] {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.ctx_mut().game.content.tips.tips.extend(tips.tips.clone());
        h.with_tips().to_quick_battle().dismiss_battle_start();
        if with_row {
            let picked_up = |s: &BattleScreen| matches!(s.mode(), Mode::Selected(_));
            let row = Row {
                trigger: name,
                when: When::State(picked_up),
            };
            h.battle_mut().unwrap().add_trigger_row(row);
        }
        let before = close_tips(&mut h);
        assert!(!before.contains(&name), "{before:?}");
        assert_eq!(h.cursor_tile(), Some(LORD));
        h.keys("f");
        let after = close_tips(&mut h);
        assert_eq!(after.contains(&name), with_row, "{after:?}");
        assert!(after.contains(&TipTrigger::FirstUnitSelected), "{after:?}");
    }
}
