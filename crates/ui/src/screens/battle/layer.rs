//! The trigger layer's guide (ticket 1538, `docs/design/controls.md`,
//! *The trigger layer*): while a layer button of the keymap (the right
//! trigger) is held, after a short hold, a small box names what each
//! button does with it. The keymap says which buttons are layer buttons
//! and what their chords do, so nothing here names a button.

use crate::input::{Action, Button, ButtonChord, CHORD_JOIN_TEXT, Device, KEY_ROWS, Keymap};
use crate::prelude::*;
use crate::screen::{Ctx, FrameInput};
use crate::widgets::help::text_with_keys;
use shuyi_ui::input::help_keys::key_name;
use shuyi_ui::text::StyledText;

/// How long a layer button is held before its guide shows, in seconds: a
/// tap (which zooms the map) never flashes it. *Tunable.*
pub const GUIDE_DELAY_S: f32 = 0.3;

/// The guide's title, `{button}` the layer button's name.
pub const GUIDE_TITLE: &str = "battle.layer.title";

/// The layer button held now and for how long, followed from the buttons
/// that go down and up each frame the battle is on top.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LayerHold {
    held: Option<(Button, f32)>,
}

impl LayerHold {
    /// Follows this frame's buttons: a layer button that went down starts
    /// a hold, its release (or a resume, whose buttons may have come up
    /// unheard) ends it, and a hold under way counts the frame's time.
    pub fn tick(&mut self, keymap: &Keymap, input: &FrameInput) {
        if input.resumed() {
            self.held = None;
        }
        if let Some((_, held)) = &mut self.held {
            *held += input.dt();
        }
        if let Some((button, _)) = self.held
            && input.released_buttons().contains(&button)
        {
            self.held = None;
        }
        if let Some(&button) = input
            .pressed_buttons()
            .iter()
            .rev()
            .find(|&&b| keymap.is_layer_button(b))
        {
            self.held = Some((button, 0.0));
        }
    }

    /// Forgets the hold: a screen went over the battle, which won't hear
    /// the button come up.
    pub fn forget(&mut self) {
        self.held = None;
    }

    /// The layer button whose guide shows: held at least
    /// [`GUIDE_DELAY_S`].
    pub fn shown(&self) -> Option<Button> {
        self.held
            .filter(|&(_, held)| held >= GUIDE_DELAY_S)
            .map(|(button, _)| button)
    }
}

/// The trigger layer's guide: its title and a row per button the held
/// layer button gives a second meaning, each that button's name (in a key
/// span) and the name of what it does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerGuideView {
    /// `RT held`, the button in a key span.
    pub title: StyledText,
    /// `X Characters' elements`, one per chord, in the keymap's button
    /// order.
    pub rows: Vec<StyledText>,
}

/// The guide while `button` is held on a pad, its buttons named as that
/// pad names them; `None` off a pad, or with no chord to show.
pub fn view(ctx: &Ctx, button: Button) -> Option<LayerGuideView> {
    let Device::Pad(kind) = ctx.device else {
        return None;
    };
    let named = |b: Button| {
        let mut text = StyledText::new();
        text.push_key(kind.button_name(b));
        text
    };
    let rows: Vec<StyledText> = ctx
        .keymap
        .chords_with(button)
        .into_iter()
        .filter_map(|(partner, actions)| {
            let label = actions.iter().find_map(|&a| label(a))?;
            let mut row = named(partner);
            row.push_plain(" ").push_plain(ctx.text(label));
            Some(row)
        })
        .collect();
    let title = text_with_keys(ctx, GUIDE_TITLE, &[("button", &named(button))]);
    (!rows.is_empty()).then_some(LayerGuideView { title, rows })
}

/// `action`'s key or button, in a key span, for help text: on a pad, a
/// chord with a layer button names that button first (`RT+X`: it is held
/// first), where the engine names a chord's buttons in their fixed order
/// (`X+RT`); otherwise as `{Action}` in the text would.
pub fn keys(ctx: &Ctx, action: Action) -> StyledText {
    let mut text = StyledText::new();
    let layered = match ctx.device {
        Device::Pad(kind) => ctx
            .keymap
            .primary_button(action)
            .and_then(ButtonChord::buttons)
            .and_then(|(a, b)| {
                let layer = |x: Button| ctx.keymap.is_layer_button(x);
                let (first, second) = if layer(a) { (a, b) } else { (b, a) };
                layer(first).then(|| {
                    let join = ctx.text(CHORD_JOIN_TEXT);
                    let [first, second] = [first, second].map(|x| kind.button_name(x));
                    format!("{first}{join}{second}")
                })
            }),
        _ => None,
    };
    text.push_key(&layered.unwrap_or_else(|| key_name(ctx.help_keys(), action)));
    text
}

/// The text key of `action`'s name on the Key bindings screen.
fn label(action: Action) -> Option<&'static str> {
    KEY_ROWS
        .iter()
        .find(|&&(a, _, _)| a == action)
        .map(|&(_, label, _)| label)
}
