//! Tests of getting a rider off and back on her horse from the battle
//! screen (ticket 1455): the action menu's line before and after moving,
//! the change on every `Act` the screen sends, the forecast and the side
//! panel on foot, the Toggle mount key and the map scene.

use trpg_core::{
    BattleState, CastTarget, Command, Equipped, ItemId, Objective, SkillId, SpellId, UnitId,
    WeaponInstance, WeaponKind, WeaponRank,
};

use super::art_list::action_art_command;
use super::attack::Targeting;
use super::items::{ItemTargeting, PackGroup};
use super::layout::{MAP_VIEW, snap};
use super::magic::{CastTargeting, SpellChoice};
use super::mode::{Effect, MenuEntry, Mode, Selection, entries_at, open_menu, step};
use super::mount;
use super::skills::use_command;
use super::testing::{Values as _, battle_with, p, quick_units, render};
use super::view::PanelView;
use super::{BattleScreen, testing};
use crate::FrameInput;
use crate::harness::Harness;
use crate::input::{Action, Chord, Key, RIGHT_HANDED};
use crate::screen::tests::ctx;
use crate::screen::{Ctx, Screen};
use crate::widgets::menu::Menu;
use insta::assert_snapshot;

/// The Quick Battle's lord, made a Rider (Mov 7) at (3, 5).
const RIDER: UnitId = UnitId(1);

/// The knight, a foot soldier.
const KNIGHT: UnitId = UnitId(2);

/// A brigand made a Guard, with an Iron Spear (effective on a mounted
/// unit), at (8, 7).
const SPEARMAN: UnitId = UnitId(5);

/// Where the rider attacks the spearman from: 6 tiles of plain from her
/// tile, in reach mounted (Mov 7), not on foot (Mov 5).
const FAR: trpg_core::Pos = p(8, 6);

/// The Quick Battle with the lord a Rider (on foot if `on_foot`, free to
/// get back on), the second brigand a Guard holding an Iron Spear at
/// (8, 7), the frost elemental out of the way.
fn riders(c: &Ctx, on_foot: bool) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[0].class = trpg_core::ClassId("rider".to_owned());
    units[0].stats.mov = 7;
    let spearman = &mut units[4];
    spearman.class = trpg_core::ClassId("guard".to_owned());
    spearman.pos = p(8, 7);
    spearman
        .weapon_ranks
        .insert(WeaponKind::Spear, WeaponRank::D);
    spearman.loadout.weapons[0] = Some(WeaponInstance {
        def: ItemId::new("iron_spear"),
        durability_left: 20,
    });
    units[6].pos = p(13, 7);
    // Every battle starts mounted.
    let state = battle_with(c, map, units, Objective::Rout { turn_limit: None });
    if on_foot {
        state.with_mount(RIDER, true)
    } else {
        state
    }
}

/// `unit` selected in `state`, its path to `dest`.
fn moved(state: &BattleState, unit: UnitId, dest: trpg_core::Pos) -> Selection {
    let mut sel = Selection::new(state, unit).expect("selectable");
    sel.path = sel.reach.path_to(dest).expect("in reach");
    sel
}

/// The rider's selection at `FAR` with getting off remembered there.
fn off_at_far(state: &BattleState) -> Selection {
    let mut sel = moved(state, RIDER, FAR);
    sel.remember_mount(state, true);
    sel
}

/// The entries of the action menu `mode` shows.
fn entries(mode: &Mode) -> Vec<MenuEntry> {
    match mode {
        Mode::ActionMenu { menu, .. } => menu.values(),
        other => panic!("not the action menu: {other:?}"),
    }
}

/// The selection of `mode`.
fn sel_of(mode: &Mode) -> &Selection {
    mode.selection().expect("a selection")
}

#[test]
fn the_menu_offers_dismount_to_a_ready_rider_before_and_after_moving() {
    let c = ctx();
    let s = riders(&c, false);
    let here = Selection::new(&s, RIDER).unwrap();
    // Before moving (its own tile) and after moving: Dismount, after the
    // tile actions and before Item, Equip and Wait.
    for sel in [here, moved(&s, RIDER, FAR)] {
        let entries = entries_at(&s, &sel);
        let at = |entry| entries.iter().position(|&e| e == entry).unwrap();
        assert!(
            at(MenuEntry::Attack) < at(MenuEntry::Dismount),
            "{entries:?}"
        );
        assert!(at(MenuEntry::Dismount) < at(MenuEntry::Item), "{entries:?}");
        assert!(!entries.contains(&MenuEntry::Mount));
    }
    // On foot: Mount instead.
    let foot = riders(&c, true);
    let entries = entries_at(&foot, &Selection::new(&foot, RIDER).unwrap());
    assert!(entries.contains(&MenuEntry::Mount) && !entries.contains(&MenuEntry::Dismount));
}

#[test]
fn no_line_for_a_foot_soldier_an_enemy_or_a_rider_that_changed_this_turn() {
    let c = ctx();
    let s = riders(&c, false);
    let none = |state: &BattleState, sel: &Selection| {
        let entries = entries_at(state, sel);
        !entries.contains(&MenuEntry::Dismount) && !entries.contains(&MenuEntry::Mount)
    };
    assert!(none(&s, &Selection::new(&s, KNIGHT).unwrap()));
    // An enemy rider (the spearman made one): enemies never get off.
    let mut units = riders(&c, false).units().to_vec();
    units[4].class = trpg_core::ClassId("rider".to_owned());
    let (map, _) = quick_units(&c);
    let enemy = battle_with(&c, map, units, Objective::Rout { turn_limit: None });
    assert!(none(&enemy, &Selection::new(&enemy, SPEARMAN).unwrap()));
    // Changed before moving: not again this turn, here or after moving.
    let mut changed = s.clone();
    let off = Command::SetMount {
        unit: RIDER,
        on_foot: true,
    };
    changed.apply(&off).unwrap();
    assert!(none(&changed, &Selection::new(&changed, RIDER).unwrap()));
    assert!(none(&changed, &moved(&changed, RIDER, p(6, 6))));
    // Remembered after moving: the line is gone from the menu.
    assert!(none(&s, &off_at_far(&s)));
}

#[test]
fn before_moving_dismount_sends_set_mount_and_the_range_is_a_foot_soldiers() {
    let c = ctx();
    let s = riders(&c, false);
    let sel = Selection::new(&s, RIDER).unwrap();
    let menu = open_menu(sel, &s);
    let (mode, effect) = choose(menu, MenuEntry::Dismount, &s);
    assert_eq!(mode, Mode::default());
    let off = Command::SetMount {
        unit: RIDER,
        on_foot: true,
    };
    assert_eq!(effect, Effect::Reselect(off.clone(), RIDER));
    // Through the screen: the unit selected again with the range on foot.
    let mut c = ctx();
    let mut screen = BattleScreen::new(riders(&c, false));
    let mounted = Selection::new(screen.state(), RIDER).unwrap();
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::Confirm]);
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    assert_eq!(screen.history().commands().last(), Some(&off));
    let Mode::Selected(sel) = screen.mode() else {
        panic!("{:?}", screen.mode());
    };
    let on_foot = s.with_mount(RIDER, true);
    let foot = Selection::new(&on_foot, RIDER).unwrap();
    assert_eq!(sel.moves, foot.moves);
    // Mov 5: two tiles less than mounted, so `FAR` is out of reach.
    assert!(!sel.reach.is_stoppable(FAR) && mounted.reach.is_stoppable(FAR));
    assert!(screen.state().unit(RIDER).unwrap().mount.on_foot);
}

#[test]
fn after_moving_dismount_is_remembered_and_the_attack_sends_it() {
    let mut c = ctx();
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    walk_to(&mut screen, &mut c, FAR);
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    // The menu stays open, without the line; nothing is sent yet.
    assert_eq!(screen.history().len(), 0);
    let entries = entries(screen.mode());
    assert!(entries.contains(&MenuEntry::Attack) && !entries.contains(&MenuEntry::Dismount));
    assert_eq!(sel_of(screen.mode()).mount_flag(), Some(true));
    // The forecast reads her on foot: the spear isn't effective, and the
    // numbers are those of the battle with her on foot (Spd +2).
    pick(&mut screen, &mut c, MenuEntry::Attack);
    let Mode::Targeting(t) = screen.mode() else {
        panic!("{:?}", screen.mode());
    };
    assert_eq!(t.target(), SPEARMAN);
    let state = screen.state();
    let on_foot = state.with_mount(RIDER, true);
    let planned = state.plan_move(RIDER, FAR).unwrap();
    let action = t.technique.action(SPEARMAN, &t.with);
    let expected = on_foot.preview_attack_after(&planned, &action).unwrap();
    assert_eq!(t.preview, expected);
    let riding = state.preview_attack(RIDER, FAR, &action).unwrap();
    assert_ne!(t.preview.forecast, riding.forecast, "Spd and tags on foot");
    let forecast = screen.view(&c).forecast.expect("a forecast");
    assert!(forecast.strikes.iter().all(|s| !s.effective), "no `!`");
    assert!(forecast.notes.iter().all(|n| !n.contains("Mounted")));
    // Confirm: one `Act` with the change.
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    let sent = screen.history().commands().to_vec();
    assert_eq!(sent, [Command::act(RIDER, FAR, action).mount(Some(true))]);
}

#[test]
fn a_mounted_riders_forecast_shows_the_spear_effective() {
    // The same attack, mounted: the `!` the change takes away.
    let mut c = ctx();
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    walk_to(&mut screen, &mut c, FAR);
    pick(&mut screen, &mut c, MenuEntry::Attack);
    let forecast = screen.view(&c).forecast.expect("a forecast");
    assert!(forecast.strikes.iter().any(|s| s.effective));
}

#[test]
fn cancelling_the_menu_drops_the_change_and_a_list_keeps_it() {
    let c = ctx();
    let s = riders(&c, false);
    let menu = open_menu(off_at_far(&s), &s);
    // Back from Attack's forecast: the change stays.
    let (forecast, _) = choose(menu.clone(), MenuEntry::Attack, &s);
    let (back, _) = step(forecast, Action::Cancel, FAR, &s);
    assert_eq!(sel_of(&back).mount_flag(), Some(true));
    assert!(!entries(&back).contains(&MenuEntry::Dismount));
    // Cancel in the menu: back to steering the path, mounted.
    let (steering, _) = step(menu, Action::Cancel, FAR, &s);
    assert!(matches!(steering, Mode::Selected(_)));
    assert_eq!(sel_of(&steering).mount_flag(), None);
}

#[test]
fn every_act_the_screen_sends_for_the_unit_carries_the_change() {
    let c = ctx();
    let s = riders(&c, false);
    let sel = off_at_far(&s);
    let carries = |cmd: Command| match cmd {
        Command::Act { unit, mount, .. } => unit == RIDER && mount == Some(true),
        other => panic!("not an Act: {other:?}"),
    };
    // Wait, from the menu.
    let (_, effect) = choose(open_menu(sel.clone(), &s), MenuEntry::Wait, &s);
    let Effect::Apply(wait) = effect else {
        panic!("{effect:?}");
    };
    assert!(carries(wait));
    // An attack.
    let weapons = super::attack::weapon_choices(&s, &sel);
    let attack = Targeting::attack(&s, sel.clone(), &weapons).unwrap();
    assert!(carries(attack.command()));
    // An action art (Overwatch), a skill, an item, a spell.
    let overwatch = trpg_core::ArtId::new("overwatch");
    assert!(carries(action_art_command(&sel, &overwatch, 0)));
    assert!(carries(use_command(
        &sel,
        &SkillId::new("lance_rush"),
        None
    )));
    let potion = PackGroup {
        item: ItemId::new("potion"),
        index: 0,
        count: 1,
        targets: vec![RIDER],
    };
    let item = ItemTargeting::new(sel.clone(), Menu::new(vec![]), potion).unwrap();
    assert!(carries(item.command()));
    let heal = SpellChoice {
        spell: SpellId::new("heal"),
        active: None,
        targets: vec![CastTarget::Unit(KNIGHT)],
        blocked: None,
    };
    let cast = CastTargeting::new(&s, sel.clone(), Menu::new(vec![]), heal).unwrap();
    assert!(carries(cast.command()));
    // The shop's visit (its `Act` is sent when the shop closes).
    let shop = super::shop::ShopVisit {
        unit: RIDER,
        dest: FAR,
        txns: vec![trpg_core::ShopTxn::Buy {
            item: ItemId::new("potion"),
        }],
        mount: sel.mount_flag(),
    };
    assert!(carries(shop.command().unwrap()));
}

#[test]
fn the_change_stays_after_equipping() {
    let mut c = ctx();
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    walk_to(&mut screen, &mut c, FAR);
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    let Mode::ActionMenu { sel, .. } = screen.mode().clone() else {
        panic!("{:?}", screen.mode());
    };
    // Equip is free: the menu comes back with the change remembered.
    let cmd = super::items::equip_command(RIDER, Equipped::Weapon(0));
    screen.apply_stay(&cmd, sel);
    assert_eq!(sel_of(screen.mode()).mount_flag(), Some(true));
}

#[test]
fn the_side_panel_and_the_map_show_her_on_foot() {
    let mut c = ctx();
    let mut screen = BattleScreen::new(riders(&c, false));
    let (mov, spd) = panel_mov_spd(&screen.view(&c).panel.unwrap());
    let unit = |s: &BattleScreen, c: &Ctx| {
        let scene = s.scene(c);
        scene.units.into_iter().find(|u| u.id == RIDER).unwrap()
    };
    assert!(!unit(&screen, &c).is_on_foot());
    // Off before moving: Mov 2 less and Spd 2 more, on foot on the map.
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::Confirm]);
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    assert_eq!(
        panel_mov_spd(&screen.view(&c).panel.unwrap()),
        (mov - 2, spd + 2)
    );
    assert!(unit(&screen, &c).is_on_foot());
    // Remembered after moving: the same while the menu is open, then
    // mounted again once the menu is cancelled.
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    walk_to(&mut screen, &mut c, FAR);
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    assert!(unit(&screen, &c).is_on_foot());
    assert_eq!(
        panel_mov_spd(&screen.view(&c).panel.unwrap()),
        (mov - 2, spd + 2)
    );
    // The info screen over the menu shows her on foot too.
    testing::step(&mut screen, &mut c, &[Action::Info]);
    let info = screen.view(&c).info.expect("the info screen");
    let shown = format!("{info:?}");
    assert!(matches!(screen.mode(), Mode::Info { .. }), "{shown}");
    let acting = screen.acting().unit(RIDER).unwrap().mount_stats();
    assert_eq!((acting.mov, acting.spd), (mov - 2, spd + 2));
    testing::step(&mut screen, &mut c, &[Action::Info]);
    testing::step(&mut screen, &mut c, &[Action::Cancel]);
    assert!(!unit(&screen, &c).is_on_foot());
}

#[test]
fn the_toggle_key_does_what_the_line_does_and_nothing_where_it_isnt_offered() {
    let c = ctx();
    let s = riders(&c, false);
    // Selected, the path steered away: a change before moving.
    let selected = Mode::Selected(moved(&s, RIDER, p(5, 6)));
    let (_, effect) = step(selected, Action::ToggleMount, p(5, 6), &s);
    let off = Command::SetMount {
        unit: RIDER,
        on_foot: true,
    };
    assert_eq!(effect, Effect::Reselect(off, RIDER));
    // In the menu after moving: remembered, as the line.
    let menu = open_menu(moved(&s, RIDER, FAR), &s);
    let (mode, effect) = step(menu, Action::ToggleMount, FAR, &s);
    assert_eq!(effect, Effect::None);
    assert_eq!(sel_of(&mode).mount_flag(), Some(true));
    // Again: not offered once remembered; a foot soldier, browsing: nothing.
    let (again, effect) = step(mode.clone(), Action::ToggleMount, FAR, &s);
    assert_eq!((again, effect), (mode, Effect::None));
    let knight = Mode::Selected(Selection::new(&s, KNIGHT).unwrap());
    let (same, effect) = step(knight.clone(), Action::ToggleMount, p(4, 6), &s);
    assert_eq!((same, effect), (knight, Effect::None));
    let idle = Mode::default();
    assert_eq!(
        step(idle.clone(), Action::ToggleMount, p(3, 5), &s),
        (idle, Effect::None)
    );
    assert_eq!(mount::toggled(&Mode::default(), &s), None);
}

#[test]
fn the_toggle_key_gets_a_rider_on_foot_back_on_and_leaves_a_foot_soldier() {
    let c = ctx();
    let foot = riders(&c, true);
    // Selected, on foot: back on before moving.
    let selected = Mode::Selected(Selection::new(&foot, RIDER).unwrap());
    assert_eq!(mount::toggled(&selected, &foot), Some(false));
    let (_, effect) = step(selected, Action::ToggleMount, p(3, 5), &foot);
    let on = Command::SetMount {
        unit: RIDER,
        on_foot: false,
    };
    assert_eq!(effect, Effect::Reselect(on, RIDER));
    // In the menu after moving: back on, remembered.
    let menu = open_menu(moved(&foot, RIDER, p(6, 6)), &foot);
    assert_eq!(mount::toggled(&menu, &foot), Some(false));
    let (mode, _) = step(menu, Action::ToggleMount, p(6, 6), &foot);
    assert_eq!(sel_of(&mode).mount_flag(), Some(false));
    // A foot soldier's menu: nothing to change.
    let s = riders(&c, false);
    let knight = open_menu(Selection::new(&s, KNIGHT).unwrap(), &s);
    assert_eq!(mount::toggled(&knight, &s), None);
    let (mode, _) = step(knight, Action::ToggleMount, p(4, 6), &s);
    assert_eq!(sel_of(&mode).mount_flag(), None);
}

#[test]
fn bound_to_a_key_it_gets_her_off_and_the_help_line_says_so() {
    let c = ctx();
    let mut h = Harness::with_screen(Box::new(BattleScreen::new(riders(&c, false))));
    // No key by default: no hint.
    h.keys("f");
    assert!(!help(&h).contains("dismount"), "{}", help(&h));
    let mut keys = h.ctx_mut().layout_bindings(RIGHT_HANDED);
    keys.bind(Action::ToggleMount, 0, Chord::plain(Key::M))
        .unwrap();
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    assert!(help(&h).contains("m dismount"), "{}", help(&h));
    h.keys("m");
    let battle = h.battle().unwrap();
    assert!(battle.state().unit(RIDER).unwrap().mount.on_foot);
    assert!(matches!(battle.mode(), Mode::Selected(_)));
    // Changed this turn: the key does nothing more, and has no hint.
    assert!(!help(&h).contains("mount"), "{}", help(&h));
}

#[test]
fn the_action_menu_with_the_line_before_and_after_moving() {
    let mut c = ctx();
    let shown = |s: &BattleScreen, c: &Ctx| snap(&render(s, c), c, MAP_VIEW);
    // Before moving, mounted: Dismount.
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_snapshot!("dismount_before_moving", shown(&screen, &c));
    // After moving next to the spearman: Dismount; chosen, the line goes.
    let mut screen = BattleScreen::new(riders(&c, false));
    testing::step(&mut screen, &mut c, &[Action::Confirm]);
    walk_to(&mut screen, &mut c, FAR);
    assert_snapshot!("dismount_after_moving", shown(&screen, &c));
    pick(&mut screen, &mut c, MenuEntry::Dismount);
    assert_snapshot!("after_moving_dismounted", shown(&screen, &c));
    // On foot: Mount.
    let mut screen = BattleScreen::new(riders(&c, true));
    testing::step(&mut screen, &mut c, &[Action::Confirm, Action::Confirm]);
    assert_snapshot!("mount_on_foot", shown(&screen, &c));
}

/// The help line on `h`.
fn help(h: &Harness) -> String {
    let battle = h.battle().expect("a battle");
    battle.view(h.game().ctx()).help.plain()
}

/// The Mov and Spd the side panel shows.
fn panel_mov_spd(panel: &PanelView) -> (i32, i32) {
    let unit = panel.unit.as_ref().expect("a unit");
    let stat = |name: &str| {
        let cell = unit.stats.iter().find(|c| c.name == name).expect(name);
        cell.value.parse::<i32>().unwrap()
    };
    (stat("Mov"), stat("Spd"))
}

/// `entry` chosen in the action menu `menu`.
fn choose(menu: Mode, entry: MenuEntry, state: &BattleState) -> (Mode, Effect) {
    let mut mode = menu;
    let at = entries(&mode)
        .iter()
        .position(|&e| e == entry)
        .expect("offered");
    if let Mode::ActionMenu { menu, .. } = &mut mode {
        *menu = menu.clone().focused(at);
    }
    let dest = sel_of(&mode).dest();
    step(mode, Action::Confirm, dest, state)
}

/// `entry` chosen in the screen's action menu, with the cursor keys (down
/// until it has the focus: the menu skips disabled entries).
fn pick(screen: &mut BattleScreen, c: &mut Ctx, entry: MenuEntry) {
    let focused = |s: &BattleScreen| match s.mode() {
        Mode::ActionMenu { menu, .. } => menu.values()[menu.focus()],
        other => panic!("{other:?}"),
    };
    assert!(entries(screen.mode()).contains(&entry), "{entry:?} offered");
    for _ in 0..entries(screen.mode()).len() {
        if focused(screen) == entry {
            break;
        }
        testing::step(screen, c, &[Action::CursorDown]);
    }
    assert_eq!(focused(screen), entry);
    testing::step(screen, c, &[Action::Confirm]);
}

/// The selected unit walked to `dest` (from its own tile), its action menu
/// open.
fn walk_to(screen: &mut BattleScreen, c: &mut Ctx, dest: trpg_core::Pos) {
    let from = screen.cursor().pos;
    let (dx, dy) = (dest.x - from.x, dest.y - from.y);
    let x = if dx > 0 {
        Action::CursorRight
    } else {
        Action::CursorLeft
    };
    let y = if dy > 0 {
        Action::CursorDown
    } else {
        Action::CursorUp
    };
    for _ in 0..dy.abs() {
        testing::step(screen, c, &[y]);
    }
    for _ in 0..dx.abs() {
        testing::step(screen, c, &[x]);
    }
    testing::step(screen, c, &[Action::Confirm]);
    screen.update(c, &FrameInput::new(vec![], 10.0, vec![]));
    assert!(
        matches!(screen.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        screen.mode()
    );
}
