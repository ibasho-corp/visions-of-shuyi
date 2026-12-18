use super::*;

use crate::image::png_header;
use crate::motion::{Drawn, GraphicsTier, Show};

/// The table as the game ships it.
fn table() -> &'static str {
    include_str!("../../../../../assets/data/states.ron")
}

/// The sheets the table names, each its size.
const SIZES: [(&str, (u32, u32)); 8] = [
    ("effects/states/puddle.png", (32, 32)),
    ("effects/states/ice.png", (64, 32)),
    ("effects/states/ripple.png", (1280, 64)),
    ("effects/states/mist.png", (384, 24)),
    ("effects/states/steam.png", (480, 96)),
    ("effects/states/static.png", (192, 72)),
    ("effects/states/crackle.png", (192, 24)),
    ("effects/states/oil.png", (384, 96)),
];

/// An image table with every sheet the table names, each big enough.
fn images() -> ImageTable {
    let pngs: Vec<(&'static str, Vec<u8>)> = SIZES
        .iter()
        .map(|&(path, (w, h))| (path, png_header(w, h)))
        .collect();
    crate::image::from_files(pngs.iter().map(|(p, b)| (*p, b.as_slice()))).expect("the sheets")
}

#[test]
fn the_games_table_names_every_sheet_the_map_draws() {
    let states = from_source("states.ron", table(), &images()).expect("the table loads");
    for id in SHEETS {
        let sheet = states.get(id).unwrap_or_else(|| panic!("{id}"));
        // It moves at Full and holds its first frame below (ADR-0131).
        assert_eq!(
            sheet.motion.drawn(GraphicsTier::Full),
            Drawn::Moving,
            "{id}"
        );
        for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
            assert_eq!(
                sheet.motion.drawn(tier),
                Drawn::Still(Show::FirstFrame),
                "{id}"
            );
        }
    }
    // The ripple's twenty rings, 120 ms each.
    assert_eq!(
        states.get("ripple").map(|s| s.book.length_ms(0)),
        Some(2400)
    );
}

#[test]
fn the_bundles_table_loads() {
    let states = load(&crate::image::load().unwrap_or_default()).expect("the bundle's table");
    assert_eq!(states.sheets.len(), SHEETS.len());
}

#[test]
fn the_stills_check_reads_every_sheet() {
    let states = from_source("states.ron", table(), &images()).expect("loads");
    let named: Vec<String> = moving_rows(&states).into_iter().map(|(n, _)| n).collect();
    assert_eq!(named.len(), SHEETS.len());
    assert!(
        named.contains(&"state sheet \"ripple\"".to_owned()),
        "{named:?}"
    );
}

#[test]
fn without_its_pictures_the_table_loads_and_draws_nothing() {
    let states = from_source("states.ron", table(), &ImageTable::default()).expect("loads");
    assert_eq!(states.sheets.len(), SHEETS.len());
    assert!(SHEETS.iter().all(|id| states.get(id).is_none()));
}

#[test]
fn a_missing_or_unknown_sheet_is_an_error() {
    let source = table().replace("\"mist\":", "\"fog\":");
    let errors = from_source("states.ron", &source, &images()).expect_err("fails");
    let text: Vec<String> = errors.iter().map(ToString::to_string).collect();
    let has = |s: &str| text.iter().any(|e| e.contains(s));
    assert!(has("sheet \"fog\": not one the map draws"), "{text:?}");
    assert!(has("no sheet \"mist\""), "{text:?}");
}

#[test]
fn a_sheet_too_small_for_its_frames_is_an_error() {
    let png = png_header(8, 8);
    let small =
        crate::image::from_files([("effects/states/puddle.png", png.as_slice())]).expect("one");
    let errors = from_source("states.ron", table(), &small).expect_err("fails");
    assert!(
        errors
            .iter()
            .any(|e| e.to_string().contains("sheet \"puddle\""))
    );
}
