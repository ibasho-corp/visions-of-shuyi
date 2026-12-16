//! Scripted tests of the Key bindings screen through the real game (ticket
//! 0815, `docs/design/controls.md` *Rebinding keys*), opened from the
//! Options screen's "Key bindings" row (0805).
//!
//! Rows, top to bottom: Cursor up, down, left, right, Confirm, Cancel, End
//! turn, Select, Confirm end turn, Previous / Next ready unit, Unit info, …,
//! Restore defaults, the keyboard / controller switch (one `Up` from the
//! first row). The controller side is tested in `rebind_buttons.rs`.
//!
//! What a row holds is read from the screen's view
//! (`KeyBindingsScreen::view`: plain data), not from the glyphs a skin
//! painted; the snapshots pin the glyph look.

use insta::assert_snapshot;
use trpg_ui::harness::Harness;
use trpg_ui::input::{Action, Chord, Device, Layout, LayoutBindings};
use trpg_ui::input::{LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::screens::battle::split_keys::{end_turn_accept_actions, select_action};
use trpg_ui::screens::key_bindings::{KeyBindingsScreen, KeyBindingsView, SlotView};
use trpg_ui::screens::options::OptionsScreen;

/// From the first row down to Confirm, and to Unit info.
const TO_CONFIRM: &str = "Down Down Down Down";
const TO_INFO: &str = "Down Down Down Down Down Down Down Down Down Down Down";

fn chord(s: &str) -> Chord {
    Chord::parse(s).unwrap_or_else(|e| panic!("{e}"))
}

/// A later launch with `layout`, on the Key bindings screen.
fn open(layout: Layout) -> Harness {
    let mut h = Harness::with_layout(layout);
    reopen(&mut h);
    h
}

/// Opens the screen from the title, with `h`'s current keys: Options is
/// two rows under New Game (past Quick Battle), and Key bindings three
/// rows up from the Options screen's first (round past Restore defaults
/// and Reset tips).
fn reopen(h: &mut Harness) {
    let km = h.game().ctx().keymap.clone();
    let key = |a| km.primary(a).map_or_default(|c| c.to_string());
    let (up, down) = (key(Action::CursorUp), key(Action::CursorDown));
    let confirm = key(Action::Confirm);
    h.keys(&format!("{down} {down} {confirm} {up} {up} {up} {confirm}"));
    assert_eq!(h.screens(), ["title", "options", "key_bindings"]);
}

fn bindings(h: &Harness, layout: Layout) -> LayoutBindings {
    h.game().ctx().layout_bindings(layout)
}

fn defaults(h: &Harness, layout: Layout) -> LayoutBindings {
    LayoutBindings::defaults(&h.game().ctx().game.content.keymap, layout)
}

/// The Key bindings screen on the stack, as it shows itself now.
fn view(h: &Harness) -> KeyBindingsView {
    let screen = h.game().screen::<KeyBindingsScreen>();
    screen
        .unwrap_or_else(|| panic!("no key bindings screen"))
        .view(h.game().ctx())
}

/// What `action`'s slots show: the key's name, `-` for an empty slot, and
/// the prompt for the one waiting for a key.
fn slots(h: &Harness, action: Action) -> Vec<String> {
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
fn shows(h: &Harness, action: Action, text: &str) -> bool {
    slots(h, action).iter().any(|s| s == text)
}

/// Whether `action` has nothing in any slot (the screen says `! not
/// mapped`).
fn unmapped(h: &Harness, action: Action) -> bool {
    view(h).row(action).is_some_and(|r| r.unmapped)
}

/// The message under the panel; empty if none.
fn message(h: &Harness) -> String {
    view(h).message.unwrap_or_default()
}

/// The question the Options screen is asking, if any.
fn options_question(h: &Harness) -> Option<String> {
    let screen = h.game().screen::<OptionsScreen>()?;
    screen.view(h.game().ctx()).question.map(|q| q.text)
}

#[test]
fn the_list_snapshot() {
    let h = open(RIGHT_HANDED);
    assert_snapshot!(h.snapshot());
}

/// The list is longer than the panel: `Up` from the first row goes round
/// to the switch, then Restore defaults, then the world map's last row, and
/// the panel scrolls to show each (ticket 1198).
#[test]
fn the_list_fits_to_its_bottom() {
    // On the 160 × 45 console (ticket 0267) the whole list shows at once,
    // its last rows with it.
    let mut h = open(RIGHT_HANDED);
    assert!(h.snapshot().contains("Restore defaults"));
    h.keys("Up Up Up");
    let bottom = h.snapshot();
    assert!(bottom.contains("On the world map"));
    assert!(bottom.contains("Your army"));
    assert!(bottom.contains("Find"));
    assert_snapshot!(bottom);
}

#[test]
fn the_left_handed_list_shows_that_layouts_keys() {
    let h = open(LEFT_HANDED);
    assert_eq!(view(&h).switch.unwrap().keyboard, "Keyboard · Left-handed");
    assert!(shows(&h, Action::Confirm, "j"));
    assert!(shows(&h, Action::CursorUp, "w"));
}

#[test]
fn the_capture_prompt_snapshot() {
    let mut h = open(RIGHT_HANDED);
    h.keys(TO_CONFIRM).keys("Right f");
    assert_eq!(slots(&h, Action::Confirm), ["f", "Press a key…", "-"]);
    assert_snapshot!(h.snapshot());
}

/// The Debug key can't be bound in a build with debug tools, and doesn't
/// open the debug menu over this screen.
#[test]
fn the_debug_key_is_refused_while_capturing() {
    let mut h = open(RIGHT_HANDED);
    h.keys("F2");
    assert_eq!(h.top_screen(), "key_bindings");
    h.keys("f F2");
    assert_eq!(h.top_screen(), "key_bindings");
    if trpg_ui::screen::DEBUG_TOOLS {
        assert_eq!(message(&h), "That key can't be used");
        assert!(shows(&h, Action::CursorUp, "Press a key…"));
    }
}

/// Ticket 1390: the pause and step keys are kept like the Debug key. In a
/// build with the debug menu, pressed at `Press a key…` with the debug
/// tools off they are refused and the slot keeps waiting; with them on,
/// the pause key holds the game (the screen with it) and runs it again,
/// and the slot is still waiting. Neither ends on a slot.
#[test]
fn the_pause_and_step_keys_are_refused_while_capturing() {
    for key in ["F3", "F4"] {
        let mut h = open(RIGHT_HANDED);
        h.ctx_mut().debug_tools = false;
        h.keys(&format!("f {key}"));
        assert_eq!(h.top_screen(), "key_bindings");
        if trpg_ui::screen::DEBUG_TOOLS {
            assert_eq!(message(&h), "That key can't be used", "{key}");
            assert!(shows(&h, Action::CursorUp, "Press a key…"), "{key}");
        }
        assert_eq!(bindings(&h, RIGHT_HANDED), defaults(&h, RIGHT_HANDED));
    }
    let mut h = open(RIGHT_HANDED);
    h.keys("f F3 F4 F3");
    assert!(!h.ctx().debug_view.paused());
    assert_eq!(h.top_screen(), "key_bindings");
    assert!(shows(&h, Action::CursorUp, "Press a key…"));
    assert_eq!(bindings(&h, RIGHT_HANDED), defaults(&h, RIGHT_HANDED));
}

/// Acceptance: the keys the screen was opened with steer it, even after
/// every cursor key has been moved to other actions.
#[test]
fn navigation_survives_moving_every_cursor_key_away() {
    let mut h = open(RIGHT_HANDED);
    // Unit info takes Up, Down and Left; Rewind (three rows on) takes Right.
    h.keys(TO_INFO).keys("f Up Right f Down Right f Left");
    h.keys("Down Down Down f Right");
    let cursors = [
        Action::CursorUp,
        Action::CursorDown,
        Action::CursorLeft,
        Action::CursorRight,
    ];
    for cursor in cursors {
        assert!(unmapped(&h, cursor), "{cursor:?}");
    }
    h.keys("d");
    assert_eq!(message(&h), "Give Cursor up a key first");
    // The arrows still move: back up to the cursor rows to give them
    // `i` `k` `j` `l`. Rewind is 14 rows below Cursor up.
    h.keys("Up Up Up Up Up Up Up Up Up Up Up Up Up Up");
    h.keys("f i Down f k Down f j Down f l");
    h.keys("d");
    assert_eq!(h.screens(), ["title", "options"]);
    let keymap = &h.game().ctx().keymap;
    assert_eq!(keymap.primary(Action::CursorUp), Some(chord("i")));
    assert_eq!(keymap.primary(Action::CursorRight), Some(chord("l")));
    assert_eq!(keymap.action(chord("Up")), Some(Action::Info));
    // In the game the new keys steer: `k` is Cursor down on the Options
    // screen (from "Key bindings" past Reset tips to Restore defaults,
    // which asks first), and the arrows no longer move there.
    h.keys("Down k k f");
    assert_eq!(h.top_screen(), "options");
    assert_eq!(
        options_question(&h).as_deref(),
        Some("Restore every option to its default?")
    );
}

/// Sign-off: Select and Confirm end turn get their own keys.
#[test]
fn the_optional_split_keys_can_be_given_keys() {
    let mut h = open(RIGHT_HANDED);
    // Select is 7 rows down, Confirm end turn the next.
    h.keys("Down Down Down Down Down Down Down f g Down f Insert d d");
    let keymap = &h.game().ctx().keymap;
    assert_eq!(select_action(keymap, Device::Keyboard), Action::Select);
    assert_eq!(keymap.action(chord("g")), Some(Action::Select));
    assert_eq!(
        end_turn_accept_actions(keymap, Device::Keyboard),
        [Action::ConfirmEndTurn, Action::Confirm]
    );
}

#[test]
fn every_glyph_drawn_is_in_the_font() {
    let font = trpg_content::font::load().unwrap_or_default();
    let mut h = open(RIGHT_HANDED);
    h.keys("f");
    let snap = h.snapshot();
    let glyphs = snap.split("\n--- colours ---").next().unwrap_or("");
    for g in glyphs.chars().filter(|&c| c != '\n') {
        assert!(font.glyph_rect(g).is_some(), "{g:?} missing from the font");
    }
}
