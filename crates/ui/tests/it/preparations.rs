//! Scripted tests of the Preparations screen (ticket 0408) through the real
//! game: the debug Quick Battle (`assets-test/battles/quick.ron`) opens it
//! first, with a stock of spare gear, six Potions and two Elixirs, and a
//! scout left out of the battle who carries a Steel Bow.

use crate::support::state as battle;
use trpg_core::{BattleState, ItemId, UnitId};
use trpg_ui::harness::Harness;
use trpg_ui::input::{Action, Chord, LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::screens::preparations::PrepBody;

/// The lord's unit (the first slot).
const LORD: UnitId = UnitId(1);

/// From the title: Quick Battle, which opens Preparations.
fn preparations() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.keys("Down f");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    h
}

/// The lord's weapons in the battle on screen, by slot.
fn lord_weapons(state: &BattleState) -> Vec<String> {
    let lord = state.unit(LORD).unwrap_or_else(|| panic!("no lord"));
    let weapons = lord.loadout.weapons.iter().flatten();
    weapons.map(|w| w.def.0.clone()).collect()
}

fn potion() -> ItemId {
    ItemId::new("potion")
}

/// Whether some row of the screen contains `text`.
fn shows(h: &Harness, text: &str) -> bool {
    let buf = h.game().buffer();
    (0..trpg_ui::console::PC_ROWS).any(|y| {
        (0..trpg_ui::console::PC_COLS)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect::<String>()
            .contains(text)
    })
}

/// Loadouts → the lord → his empty third slot → the Iron Sword (the last
/// of the stock's three weapons; the others he can't use) → back to the
/// tabs; then Pack → two Potions (below the Elixirs) → back to the tabs.
const SET_UP: &str = "f f Down Down f Up f d d Right f Down f f d";

/// Acceptance: move a weapon from the stock into a slot, add 2 Potions to
/// the pack, Fight! → the battle starts with that loadout and pack.
#[test]
fn the_battle_starts_with_the_loadout_and_pack_set_up() {
    let mut h = preparations();
    h.keys(SET_UP);
    assert!(shows(&h, "Pack 2/6"), "{}", h.snapshot());
    // From the Pack tab, `Fight!` is past Shop and Options.
    h.keys("Right Right Right f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let state = battle(&h);
    assert_eq!(
        lord_weapons(&state),
        ["iron_sword", "steel_sword", "iron_sword"]
    );
    assert_eq!(state.pack().items, [potion(), potion()]);
    assert_eq!(state.pack().cap, 6);
    // What wasn't brought stays in the stock.
    assert_eq!(state.stock().count(&potion()), 4);
    assert_eq!(state.stock().count(&ItemId::new("elixir")), 2);
    assert_eq!(state.stock().weapons.len(), 2);
}

/// Acceptance: the pack can never exceed the cap; unusable items can't be
/// equipped.
#[test]
fn the_cap_and_unusable_items_hold() {
    let mut h = preparations();
    // The lord's third slot, on the Steel Spear: refused, with the reason.
    h.keys("f f Down Down f");
    assert!(shows(&h, "Steel Spear     can't use spears"));
    h.keys("f");
    assert!(shows(&h, "Test Lord can't use spears."), "{}", h.snapshot());
    // Every consumable there is: two Elixirs, then Potions until full.
    h.keys("d d d Right f f f f f f f f f");
    assert!(shows(&h, "Pack 6/6"), "{}", h.snapshot());
    assert!(shows(&h, "The pack is full (6/6)."));
    h.keys("d Right Right Right f");
    let state = battle(&h);
    assert_eq!(lord_weapons(&state), ["iron_sword", "steel_sword"]);
    assert_eq!(state.pack().items.len(), 6);
    assert_eq!(state.stock().count(&potion()), 2);
}

/// Nick (0408): restarting the battle goes back to Preparations, as the
/// player left them, and the battle then starts the same again.
#[test]
fn restart_battle_goes_back_to_preparations_as_they_were_left() {
    let mut h = preparations();
    h.keys(SET_UP);
    h.keys("Right Right Right f");
    let start = battle(&h);
    // The objective's and `PLAYER PHASE` banners close; the lord waits where he stands, then the map menu's Restart Battle
    // (after Units, Objective, Guides, Options and Suspend) and its confirm.
    h.keys("f f f f f d Down Down Down Down Down f");
    assert!(
        shows(&h, "Restart the battle from turn 1?"),
        "{}",
        h.snapshot()
    );
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    let prep = h.screen::<trpg_ui::screens::PreparationsScreen>();
    let prep = prep.unwrap_or_else(|| panic!("no preparations"));
    assert_eq!(prep.packed(), [(potion(), 2)]);
    assert_eq!(prep.setup().stock.weapons.len(), 2);
    // One more Potion this time.
    h.keys("Right f Down f d Right Right Right f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let again = battle(&h);
    assert_eq!(again.pack().items, [potion(), potion(), potion()]);
    assert_eq!(lord_weapons(&again), lord_weapons(&start));
    assert_eq!(again.turn(), 1);
    let charges = h.battle();
    assert_eq!(charges.map(|b| b.history().charges_left()), Some(3));
}

/// The Quick Battle's Preparations can be left: back to the title.
#[test]
fn leaving_the_quick_battles_preparations_returns_to_the_title() {
    let mut h = preparations();
    h.keys("d");
    assert!(shows(&h, "Leave preparations?"), "{}", h.snapshot());
    h.keys("d");
    assert!(!shows(&h, "Leave preparations?"));
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    h.keys("d f");
    assert_eq!(h.screens(), ["title"]);
}

/// The screen works with the player's own keys and a controller.
#[test]
fn rebound_keys_and_a_controller_work() {
    let mut h = Harness::with_layout(LEFT_HANDED);
    // Left-handed: `s` is down, `j` confirms, `a` is left.
    h.keys("s j");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    assert!(
        shows(&h, "w a s d choose · j open · k leave"),
        "{}",
        h.snapshot()
    );
    h.pad("DpadRight South South DpadRight East");
    // After a button press the help names the controller's buttons.
    assert!(shows(&h, "D-pad/L-stick choose · "), "{}", h.snapshot());
    assert!(!shows(&h, "w a s d choose"));
    let prep = h.screen::<trpg_ui::screens::PreparationsScreen>();
    let prep = prep.unwrap_or_else(|| panic!("no preparations"));
    assert_eq!(prep.packed(), [(ItemId::new("elixir"), 1)]);
    // Past the Shop and Options tabs to `Fight!`.
    h.keys("d d d j");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
}

/// Nick (0408): two archers, only one in the battle, and the other has the
/// better bow: trade it on the Preparations screen. The trade holds through
/// the battle and a restart, and the scout is left without it.
#[test]
fn the_benched_scouts_bow_goes_to_the_archer() {
    let mut h = preparations();
    // The scout (last in the list): her only weapon back to the stock.
    h.keys("f Up f f f");
    // The archer (two above her, past the mage): his second slot takes it
    // (the last stock row).
    h.keys("d Up Up f Down f Up f");
    assert!(
        shows(&h, "Weapon     Steel Bow       25/25"),
        "{}",
        h.snapshot()
    );
    h.keys("d d Left f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let state = battle(&h);
    let archer = state.unit(UnitId(3)).unwrap_or_else(|| panic!("no archer"));
    let bows: Vec<&str> = archer
        .loadout
        .weapons
        .iter()
        .flatten()
        .map(|w| w.def.0.as_str())
        .collect();
    assert_eq!(bows, ["iron_bow", "steel_bow"]);
    // The scout isn't in the battle, and in the army she has no bow now.
    assert_eq!(state.units().len(), 8);
    let scout = |h: &Harness| {
        let campaign = h.flow().and_then(|f| f.campaign_now(h.game().ctx()));
        let roster = &campaign.unwrap_or_else(|| panic!("no campaign")).roster;
        roster[4].clone()
    };
    assert_eq!(scout(&h).name, "Test Scout");
    assert_eq!(scout(&h).loadout.weapon_count(), 0);
    // Past the banners, Restart Battle: Preparations again, the trade as
    // it was left.
    h.keys("f f f f f d Down Down Down Down Down f f");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    let prep = h.screen::<trpg_ui::screens::PreparationsScreen>();
    let prep = prep.unwrap_or_else(|| panic!("no preparations")).prep();
    assert_eq!(prep.bench[0].loadout.weapon_count(), 0);
    assert_eq!(prep.setup.units[2].loadout.weapon_count(), 2);
}

/// A suspended battle continues with what Preparations set up, and a
/// restart after it goes back to Preparations as they were left (the
/// suspend save holds the battle's first state, ticket 0802).
#[test]
fn a_continued_battle_keeps_its_preparations() {
    let mut h = preparations();
    h.keys(SET_UP);
    // Fight!, the banners, then the map menu's Suspend and its confirm.
    h.keys("Right Right Right f f f");
    let start = battle(&h);
    h.keys("d Down Down Down Down f f");
    assert_eq!(h.screens(), ["title"]);
    // The next launch: Continue is on top of the title menu.
    let mut h = Harness::with_storage(h.into_storage());
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(battle(&h), start);
    assert_eq!(battle(&h).pack().items, [potion(), potion()]);
    // Restart Battle: Preparations, with the sword and the Potions.
    h.keys("d Down Down Down Down Down f f");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    let prep = h.screen::<trpg_ui::screens::PreparationsScreen>();
    let prep = prep.unwrap_or_else(|| panic!("no preparations")).prep();
    assert_eq!(prep.setup.pack.items, [potion(), potion()]);
    assert_eq!(prep.setup.stock, *start.stock());
    assert_eq!(prep.setup.units[0].loadout.weapon_count(), 3);
    assert_eq!(prep.bench.len(), 1);
    // And the battle starts as it did.
    h.keys("Left f");
    let again = battle(&h);
    assert_eq!(lord_weapons(&again), lord_weapons(&start));
    assert_eq!(again.pack(), start.pack());
}

/// Nick (PR #140): the scout's bow goes straight to the archer, whose own
/// bow goes back to her.
#[test]
fn the_archer_swaps_bows_with_the_benched_scout() {
    let mut h = preparations();
    // The archer (third unit), his first slot; the last row of its list is
    // the scout's Steel Bow.
    h.keys("f Down Down f f Up");
    assert!(
        shows(&h, "Steel Bow       25/25  from Test Scout"),
        "{}",
        h.snapshot()
    );
    h.keys("f d d Left f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let state = battle(&h);
    let archer = state.unit(UnitId(3)).unwrap_or_else(|| panic!("no archer"));
    assert_eq!(
        archer.loadout.weapon(0).map(|w| w.def.0.as_str()),
        Some("steel_bow")
    );
    let campaign = h.flow().and_then(|f| f.campaign_now(h.game().ctx()));
    let roster = &campaign.unwrap_or_else(|| panic!("no campaign")).roster;
    assert_eq!(roster[4].name, "Test Scout");
    assert_eq!(
        roster[4].loadout.weapon(0).map(|w| w.def.0.as_str()),
        Some("iron_bow")
    );
}

/// The Preparations screen's help line and chosen unit (the title of its
/// slots: name · class).
fn help_and_unit(h: &Harness) -> (String, String) {
    let prep = h.screen::<trpg_ui::screens::PreparationsScreen>();
    let prep = prep.unwrap_or_else(|| panic!("no preparations: {:?}", h.screens()));
    let view = prep.view(h.game().ctx());
    let unit = match &view.body {
        PrepBody::Loadouts(l) => l.gear.as_ref().map(|g| g.slots.title.clone()),
        _ => None,
    };
    (view.help.plain(), unit.unwrap_or_default())
}

/// Ticket 0487: in a unit's slots, Next unit (`s`, right-handed) changes
/// to the next unit, keeping the slots, and Previous unit (`a`) goes back;
/// the help lines name both keys.
#[test]
fn previous_and_next_unit_step_the_unit_whose_gear_is_shown() {
    let mut h = preparations();
    h.keys("f");
    let (help, _) = help_and_unit(&h);
    assert_eq!(help, "arrows choose · a s unit · f change gear · d back");
    h.keys("f Down Down Down");
    let (help, unit) = help_and_unit(&h);
    assert_eq!(help, "arrows choose · a s unit · f stock · d back");
    assert!(unit.starts_with("Test Lord"), "{unit}");
    h.keys("s");
    let (_, unit) = help_and_unit(&h);
    assert!(unit.starts_with("Test Knight"), "{unit}");
    h.keys("a a");
    let (_, unit) = help_and_unit(&h);
    assert!(unit.starts_with("Test Scout"), "wraps to the last: {unit}");
    h.keys("s f");
    let (help, unit) = help_and_unit(&h);
    assert_eq!(help, "arrows choose · a s unit · f take · d back");
    assert!(unit.starts_with("Test Lord"), "wraps to the first: {unit}");
}

/// Ticket 0487: with Next unit rebound, the new key steps the unit and the
/// help line names it.
#[test]
fn a_rebound_next_unit_key_steps_the_unit_and_is_on_the_help_line() {
    let mut h = preparations();
    let mut b = h.game().ctx().layout_bindings(RIGHT_HANDED);
    let x = Chord::parse("x").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.bind(Action::NextUnit, 0, x), Ok(None));
    if let Err(e) = h.ctx_mut().set_layout_bindings(RIGHT_HANDED, b) {
        panic!("saving key bindings: {e}");
    }
    h.keys("f f");
    let (help, unit) = help_and_unit(&h);
    assert_eq!(help, "arrows choose · a x unit · f stock · d back");
    assert!(unit.starts_with("Test Lord"), "{unit}");
    h.keys("x");
    let (_, unit) = help_and_unit(&h);
    assert!(unit.starts_with("Test Knight"), "{unit}");
}
