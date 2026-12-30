//! Scripted tests of rebinding controller buttons through the real game
//! (ticket 0816, `docs/design/controls.md` *Rebinding buttons*): the Key
//! bindings screen's controller side, opened from the Options screen's
//! "Key bindings" row (0805) and used with a controller only.
//!
//! Rows, top to bottom: the keyboard / controller switch, Cursor up, down,
//! left, right, Confirm, Cancel, End turn, Select, Confirm end turn,
//! Previous / Next ready unit, Unit info, …, Restore defaults.
//!
//! What the screen shows is read from its view
//! (`KeyBindingsScreen::view`: plain data), not from the glyphs a skin
//! painted; the snapshots pin the glyph look.

use insta::assert_snapshot;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::input::{Action, Button, Device, PadBindings, PadKind};
use trpg_ui::screen::KEYBINDINGS_KEY;
use trpg_ui::screens::key_bindings::{KeyBindingsScreen, KeyBindingsView, SlotView};
use trpg_ui::{MemoryStorage, Storage};

/// From the first row down to Confirm, and to Unit info.
const TO_CONFIRM: &str = "DpadDown DpadDown DpadDown DpadDown";
const TO_INFO: &str = "DpadDown DpadDown DpadDown DpadDown DpadDown DpadDown DpadDown \
                       DpadDown DpadDown DpadDown DpadDown";

/// The Key bindings screen, opened from Options with a pad of `kind`: on
/// its controller side.
fn open(kind: PadKind) -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.use_pad(kind);
    reopen(&mut h);
    h
}

/// Opens the screen from the title (on New Game) with the default cursor
/// buttons and the button now on Confirm: Options is two rows down (past
/// Quick Battle), and Key bindings three rows up from the Options screen's
/// first (round past Restore defaults and Reset tips).
fn reopen(h: &mut Harness) {
    h.pad("DpadDown DpadDown");
    reopen_from_options(h);
}

/// [`reopen`] from the title still on its Options item (the screen was
/// closed back to it).
fn reopen_from_options(h: &mut Harness) {
    let confirm = h.game().ctx().keymap.primary_button(Action::Confirm);
    let confirm = confirm.map_or_default(|b| b.to_string());
    h.pad(&format!("{confirm} DpadUp DpadUp DpadUp {confirm}"));
    assert_eq!(h.screens(), ["title", "options", "key_bindings"]);
}

fn buttons(h: &Harness) -> PadBindings {
    h.game().ctx().pad_bindings()
}

fn default_buttons(h: &Harness) -> PadBindings {
    PadBindings::defaults(&h.game().ctx().game.content.keymap)
}

/// `action`'s button slots as names, `-` for empty.
fn slots(h: &Harness, action: Action) -> [String; 3] {
    buttons(h)
        .slots(action)
        .map(|b| b.map_or_else(|| "-".to_owned(), |b| b.to_string()))
}

/// The Key bindings screen on the stack, as it shows itself now.
fn view(h: &Harness) -> KeyBindingsView {
    let screen = h.game().screen::<KeyBindingsScreen>();
    screen
        .unwrap_or_else(|| panic!("no key bindings screen"))
        .view(h.game().ctx())
}

/// What `action`'s slots show: the button's name as the pad names it, `-`
/// for an empty slot, and the prompt for the one waiting for a button.
fn shown(h: &Harness, action: Action) -> Vec<String> {
    let view = view(h);
    let row = view.row(action);
    let row = row.unwrap_or_else(|| panic!("no row for {action:?}"));
    let text = |slot: &SlotView| match slot {
        SlotView::Empty => "-".to_owned(),
        SlotView::Bound(name) | SlotView::Capturing(name) => name.clone(),
        other => panic!("a slot this test doesn't know: {other:?}"),
    };
    row.slots.iter().map(text).collect()
}

/// Whether one of `action`'s slots shows `text`.
fn has(h: &Harness, action: Action, text: &str) -> bool {
    shown(h, action).iter().any(|s| s == text)
}

/// The help line.
fn help(h: &Harness) -> String {
    view(h).help.plain()
}

#[test]
fn the_controller_side_snapshot() {
    let h = open(PadKind::Xbox);
    assert_eq!(shown(&h, Action::CursorUp), ["↑", "L-stick ↑", "-"]);
    assert_eq!(help(&h), "D-pad/L-stick move · A change · B back");
    assert_snapshot!(h.snapshot());
}

#[test]
fn the_choices_and_the_capture_prompt_snapshots() {
    let mut h = open(PadKind::PlayStation);
    h.pad(TO_INFO).pad("DpadRight South");
    assert_snapshot!("choices_playstation", h.snapshot());
    h.pad("South");
    assert!(has(&h, Action::Info, "Press a button…"));
    assert_eq!(help(&h), "Press a button… · hold any button to cancel");
    assert_snapshot!("capture_prompt_playstation", h.snapshot());
}

/// Acceptance: the screen can be used start to finish with pad events
/// only, and a turn played with the new button.
#[test]
fn a_rebound_button_plays_a_battle() {
    let mut h = open(PadKind::Xbox);
    h.pad(TO_CONFIRM)
        .pad("South South RightStickPress East East");
    assert_eq!(h.screens(), ["title"]);
    assert_eq!(slots(&h, Action::Confirm), ["RightStickPress", "-", "-"]);
    // Quick Battle (one up from Options) with the new Confirm (through
    // Preparations: left wraps to `Fight!`), and the same with the
    // keyboard.
    h.pad("DpadUp RightStickPress DpadLeft RightStickPress RightStickPress RightStickPress");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    let mut keys = Harness::quick_battle();
    assert_eq!(h.cursor_tile(), keys.cursor_tile());
    // Pick the unit under the cursor and move it one tile.
    h.pad("RightStickPress DpadRight RightStickPress");
    keys.keys("f Right f");
    assert_eq!(h.cursor_tile(), keys.cursor_tile());
    assert_eq!(
        h.snapshot_as(Device::Keyboard),
        keys.snapshot_as(Device::Keyboard)
    );
    // The old button does nothing any more.
    let before = h.snapshot_whole();
    h.pad("South");
    assert_eq!(h.snapshot_whole(), before);
    // The help bar names the new button.
    assert!(h.snapshot_whole().contains("RS "), "{}", h.snapshot_whole());
}

#[test]
fn a_stick_direction_can_be_bound_like_a_button() {
    let mut h = open(PadKind::Xbox);
    // Cursor up's third slot: the right stick pushed up.
    h.pad("DpadRight DpadRight South South RightStickUp");
    assert!(has(&h, Action::CursorUp, "R-stick ↑"));
    h.pad("East");
    assert_eq!(
        slots(&h, Action::CursorUp),
        ["DpadUp", "LeftStickUp", "RightStickUp"]
    );
    // It moves the debug menu's cursor up, from "Key bindings".
    let before = h.snapshot_whole();
    h.pad("RightStickUp");
    assert_ne!(h.snapshot_whole(), before);
    h.pad("DpadDown");
    assert_eq!(h.snapshot_whole(), before);
}

/// Acceptance: edits persist across a restart.
#[test]
fn edited_buttons_survive_a_restart() {
    let mut h = open(PadKind::Xbox);
    h.pad(TO_CONFIRM)
        .pad("DpadRight South South RightStickPress East East");
    let edited = buttons(&h);
    assert_eq!(
        slots(&h, Action::Confirm),
        ["South", "RightStickPress", "-"]
    );
    let mut h = Harness::with_storage(h.into_storage());
    assert_eq!(buttons(&h), edited);
    h.pad("RightStickPress");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
    h.pad("East");
    // The screen shows the saved buttons when opened again, and Restore
    // defaults (one down from the last row) puts the defaults back.
    reopen(&mut h);
    assert_eq!(shown(&h, Action::Confirm), ["A", "RS", "-"]);
    h.pad("DpadUp DpadUp South");
    let question = view(&h).question.map(|q| q.text);
    assert_eq!(question.as_deref(), Some("Restore the default buttons?"));
    h.pad("South East East");
    assert_eq!(buttons(&h), default_buttons(&h));
    let h = Harness::with_storage(h.into_storage());
    assert_eq!(buttons(&h), default_buttons(&h));
}

/// Acceptance: an old `version: 1` config loads with the default buttons.
#[test]
fn a_version_1_config_keeps_its_keys_and_gets_the_default_buttons() {
    let old = "PlayerKeys(version: 1, layouts: {\"RightHanded\": {\"Info\": [Some(\"g\")]}})";
    let mut storage = MemoryStorage::new();
    storage.write("layout", "RightHanded").ok();
    storage.write(KEYBINDINGS_KEY, old).ok();
    let mut h = Harness::with_storage(Box::new(storage));
    let ctx = h.game().ctx();
    assert_eq!(buttons(&h), default_buttons(&h));
    assert!(ctx.player_keys().is_custom(RIGHT_HANDED));
    let info = ctx.keymap.primary(Action::Info).map(|c| c.to_string());
    assert_eq!(info.as_deref(), Some("g"));
    // The default buttons work.
    h.pad("South");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
}

/// A config that still binds an action the game no longer has (ticket
/// 1769) keeps every other key and button, and the action's go free.
#[test]
fn a_config_with_an_action_the_game_no_longer_has_keeps_the_rest() {
    let old = "PlayerKeys(version: 2, layouts: {\"RightHanded\": {\"Info\": [Some(\"g\")], \
               \"GoneAction\": [Some(\"2\")]}}, pad: Some({\"Info\": [Some(\"Select\")], \
               \"GoneAction\": [Some(\"RightTrigger+West\")]}))";
    let mut storage = MemoryStorage::new();
    storage.write("layout", "RightHanded").ok();
    storage.write(KEYBINDINGS_KEY, old).ok();
    let mut h = Harness::with_storage(Box::new(storage));
    assert_eq!(slots(&h, Action::Info), ["Select", "-", "-"]);
    let keymap = &h.game().ctx().keymap;
    let info = keymap.primary(Action::Info).map(|c| c.to_string());
    assert_eq!(info.as_deref(), Some("g"));
    assert_eq!(keymap.chords_with(Button::RightTrigger), []);
    h.pad("South");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
}

/// With the keyboard, the controller side is one move away, and the
/// keyboard's own keys clear a slot and back out of a capture.
#[test]
fn the_keyboard_can_edit_the_buttons_from_the_switch_row() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.keys("Down Down f Up Up Up f");
    assert_eq!(view(&h).columns[0], "Key 1");
    h.keys("Up Right");
    assert_eq!(view(&h).columns[0], "Button 1");
    assert_eq!(
        help(&h),
        "Left/Right keyboard or controller · arrows move · d back"
    );
    assert_snapshot!(h.snapshot());
    // Confirm goes straight to the prompt; Escape backs out.
    h.keys("Down f");
    assert!(has(&h, Action::CursorUp, "Press a button…"));
    h.keys("Escape");
    assert!(!has(&h, Action::CursorUp, "Press a button…"));
    // Delete empties a button slot; a button tapped at the prompt goes in.
    h.keys("Right Delete");
    assert!(!has(&h, Action::CursorUp, "L-stick ↑"));
    h.keys("f").pad("RightStickUp");
    // The pad was used last now: the buttons are named as it names them.
    assert!(has(&h, Action::CursorUp, "R-stick ↑"));
    h.keys("d");
    assert_eq!(slots(&h, Action::CursorUp), ["DpadUp", "RightStickUp", "-"]);
}

#[test]
fn every_glyph_drawn_is_in_the_font() {
    let font = trpg_content::font::load().unwrap_or_default();
    for kind in [PadKind::Xbox, PadKind::PlayStation, PadKind::Nintendo] {
        let mut h = open(kind);
        h.pad("South");
        let snap = h.snapshot_whole();
        let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
        for g in glyphs.chars().filter(|&c| c != '\n') {
            assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
        }
    }
}
