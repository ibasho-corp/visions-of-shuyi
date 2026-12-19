use super::*;

use crate::image::png_header;
use crate::motion::{Drawn, GraphicsTier, Show};

/// An image table with one `w × h` sheet at `effects/a.png`.
fn images(w: u32, h: u32) -> ImageTable {
    let png = png_header(w, h);
    crate::image::from_files([("effects/a.png", png.as_slice())]).expect("the sheet")
}

/// An effect file of 8 frames of 32×16 px, 4 across, at 10 fps.
const FILE: &str = r#"(
    image: "effects/a.png",
    frame_px: (32, 16),
    columns: 4,
    frames: 8,
    fps: 10,
    motion: (stills: {Reduced: (show: Nothing), Minimal: (show: Nothing)}),
)"#;

fn effect() -> Effect {
    from_source("a.ron", FILE, &images(128, 32)).expect("the effect loads")
}

#[test]
fn an_effect_file_loads_with_its_sheet() {
    let e = effect();
    let table = images(128, 32);
    assert_eq!(e.image, table.id("effects/a.png"));
    assert_eq!(
        (e.frame_px, e.columns, e.frames, e.fps),
        ((32, 16), 4, 8, 10)
    );
    assert!(!e.glows);
    assert_eq!(e.loop_ms(), 800);
    // Moves at Full only; nothing on the Playdate's tier and below.
    assert_eq!(e.motion.drawn(GraphicsTier::Full), Drawn::Moving);
    for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
        assert_eq!(e.motion.drawn(tier), Drawn::Still(Show::Nothing));
    }
}

#[test]
fn without_its_picture_an_effect_loads_and_has_none() {
    let e = from_source("a.ron", FILE, &ImageTable::default()).expect("loads");
    assert_eq!(e.image, None);
}

#[test]
fn a_sheet_too_small_for_its_frames_is_an_error() {
    let errors = from_source("a.ron", FILE, &images(128, 16)).unwrap_err();
    assert_eq!(errors.len(), 1);
    let message = errors[0].to_string();
    assert!(message.contains("need 128×32 px"), "{message}");
}

#[test]
fn zero_frames_columns_or_speed_is_an_error() {
    let bad = FILE
        .replace("fps: 10", "fps: 0")
        .replace("columns: 4", "columns: 0");
    let errors = from_source("a.ron", &bad, &images(128, 32)).unwrap_err();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages[0].contains("columns: must be more than 0"));
    assert!(messages[1].contains("fps: must be more than 0"));
}

#[test]
fn each_frame_is_its_cell_of_the_sheet() {
    let e = effect();
    assert_eq!(
        e.frame_rect(0),
        ImageRect {
            x: 0,
            y: 0,
            w: 32,
            h: 16
        }
    );
    assert_eq!(
        e.frame_rect(3),
        ImageRect {
            x: 96,
            y: 0,
            w: 32,
            h: 16
        }
    );
    assert_eq!(
        e.frame_rect(5),
        ImageRect {
            x: 32,
            y: 16,
            w: 32,
            h: 16
        }
    );
}

/// The same seed and time give the same frame and shift, every time.
#[test]
fn the_same_seed_and_time_place_the_loop_the_same() {
    let e = effect();
    for seed in [0, 1, 12_345, u64::MAX] {
        for t_ms in [0, 99, 100, 799, 800, 1_000_000] {
            assert_eq!(e.placed(seed, t_ms), e.placed(seed, t_ms), "{seed}, {t_ms}");
        }
    }
}

/// The loop plays at the art's speed from the seed's own point and comes
/// round again after one loop; the shift never moves.
#[test]
fn the_loop_plays_at_its_speed_from_the_seeds_point() {
    let e = effect();
    let start = e.placed(7, 0);
    let (w, h) = e.frame_px;
    assert!(start.shift.0 < w && start.shift.1 < h);
    for step in 0..16 {
        let at = e.placed(7, step * 100);
        assert_eq!(at.frame, (start.frame + u32::try_from(step).unwrap()) % 8);
        assert_eq!(at.shift, start.shift);
    }
    assert_eq!(e.placed(7, e.loop_ms()), start);
}

/// Seeds next to each other place the loop apart.
#[test]
fn different_seeds_place_the_loop_differently() {
    let e = effect();
    let placed: Vec<Placed> = (0..8).map(|seed| e.placed(seed, 0)).collect();
    let shifts: alloc::collections::BTreeSet<(u32, u32)> = placed.iter().map(|p| p.shift).collect();
    assert!(shifts.len() > 4, "{placed:?}");
}

#[test]
fn a_battle_naming_an_unknown_effect_is_an_error() {
    let battles = BTreeMap::from([("ch99".to_owned(), "no_such_effect".to_owned())]);
    let errors = load(&ImageTable::default(), &battles, &BTreeMap::new()).unwrap_err();
    assert_eq!(errors.len(), 1);
    let message = errors[0].to_string();
    assert!(message.contains("ch99.ron"), "{message}");
    assert!(
        message.contains("no effect \"no_such_effect\""),
        "{message}"
    );
}

/// The seed is stirred as `SplitMix64` does: its first number from seed 0
/// is the published `0xe220a8397b1dcdaf`.
#[test]
fn a_seed_is_stirred_as_splitmix64_does() {
    assert_eq!(mix(0), 0xe220_a839_7b1d_cdaf);
    assert_eq!(mix(1), 0x910a_2dec_8902_5cc1);
}

/// Where the loop stands for a few seeds and times, worked out by hand from
/// `SplitMix64`: the frame from the seed's point of the 800 ms loop, the
/// shift from the stirred seed's bits 16 and up (across) and 40 and up
/// (down).
#[test]
fn the_loop_stands_where_the_seed_puts_it() {
    let e = effect();
    let at = |seed, t_ms| {
        let p = e.placed(seed, t_ms);
        (p.frame, p.shift)
    };
    assert_eq!(at(0, 0), (3, (29, 8)));
    assert_eq!(at(0, 350), (6, (29, 8)));
    assert_eq!(at(1, 0), (0, (2, 13)));
    assert_eq!(at(1, 350), (4, (2, 13)));
    assert_eq!(at(12_345, 0), (5, (17, 2)));
    assert_eq!(at(12_345, 350), (0, (17, 2)));
}

#[test]
fn a_sheet_too_narrow_for_its_frames_is_an_error() {
    let errors = from_source("a.ron", FILE, &images(96, 32)).unwrap_err();
    assert_eq!(errors.len(), 1);
    let message = errors[0].to_string();
    assert!(
        message.contains("need 128×32 px, and it is 96×32 px"),
        "{message}"
    );
}

/// The bundle's battle files name their effects: the debug Quick Battle
/// the test effect, the test chapter's battle none.
#[test]
fn the_battle_files_name_their_effects() {
    let named = crate::battle::effects();
    assert_eq!(named.get("quick").map(String::as_str), Some("test_drift"));
    assert_eq!(named.get("test"), None);
}
