//! Tests of the trigger layer on the battle screen (ticket 1538,
//! `docs/design/controls.md`, *The trigger layer*). The game puts no
//! action on the layer, so here the player has bound Auto-end to it: the
//! right trigger held, the left face button switches auto-end; tapped
//! alone, the trigger still zooms the map; the left face button alone
//! still switches the danger zone; a guide shows while the trigger is held.

use super::layer::{GUIDE_DELAY_S, LayerHold};
use super::*;
use crate::harness::{FRAME_DT, Harness};
use crate::input::{Button, ButtonChord, Device, PadKind};
use crate::screen::tests::ctx;
use crate::settings::MapZoom;

const XBOX: PadKind = PadKind::Xbox;

/// Puts Auto-end on the layer: the right trigger and the left face button.
fn bind_the_layer(c: &mut Ctx) {
    let mut buttons = c.pad_bindings();
    let chord = ButtonChord::pair(Button::RightTrigger, Button::West).expect("a chord");
    let moved = buttons.bind(Action::ToggleAutoEnd, 0, chord);
    assert_eq!(moved, Ok(None));
    c.set_pad_bindings(buttons).expect("saved");
}

/// The Quick Battle under the test tileset (which can zoom), Auto-end on
/// the layer, with a pad pressed once so the help names its buttons.
fn on_a_pad() -> Harness {
    let mut h = Harness::quick_battle();
    bind_the_layer(h.ctx_mut());
    h.with_map_skin("sprite").wait(FRAME_DT);
    h.use_pad(XBOX).pad("DpadRight DpadLeft");
    h
}

fn auto_end(h: &Harness) -> bool {
    h.battle().expect("a battle").auto_end()
}

fn zoom(h: &Harness) -> Option<MapZoom> {
    h.game().ctx().game.map_skin.zoom()
}

fn guide(h: &Harness) -> Option<layer::LayerGuideView> {
    let battle = h.battle().expect("a battle");
    battle.view(h.game().ctx()).layer_guide
}

#[test]
fn the_trigger_held_and_the_left_face_button_do_the_layers_action() {
    let mut h = on_a_pad();
    assert!(!auto_end(&h));
    // Held well past the chord window before the face button.
    h.pad_down("RightTrigger", XBOX).wait(0.5);
    h.pad("West");
    assert!(auto_end(&h));
    // Again, in the same hold.
    h.pad("West");
    assert!(!auto_end(&h));
    h.pad_up("RightTrigger").wait(0.2);
    // Neither the zoom nor the danger zone moved.
    assert_eq!(zoom(&h), Some(MapZoom::X4));
    assert!(h.battle_shows("X danger zone: OFF"));
}

#[test]
fn the_trigger_tapped_or_held_alone_still_zooms() {
    let mut h = on_a_pad();
    h.pad("RightTrigger");
    assert_eq!(zoom(&h), Some(MapZoom::X2));
    // Held, nothing until it is let go.
    h.pad_down("RightTrigger", XBOX).wait(0.5);
    assert_eq!(zoom(&h), Some(MapZoom::X2));
    h.pad_up("RightTrigger");
    assert_eq!(zoom(&h), Some(MapZoom::X4));
    assert!(!auto_end(&h));
}

#[test]
fn the_left_face_button_alone_still_switches_the_danger_zone() {
    let mut h = on_a_pad();
    h.pad("West");
    assert!(h.battle_shows("X danger zone: ON"));
    assert!(!auto_end(&h));
    assert_eq!(zoom(&h), Some(MapZoom::X4));
}

#[test]
fn the_guide_shows_after_a_short_hold_and_goes_on_release() {
    let mut h = on_a_pad();
    h.pad_down("RightTrigger", XBOX);
    assert_eq!(guide(&h), None, "not at once: a tap never flashes it");
    h.wait(GUIDE_DELAY_S);
    let shown = guide(&h).expect("the guide, after the hold");
    assert_eq!(shown.title.plain(), "RT held");
    let rows: Vec<String> = shown.rows.iter().map(StyledText::plain).collect();
    assert_eq!(rows, ["X Auto-end on/off"]);
    // A chord keeps it up while the trigger is held.
    h.pad("West");
    assert!(guide(&h).is_some());
    h.pad_up("RightTrigger");
    assert_eq!(guide(&h), None);
}

#[test]
fn the_guide_names_the_buttons_of_the_pad_in_use() {
    let rows = |kind| {
        let mut h = Harness::quick_battle();
        bind_the_layer(h.ctx_mut());
        h.use_pad(kind).pad("DpadRight DpadLeft");
        h.pad_down("RightTrigger", kind).wait(GUIDE_DELAY_S);
        let shown = guide(&h).expect("the guide");
        let mut text = vec![shown.title.plain()];
        text.extend(shown.rows.iter().map(StyledText::plain));
        text
    };
    assert_eq!(rows(XBOX), ["RT held", "X Auto-end on/off"]);
    assert_eq!(rows(PadKind::PlayStation), ["R2 held", "□ Auto-end on/off"]);
    assert_eq!(rows(PadKind::Nintendo), ["ZR held", "Y Auto-end on/off"]);
}

#[test]
fn the_guide_is_only_for_a_pad_with_something_on_the_layer() {
    let mut c = ctx();
    c.device = Device::Pad(XBOX);
    // The game's own buttons: nothing is on the layer.
    assert_eq!(layer::view(&c, Button::RightTrigger), None);
    bind_the_layer(&mut c);
    assert!(layer::view(&c, Button::RightTrigger).is_some());
    // A button that is no layer's has no chords to show.
    assert_eq!(layer::view(&c, Button::LeftTrigger), None);
    c.device = Device::Keyboard;
    assert_eq!(layer::view(&c, Button::RightTrigger), None);
}

/// One frame of `dt` seconds in which `down` went down and `up` came up.
fn frame(dt: f32, down: &[Button], up: &[Button]) -> FrameInput {
    FrameInput::new(vec![], dt, vec![]).with_buttons(down.to_vec(), up.to_vec())
}

#[test]
fn a_hold_counts_from_the_press_and_ends_on_release_or_a_resume() {
    let keymap = ctx().keymap;
    let mut hold = LayerHold::default();
    let rt = Button::RightTrigger;
    // A button that is no layer's starts nothing.
    hold.tick(&keymap, &frame(1.0, &[Button::West], &[]));
    hold.tick(&keymap, &frame(1.0, &[], &[]));
    assert_eq!(hold.shown(), None);
    // Pressed: counted from the next frame.
    hold.tick(&keymap, &frame(1.0, &[rt], &[]));
    assert_eq!(hold.shown(), None);
    hold.tick(&keymap, &frame(GUIDE_DELAY_S, &[], &[]));
    assert_eq!(hold.shown(), Some(rt));
    // Another button let go: still held.
    hold.tick(&keymap, &frame(0.1, &[], &[Button::West]));
    assert_eq!(hold.shown(), Some(rt));
    hold.tick(&keymap, &frame(0.1, &[], &[rt]));
    assert_eq!(hold.shown(), None);
    // A resume forgets it: its release may have gone unheard.
    hold.tick(&keymap, &frame(0.0, &[rt], &[]));
    hold.tick(&keymap, &frame(1.0, &[], &[]));
    assert_eq!(hold.shown(), Some(rt));
    hold.tick(
        &keymap,
        &FrameInput::new(vec![], 1.0, vec![]).with_resumed(true),
    );
    assert_eq!(hold.shown(), None);
    // So does a screen over the battle.
    hold.tick(&keymap, &frame(0.0, &[rt], &[]));
    hold.tick(&keymap, &frame(1.0, &[], &[]));
    hold.forget();
    assert_eq!(hold.shown(), None);
}
