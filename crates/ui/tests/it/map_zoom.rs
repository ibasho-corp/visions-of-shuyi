//! The Zoom map key (tickets 0439 and 1522, `docs/design/look-and-feel.md`,
//! *Zoom*): under a skin that paints the whole map from pictures it
//! switches the battle map between 4× and 2×, the cursor's tile stays in
//! view, and the game remembers the choice. Played on the generated test
//! tileset (24 px tiles: as many as the map area's pixels hold at 2×, and
//! at 4×).

use insta::assert_snapshot;
use trpg_content::keymap::ActionSet;
use trpg_core::Pos;
use trpg_ui::harness::{FRAME_DT, Harness};
use trpg_ui::input::{Action, Chord, PadKind};
use trpg_ui::input::{LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::screens::battle::layout::MAP_VIEW;
use trpg_ui::settings::MapZoom;

/// The tiles the test tileset shows at 2× and at 4×: its 24 px tiles, 48
/// px and 96 px, in the map area's pixels (8 × 16 a cell).
const VIEW_X2: (i32, i32) = (MAP_VIEW.w * 8 / 48, MAP_VIEW.h * 16 / 48);
const VIEW_X4: (i32, i32) = (MAP_VIEW.w * 8 / 96, MAP_VIEW.h * 16 / 96);

/// The Quick Battle (a 14 × 8 map) under the skin `skin`, past
/// Preparations and its `PLAYER PHASE` banner, with the game `h`, reached
/// with `keys`.
fn battle_with(mut h: Harness, skin: &str, keys: &str) -> Harness {
    h.with_map_skin(skin);
    h.keys(keys);
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h
}

/// The Quick Battle under the skin `skin`, with the game `h` and the
/// right-handed layout's keys.
fn battle_in(mut h: Harness, skin: &str) -> Harness {
    h.with_map_skin(skin);
    h.to_quick_battle().dismiss_battle_start();
    h
}

/// A new game's Quick Battle under the skin `skin`.
fn skinned_battle(skin: &str) -> Harness {
    battle_in(Harness::with_layout(RIGHT_HANDED), skin)
}

/// The zoom in the player's settings.
fn saved_zoom(h: &Harness) -> MapZoom {
    h.game().ctx().settings().game.map_zoom
}

/// The zoom the map is painted at, if its skin can zoom.
fn skin_zoom(h: &Harness) -> Option<MapZoom> {
    h.game().ctx().game.map_skin.zoom()
}

/// How many tiles the map scene shows.
fn view(h: &Harness) -> (i32, i32) {
    h.map_scene().map_or((0, 0), |scene| scene.size)
}

/// Whether the cursor's tile is in the view.
fn cursor_in_view(h: &Harness) -> bool {
    let scene = h.map_scene();
    scene
        .zip(h.cursor_tile())
        .is_some_and(|(s, tile)| s.contains(tile))
}

/// The row of the toggles' state, above the help bar.
fn status(h: &Harness) -> String {
    let buf = h.game().buffer();
    let row: String = (0..trpg_ui::console::PC_COLS)
        .map(|x| buf.get(x, MAP_VIEW.h).map_or(' ', |c| c.glyph))
        .collect();
    row.trim().to_owned()
}

/// `key` pressed `times` times.
fn presses(key: &str, times: usize) -> String {
    vec![key; times].join(" ")
}

#[test]
fn the_default_key_switches_between_the_two_zooms() {
    let mut h = skinned_battle("sprite");
    // A new player starts at 4×.
    assert_eq!(
        (saved_zoom(&h), skin_zoom(&h)),
        (MapZoom::X4, Some(MapZoom::X4))
    );
    assert_eq!(view(&h), VIEW_X4);
    assert!(status(&h).starts_with("q zoom: 4× · "), "{}", status(&h));
    let state = h.battle().map(|b| b.state().clone());
    let cursor = h.cursor_tile();
    h.clear_audio().keys("q");
    assert_eq!(
        (saved_zoom(&h), skin_zoom(&h)),
        (MapZoom::X2, Some(MapZoom::X2))
    );
    assert_eq!(view(&h), VIEW_X2);
    assert!(status(&h).starts_with("q zoom: 2× · "), "{}", status(&h));
    h.keys("q");
    assert_eq!(
        (saved_zoom(&h), skin_zoom(&h)),
        (MapZoom::X4, Some(MapZoom::X4))
    );
    assert_eq!(view(&h), VIEW_X4);
    // Only the view changed: the same battle, the cursor on the same
    // tile, and nothing heard.
    assert_eq!(h.battle().map(|b| b.state().clone()), state);
    assert_eq!(h.cursor_tile(), cursor);
    assert!(h.sounds().is_empty(), "{:?}", h.sounds());
}

/// At each corner of the map, the cursor's tile is in the view after
/// every switch (at 4× `test_wide`'s 20-tile map is wider than the view).
#[test]
fn the_cursors_tile_stays_in_view_at_every_corner_of_the_map() {
    let corners = [
        ("Left", "Up", Pos::new(0, 0)),
        ("Right", "Up", Pos::new(19, 0)),
        ("Right", "Down", Pos::new(19, 5)),
        ("Left", "Down", Pos::new(0, 5)),
    ];
    for (across, down, corner) in corners {
        let mut h = wide_battle("sprite");
        h.keys(&presses(across, 20)).keys(&presses(down, 6));
        assert_eq!(h.cursor_tile(), Some(corner));
        for zoom in [MapZoom::X2, MapZoom::X4, MapZoom::X2, MapZoom::X4] {
            h.keys("q");
            assert_eq!(skin_zoom(&h), Some(zoom), "{corner:?}");
            assert_eq!(h.cursor_tile(), Some(corner));
            assert!(cursor_in_view(&h), "{corner:?} at {zoom:?}");
            // And a frame later, once the camera is fitted to the view.
            h.wait(FRAME_DT);
            assert!(cursor_in_view(&h), "{corner:?} at {zoom:?}");
            // The view never shows past the map's sides at 4×.
            let origin = h.map_scene().map(|s| s.origin.x);
            if zoom == MapZoom::X4 {
                let past = 20 - VIEW_X4.0;
                assert!(
                    origin.is_some_and(|x| (0..=past).contains(&x)),
                    "{origin:?}"
                );
            }
        }
        // The cursor still scrolls the map as before.
        h.keys(&presses(
            if across == "Left" { "Right" } else { "Left" },
            19,
        ));
        assert!(cursor_in_view(&h), "{corner:?}");
    }
}

/// It works with a unit selected, while picking a target and in a menu's
/// absence only: a menu or a prompt keeps the zoom as it is.
#[test]
fn it_works_with_a_unit_selected_and_not_in_a_menu() {
    let mut h = skinned_battle("sprite");
    // The lord selected: its range shown.
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    h.keys("q");
    assert_eq!(skin_zoom(&h), Some(MapZoom::X2));
    assert_eq!(view(&h), VIEW_X2);
    // Its action menu (Confirm on its own tile), the map menu and the
    // end-turn prompt: the key does what a key bound to nothing does
    // (time passes in both, for whatever pulses).
    for menu in ["f f", "Right Right Right d", "Space"] {
        let mut h = skinned_battle("sprite");
        let mut idle = skinned_battle("sprite");
        h.keys(menu).keys("q");
        idle.keys(menu).keys("z");
        assert_eq!(skin_zoom(&h), Some(MapZoom::X4), "{menu}");
        assert_eq!(h.snapshot(), idle.snapshot(), "{menu}");
        // It was a menu: the map is back at 2× once the key works.
        assert_ne!(h.snapshot(), skinned_battle("sprite").snapshot(), "{menu}");
    }
}

/// The glyph skin's tile is two font cells: the key changes nothing
/// there, on screen or in the settings, and the help doesn't list it.
/// The same under unit pictures on glyph terrain.
#[test]
fn skins_on_glyph_tiles_dont_zoom_and_dont_list_the_key() {
    for skin in ["glyph", "sprite_units"] {
        let mut h = skinned_battle(skin);
        assert_eq!(skin_zoom(&h), None, "{skin}");
        assert!(!h.snapshot().contains("zoom"), "{skin}");
        // The same as a key bound to nothing (the cursor pulses, so time
        // has to pass in both).
        let mut idle = skinned_battle(skin);
        idle.keys("z");
        h.keys("q");
        assert_eq!(h.snapshot(), idle.snapshot(), "{skin}");
        assert_eq!(saved_zoom(&h), MapZoom::X4, "{skin}");
    }
}

/// The zoom is kept for the next battle and the next launch.
#[test]
fn the_zoom_is_remembered_by_the_next_battle_and_the_next_launch() {
    let mut h = skinned_battle("sprite");
    h.keys("q");
    assert_eq!(view(&h), VIEW_X2);
    // Restart the battle from the map menu: a new battle screen.
    h.keys("Right Right Right d Up Up f f");
    h.keys("Left f f");
    assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
    assert_eq!(h.battle().map(|b| b.state().turn()), Some(1));
    assert_eq!((skin_zoom(&h), view(&h)), (Some(MapZoom::X2), VIEW_X2));
    // The next launch, with what this one saved.
    let h = battle_in(Harness::with_storage(h.into_storage()), "sprite");
    assert_eq!(saved_zoom(&h), MapZoom::X2);
    assert_eq!((skin_zoom(&h), view(&h)), (Some(MapZoom::X2), VIEW_X2));
    assert!(status(&h).starts_with("q zoom: 2× · "), "{}", status(&h));
}

/// The player's own key works, the default one stops, and with no key at
/// all the hint says so.
#[test]
fn the_key_can_be_rebound_and_left_unbound() {
    let mut h = skinned_battle("sprite");
    let layout = RIGHT_HANDED;
    let mut keys = h.game().ctx().layout_bindings(layout);
    let z = Chord::parse("z").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(keys.bind(Action::ZoomMap, 0, z), Ok(None));
    assert_eq!(
        h.ctx_mut().set_layout_bindings(layout, keys.clone()),
        Ok(())
    );
    h.keys("q");
    assert_eq!(skin_zoom(&h), Some(MapZoom::X4), "the old key does nothing");
    h.keys("z");
    assert_eq!(skin_zoom(&h), Some(MapZoom::X2));
    assert!(status(&h).starts_with("z zoom: 2× · "), "{}", status(&h));
    // Optional: it may be left with no key.
    assert!(!Action::ZoomMap.is_required());
    keys.clear(Action::ZoomMap, 0);
    assert_eq!(h.ctx_mut().set_layout_bindings(layout, keys), Ok(()));
    h.keys("z q").wait(FRAME_DT);
    assert_eq!(skin_zoom(&h), Some(MapZoom::X2));
    let status = status(&h);
    assert!(status.starts_with("! not mapped zoom: 2× · "), "{status}");
}

/// The left-handed layout's key and the controller's button.
#[test]
fn the_left_handed_key_and_the_right_trigger_zoom_too() {
    let left = Harness::with_layout(LEFT_HANDED);
    let mut h = battle_with(left, "sprite", "s j a j j");
    h.keys("p");
    assert_eq!(skin_zoom(&h), Some(MapZoom::X2));
    // The toggles show once the phase banner has gone (0445).
    h.wait(3.0);
    assert!(status(&h).starts_with("p zoom: 2× · "), "{}", status(&h));
    for (kind, name) in [
        (PadKind::Xbox, "RT"),
        (PadKind::PlayStation, "R2"),
        (PadKind::Nintendo, "ZR"),
    ] {
        let mut h = skinned_battle("sprite");
        h.use_pad(kind).pad("RightTrigger");
        assert_eq!(skin_zoom(&h), Some(MapZoom::X2), "{kind:?}");
        h.wait(3.0);
        let status = status(&h);
        assert!(
            status.starts_with(&format!("{name} zoom: 2× · ")),
            "{status}"
        );
        let cols = usize::try_from(trpg_ui::console::PC_COLS).unwrap_or(0);
        assert!(status.chars().count() < cols, "{status}");
    }
}

/// The Quick Battle on the test tileset at 4×, the lord selected: tiles,
/// units, HP bars, the cursor and the range all four times the size.
#[test]
fn quick_battle_at_four_times_the_size() {
    let mut h = skinned_battle("sprite");
    h.keys("f");
    assert_eq!(view(&h), VIEW_X4);
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
}

/// The same at 4× with the lord's action menu open: beside its tile.
#[test]
fn a_menu_opens_beside_its_unit_at_four_times_the_size() {
    let mut h = skinned_battle("sprite");
    h.keys("f f");
    assert_snapshot!(h.snapshot_of(MAP_VIEW));
}

/// The sides the map goes on past in the map scene: left, right, up, down.
fn more(h: &Harness) -> [bool; 4] {
    let m = h.map_scene().map_or_default(|s| s.more);
    [m.left(), m.right(), m.up(), m.down()]
}

/// The test battle `test_wide` (a 20 × 6 map) under the skin `skin`,
/// past its start.
fn wide_battle(skin: &str) -> Harness {
    let start = |ctx| trpg_ui::game::start_on_battle(ctx, "test_wide");
    let h = Harness::with_layout_starting(RIGHT_HANDED, |_| {}, start);
    let mut h = h.unwrap_or_else(|e| panic!("{e}"));
    h.with_map_skin(skin);
    h.dismiss_battle_start();
    h
}

/// The arrows at the map's edges (ticket 0449): at 2× the `test_wide`
/// battle's 20 × 6 map fits the test tileset's view and has none; at 4×
/// it is wider than the view, so the scene says the map goes on
/// to the right at its left edge, both ways in the middle and to the left
/// at its right edge, as the cursor scrolls across it; never up or down.
#[test]
fn the_scene_says_where_the_map_goes_on_past_the_view_at_each_zoom() {
    let mut h = wide_battle("sprite");
    if skin_zoom(&h) != Some(MapZoom::X4) {
        h.keys("q");
    }
    assert_eq!(skin_zoom(&h), Some(MapZoom::X4));
    // How far the camera goes: the map's width less the view's.
    let past = 20 - VIEW_X4.0;
    h.keys(&presses("Left", 20));
    assert_eq!(more(&h), [false, true, false, false]);
    let mut seen = vec![more(&h)];
    for _ in 0..19 {
        h.keys("Right");
        let sides = more(&h);
        let origin = h.map_scene().map_or(0, |s| s.origin.x);
        assert_eq!(sides, [origin > 0, origin < past, false, false], "{origin}");
        if seen.last() != Some(&sides) {
            seen.push(sides);
        }
    }
    let both = [true, true, false, false];
    let ends = [
        [false, true, false, false],
        both,
        [true, false, false, false],
    ];
    assert_eq!(seen, ends);
    // At 2× the map fits: none, wherever the cursor is.
    h.keys("q");
    assert_eq!(skin_zoom(&h), Some(MapZoom::X2));
    assert_eq!(more(&h), [false; 4]);
    h.keys(&presses("Left", 19));
    assert_eq!(more(&h), [false; 4]);
}
