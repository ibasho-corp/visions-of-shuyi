//! Tests of the `Item` and `Equip` menus (ticket 0407): the pack list, item
//! targeting and the heal it does, the heal popup, the equip list, and that
//! cancelling at each level leaves the battle unchanged.

use crate::screens::battle::testing::{Lines as _, Values as _};
use insta::assert_snapshot;
use trpg_core::{BattlePack, BattleState, Equipped, ItemId, Objective, Pos, StatValue, UnitId};

use super::items::{ItemTargeting, item_targets, pack_groups};
use super::layout::{HELP_BAR, MAP_VIEW, snap};
use super::mode::{MenuEntry, Mode};
use super::testing::{SMALL_ORIGIN, p, render, step};
use super::testing::{battle_packed, quick_units};
use super::{BattleScreen, HealPopup, PopupKind, TIMINGS};
use crate::FrameInput;
use crate::color::UiColor;
use crate::console::{ConsoleSizes, ConsoleSpec};
use crate::glyph_buffer::GlyphBuffer;
use crate::input::Action;
use crate::map_view::range;
use crate::screen::tests::ctx;
use crate::screen::{Ctx, Screen};
use crate::words::Words;

/// The Quick Battle with the lord (unit 1, at (3, 5)) and the knight (unit
/// 2, moved to (4, 5), beside it) `lord_hurt` and `knight_hurt` HP below
/// full, and a pack of `pack` (three potions and an elixir, or as given).
fn hurt_pair(c: &Ctx, lord_hurt: StatValue, knight_hurt: StatValue, pack: &[&str]) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[1].pos = p(4, 5);
    units[0].hp = units[0].stats.hp - lord_hurt;
    units[1].hp = units[1].stats.hp - knight_hurt;
    let items = pack.iter().map(|id| ItemId::new(id)).collect();
    let pack = BattlePack::bring(items, 6).expect("fits");
    let rout = Objective::Rout { turn_limit: None };
    battle_packed(c, map, units, rout, 0, pack)
}

fn wait(s: &mut BattleScreen, c: &mut Ctx, seconds: f32) {
    s.update(c, &FrameInput::new(vec![], seconds, vec![]));
}

/// The lord's action menu, opened without moving.
fn lord_menu(c: &mut Ctx, state: BattleState) -> BattleScreen {
    let mut s = BattleScreen::new(state);
    step(&mut s, c, &[Action::Confirm, Action::Confirm]);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    s
}

/// Focus is on `Wait`; `ups` steps up to the entry wanted.
const ITEM: [Action; 3] = [Action::CursorUp, Action::CursorUp, Action::Confirm];
const EQUIP: [Action; 2] = [Action::CursorUp, Action::Confirm];

fn text(buf: &GlyphBuffer, x: i32, y: i32, w: i32) -> String {
    (x..x + w)
        .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
        .collect::<String>()
        .trim_end()
        .to_owned()
}

#[test]
fn item_is_enabled_only_with_a_usable_item_and_someone_hurt() {
    let mut c = ctx();
    let enabled = |s: &BattleScreen| {
        let Mode::ActionMenu { menu, .. } = s.mode() else {
            panic!("{:?}", s.mode());
        };
        let entries = menu.values();
        let i = entries.iter().position(|&e| e == MenuEntry::Item).unwrap();
        menu.items()[i].enabled
    };
    // Someone hurt beside the lord, potions in the pack.
    let s = {
        let st = hurt_pair(&c, 0, 4, &["potion"]);
        lord_menu(&mut c, st)
    };
    assert!(enabled(&s));
    // Nobody hurt: nothing to heal.
    let s = {
        let st = hurt_pair(&c, 0, 0, &["potion"]);
        lord_menu(&mut c, st)
    };
    assert!(!enabled(&s));
    // Hurt, but an empty pack.
    let s = {
        let st = hurt_pair(&c, 3, 4, &[]);
        lord_menu(&mut c, st)
    };
    assert!(!enabled(&s));
    // The lord itself hurt is enough.
    let s = {
        let st = hurt_pair(&c, 3, 0, &["potion"]);
        lord_menu(&mut c, st)
    };
    assert!(enabled(&s));
}

#[test]
fn the_pack_groups_by_item_and_targets_are_self_then_adjacent_allies_in_order() {
    let c = ctx();
    let state = hurt_pair(&c, 3, 4, &["potion", "elixir", "potion", "potion"]);
    let groups = pack_groups(&state, UnitId(1), p(3, 5));
    let shown: Vec<_> = groups
        .iter()
        .map(|g| (g.item.0.as_str(), g.index, g.count))
        .collect();
    assert_eq!(shown, [("potion", 0, 3), ("elixir", 1, 1)]);
    // The lord at (3, 5) and the knight at (4, 5): one row, left first.
    assert_eq!(
        item_targets(&state, UnitId(1), p(3, 5)),
        [UnitId(1), UnitId(2)]
    );
    // Moved a tile: the knight is no longer beside it.
    assert_eq!(item_targets(&state, UnitId(1), p(3, 4)), [UnitId(1)]);
    // Enemies never.
    assert!(item_targets(&state, UnitId(4), p(8, 2)).len() <= 1);
}

#[test]
fn select_move_item_potion_ally_heals_the_ally_and_ends_the_action() {
    let mut c = ctx();
    let state = hurt_pair(&c, 0, 25, &["potion", "potion", "potion"]);
    let max = state.unit(UnitId(2)).unwrap().stats.hp;
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &ITEM);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.groups().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    step(&mut s, &mut c, &[Action::Confirm]);
    let Mode::ItemTarget(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    // Only the knight is hurt: it is the one target, under the cursor.
    assert_eq!(t.target(), UnitId(2));
    assert_eq!(s.cursor().pos, p(4, 5));
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.mode(), &Mode::default());
    let state = s.state();
    assert_eq!(state.unit(UnitId(2)).unwrap().hp, max - 5);
    assert!(state.unit(UnitId(1)).unwrap().acted);
    assert!(!state.unit(UnitId(2)).unwrap().acted);
    assert_eq!(state.pack().items.len(), 2);
    // The popup floats over the knight, then goes.
    assert_eq!(
        s.popups(),
        [HealPopup {
            pos: p(4, 5),
            amount: 20,
            kind: PopupKind::Heal,
            t: 0.0
        }]
    );
    wait(&mut s, &mut c, TIMINGS.heal_popup + 0.1);
    assert_eq!(s.popups(), []);
}

#[test]
fn an_item_can_be_used_on_oneself_and_targets_cycle_both_ways() {
    let mut c = ctx();
    let mut s = {
        let st = hurt_pair(&c, 4, 6, &["potion"]);
        lord_menu(&mut c, st)
    };
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm]);
    let target = |s: &BattleScreen| match s.mode() {
        Mode::ItemTarget(t) => t.target(),
        m => panic!("{m:?}"),
    };
    // Starts on the user; both cycle keys wrap.
    assert_eq!(target(&s), UnitId(1));
    step(&mut s, &mut c, &[Action::CursorRight]);
    assert_eq!((target(&s), s.cursor().pos), (UnitId(2), p(4, 5)));
    step(&mut s, &mut c, &[Action::NextUnit]);
    assert_eq!(target(&s), UnitId(1));
    step(&mut s, &mut c, &[Action::PrevUnit]);
    assert_eq!(target(&s), UnitId(2));
    step(&mut s, &mut c, &[Action::CursorLeft]);
    assert_eq!((target(&s), s.cursor().pos), (UnitId(1), p(3, 5)));
    let max = s.state().unit(UnitId(1)).unwrap().stats.hp;
    step(&mut s, &mut c, &[Action::Confirm]);
    assert_eq!(s.state().unit(UnitId(1)).unwrap().hp, max);
    assert_eq!(s.state().pack().items, [] as [trpg_core::ItemId; 0]);
}

#[test]
fn the_preview_line_shows_hp_before_and_after_capped_at_max() {
    let c = ctx();
    let state = hurt_pair(&c, 4, 25, &["potion", "elixir"]);
    let (lord, knight) = (
        state.unit(UnitId(1)).unwrap(),
        state.unit(UnitId(2)).unwrap(),
    );
    let (sel, groups) = {
        let sel = super::mode::Selection::new(&state, UnitId(1)).unwrap();
        let groups = pack_groups(&state, UnitId(1), p(3, 5));
        (sel, groups)
    };
    let menu = super::items::pack_menu(&state, Words::ENGLISH, &groups);
    let mut t = ItemTargeting::new(sel.clone(), menu.clone(), groups[0].clone()).unwrap();
    // The potion on the lord, 4 down: only 4 restored.
    let line = t.preview(&state, Words::ENGLISH);
    assert_eq!(
        line,
        format!(
            "Potion on {}: HP {} → {}",
            lord.name, lord.hp, lord.stats.hp
        )
    );
    t.cycle(true);
    assert_eq!(
        t.preview(&state, Words::ENGLISH),
        format!(
            "Potion on {}: HP {} → {}",
            knight.name,
            knight.hp,
            knight.hp + 20
        )
    );
    // The elixir restores all.
    let elixir = ItemTargeting::new(sel, menu, groups[1].clone()).unwrap();
    assert!(
        elixir
            .preview(&state, Words::ENGLISH)
            .starts_with("Elixir on ")
    );
}

#[test]
fn cancelling_at_each_level_leaves_the_battle_unchanged() {
    let mut c = ctx();
    let state = hurt_pair(&c, 3, 4, &["potion", "potion"]);
    let before = state.clone();
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)));
    // Target → pack list (cursor back on the unit) → action menu, on Item.
    step(&mut s, &mut c, &[Action::CursorRight, Action::Cancel]);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.groups().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    assert_eq!(s.cursor().pos, p(3, 5));
    step(&mut s, &mut c, &[Action::Cancel]);
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Item);
    assert_eq!(s.state(), &before);
    // Equip list → action menu, on Equip.
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    assert!(
        matches!(
            s.mode(),
            Mode::List { menu, .. } if !menu.equips().is_empty()
        ),
        "{:?}",
        s.mode()
    );
    step(&mut s, &mut c, &[Action::Cancel]);
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Equip);
    assert_eq!(s.state(), &before);
    assert_eq!(s.popups(), []);
}

#[test]
fn equip_swaps_the_weapon_and_the_unit_can_still_act() {
    let mut c = ctx();
    let state = hurt_pair(&c, 0, 0, &["potion"]);
    let lord = state.unit(UnitId(1)).unwrap();
    assert_eq!(lord.loadout.equipped, Some(Equipped::Weapon(0)));
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &EQUIP);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let choices = menu.equips();
    // The equipped weapon is focused; the next one is chosen.
    assert_eq!((menu.focus(), choices.len()), (0, 2));
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    let lord = s.state().unit(UnitId(1)).unwrap();
    assert_eq!(lord.loadout.equipped, Some(Equipped::Weapon(1)));
    assert!(!lord.acted, "equipping is free");
    // Back at the action menu, at the same tile, on Equip.
    let Mode::ActionMenu { menu, sel, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    assert_eq!(entries[menu.focus()], MenuEntry::Equip);
    assert_eq!(sel.dest(), p(3, 5));
    // It can still act: Wait.
    step(&mut s, &mut c, &[Action::CursorDown, Action::Confirm]);
    assert!(s.state().unit(UnitId(1)).unwrap().acted);
    assert_eq!(s.mode(), &Mode::default());
}

#[test]
fn equip_needs_two_usable_weapons() {
    let mut c = ctx();
    let (map, mut units) = quick_units(&c);
    units[0].loadout.weapons[1] = None;
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_packed(&c, map, units, rout, 0, BattlePack::default());
    let s = lord_menu(&mut c, state);
    let Mode::ActionMenu { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    let entries = menu.values();
    let i = entries.iter().position(|&e| e == MenuEntry::Equip).unwrap();
    assert!(!menu.items()[i].enabled);
}

#[test]
fn pack_menu_snapshot() {
    let mut c = ctx();
    let pack = ["potion", "elixir", "potion", "potion"];
    let mut s = {
        let st = hurt_pair(&c, 3, 12, &pack);
        lord_menu(&mut c, st)
    };
    step(&mut s, &mut c, &ITEM);
    let buf = render(&s, &c);
    // The menu's top border, beside the lord at (3, 5).
    let (x, y) = (2 * (3 - SMALL_ORIGIN.x) - 4, 4 - SMALL_ORIGIN.y);
    assert!(text(&buf, x, y, 40).contains("Pack 4/6"));
    assert_snapshot!(snap(&buf, &c, MAP_VIEW));
}

#[test]
fn item_target_snapshot() {
    let mut c = ctx();
    let pack = ["potion", "elixir", "potion", "potion"];
    let mut s = {
        let st = hurt_pair(&c, 3, 12, &pack);
        lord_menu(&mut c, st)
    };
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm, Action::CursorRight]);
    let buf = render(&s, &c);
    let message = text(&buf, 1, HELP_BAR.y, 60);
    assert!(message.contains(": HP "), "{message}");
    assert_snapshot!(snap(&buf, &c, MAP_VIEW));
}

#[test]
fn equip_menu_with_a_broken_weapon_snapshot() {
    let mut c = ctx();
    let (map, mut units) = quick_units(&c);
    if let Some(w) = units[0].loadout.weapons[1].as_mut() {
        w.durability_left = 0;
    }
    if let Some(w) = units[0].loadout.weapons[0].as_mut() {
        w.durability_left = 12;
    }
    let rout = Objective::Rout { turn_limit: None };
    let state = battle_packed(&c, map, units, rout, 0, BattlePack::default());
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &EQUIP);
    let buf = render(&s, &c);
    // `(broken)` in the warning colour, after the durability `0/25`.
    let row = (0..i32::from(ConsoleSpec::PC.rows))
        .find(|&y| text(&buf, 0, y, i32::from(ConsoleSpec::PC.cols)).contains("(broken)"))
        .expect("a broken weapon is tagged");
    let cell = (0..i32::from(ConsoleSpec::PC.cols))
        .find(|&cx| text(&buf, cx, row, 8) == "(broken)")
        .expect("cell");
    assert_eq!(
        buf.get(cell, row).unwrap().fg,
        c.palette.get(UiColor::HpLow)
    );
    assert!(text(&buf, 0, row, i32::from(ConsoleSpec::PC.cols)).contains("0/25"));
    assert_snapshot!(snap(&buf, &c, MAP_VIEW));
}

/// The Quick Battle's units 1 (lord) and 2 (knight) placed at `lord` and
/// `knight`, both `hurt` HP down, with a potion pack.
fn placed(c: &Ctx, lord: Pos, knight: Pos, hurt: StatValue) -> BattleState {
    let (map, mut units) = quick_units(c);
    units[0].pos = lord;
    units[1].pos = knight;
    for u in &mut units[..2] {
        u.hp = u.stats.hp - hurt;
    }
    let pack = BattlePack::bring(vec![ItemId::new("potion"); 2], 6).expect("fits");
    let rout = Objective::Rout { turn_limit: None };
    battle_packed(c, map, units, rout, 0, pack)
}

#[test]
fn targets_are_hurt_allies_beside_the_destination_in_row_order() {
    let c = ctx();
    // The lord starts above the knight but ends below it, at (3, 6): the
    // knight first.
    let s = placed(&c, p(3, 4), p(3, 5), 5);
    assert_eq!(item_targets(&s, UnitId(1), p(3, 6)), [UnitId(2), UnitId(1)]);
    // Not beside it: only the user.
    assert_eq!(item_targets(&s, UnitId(1), p(3, 3)), [UnitId(1)]);
    // Unhurt units are not targets, the user included.
    let s = placed(&c, p(3, 5), p(4, 5), 0);
    assert_eq!(
        item_targets(&s, UnitId(1), p(3, 5)),
        [] as [trpg_core::UnitId; 0]
    );
    // A hostile unit beside the lord is never one (a hurt brigand).
    let (map, mut units) = quick_units(&c);
    let brigand = units.iter().position(|u| u.id == UnitId(4)).unwrap();
    units[brigand].pos = p(4, 5);
    units[brigand].hp = 1;
    let rout = Objective::Rout { turn_limit: None };
    let s = battle_packed(&c, map, units, rout, 0, BattlePack::default());
    assert_eq!(
        item_targets(&s, UnitId(1), p(3, 5)),
        [] as [trpg_core::UnitId; 0]
    );
}

#[test]
fn cycling_back_wraps_over_three_targets() {
    let c = ctx();
    // The lord with two hurt allies beside it: the knight and the archer.
    let (map, mut units) = quick_units(&c);
    units[0].pos = p(3, 5);
    units[1].pos = p(4, 5);
    units[2].pos = p(3, 6);
    for u in &mut units[..3] {
        u.hp = u.stats.hp - 3;
    }
    let pack = BattlePack::bring(vec![ItemId::new("potion")], 6).expect("fits");
    let rout = Objective::Rout { turn_limit: None };
    let s = battle_packed(&c, map, units, rout, 0, pack);
    let sel = super::mode::Selection::new(&s, UnitId(1)).unwrap();
    let groups = pack_groups(&s, UnitId(1), p(3, 5));
    let menu = super::items::pack_menu(&s, Words::ENGLISH, &groups);
    let mut t = ItemTargeting::new(sel, menu, groups[0].clone()).unwrap();
    // Row order: the lord (3, 5), the knight (4, 5), the archer (3, 6).
    assert_eq!(t.targets(), [UnitId(1), UnitId(2), UnitId(3)]);
    assert_eq!(t.target(), UnitId(1));
    t.cycle(false);
    assert_eq!(t.target(), UnitId(3));
    t.cycle(false);
    assert_eq!(t.target(), UnitId(2));
}

#[test]
fn a_heal_of_nothing_shows_no_popup_and_popups_last_their_time() {
    let mut c = ctx();
    let mut s = BattleScreen::new(placed(&c, p(3, 5), p(4, 5), 0));
    // An item used on an unhurt unit (the core allows it) heals 0.
    let use_on_full = trpg_core::Command::act(
        UnitId(1),
        p(3, 5),
        trpg_core::UnitAction::UseItem {
            pack_index: 0,
            target: UnitId(2),
        },
    );
    s.apply(&use_on_full);
    assert_eq!(s.popups(), []);
    // A real heal: the popup stays for exactly its time.
    let mut s = BattleScreen::new(placed(&c, p(3, 5), p(4, 5), 5));
    s.apply(&trpg_core::Command::act(
        UnitId(1),
        p(3, 5),
        trpg_core::UnitAction::UseItem {
            pack_index: 0,
            target: UnitId(2),
        },
    ));
    assert_eq!(s.popups().len(), 1);
    assert_eq!(s.popups()[0].amount, 5, "capped at what was missing");
    wait(&mut s, &mut c, 0.0);
    wait(&mut s, &mut c, 0.3);
    assert_eq!(s.popups().len(), 1, "still up after half its time");
    wait(&mut s, &mut c, 0.3);
    assert!(s.popups().is_empty(), "gone once its time is up");
    assert!((TIMINGS.heal_popup - 0.6).abs() < f32::EPSILON);
}

#[test]
fn the_popup_is_drawn_on_the_row_above_the_healed_unit() {
    let c = ctx();
    let mut s = BattleScreen::new(placed(&c, p(3, 5), p(4, 5), 25));
    s.apply(&trpg_core::Command::act(
        UnitId(1),
        p(3, 5),
        trpg_core::UnitAction::UseItem {
            pack_index: 0,
            target: UnitId(2),
        },
    ));
    let (x, y) = super::testing::tile_cell(&s, &c, p(4, 5)).expect("in view");
    let buf = render(&s, &c);
    assert_eq!(text(&buf, x, y - 1, 3), "+20");
    assert_eq!(
        buf.get(x, y - 1).unwrap().fg,
        c.palette.get(UiColor::HpHigh)
    );
}

#[test]
fn the_user_is_drawn_at_its_destination_while_choosing_an_item_target() {
    let mut c = ctx();
    // The lord walks right to (4, 5), above the knight at (4, 6).
    let state = placed(&c, p(3, 5), p(4, 6), 5);
    let mut s = BattleScreen::new(state);
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::CursorRight, Action::Confirm],
    );
    wait(&mut s, &mut c, 1.0);
    assert!(
        matches!(s.mode(), Mode::ActionMenu { .. }),
        "{:?}",
        s.mode()
    );
    step(
        &mut s,
        &mut c,
        &[Action::CursorUp, Action::CursorUp, Action::Confirm],
    );
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)), "{:?}", s.mode());
    assert_eq!(s.mode().drawn_pos(UnitId(1)), Some(p(4, 5)));
    assert_eq!(s.mode().drawn_pos(UnitId(2)), None);
    // Its own tile is where the cursor goes for the user.
    assert_eq!(s.cursor().pos, p(4, 5));
}

/// The map scene (ADR-0038) while choosing who gets an item: its targets
/// are a heal range, the user's own tile being where it will stand.
#[test]
fn the_scene_marks_who_an_item_can_target() {
    let mut c = ctx();
    // The lord and the knight beside it, both hurt.
    let state = hurt_pair(&c, 5, 15, &["potion"]);
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &ITEM);
    // The pack: no cursor, no range.
    let scene = s.scene(&c);
    assert_eq!(scene.cursor, None);
    assert_eq!(scene.tinted(range::HEAL), [] as [trpg_core::Pos; 0]);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)), "{:?}", s.mode());
    let scene = s.scene(&c);
    assert_eq!(scene.tinted(range::HEAL), [p(3, 5), p(4, 5)]);
    for kind in [range::DANGER, range::MOVE, range::ATTACK] {
        assert!(scene.tinted(kind).is_empty(), "{kind:?}");
    }
    assert_eq!(scene.cursor.map(|c| c.pos), Some(s.cursor().pos));
    // The lord walks up to (3, 4) first: it is the only one hurt beside
    // that tile, and the range is there, not where it started.
    let state = hurt_pair(&c, 5, 15, &["potion"]);
    let mut s = BattleScreen::new(state);
    step(
        &mut s,
        &mut c,
        &[Action::Confirm, Action::CursorUp, Action::Confirm],
    );
    wait(&mut s, &mut c, 1.0);
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)), "{:?}", s.mode());
    let scene = s.scene(&c);
    assert_eq!(scene.tinted(range::HEAL), [p(3, 4)]);
    assert_eq!(scene.unit(UnitId(1)).map(|u| u.pos), Some(p(3, 4)));
    assert_eq!(scene.cursor.map(|c| c.pos), Some(p(3, 4)));
}

/// The pack list is painted in the player's language (ticket 0235), and
/// so is the line that previews an item's use.
#[test]
fn the_pack_list_and_the_preview_are_told_in_the_players_language() {
    use crate::words::testing::{shout, shouting};

    let mut c = ctx();
    let (lang, code) = (shouting(&c.game.content), shout());
    let words = Words::new(&lang, &code);
    let state = hurt_pair(&c, 4, 15, &["potion", "elixir"]);
    let mut s = lord_menu(&mut c, state);
    for _ in 0..8 {
        let Mode::ActionMenu { menu, .. } = s.mode() else {
            break;
        };
        let entries = menu.values();
        let on_item = entries.get(menu.focus()) == Some(&MenuEntry::Item);
        let action = if on_item {
            Action::Confirm
        } else {
            Action::CursorDown
        };
        step(&mut s, &mut c, &[action]);
    }
    step(&mut s, &mut c, &[Action::CursorDown]);
    let Mode::List { menu, .. } = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_ne!(
        menu.groups(),
        [] as [crate::screens::battle::items::PackGroup; 0]
    );
    let labels = |menu: &crate::widgets::menu::Menu<super::mode::Line>| -> Vec<String> {
        let labels = menu
            .items()
            .iter()
            .map(|i| crate::widgets::menu::text_of(&i.label));
        labels.map(str::to_owned).collect()
    };
    assert!(labels(menu)[0].starts_with("Potion"), "{:?}", labels(menu));
    // The same list, opened in the player's language.
    let theirs = &super::items::pack_menu(s.state(), words, &menu.groups());
    assert!(
        labels(theirs)[0].starts_with("POTION"),
        "{:?}",
        labels(theirs)
    );
    assert!(labels(theirs)[1].starts_with("ELIXIR"));
    assert_eq!(theirs.values(), menu.values());
    assert_eq!(menu.focus(), 1);
    // Using it: the preview names the item and who it is used on.
    step(&mut s, &mut c, &[Action::CursorUp, Action::Confirm]);
    let Mode::ItemTarget(t) = s.mode() else {
        panic!("{:?}", s.mode());
    };
    assert_eq!(
        t.preview(s.state(), Words::ENGLISH),
        "Potion on Test Lord: HP 15 → 19"
    );
    assert_eq!(
        t.preview(s.state(), words),
        "POTION on TEST LORD: HP 15 → 19"
    );
}

#[test]
fn a_potion_aimed_at_an_ally_shows_on_its_hp_line_in_the_side_panel() {
    let mut c = ctx();
    let state = hurt_pair(&c, 0, 12, &["potion"]);
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)), "{:?}", s.mode());
    let panel = s.view(&c).panel.expect("the side panel");
    // Nick (1286): the HP line says it, with no block over it.
    assert_eq!(panel.preview, None);
    let knight = panel.unit.expect("the knight");
    let max = knight.max;
    assert_eq!((knight.hp, knight.hp_then), (max - 12, Some(max)));
}

#[test]
fn a_potion_aimed_with_another_unit_under_the_cursor_shows_the_block() {
    let mut c = ctx();
    let state = hurt_pair(&c, 0, 12, &["potion"]);
    let mut s = lord_menu(&mut c, state);
    step(&mut s, &mut c, &ITEM);
    step(&mut s, &mut c, &[Action::Confirm]);
    assert!(matches!(s.mode(), Mode::ItemTarget(_)), "{:?}", s.mode());
    // The cursor on the lord, not the knight it is aimed at: the knight's
    // HP line isn't in the panel, so the block says it (1286).
    s.cursor.jump(p(3, 5));
    let panel = s.view(&c).panel.expect("the side panel");
    let lord = panel.unit.expect("the lord");
    assert_eq!((lord.name.as_str(), lord.hp_then), ("Test Lord", None));
    let preview = panel.preview.expect("the preview block");
    assert_eq!(preview.title, "Potion");
    assert!(
        preview.text.starts_with("Potion on Test Knight: HP "),
        "{}",
        preview.text
    );
}

/// A wide item name (two cells a character) pads the pack's name column
/// in cells: the counts line up under the English names' (ticket 0263).
#[test]
fn a_wide_item_name_keeps_the_pack_columns_in_line() {
    let mut c = ctx();
    let potion = c.game.content.items.items.get_mut(&ItemId::new("potion"));
    let Some(trpg_core::ItemDef::Consumable(potion)) = potion else {
        panic!("no potion");
    };
    potion.name = "姝怡".into();
    let state = hurt_pair(&c, 4, 25, &["potion", "elixir"]);
    let groups = pack_groups(&state, UnitId(1), p(3, 5));
    let wide = shuyi_assets::font::CellWidths::wide("姝怡".chars());
    let words = Words::ENGLISH.with_widths(&wide);
    let menu = super::items::pack_menu(&state, words, &groups);
    let lines: Vec<&str> = menu
        .items()
        .iter()
        .map(|i| crate::widgets::menu::text_of(&i.label))
        .collect();
    assert!(lines[0].starts_with("姝怡"), "{lines:?}");
    let counts: Vec<usize> = lines
        .iter()
        .map(|l| crate::screens::cells_before(l, "×", &wide))
        .collect();
    assert_eq!(counts, ["Elixir ".len(); 2], "{lines:?}");
}

/// Ticket 1382: in the picture look the Item list shows each item's icon
/// before its name and the Equip list each weapon's; the view names them,
/// whatever the look.
#[test]
fn the_picture_look_lists_items_and_weapons_with_their_icons() {
    use crate::frames::icons::IconKind;
    use crate::frames::tests::{framed_ctx, sprites_of};
    let mut c = framed_ctx();
    let pack = ["potion", "elixir"];
    let mut s = {
        let st = hurt_pair(&c, 3, 12, &pack);
        lord_menu(&mut c, st)
    };
    step(&mut s, &mut c, &ITEM);
    let view = s.view(&c);
    let menu = view.menu.as_ref().unwrap();
    assert_eq!(menu.icons, [Some(IconKind::Consumable); 2]);
    let buf = render(&s, &c);
    let drawn = sprites_of(&buf, "ui/icons/consumable.png");
    assert_eq!(drawn.len(), 2, "{drawn:?}");
    // The Equip list: the lord's weapons, each with its kind's icon.
    let mut s = {
        let st = hurt_pair(&c, 3, 12, &pack);
        lord_menu(&mut c, st)
    };
    step(&mut s, &mut c, &EQUIP);
    let view = s.view(&c);
    let icons = &view.menu.as_ref().unwrap().icons;
    assert!(!icons.is_empty(), "the lord has weapons");
    assert!(
        icons.iter().all(|k| matches!(k, Some(IconKind::Weapon(_)))),
        "{icons:?}"
    );
    let buf = render(&s, &c);
    let drawn = buf
        .sprites()
        .iter()
        .filter(|s| s.image.path().starts_with("ui/icons/"))
        .count();
    // The list's, and the side panel's weapon before its name.
    assert_eq!(drawn, icons.len() + 1);
    // The glyph look: the same view, no icon drawn.
    let buf = render(&s, &ctx());
    assert!(
        buf.sprites()
            .iter()
            .all(|s| !s.image.path().starts_with("ui/icons/"))
    );
}
