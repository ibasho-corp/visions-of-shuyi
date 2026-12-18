//! Tests of the battle screen around the move loop (ticket 0405): the
//! danger zone, the info screen, the map menu, ending the turn, auto-end,
//! and the phase and outcome banners.

use insta::assert_snapshot;
use trpg_core::{ItemId, Objective, Outcome, UnitAction, danger_zone};

use super::banner::{BannerKind, PHASE_BANNER_S};
use super::layout::{ABOVE_HELP_BAR, MAP_VIEW, snap};
use super::testing::{Stacked, battle_with, skirmish, through_ai_phases, wait};
use super::testing::{quick, render};
use super::*;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::map_view::{RangeName, range};
use crate::screen::tests::ctx;
use crate::screens::popped_with;
use crate::settings::SETTINGS_KEY;
use crate::storage::Storage;

/// One frame of `dt` seconds with `actions`; the screen's answer.
fn frame(s: &mut BattleScreen, c: &mut Ctx, actions: &[Action], dt: f32) -> String {
    format!(
        "{:?}",
        s.update(c, &FrameInput::new(actions.to_vec(), dt, vec![]))
    )
}

/// One instant frame with `actions`.
fn press(s: &mut BattleScreen, c: &mut Ctx, actions: &[Action]) -> String {
    frame(s, c, actions, 0.0)
}

/// The text of row `y`, trimmed.
fn row(buf: &GlyphBuffer, y: i32) -> String {
    (0..i32::from(ConsoleSpec::PC.cols))
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Whether some row of `buf` contains `text`.
fn shows(buf: &GlyphBuffer, text: &str) -> bool {
    (0..i32::from(ConsoleSpec::PC.rows)).any(|y| row(buf, y).contains(text))
}

// engine-friction: engine#3204, moves (game 1214 deletes it)
/// Every glyph of `buf` is in the game's font.
fn assert_in_font(buf: &GlyphBuffer) {
    let font = trpg_content::font::load().unwrap_or_default();
    for y in 0..i32::from(ConsoleSpec::PC.rows) {
        for x in 0..i32::from(ConsoleSpec::PC.cols) {
            let g = buf.get(x, y).unwrap().glyph;
            assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
        }
    }
}

/// Where the Quick Battle's player units are among its units: the lord,
/// the knight and the archer, then the mage after the enemies.
const PLAYERS: [usize; 4] = [0, 1, 2, 7];

/// Player unit `index` of the screen's battle waits where it stands.
fn wait_unit(s: &mut BattleScreen, index: usize) {
    let u = &s.state().units()[index];
    let cmd = Command::act(u.id, u.pos, UnitAction::Wait);
    s.apply(&cmd);
}

fn phase_banner(s: &BattleScreen) -> Option<(Phase, u32)> {
    match s.banner()?.kind {
        BannerKind::Phase { phase, turn } => Some((phase, turn)),
        BannerKind::Outcome(_) | BannerKind::Objective => None,
    }
}

// Danger zone.

#[test]
fn the_danger_zone_is_the_cores_danger_zone_tinted_under_the_ranges() {
    let mut c = ctx();
    let mut s = quick();
    assert_eq!(s.danger(), None);
    assert_eq!(s.scene(&c).tinted(range::DANGER), [] as [trpg_core::Pos; 0]);
    press(&mut s, &mut c, &[Action::DangerZone]);
    let state = s.state();
    let expected = danger_zone(
        state.map(),
        state.terrain(),
        state.classes(),
        state.units(),
        Faction::Player,
        |u| state.threat_ranges(u),
    )
    .unwrap();
    assert!(!expected.is_empty());
    assert_eq!(s.danger(), Some(&expected));
    // Every map tile is in the danger zone range exactly if it is in the
    // zone.
    let scene = s.scene(&c);
    let tiles = &s.state().map().tiles;
    for y in 0..i32::from(tiles.height()) {
        for x in 0..i32::from(tiles.width()) {
            let pos = Pos::new(x, y);
            assert!(scene.contains(pos), "{pos:?}");
            let want: &[RangeName] = if expected.contains(pos) {
                &[range::DANGER]
            } else {
                &[]
            };
            assert_eq!(scene.tints_at(pos), want, "{pos:?}");
        }
    }
    assert!(
        s.status(&c).plain().starts_with("w danger zone: ON"),
        "{}",
        s.status(&c).plain()
    );
    // A selected unit's ranges go over it.
    press(&mut s, &mut c, &[Action::Confirm]);
    let Mode::Selected(sel) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let both = sel.moves.iter().find(|&p| expected.contains(p)).unwrap();
    let laid = [range::DANGER, range::MOVE];
    assert_eq!(s.scene(&c).tints_at(both), laid);
    // Not in a menu.
    let mut menu = quick();
    press(&mut menu, &mut c, &[Action::Cancel, Action::DangerZone]);
    assert_eq!(menu.danger(), None);
    // The toggle works while a unit is selected, too.
    press(&mut s, &mut c, &[Action::DangerZone]);
    assert_eq!(s.danger(), None);
    assert!(s.status(&c).plain().starts_with("w danger zone: OFF"));
}

#[test]
fn the_danger_zone_follows_the_battle_and_stays_on_across_turns() {
    let mut c = ctx();
    let mut s = BattleScreen::new(skirmish(&c, 1));
    press(&mut s, &mut c, &[Action::DangerZone]);
    let before = s.danger().cloned().unwrap();
    // The lord kills the first brigand: the zone shrinks at once.
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(7, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: None,
            art: None,
        },
    ));
    assert!(s.state().unit(UnitId(4)).is_none());
    let after = s.danger().cloned().unwrap();
    assert_ne!(after, before);
    assert_eq!(after, danger_tiles(s.state()));
    // Through the next turn: still shown.
    frame(&mut s, &mut c, &[], 30.0);
    press(&mut s, &mut c, &[Action::EndTurn, Action::EndTurn]);
    through_ai_phases(&mut s, &mut c, 1.0);
    assert_eq!(s.state().turn(), 2);
    assert_eq!(s.danger(), Some(&danger_tiles(s.state())));
}

#[test]
fn a_rewind_brings_the_danger_zone_back_with_the_battle() {
    let mut c = ctx();
    let mut s = BattleScreen::new(super::testing::skirmish_charged(&c, 1, 3));
    press(&mut s, &mut c, &[Action::DangerZone]);
    let before = s.danger().cloned().unwrap();
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(7, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: None,
            art: None,
        },
    ));
    frame(&mut s, &mut c, &[], 30.0);
    assert_ne!(s.danger(), Some(&before));
    // Rewind to before the attack: the brigand, and its threat, are back.
    let mut s = Stacked::new(s);
    s.press(&mut c, &[Action::Rewind, Action::Confirm, Action::Confirm]);
    assert!(s.rewind().is_none());
    assert!(s.state().unit(UnitId(4)).is_some());
    assert_eq!(s.danger(), Some(&before));
}

/// The danger zone of the Quick Battle's three enemies.
#[test]
fn danger_zone_snapshot() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::DangerZone]);
    let buf = render(&s, &c);
    assert_snapshot!(snap(&buf, &c, MAP_VIEW));
}

// Info screen.

#[test]
fn info_opens_on_any_unit_cycles_its_faction_and_closes_on_the_last_one() {
    let mut c = ctx();
    let mut s = quick();
    let info = |s: &BattleScreen| match s.mode() {
        Mode::Info { unit, .. } => Some(unit.0),
        _ => None,
    };
    // On the lord.
    press(&mut s, &mut c, &[Action::Info]);
    assert_eq!(info(&s), Some(1));
    assert_eq!(s.help(&c), "s next unit · a previous · d close");
    // Players in reading order: archer (2, 4), lord (3, 5), mage (3, 6),
    // knight (4, 6).
    let mut visit = |a| {
        press(&mut s, &mut c, &[a]);
        info(&s)
    };
    assert_eq!(visit(Action::CursorDown), Some(8));
    assert_eq!(visit(Action::NextUnit), Some(2));
    assert_eq!(visit(Action::NextUnit), Some(3));
    assert_eq!(visit(Action::PrevUnit), Some(2));
    assert_eq!(visit(Action::CursorUp), Some(8));
    assert_eq!(visit(Action::CursorUp), Some(1));
    assert_eq!(visit(Action::CursorUp), Some(3));
    // Other keys do nothing; Cancel closes it on the archer.
    assert_eq!(visit(Action::CursorLeft), Some(3));
    assert_eq!(visit(Action::Cancel), None);
    assert_eq!(s.cursor().pos, Pos::new(2, 4));
    // An enemy: the enemies, in reading order: raider (7, 1), brigands
    // (8, 2) and (7, 4). Info closes it too.
    s.cursor.jump(Pos::new(8, 2));
    press(&mut s, &mut c, &[Action::Info, Action::NextUnit]);
    assert_eq!(info(&s), Some(5));
    press(&mut s, &mut c, &[Action::Info]);
    assert_eq!((info(&s), s.cursor().pos), (None, Pos::new(7, 4)));
    // Nothing on an empty tile.
    s.cursor.jump(Pos::new(6, 5));
    press(&mut s, &mut c, &[Action::Info]);
    assert_eq!(s.mode(), &Mode::default());
}

#[test]
fn info_shows_plain_stats_and_the_loadout() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::Info]);
    let info = s.view(&c).info.expect("the info screen");
    let lord = s.state().unit(UnitId(1)).unwrap().clone();
    assert_eq!(info.name, "Test Lord");
    // Stats are plain numbers, no class caps (0423); HP is only on the HP
    // line, so Str is the first stat.
    let stat = |i: usize| (info.stats[i].name.as_str(), info.stats[i].value);
    assert_eq!(stat(0), ("Str", lord.stats.str));
    assert_eq!(stat(1), ("Mag", lord.stats.mag));
    assert!(info.stats.iter().all(|s| s.name != "HP"));
    assert_eq!((info.hp, info.max), (lord.hp, lord.stats.hp));
    assert_eq!(info.weapons_title, "Weapons");
    assert_eq!(info.ranks_title, "Weapon ranks");
    assert_eq!(info.portrait, "portrait");
    let equipped = lord.loadout.equipped_slot().unwrap();
    let def = &lord.loadout.weapon(equipped).unwrap().def;
    let name = &s.state().items().weapon(def).unwrap().name;
    let shown = info.weapons[equipped]
        .as_ref()
        .expect("the equipped weapon");
    assert_eq!((&shown.name, shown.equipped), (name, true));
    assert_eq!(info.equipped_mark, "E");
    assert_in_font(&render(&s, &c));
}

/// The knight (armoured) wounded, its spear broken, with a ring and a
/// spell.
#[test]
fn info_screen_full_loadout_snapshot() {
    let mut c = ctx();
    let quick = quick_battle(&c.game.content).unwrap();
    let mut units = quick.units().to_vec();
    let knight = &mut units[1];
    knight.hp = knight.stats.hp / 3;
    knight.loadout.accessory = Some(ItemId::new("power_ring"));
    knight.learned.insert(trpg_core::SpellId::new("fire"));
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_with(&c, quick.map().clone(), units, rout);
    // Its spear broken (durability survives the battle's start).
    let mut units = state.units().to_vec();
    if let Some(w) = units[1].loadout.weapons[0].as_mut() {
        w.durability_left = 0;
    }
    let state = battle_with(&c, quick.map().clone(), units, rout);
    let mut s = BattleScreen::new(state);
    s.cursor.jump(Pos::new(4, 6));
    press(&mut s, &mut c, &[Action::Info]);
    let info = s.view(&c).info.expect("the info screen");
    assert_eq!(info.tags, ["Armored"]);
    let ring = ("Power Ring".to_owned(), "Str +2".to_owned());
    assert_eq!(info.accessory.item, Some(ring));
    assert!(info.spells.iter().any(|s| s.name == "Fire"));
    assert!(info.weapons[0].as_ref().is_some_and(|w| w.broken.is_some()));
    // The info screen covers the screen: all of it but the help bar (1290).
    assert_snapshot!(snap(&render(&s, &c), &c, ABOVE_HELP_BAR));
}

/// The lord's info screen.
#[test]
fn info_screen_snapshot() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::Info]);
    // The info screen covers the screen: all of it but the help bar (1290).
    assert_snapshot!(snap(&render(&s, &c), &c, ABOVE_HELP_BAR));
}

/// 1441: the Quick Battle's test mage given Water: her info screen shows
/// it under her class's tags, and the side panel after her side.
#[test]
fn an_info_screen_with_an_element_snapshot() {
    let mut c = ctx();
    let content = &c.game.content;
    let def = &content.battles[super::QUICK_BATTLE];
    let lead = c.game.lead.clone();
    let campaign = trpg_content::battle_campaign(content, def, trpg_core::GameMode::Classic, lead);
    let mut setup = campaign.battle_setup(def, &content.tables());
    for u in &mut setup.units {
        if u.character.as_ref().is_some_and(|id| id.0 == "test_mage") {
            u.element = Some(trpg_core::Element::Water);
        }
    }
    let mut s = super::BattleScreen::new(trpg_core::BattleState::new(setup).0);
    s.cursor.jump(Pos::new(3, 6));
    press(&mut s, &mut c, &[Action::Info]);
    let element = s.view(&c).info.and_then(|i| i.element);
    let words = element.map(|e| (e.element, e.label, e.name));
    let water = trpg_core::Element::Water;
    assert_eq!(words, Some((water, "Element".into(), "Water".into())));
    assert_snapshot!(snap(&render(&s, &c), &c, ABOVE_HELP_BAR));
}

/// 1303: an unnamed enemy's info screen draws the shared soldier face
/// (here a copy of a test portrait), not the placeholder label.
#[test]
fn an_unnamed_enemys_info_screen_snapshot() {
    let mut c = ctx();
    let soldier = c.game.content.portraits["test_knight"].clone();
    let id = info::UNNAMED_ENEMY_PORTRAIT;
    c.game.content.portraits.insert(id.into(), soldier);
    let mut s = quick();
    s.cursor.jump(Pos::new(8, 2));
    press(&mut s, &mut c, &[Action::Info]);
    let face = s.view(&c).info.and_then(|i| i.face);
    assert_eq!(face.map(|f| f.portrait), Some(id.to_owned()));
    let shot = snap(&render(&s, &c), &c, ABOVE_HELP_BAR);
    assert!(shot.contains("portraits/test_knight/neutral.png"), "{shot}");
    assert!(!shot.contains("portrait "), "{shot}");
    assert_snapshot!(shot);
}

// Map menu.

#[test]
fn the_map_menu_opens_from_cancel_an_empty_tile_or_the_menu_key() {
    let mut c = ctx();
    let is_menu = |s: &BattleScreen| matches!(s.mode(), Mode::MapMenu { .. });
    for (at, key) in [
        (Pos::new(3, 5), Action::Cancel),
        (Pos::new(6, 5), Action::Confirm),
        (Pos::new(3, 5), Action::Menu),
    ] {
        let mut s = quick();
        s.cursor.jump(at);
        press(&mut s, &mut c, &[key]);
        assert!(is_menu(&s), "{key:?}");
        assert_eq!(s.help(&c), "arrows choose · f confirm · d back");
        press(&mut s, &mut c, &[Action::Cancel]);
        assert_eq!(s.mode(), &Mode::default());
    }
}

/// Ticket 0243: the battle's own text follows the player's language.
#[test]
fn the_battle_is_drawn_in_the_players_language() {
    let mut c = ctx();
    let mut s = quick();
    s.cursor.jump(Pos::new(3, 5));
    press(&mut s, &mut c, &[Action::Cancel]);
    let english = render(&s, &c);
    assert!(shows(&english, "End Turn"));
    assert!(!shows(&english, "END TURN"));
    let before = s.mode().clone();
    c.lang = trpg_content::LangCode::new(trpg_content::lang::TEST).unwrap();
    let shouted = render(&s, &c);
    assert!(shows(&shouted, "UNITS"));
    assert!(shows(&shouted, "END TURN"));
    assert!(!shows(&shouted, "End Turn"));
    assert!(shows(&shouted, "RESTART BATTLE"));
    assert_eq!(s.help(&c), "ARROWS CHOOSE · f CONFIRM · d BACK");
    assert!(shows(&shouted, "ARROWS CHOOSE"));
    // The toggles are hidden while a menu is open (0445); their words
    // come from the pack too.
    assert!(!shows(&shouted, "DANGER ZONE"));
    assert!(s.status(&c).plain().contains("DANGER ZONE: OFF"));
    // Drawing changes nothing that is played.
    assert_eq!(s.mode(), &before);
}

#[test]
fn units_jumps_the_cursor_to_the_chosen_unit() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::Cancel, Action::Confirm]);
    assert!(matches!(s.mode(), Mode::UnitList { .. }), "{:?}", s.mode());
    assert!(s.view(&c).shows("Test Archer  HP 17/17  ready"));
    // Cancel: back to the menu, on Units.
    press(&mut s, &mut c, &[Action::Cancel]);
    let Mode::MapMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(menu.focus(), 0);
    // The archer, third.
    press(
        &mut s,
        &mut c,
        &[
            Action::Confirm,
            Action::CursorDown,
            Action::CursorDown,
            Action::Confirm,
        ],
    );
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(s.cursor().pos, Pos::new(2, 4));
}

#[test]
fn objective_shows_the_goal_and_the_turn() {
    let mut c = ctx();
    let mut s = quick();
    press(
        &mut s,
        &mut c,
        &[Action::Cancel, Action::CursorDown, Action::Confirm],
    );
    assert_eq!(s.mode(), &Mode::Objective);
    assert_eq!(s.help(&c), "d back");
    assert!(s.view(&c).shows("Rout the enemy"));
    assert!(s.view(&c).shows("Turn 1"));
    // Other keys do nothing; Cancel goes back to the menu, on Objective.
    press(&mut s, &mut c, &[Action::CursorDown, Action::Cancel]);
    let Mode::MapMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(menu.focus(), 1);
    // Down goes on to Guides, Options, Suspend, Restart Battle, then End
    // Turn.
    for focus in [2, 3, 4, 5] {
        press(&mut s, &mut c, &[Action::CursorDown]);
        let Mode::MapMenu { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        assert_eq!(menu.focus(), focus);
    }
    press(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    assert_eq!(s.mode(), &Mode::end_turn_prompt(4));
}

/// Ticket 0805: `Options` in the map menu opens the Options screen over
/// the battle, and the map menu stays open under it.
#[test]
fn options_opens_the_options_screen_over_the_map_menu() {
    let mut c = ctx();
    let mut s = quick();
    // The map menu: Units, Objective, Guides, Options. The key after the
    // one that opens it isn't the battle's.
    let keys = [
        Action::Cancel,
        Action::CursorDown,
        Action::CursorDown,
        Action::CursorDown,
        Action::Confirm,
        Action::CursorDown,
    ];
    c.audio.take();
    assert_eq!(press(&mut s, &mut c, &keys), "Push(options)");
    let Mode::MapMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(menu.focus(), 3);
    let last = c
        .audio
        .take()
        .pop()
        .and_then(|r| r.cue().map(str::to_owned));
    assert_eq!(last.as_deref(), Some("menu_select"));
    // Once: the battle doesn't open it again by itself.
    assert_eq!(press(&mut s, &mut c, &[]), "None");
    // It opens in the enemy phase too (and after the battle is decided).
    assert!(map_menu::MapEntry::Options.enabled(s.state()));
}

/// The map menu beside the cursor on the lord, focused on `Units`.
/// Nick (PR #141): Suspend asks before it leaves the battle.
#[test]
fn suspend_asks_first() {
    let mut c = ctx();
    let mut s = quick();
    // The map menu: Units, Objective, Guides, Options, Suspend.
    let to_suspend = [
        Action::Cancel,
        Action::CursorDown,
        Action::CursorDown,
        Action::CursorDown,
        Action::CursorDown,
        Action::Confirm,
    ];
    assert_eq!(press(&mut s, &mut c, &to_suspend), "None");
    assert_eq!(s.mode(), &Mode::suspend_prompt());
    assert_eq!(s.help(&c), "f suspend · d back");
    assert!(
        s.view(&c)
            .shows("Suspend the battle and return to the title?")
    );
    assert!(s.view(&c).shows("f yes / d no"));
    // Other keys do nothing; Cancel goes back to the menu, on Suspend.
    let back = [Action::CursorDown, Action::Info, Action::Cancel];
    assert_eq!(press(&mut s, &mut c, &back), "None");
    let Mode::MapMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(menu.focus(), 4);
    assert!(!s.view(&c).shows("Suspend the battle"));
    // Asked again and confirmed: the screen pops with itself, for the
    // flow to save.
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "None");
    let input = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    let ended = popped_with::<BattleEnd>(s.update(&mut c, &input));
    let Some(BattleEnd::Suspend(mut s)) = ended else {
        panic!("{ended:?}");
    };
    // A failed save puts the battle back, saying why.
    s.suspend_failed("no room".into());
    assert_eq!(s.toast(), Some("no room"));
    assert_eq!(press(&mut s, &mut c, &[]), "None");
}

#[test]
fn map_menu_snapshot() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::Cancel]);
    let buf = render(&s, &c);
    assert_in_font(&buf);
    assert_snapshot!(snap(&buf, &c, MAP_VIEW));
}

/// The unit list, the objective and the end-turn question, centred on
/// the map.
#[test]
fn map_menu_boxes_snapshot() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::Cancel, Action::Confirm]);
    assert_snapshot!("unit_list", snap(&render(&s, &c), &c, MAP_VIEW));
    press(
        &mut s,
        &mut c,
        &[Action::Cancel, Action::CursorDown, Action::Confirm],
    );
    assert_snapshot!("objective", snap(&render(&s, &c), &c, MAP_VIEW));
    press(
        &mut s,
        &mut c,
        &[Action::Cancel, Action::Cancel, Action::EndTurn],
    );
    assert_snapshot!("end_turn_prompt", snap(&render(&s, &c), &c, MAP_VIEW));
}

// Ending the turn.

#[test]
fn end_turn_asks_while_units_are_ready_and_space_again_ends_it() {
    let mut c = ctx();
    let mut s = quick();
    wait_unit(&mut s, 2);
    press(&mut s, &mut c, &[Action::EndTurn]);
    assert_eq!(s.mode(), &Mode::end_turn_prompt(3));
    assert!(s.view(&c).shows("End turn with 3 units ready?"));
    assert!(s.view(&c).shows("f yes / d no"));
    assert_eq!(s.help(&c), "Space yes · f yes · d no");
    // Cancel backs out; other keys wait.
    press(&mut s, &mut c, &[Action::Info, Action::Cancel]);
    assert_eq!(s.mode(), &Mode::default());
    assert_eq!(s.state().phase(), Phase::Player);
    // Double-tap Space: the enemy phase starts, with its banner.
    press(&mut s, &mut c, &[Action::EndTurn, Action::EndTurn]);
    assert_eq!(s.state().phase(), Phase::Enemy);
    assert_eq!(phase_banner(&s), Some((Phase::Enemy, 1)));
    // Confirm on the prompt works too.
    let mut s = quick();
    press(&mut s, &mut c, &[Action::EndTurn, Action::Confirm]);
    assert_eq!(s.state().phase(), Phase::Enemy);
}

#[test]
fn with_no_unit_ready_end_turn_ends_at_once() {
    let mut c = ctx();
    let mut s = quick();
    for i in PLAYERS {
        wait_unit(&mut s, i);
    }
    press(&mut s, &mut c, &[]);
    assert_eq!(s.state().phase(), Phase::Player, "auto-end is off");
    press(&mut s, &mut c, &[Action::EndTurn]);
    assert_eq!(s.state().phase(), Phase::Enemy);
    // From the map menu, too.
    let mut s = quick();
    for i in PLAYERS {
        wait_unit(&mut s, i);
    }
    press(
        &mut s,
        &mut c,
        &[Action::Cancel, Action::CursorUp, Action::Confirm],
    );
    assert_eq!(s.state().phase(), Phase::Enemy);
}

#[test]
fn auto_end_is_off_by_default_and_toggles_on() {
    let mut c = ctx();
    // Off by default (ticket 0420): the last unit's action doesn't end the
    // phase.
    let mut s = quick();
    assert!(!s.auto_end());
    assert!(s.status(&c).plain().ends_with("Shift+Space auto-end: OFF"));
    for i in PLAYERS {
        wait_unit(&mut s, i);
    }
    press(&mut s, &mut c, &[]);
    assert_eq!(s.state().phase(), Phase::Player);
    // Turned on with everyone done: nothing until the turn is ended.
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    assert_eq!(s.toast(), Some("Auto-end: ON"));
    frame(&mut s, &mut c, &[], 1.0);
    assert_eq!(s.state().phase(), Phase::Player);
    // It is the player's setting (0805): saved, and on in the next battle.
    assert!(c.settings().game.auto_end_turn);
    let saved = c.storage.read(SETTINGS_KEY).unwrap().unwrap();
    assert!(saved.contains("auto_end_turn: true"), "{saved}");
    let mut s = quick();
    press(&mut s, &mut c, &[]);
    assert!(s.auto_end());
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    assert!(!s.auto_end() && !c.settings().game.auto_end_turn);
    assert_eq!(s.toast(), Some("Auto-end: OFF"));
    // On: a message for a moment, and the last unit's action ends the
    // phase.
    let mut s = quick();
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    assert!(s.auto_end());
    assert_eq!(s.toast(), Some("Auto-end: ON"));
    let message = s.view(&c).message.map(|m| m.text);
    assert_eq!(message.as_deref(), Some("Auto-end: ON"));
    assert!(s.status(&c).plain().ends_with("auto-end: ON"));
    frame(&mut s, &mut c, &[], TOAST_S / 2.0);
    assert!(s.toast().is_some());
    frame(&mut s, &mut c, &[], TOAST_S / 2.0);
    assert_eq!(s.toast(), None);
    wait_unit(&mut s, 0);
    wait_unit(&mut s, 1);
    wait_unit(&mut s, 7);
    press(&mut s, &mut c, &[]);
    assert_eq!(s.state().phase(), Phase::Player);
    wait_unit(&mut s, 2);
    press(&mut s, &mut c, &[]);
    assert_eq!(s.state().phase(), Phase::Enemy);
    // Not while the enemy plays (0502); back off in the player's turn.
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    assert!(s.auto_end());
    through_ai_phases(&mut s, &mut c, 30.0);
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    assert!(!s.auto_end());
}

#[test]
fn auto_end_waits_for_the_combat_to_play() {
    let mut c = ctx();
    let mut state = skirmish(&c, 20);
    // Only the lord is left to act.
    wait(&mut state, 1);
    wait(&mut state, 2);
    wait(&mut state, 7);
    let mut s = BattleScreen::new(state);
    press(&mut s, &mut c, &[Action::ToggleAutoEnd]);
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(7, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: None,
            art: None,
        },
    ));
    press(&mut s, &mut c, &[]);
    assert!(matches!(s.mode(), Mode::Combat(_)));
    assert_eq!(s.state().phase(), Phase::Player);
    frame(&mut s, &mut c, &[], 30.0);
    press(&mut s, &mut c, &[]);
    assert_eq!(s.state().phase(), Phase::Enemy);
}

// Banners.

/// The Quick Battle as the flow starts it, and its start events.
fn quick_start(c: &Ctx) -> (BattleState, Vec<Event>) {
    let def = &c.game.content.battles[QUICK_BATTLE];
    let lead = LeadProfile::new(DEFAULT_NAME, LeadGender::Male);
    let campaign = battle_campaign(&c.game.content, def, GameMode::Classic, lead);
    BattleState::new(campaign.battle_setup(def, &c.game.content.tables()))
}

/// Acceptance (0481): a battle just started shows its objective's banner
/// once, before turn 1's `PLAYER PHASE`; it waits for Confirm, which does
/// nothing else.
#[test]
fn a_battle_just_started_opens_on_its_objective_until_confirmed() {
    let mut c = ctx();
    let (state, events) = quick_start(&c);
    let mut s = BattleScreen::start(state, &events);
    let objective =
        |s: &BattleScreen, c: &Ctx| s.view(c).banner.filter(|b| b.kind == BannerKind::Objective);
    let shown = objective(&s, &c).expect("the objective banner");
    assert_eq!(shown.title, "OBJECTIVE");
    assert_eq!(shown.lines[0].text, "Rout the enemy");
    assert_eq!(s.help(&c), "f continue");
    // Keys other than Confirm are ignored, and it never closes by itself.
    let before = s.cursor().pos;
    press(&mut s, &mut c, &[Action::CursorRight, Action::Cancel]);
    frame(&mut s, &mut c, &[], 60.0);
    assert!(objective(&s, &c).is_some());
    assert_eq!(s.cursor().pos, before);
    assert_eq!(s.mode(), &Mode::default());
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(objective(&s, &c), None);
    assert_eq!(phase_banner(&s), Some((Phase::Player, 1)));
    assert_eq!(s.mode(), &Mode::default());
    // Once: not again after the phase banner, nor on the next turn.
    frame(&mut s, &mut c, &[], PHASE_BANNER_S * 1.1);
    assert_eq!(s.banner(), None);
    press(&mut s, &mut c, &[Action::EndTurn, Action::EndTurn]);
    for _ in 0..200 {
        assert_eq!(objective(&s, &c), None);
        frame(&mut s, &mut c, &[], 0.5);
    }
}

/// `start` with `events`, past the objective's banner.
fn started(c: &mut Ctx, state: BattleState, events: &[Event]) -> BattleScreen {
    let mut s = BattleScreen::start(state, events);
    assert_eq!(s.banner().map(|b| b.kind), Some(BannerKind::Objective));
    press(&mut s, c, &[Action::Confirm]);
    s
}

#[test]
fn a_battle_just_started_opens_on_turn_ones_player_phase_banner() {
    let mut c = ctx();
    let (state, events) = quick_start(&c);
    // A screen on a given state (a unit test, a debug tool) has none.
    assert_eq!(BattleScreen::new(state.clone()).banner(), None);
    let mut s = started(&mut c, state.clone(), &events);
    assert_eq!(phase_banner(&s), Some((Phase::Player, 1)));
    assert!(s.view(&c).shows("PLAYER PHASE"));
    assert!(s.view(&c).shows("Turn 1"));
    // Keys other than Confirm are ignored.
    let before = s.cursor().pos;
    press(&mut s, &mut c, &[Action::CursorRight, Action::Cancel]);
    assert_eq!(s.cursor().pos, before);
    assert_eq!(s.mode(), &Mode::default());
    // It closes by itself after `PHASE_BANNER_S`.
    frame(&mut s, &mut c, &[], PHASE_BANNER_S * 0.9);
    assert_eq!(phase_banner(&s), Some((Phase::Player, 1)));
    frame(&mut s, &mut c, &[], PHASE_BANNER_S * 0.2);
    assert_eq!(s.banner(), None);
    assert!(!s.view(&c).shows("PLAYER PHASE"));
    assert_eq!((s.state().turn(), s.state().phase()), (1, Phase::Player));
    press(&mut s, &mut c, &[Action::CursorRight]);
    assert_ne!(s.cursor().pos, before);
    // Or on Confirm, which does nothing else (the cursor is on the lord:
    // a second Confirm selects it).
    let mut s = started(&mut c, state, &events);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.banner(), None);
    assert_eq!(s.mode(), &Mode::default());
    press(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::Selected(_)), "{:?}", s.mode());
}

#[test]
fn phase_banners_close_after_a_second_or_on_confirm_and_the_enemy_phase_passes() {
    let mut c = ctx();
    let mut s = quick();
    press(&mut s, &mut c, &[Action::EndTurn, Action::EndTurn]);
    assert_eq!(phase_banner(&s), Some((Phase::Enemy, 1)));
    assert_eq!(s.help(&c), "f skip");
    // Keys other than Confirm are ignored.
    let before = s.cursor().pos;
    press(&mut s, &mut c, &[Action::CursorRight, Action::Cancel]);
    assert_eq!(s.cursor().pos, before);
    assert_eq!(phase_banner(&s), Some((Phase::Enemy, 1)));
    frame(&mut s, &mut c, &[], PHASE_BANNER_S * 0.9);
    assert_eq!(phase_banner(&s), Some((Phase::Enemy, 1)));
    // Closed: the enemies act, then the player's turn 2 starts.
    frame(&mut s, &mut c, &[], PHASE_BANNER_S * 0.2);
    assert_eq!(phase_banner(&s), None);
    assert!(matches!(s.mode(), Mode::AiAction(_)), "{:?}", s.mode());
    through_ai_phases(&mut s, &mut c, 30.0);
    assert_eq!(phase_banner(&s), Some((Phase::Player, 2)));
    assert_eq!((s.state().turn(), s.state().phase()), (2, Phase::Player));
    let buf = render(&s, &c);
    assert!(s.view(&c).shows("PLAYER PHASE"));
    assert!(s.view(&c).shows("Turn 2"));
    assert_in_font(&buf);
    press(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.banner(), None);
    assert_eq!(
        s.ready_units().len(),
        s.state()
            .units()
            .iter()
            .filter(|u| u.faction == Faction::Player)
            .count()
    );
}

/// `PLAYER PHASE` on turn 2.
#[test]
fn phase_banner_snapshot() {
    let mut c = ctx();
    let mut s = quick();
    press(
        &mut s,
        &mut c,
        &[Action::EndTurn, Action::EndTurn, Action::Confirm],
    );
    through_ai_phases(&mut s, &mut c, 30.0);
    assert_eq!(phase_banner(&s), Some((Phase::Player, 2)));
    assert_snapshot!(snap(&render(&s, &c), &c, MAP_VIEW));
}

#[test]
fn victory_shows_after_the_combat_and_confirm_leaves() {
    let mut c = ctx();
    let quick = quick_battle(&c.game.content).unwrap();
    let mut units = quick.units().to_vec();
    units.retain(|u| u.id == UnitId(1) || u.id == UnitId(4));
    units[0].pos = Pos::new(7, 2);
    units[1].hp = 1;
    let rout = Objective::Rout { turn_limit: None };
    let mut s = BattleScreen::new(battle_with(&c, quick.map().clone(), units, rout));
    s.apply(&Command::act(
        UnitId(1),
        Pos::new(7, 2),
        UnitAction::Attack {
            target: UnitId(4),
            slot: 0,
            active: None,
            art: None,
        },
    ));
    assert_eq!(s.state().outcome(), Some(Outcome::Victory));
    // Not over the combat.
    assert_eq!(s.banner(), None);
    frame(&mut s, &mut c, &[], 30.0);
    let won = s.banner().map(|b| b.kind);
    assert_eq!(won, Some(BannerKind::Outcome(Outcome::Victory)));
    // It stays until confirmed.
    assert_eq!(frame(&mut s, &mut c, &[], 10.0), "None");
    assert_eq!(s.help(&c), "f continue");
    let buf = render(&s, &c);
    assert!(s.view(&c).shows("VICTORY"));
    assert_in_font(&buf);
    // Confirm pops with the battle won, for the flow.
    let input = FrameInput::new(vec![Action::Confirm], 0.0, vec![]);
    let ended = popped_with::<BattleEnd>(s.update(&mut c, &input));
    let Some(BattleEnd::Won(state, unused)) = ended else {
        panic!("{ended:?}");
    };
    assert_eq!(state.outcome(), Some(Outcome::Victory));
    assert_eq!(unused, s.history().charges_left());
}

#[test]
fn missing_the_turn_limit_is_a_defeat() {
    let mut c = ctx();
    let quick = quick_battle(&c.game.content).unwrap();
    let rout = Objective::Rout {
        turn_limit: Some(1),
    };
    let state = battle_with(&c, quick.map().clone(), quick.units().to_vec(), rout);
    let mut s = BattleScreen::new(state);
    press(
        &mut s,
        &mut c,
        &[Action::Cancel, Action::CursorDown, Action::Confirm],
    );
    assert!(s.view(&c).shows("Turn 1/1"));
    press(&mut s, &mut c, &[Action::Cancel, Action::Cancel]);
    press(&mut s, &mut c, &[Action::EndTurn, Action::EndTurn]);
    assert_eq!(phase_banner(&s), Some((Phase::Enemy, 1)));
    assert!(s.view(&c).shows("Turn 1/1"));
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "None");
    through_ai_phases(&mut s, &mut c, 30.0);
    let lost = s.banner().map(|b| b.kind);
    assert_eq!(lost, Some(BannerKind::Outcome(Outcome::Defeat)));
    assert!(s.view(&c).shows("DEFEAT"));
    // The map menu can't end a turn any more; Confirm opens Game Over
    // over the battle.
    assert!(!map_menu::MapEntry::EndTurn.enabled(s.state()));
    assert_eq!(press(&mut s, &mut c, &[Action::Confirm]), "Push(game_over)");
}
