//! Scripted tests of playing with a controller through the real game
//! (ADR-0007 layer 4; `docs/design/controls.md`, *Controller*; ticket
//! 0219). A controller gives the same actions as the keys, so most tests
//! play the same thing twice, once with keys and once with buttons, and
//! compare the screens. Help bars and tips name whatever was pressed last
//! (ticket 0220), so the pad's screen is compared as the keyboard would
//! show it ([`as_keys`]); the button names have their own tests below.

use crate::support::title;
use insta::assert_snapshot;
use trpg_ui::harness::{FRAME_DT, Harness};
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::input::{Action, Chord, Device, PadKind};
use trpg_ui::screens::battle::layout::MAP_VIEW;

/// The screen as it would look with the keyboard pressed last: the same
/// screen, naming keys.
fn as_keys(h: &mut Harness) -> String {
    h.snapshot_as(Device::Keyboard)
}

/// The battle's two bottom rows: the toggles' state and the help bar
/// (without the debug-menu hint at its right).
fn help_rows(h: &Harness) -> String {
    let buf = h.game().buffer();
    let row = |y| {
        let row: String = (0..trpg_ui::console::PC_COLS)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect();
        crate::unpadded(row.trim().trim_end_matches("F2 debug"))
    };
    let rows = trpg_ui::console::PC_ROWS;
    format!("{}\n{}", row(rows - 2), row(rows - 1))
}

/// Whether some row of the screen contains `text`.
fn shows(h: &Harness, text: &str) -> bool {
    let buf = h.game().buffer();
    (0..trpg_ui::console::PC_ROWS).any(|y| {
        let row: String = (0..trpg_ui::console::PC_COLS)
            .map(|x| buf.get(x, y).map_or(' ', |c| c.glyph))
            .collect();
        row.contains(text)
    })
}

/// Plays `keys` on one Quick Battle and `buttons` on another and checks
/// both end on the same screen, which isn't the one they started from.
fn same_in_battle(keys: &str, buttons: &str) {
    let mut with_keys = Harness::quick_battle();
    let mut with_pad = Harness::quick_battle();
    let start = with_keys.snapshot_whole();
    with_keys.keys(keys).wait(0.5);
    with_pad.pad(buttons).wait(0.5);
    assert_eq!(with_pad.screens(), with_keys.screens(), "{buttons}");
    assert_eq!(
        as_keys(&mut with_pad),
        with_keys.snapshot_whole(),
        "{buttons}"
    );
    assert_ne!(with_keys.snapshot_whole(), start, "{keys} did nothing");
}

#[test]
fn the_title_menu_works_with_a_pad() {
    let mut h = title();
    // The bottom button confirms, the right one backs out.
    h.pad("South");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
    h.pad("East");
    assert_eq!(h.screens(), ["title"]);
    // The D-pad and the left stick both move the menu.
    h.pad("DpadDown South");
    assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
    h.pad("DpadLeft South");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let mut h = title();
    h.pad("LeftStickDown LeftStickDown LeftStickDown LeftStickDown LeftStickDown South");
    assert!(h.quit_requested());
}

#[test]
fn quick_battle_starts_the_same_from_a_pad() {
    let mut h = title();
    h.pad("DpadDown South DpadLeft South South South");
    assert_eq!(as_keys(&mut h), Harness::quick_battle().snapshot_whole());
}

#[test]
fn each_default_button_does_what_its_key_does() {
    // Cursor: D-pad and left stick.
    same_in_battle("Right Right Up", "DpadRight DpadRight DpadUp");
    same_in_battle("Left Down", "LeftStickLeft LeftStickDown");
    same_in_battle("Right Up", "LeftStickRight LeftStickUp");
    // Confirm selects the lord; Cancel drops the selection again, the
    // cursor back on the lord (then up a tile, so the frame differs).
    same_in_battle("f", "South");
    same_in_battle("f Up d Up", "South DpadUp East DpadUp");
    // Cancel with nothing to cancel opens the map menu.
    same_in_battle("d", "East");
    // Shoulders: next and previous ready unit.
    same_in_battle("s", "RightShoulder");
    same_in_battle("s s a", "RightShoulder RightShoulder LeftShoulder");
    // Top face: unit info. Left face: the danger zone.
    same_in_battle("e", "North");
    same_in_battle("w", "West");
    // Start: the end-turn prompt. Back / Select: auto-end.
    same_in_battle("Space", "Start");
    same_in_battle("Shift+Space", "Select");
    // Left trigger: rewind (after a move, so there is something to rewind).
    same_in_battle("f f f r", "South South South LeftTrigger");
}

#[test]
fn unused_buttons_do_nothing() {
    let mut h = Harness::quick_battle();
    // The right stick's press puts the guide's box away (1517): with none
    // up it does nothing, but it is bound, so the left one twice.
    h.pad("LeftStickPress LeftStickPress");
    h.pad("RightStickUp RightStickDown RightStickLeft RightStickRight");
    // The same as pressing a key bound to nothing six times (the cursor
    // pulses, so time has to pass in both).
    let mut idle = Harness::quick_battle();
    idle.keys("z z z z z z");
    // Buttons that do nothing don't switch the help to button names.
    assert_eq!(h.snapshot_whole(), idle.snapshot_whole());
}

#[test]
fn start_twice_ends_the_turn() {
    let mut h = Harness::quick_battle();
    h.pad("Start");
    assert!(h.battle_shows("End turn with 4 units ready?"));
    // Cancel backs out; Start pressed twice ends the turn.
    h.pad("East");
    assert!(!h.battle_shows("units ready?"));
    h.pad("Start Start");
    assert!(h.battle_shows("ENEMY PHASE"));
}

#[test]
fn a_held_dpad_moves_the_cursor_like_a_held_arrow() {
    let mut with_keys = Harness::quick_battle();
    let mut with_pad = Harness::quick_battle();
    let start = with_keys.snapshot_whole();
    with_keys.hold("Right", 1.0);
    with_pad.hold_pad("DpadRight", 1.0);
    assert_eq!(as_keys(&mut with_pad), with_keys.snapshot_whole());
    assert_ne!(with_pad.snapshot_whole(), start);
    // Released, it stops.
    let stopped = with_pad.snapshot_whole();
    with_pad.wait(1.0);
    assert_eq!(with_pad.snapshot_whole(), stopped);
    // The left stick repeats the same way.
    let mut with_stick = Harness::quick_battle();
    with_stick.hold_pad("LeftStickRight", 1.0);
    assert_eq!(with_stick.snapshot_whole(), stopped);
}

/// The lord walks next to the near brigand and fights it, pad only: the
/// same fight as `battle.rs`'s keyboard one.
#[test]
fn the_lord_fights_the_near_brigand_with_a_pad() {
    let mut with_keys = Harness::quick_battle();
    with_keys.keys("f Right Right Right Up f").wait(0.5);
    with_keys.keys("f f f d f").wait(0.5);
    let mut with_pad = Harness::quick_battle();
    with_pad
        .pad("South DpadRight DpadRight DpadRight DpadUp South")
        .wait(0.5);
    with_pad.pad("South South South East South").wait(0.5);
    assert_eq!(as_keys(&mut with_pad), with_keys.snapshot_whole());
    assert_eq!(with_pad.sounds(), with_keys.sounds());
    assert_ne!(with_pad.sounds(), [] as [std::string::String; 0]);
}

#[test]
fn holding_confirm_on_the_pad_fast_forwards_like_the_key() {
    // Into the fight's playback, then hold Confirm through it.
    let mut with_keys = Harness::quick_battle();
    with_keys.keys("f Right Right Right Up f").wait(0.5);
    with_keys.keys("f f f").hold("f", 0.3);
    let mut with_pad = Harness::quick_battle();
    with_pad.keys("f Right Right Right Up f").wait(0.5);
    with_pad.keys("f f f").hold_pad("South", 0.3);
    assert_eq!(as_keys(&mut with_pad), with_keys.snapshot_whole());
    // Held is faster than not held.
    let mut unheld = Harness::quick_battle();
    unheld.keys("f Right Right Right Up f").wait(0.5);
    unheld.keys("f f f").wait(0.3 + FRAME_DT);
    assert_ne!(with_pad.snapshot_whole(), unheld.snapshot_whole());
}

#[test]
fn keys_and_buttons_work_side_by_side() {
    let mut mixed = title();
    mixed.pad("DpadDown").keys("f").pad("DpadLeft").keys("f");
    assert_eq!(mixed.screens(), ["title", "game_flow", "battle"]);
    // The objective's banner, then `PLAYER PHASE`.
    mixed.pad("South South");
    // Select the lord, move, drop the selection, open the map menu.
    mixed.keys("f").pad("DpadUp").keys("d").pad("East");
    let mut keys_only = Harness::quick_battle();
    keys_only.keys("f Up d d");
    assert_eq!(as_keys(&mut mixed), keys_only.snapshot_whole());
    // The pad was pressed last, so the map menu's help names its buttons.
    assert!(mixed.battle_shows("B back"));
    assert!(!mixed.battle_shows("d back"));
}

/// A first launch never shows a controller player the layout picker
/// (ticket 0226; the picker's own flows are in `title.rs`).
#[test]
fn a_first_launch_plays_with_a_pad_and_no_layout() {
    let mut h = Harness::new();
    h.pad("East South");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
    h.pad("East");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(h.game().ctx().layout(), None);
}

/// The title waits for a first press (tickets 0224, 0226): any
/// controller button counts, and does nothing else.
#[test]
fn a_button_ends_the_titles_wait() {
    let mut h = Harness::at_prompt_with_layout(RIGHT_HANDED);
    // Pressing the left stick in is bound to nothing: it still counts.
    h.pad("LeftStickPress");
    assert_eq!(h.snapshot_whole(), title().snapshot_whole());
    let mut h = Harness::at_prompt_with_layout(RIGHT_HANDED);
    h.pad("South");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(crate::one_shots(&h), [] as [std::string::String; 0]);
    assert_eq!(as_keys(&mut h), title().snapshot_whole());
    // The title's help names the pad's buttons from then on.
    // Cells: the title's help, with no battle.
    assert!(shows(&h, "A select"));
    h.pad("South");
    assert_eq!(h.top_screen(), "mode_select");
}

/// Ticket 0220 (`docs/design/controls.md`, *Switching between keyboard and
/// controller*): help text follows whatever was pressed last.
#[test]
fn the_battle_help_bar_names_buttons_after_a_pad_press_and_keys_after_a_key() {
    let mut h = Harness::quick_battle();
    assert!(h.battle_shows("f select"));
    // A button: the Confirm button's name, and the rest of the bar.
    h.pad("DpadRight DpadLeft");
    assert!(h.battle_shows("A select"));
    assert!(!h.battle_shows("f select"));
    assert_eq!(
        help_rows(&h),
        "X danger zone: OFF · RT+X elements: ENEMIES · Back auto-end: OFF\n\
         A select · Y info · RB next unit · LT rewind · B menu · Start end turn"
    );
    // A key: the keys again.
    h.keys("Right Left");
    assert!(h.battle_shows("f select"));
    assert_eq!(
        help_rows(&h),
        "w danger zone: OFF · 2 elements: ENEMIES · Shift+Space auto-end: OFF\n\
         f select · e info · s next unit · r rewind · d menu · Space end turn"
    );
    // And back, in the frame of the press itself.
    h.hold_pad("DpadUp", 0.0);
    assert!(h.battle_shows("D-pad/L-stick move"));
}

/// The names follow the pad in use: Xbox letters, Sony's shapes,
/// Nintendo's letters (its right button, `A`, confirms).
#[test]
fn the_help_bar_names_the_buttons_of_the_pad_in_use() {
    let rows = |kind| {
        let mut h = Harness::quick_battle();
        h.use_pad(kind).pad("DpadRight DpadLeft");
        help_rows(&h)
    };
    assert_eq!(rows(PadKind::Generic), rows(PadKind::Xbox));
    assert_snapshot!("help_bar_keyboard", help_rows(&Harness::quick_battle()));
    assert_snapshot!("help_bar_xbox", rows(PadKind::Xbox));
    assert_snapshot!("help_bar_playstation", rows(PadKind::PlayStation));
    assert_snapshot!("help_bar_nintendo", rows(PadKind::Nintendo));
}

/// Ticket 0229: a PS4 pad's left centre button is `Share`, where a PS5
/// pad's is `Create`.
#[test]
fn a_playstation_4_pad_names_auto_end_share() {
    let rows = |kind| {
        let mut h = Harness::quick_battle();
        h.use_pad(kind).pad("DpadRight DpadLeft");
        help_rows(&h)
    };
    let ps4 = rows(PadKind::PlayStation4);
    assert!(ps4.contains("Share auto-end: OFF"), "{ps4}");
    assert_eq!(ps4.replace("Share", "Create"), rows(PadKind::PlayStation));
}

/// Two pads of different kinds: the bar names the one pressed last.
#[test]
fn the_help_bar_follows_the_pad_pressed_last() {
    let mut h = Harness::quick_battle();
    h.use_pad(PadKind::PlayStation).pad("DpadRight");
    assert!(h.battle_shows("R1 next unit"));
    assert!(h.battle_shows("Options end turn"));
    h.use_pad(PadKind::Nintendo).pad("DpadLeft");
    assert!(h.battle_shows("X info"));
    assert!(h.battle_shows("+ end turn"));
}

/// The battle's first tip (`{Cursor}`, `{Select}`, `{NextUnit}`, `{Info}`
/// and its `{Confirm} close`) on the keyboard and on each kind of pad.
#[test]
fn a_tip_names_the_buttons_of_the_pad_in_use() {
    let tip = |kind: Option<PadKind>| {
        let mut h = title();
        h.with_tips();
        match kind {
            Some(kind) => h
                .use_pad(kind)
                .pad("DpadDown South DpadLeft South South South"),
            // The objective and the banner by hand, as the pad does:
            // `dismiss_battle_start` would close the tip too.
            None => h.to_quick_battle().keys("f f"),
        };
        assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
        h.wait(0.5);
        h
    };
    let keys = tip(None);
    assert!(keys.battle_shows("Move the cursor: arrows. Pick up a unit: f"));
    assert!(keys.battle_shows("f close"));
    let xbox = tip(Some(PadKind::Xbox));
    assert!(xbox.battle_shows("Move the cursor: D-pad/L-stick. Pick up a unit: A"));
    assert!(xbox.battle_shows("A close"));
    let sony = tip(Some(PadKind::PlayStation));
    assert!(sony.battle_shows("D-pad/L-stick. Pick up a unit: ✕"));
    assert!(sony.battle_shows("✕ close"));
    assert_snapshot!("tip_keyboard", keys.snapshot_of(MAP_VIEW));
    assert_snapshot!("tip_xbox", xbox.snapshot_of(MAP_VIEW));
    assert_snapshot!("tip_playstation", sony.snapshot_of(MAP_VIEW));
    assert_snapshot!(
        "tip_nintendo",
        tip(Some(PadKind::Nintendo)).snapshot_of(MAP_VIEW)
    );
    // Pressing a key while the tip is up switches it back to keys.
    let mut h = tip(Some(PadKind::PlayStation));
    h.keys("z");
    assert!(h.battle_shows("✕ close"), "an unbound key doesn't count");
    h.keys("Up");
    assert!(h.battle_shows("Move the cursor: arrows. Pick up a unit: f"));
    assert!(h.battle_shows("f close"));
}

/// An action with no button shows `! not mapped` on a pad: here Rewind,
/// whose button is cleared while its key stays.
#[test]
fn an_action_with_no_button_shows_not_mapped_on_a_pad() {
    let mut h = Harness::quick_battle();
    let mut buttons = h.game().ctx().pad_bindings();
    buttons.clear(Action::Rewind, 0);
    h.ctx_mut().set_pad_bindings(buttons).unwrap();
    h.keys("Right Left");
    assert!(h.battle_shows("r rewind"));
    h.pad("DpadRight DpadLeft");
    assert!(h.battle_shows("!\u{a0}not\u{a0}mapped rewind"));
    assert!(!h.battle_shows("LT rewind"));
}

/// Giving Select a key splits the keyboard's Confirm only: the pad has no
/// Select button, so its Confirm still picks (0230).
#[test]
fn a_key_for_select_leaves_the_pads_confirm_picking() {
    let mut h = Harness::quick_battle();
    let mut keys = h.game().ctx().layout_bindings(RIGHT_HANDED);
    let g = Chord::parse("g").unwrap();
    assert_eq!(keys.bind(Action::Select, 0, g), Ok(None));
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    // The keyboard's Confirm no longer picks the lord under the cursor.
    h.keys("Right Left");
    let before = help_rows(&h);
    h.keys("f");
    assert_eq!(help_rows(&h), before);
    // The pad's Confirm does, and its help bar never says "not mapped".
    h.pad("South");
    assert!(h.battle_shows("A move here"), "the pad's Confirm picks");
    assert!(!h.battle_shows("! not mapped"));
    h.pad("East");
    assert!(h.battle_shows("A select"));
    // The key picks too.
    h.keys("g");
    assert!(h.battle_shows("g move here"), "the key picks");
}

/// Giving Confirm end turn a key leaves Start pressed twice ending the turn
/// on a pad; End turn pressed twice on the keyboard no longer does (0230).
#[test]
fn a_key_for_confirm_end_turn_leaves_start_twice_ending_the_turn() {
    let mut h = Harness::quick_battle();
    let mut keys = h.game().ctx().layout_bindings(RIGHT_HANDED);
    let insert = Chord::parse("Insert").unwrap();
    assert_eq!(keys.bind(Action::ConfirmEndTurn, 0, insert), Ok(None));
    h.ctx_mut().set_layout_bindings(RIGHT_HANDED, keys).unwrap();
    h.keys("Space Space");
    assert!(!h.battle_shows("ENEMY PHASE"));
    h.keys("d");
    h.pad("Start");
    assert!(h.battle_shows("Start yes"));
    h.pad("Start");
    assert!(h.battle_shows("ENEMY PHASE"), "{}", h.snapshot_whole());
}

/// The longest battle help bar (an enemy's range shown, the cursor on an
/// enemy) fits the screen on every kind of pad.
#[test]
fn the_longest_help_bar_fits_on_every_pad() {
    for kind in [
        PadKind::Xbox,
        PadKind::PlayStation,
        PadKind::Nintendo,
        PadKind::Generic,
    ] {
        let mut h = Harness::quick_battle();
        h.use_pad(kind);
        // One move, so there is something to rewind; then sweep the map
        // for an enemy and show its range.
        h.pad("South South South").wait(0.5);
        let mut sweep = ["DpadRight", "DpadLeft"].into_iter().cycle();
        'rows: for _ in 0..30 {
            let along = sweep.next().unwrap_or_default();
            for step in 0..40 {
                if h.battle_shows(" range ·") {
                    break 'rows;
                }
                h.pad(if step < 39 { along } else { "DpadUp" });
            }
        }
        h.pad("South");
        let rows = help_rows(&h);
        let help = rows.lines().nth(1).unwrap_or_default();
        assert!(help.contains("hide range"), "{kind:?}: {help}");
        assert!(help.contains("rewind"), "{kind:?}: {help}");
        assert!(help.ends_with("end turn"), "{kind:?}: {help}");
        assert!(help.chars().count() < 100, "{kind:?}: {help}");
    }
}
