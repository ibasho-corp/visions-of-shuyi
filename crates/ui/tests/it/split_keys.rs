//! Scripted tests of the optional split keys (ticket 0218,
//! `docs/design/controls.md` *Optional split keys*): once Select has a key
//! it picks on the map instead of Confirm, and once Confirm end turn has a
//! key it accepts the end-turn prompt instead of End turn pressed again.
//! With neither bound the battle plays as before (see `battle.rs`).

use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::input::{Action, Chord};

/// At the title with the right-handed layout, `action`'s first slot on
/// `key`, then Quick Battle, its `PLAYER PHASE` banner closed.
fn quick_battle_with(action: Action, key: &str) -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    let mut b = h.game().ctx().layout_bindings(RIGHT_HANDED);
    let chord = Chord::parse(key).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.bind(action, 0, chord), Ok(None));
    if let Err(e) = h.ctx_mut().set_layout_bindings(RIGHT_HANDED, b) {
        panic!("saving key bindings: {e}");
    }
    h.to_quick_battle().dismiss_battle_start();
    h
}

/// The key-help line, left of the right-aligned debug hint.
fn help(h: &Harness) -> String {
    let buf = h.game().buffer();
    let (cols, rows) = (trpg_ui::console::PC_COLS, trpg_ui::console::PC_ROWS);
    let row = (0..cols - 24)
        .map(|x| buf.get(x, rows - 1).map_or(' ', |c| c.glyph))
        .collect::<String>();
    crate::unpadded(&row)
}

#[test]
fn select_picks_on_the_map_and_confirm_keeps_menus_and_the_forecast() {
    let mut h = quick_battle_with(Action::Select, "g");
    assert_eq!(
        help(&h),
        "g select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // Confirm no longer selects the lord under the cursor.
    h.keys("f");
    assert_eq!(
        help(&h),
        "g select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // Select does; steer beside the brigand at (7, 4).
    h.keys("g Right Right Right Up");
    assert_eq!(
        help(&h),
        "arrows move · g move here · d cancel · e Test Lord's info"
    );
    // Confirm doesn't pick the tile; Select does.
    h.keys("f");
    assert_eq!(
        help(&h),
        "arrows move · g move here · d cancel · e Test Lord's info"
    );
    h.keys("g").wait(0.5);
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    // Select does nothing in the menu; Confirm picks Attack, and the
    // forecast stays on Confirm.
    h.keys("g");
    assert_eq!(
        help(&h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    h.keys("f");
    assert_eq!(
        help(&h),
        "Left/Right swap · Up/Down target · f attack · d back"
    );
    h.keys("g");
    assert_eq!(
        help(&h),
        "Left/Right swap · Up/Down target · f attack · d back"
    );
    // Confirm accepts the forecast: the attack plays.
    h.keys("f");
    assert_eq!(help(&h), "d skip · hold f fast");
}

#[test]
fn select_on_an_empty_tile_opens_the_map_menu_and_on_an_enemy_its_range() {
    let mut h = quick_battle_with(Action::Select, "g");
    // To an empty tile left of the lord: Confirm does nothing there.
    h.keys("Left f");
    assert!(help(&h).starts_with("arrows move · g menu"), "{}", help(&h));
    h.keys("g");
    assert_eq!(help(&h), "arrows choose · f confirm · d back");
    h.keys("d");
    // To the brigand at (8, 2): Select shows its range.
    h.keys("Right Right Right Right Right Right Up Up Up");
    assert!(help(&h).contains("g range"), "{}", help(&h));
    h.keys("f");
    assert!(!help(&h).contains("hide range"), "{}", help(&h));
    h.keys("g");
    assert!(help(&h).contains("d hide range"), "{}", help(&h));
}

/// The lord waits where it stands, so three units stay ready.
fn one_wait(h: &mut Harness) {
    h.keys("f f");
    assert_eq!(
        help(h),
        "arrows choose · f confirm · d back · e Test Lord's info"
    );
    h.keys("f");
}

#[test]
fn confirm_end_turn_accepts_the_prompt_instead_of_end_turn_again() {
    let mut h = quick_battle_with(Action::ConfirmEndTurn, "Insert");
    one_wait(&mut h);
    // End turn opens the prompt; End turn again does nothing.
    h.keys("Space");
    assert!(h.battle_shows("End turn with 3 units ready?"));
    assert_eq!(help(&h), "Insert yes · f yes · d no");
    h.keys("Space");
    assert!(h.battle_shows("End turn with 3 units ready?"));
    assert!(!h.battle_shows("ENEMY PHASE"));
    // Cancel backs out.
    h.keys("d");
    assert!(!h.battle_shows("units ready?"));
    // Confirm end turn ends the turn.
    h.keys("Space Insert");
    assert!(h.battle_shows("ENEMY PHASE"), "{}", h.snapshot());
}

#[test]
fn confirm_still_accepts_the_prompt_with_confirm_end_turn_bound() {
    let mut h = quick_battle_with(Action::ConfirmEndTurn, "Insert");
    one_wait(&mut h);
    h.keys("Space f");
    assert!(h.battle_shows("ENEMY PHASE"), "{}", h.snapshot());
}

#[test]
fn without_split_keys_end_turn_again_accepts_the_prompt() {
    let mut h = Harness::quick_battle();
    one_wait(&mut h);
    h.keys("Space");
    assert_eq!(help(&h), "Space yes · f yes · d no");
    h.keys("Space");
    assert!(h.battle_shows("ENEMY PHASE"));
}
