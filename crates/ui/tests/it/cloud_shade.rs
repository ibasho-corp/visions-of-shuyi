//! Two effects over one battle map and the Options switch that keeps
//! shade off the units (ticket 1550, `docs/design/look-and-feel.md`,
//! *Cloud shadows*; `docs/design/options.md`, *Cloud shade on units*),
//! through the real game: the Quick Battle names the test shade (a ground
//! effect, as the cloud shadows are) under the test specks.
//!
//! What the battle shows is read from its view; the order and the layers
//! are the sprite skin's look, read from the frame's sprite lines.

use trpg_ui::CloudShade;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;
use trpg_ui::screens::battle::layout::MAP_VIEW;
use trpg_ui::screens::options::{OptionsScreen, Row, ValueView};

use crate::options::launch_with_pictures;
use crate::support::title;

const SHADE: &str = " effects/test_shade.png ";
const SPECKS: &str = " effects/test_drift.png ";
/// The units' pictures under the test skin.
const UNITS: &str = " tilesets/test_units";
/// The ground's pictures under the test skin.
const GROUND: &str = " tilesets/test_auto.png ";

/// The Quick Battle under the test tileset with terrain pictures, past
/// its start panels.
fn quick_battle() -> Harness {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    h.with_map_skin("test_auto");
    h.to_quick_battle().dismiss_battle_start();
    h
}

/// The battle's drifting effects: each one's id and whether it lies under
/// the units.
fn drifts(h: &Harness) -> Vec<(String, bool)> {
    let Some(view) = h.battle_view() else {
        panic!("no battle on screen");
    };
    let drifts = view.drifts.into_iter();
    drifts.map(|d| (d.effect, d.under_units)).collect()
}

/// Where the frame's sprite lines naming `image` are, in drawing order:
/// the first's and the last's place, and their layer (all one).
fn lines_of(h: &Harness, image: &str) -> (usize, usize, &'static str) {
    let frame = h.snapshot_of(MAP_VIEW);
    let sprites = frame.lines().filter(|l| l.contains(" sprite "));
    let at: Vec<(usize, &str)> = sprites
        .enumerate()
        .filter(|(_, l)| l.contains(image))
        .collect();
    let (Some(first), Some(last)) = (at.first(), at.last()) else {
        panic!("no sprite of {image}");
    };
    let layer = if first.1.starts_with("under sprite ") {
        "under"
    } else {
        "over"
    };
    for (_, line) in &at {
        assert!(line.starts_with(&format!("{layer:<5} sprite ")), "{line}");
    }
    (first.0, last.0, layer)
}

/// Where the player's settings put the cloud shade.
fn shade(h: &Harness) -> CloudShade {
    h.game().ctx().settings().game.cloud_shade
}

fn switch(h: &mut Harness, on: bool) {
    let shade = if on {
        CloudShade::OnUnits
    } else {
        CloudShade::GroundOnly
    };
    let saved = h.ctx_mut().change_settings(|s| s.game.cloud_shade = shade);
    assert_eq!(saved, Ok(()));
}

/// A battle naming two effects shows both, the first named at the bottom:
/// the shade is painted after the units' pictures and before the specks,
/// all over the units.
#[test]
fn the_quick_battle_drifts_its_shade_under_its_specks_and_over_the_units() {
    let h = quick_battle();
    assert_eq!(
        drifts(&h),
        [
            ("test_shade".to_owned(), false),
            ("test_drift".to_owned(), false)
        ]
    );
    let view = h.battle_view().expect("a battle");
    assert_ne!(view.drifts[0].seed, view.drifts[1].seed);
    let (units, shade, specks) = (
        lines_of(&h, UNITS),
        lines_of(&h, SHADE),
        lines_of(&h, SPECKS),
    );
    assert_eq!((shade.2, specks.2), ("over", "over"));
    assert!(units.1 < shade.0, "{units:?} {shade:?}");
    assert!(shade.1 < specks.0, "{shade:?} {specks:?}");
}

/// With the switch off the shade lies on the ground only: painted after
/// the ground's pictures and before the units', on the layer under them.
/// The specks, which aren't shade, stay over the units. Turned on again,
/// the frame is the first one.
#[test]
fn with_the_switch_off_the_shade_lies_under_the_units() {
    let mut h = quick_battle();
    let on = h.snapshot_of(MAP_VIEW);
    switch(&mut h, false);
    h.wait(0.0);
    assert_eq!(
        drifts(&h),
        [
            ("test_shade".to_owned(), true),
            ("test_drift".to_owned(), false)
        ]
    );
    let (units, shade, specks) = (
        lines_of(&h, UNITS),
        lines_of(&h, SHADE),
        lines_of(&h, SPECKS),
    );
    assert_eq!((shade.2, specks.2), ("under", "over"));
    assert!(shade.1 < units.0, "{shade:?} {units:?}");
    assert!(units.1 < specks.0, "{units:?} {specks:?}");
    let ground = lines_of(&h, GROUND);
    assert!(ground.0 < shade.0, "{ground:?} {shade:?}");
    // The same copies of the same frame, only lower.
    let off = h.snapshot_of(MAP_VIEW);
    let count = |frame: &str| frame.lines().filter(|l| l.contains(SHADE)).count();
    assert_eq!(count(&off), count(&on));
    assert_ne!(off, on);
    // What happens on the map is the same either way.
    let text = h.map_text();
    switch(&mut h, true);
    h.wait(0.0);
    assert_eq!(h.map_text(), text);
    assert_eq!(h.snapshot_of(MAP_VIEW), on);
}

/// The Options row's value, and whether the cursor is on it.
fn row(h: &Harness) -> Option<(ValueView, bool)> {
    let screen = h.game().screen::<OptionsScreen>()?;
    let view = screen.view(h.game().ctx());
    view.row(Row::CloudShade)
        .map(|r| (r.value.clone(), r.focused))
}

fn says(text: &str) -> ValueView {
    ValueView::Text {
        text: text.to_owned(),
        adjustable: true,
    }
}

/// With pictures, Options has the row, On for a new player. Turned off
/// from a battle's Options and kept, the battle's shade is under its
/// units at once, and the next launch remembers it.
#[test]
fn options_has_the_switch_and_it_is_kept_and_saved() {
    let mut h = launch_with_pictures(None);
    assert_eq!(shade(&h), CloudShade::OnUnits);
    h.to_quick_battle().dismiss_battle_start();
    assert_eq!(drifts(&h)[0], ("test_shade".to_owned(), false));
    // The map menu: Units, Objective, Guides, Options.
    h.keys("d Down Down Down f");
    assert_eq!(h.screens().last(), Some(&"options"));
    assert_eq!(row(&h), Some((says("On"), false)));
    for _ in 0..Row::ALL.len() {
        if row(&h).is_some_and(|(_, focused)| focused) {
            break;
        }
        h.keys("Down");
    }
    assert_eq!(row(&h), Some((says("On"), true)));
    // Confirm flips a switch.
    h.keys("f");
    assert_eq!(row(&h), Some((says("Off"), true)));
    assert_eq!(shade(&h), CloudShade::GroundOnly);
    // Leaving asks; two left of Back is Keep (0839).
    h.keys("d Left Left f");
    assert_eq!(h.screens().last(), Some(&"battle"));
    assert_eq!(
        drifts(&h),
        [
            ("test_shade".to_owned(), true),
            ("test_drift".to_owned(), false)
        ]
    );

    let mut h = launch_with_pictures(Some(h.into_storage()));
    assert_eq!(shade(&h), CloudShade::GroundOnly);
    h.to_quick_battle().dismiss_battle_start();
    assert_eq!(drifts(&h)[0], ("test_shade".to_owned(), true));
}

/// Without pictures there are no cloud shadows to switch: no row.
#[test]
fn without_pictures_options_has_no_switch() {
    let mut h = title();
    h.keys("Down Down f");
    assert_eq!(h.screens(), ["title", "options"]);
    assert_eq!(row(&h), None);
}
