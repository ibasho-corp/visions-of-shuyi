use super::*;

use crate::effect::touches::{self, Touch};
use crate::motion::{Drawn, GraphicsTier, Show};
use shuyi_assets::anim::Repeat;

/// The game's own table, without its pictures (the gates never read the
/// bought art).
fn game() -> Bursts {
    let source = bundle::file(BURSTS_PATH).expect("the table is in the bundle");
    from_source(BURSTS_PATH, &source, &ImageTable::default()).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The sheets and places of `bursts`.
fn named(bursts: &[Burst]) -> Vec<(&str, Spot)> {
    bursts.iter().map(|b| (b.sheet.as_str(), b.at)).collect()
}

#[test]
fn each_strike_throws_what_the_design_picked() {
    let t = game();
    for kind in [WeaponKind::Sword, WeaponKind::Spear, WeaponKind::Axe] {
        assert_eq!(
            named(t.of_weapon(kind)),
            [("spark", Spot::Edge)],
            "{kind:?}"
        );
    }
    assert_eq!(named(t.of_weapon(WeaponKind::Bow)), [("star", Spot::Edge)]);
    assert_eq!(
        named(t.of_weapon(WeaponKind::Gauntlet)),
        [("poof", Spot::Edge), ("dust", Spot::Feet)]
    );
    assert_eq!(named(t.of_spell(Element::Fire)), [("fire", Spot::Edge)]);
    assert_eq!(named(t.of_spell(Element::Ice)), [("ice", Spot::Edge)]);
    // No element, and an element with no row of its own: arcane.
    for element in [Element::None, Element::Water, Element::Lightning] {
        assert_eq!(named(t.of_spell(element)), [("arcane", Spot::Edge)]);
    }
    assert_eq!(named(&t.crit), [("crit", Spot::Edge)]);
    assert_eq!(named(&t.miss), [("landdust", Spot::Feet)]);
    assert_eq!(named(&t.absorb), [("heal", Spot::Feet)]);
    let arrow = &t.flights[&WeaponKind::Bow];
    assert_eq!(
        (arrow.sheet.as_str(), arrow.rows, arrow.ms),
        ("arrow", (0, 4), 200)
    );
    assert_eq!(t.flights.len(), 1);
}

#[test]
fn the_sheets_carry_the_packs_numbers_and_play_at_full_only() {
    let t = game();
    let spark = &t.sheets["spark"];
    assert_eq!(spark.book.image, None);
    assert_eq!(
        (spark.book.frame_px, spark.book.anchor),
        ((64, 64), (32, 32))
    );
    // A dense shower of sparks: 12 frames of 50 ms, three takes.
    let clips = &spark.book.clips;
    assert_eq!(
        clips.iter().map(|c| c.frames.len()).collect::<Vec<_>>(),
        [12, 12, 12]
    );
    assert!(clips.iter().flat_map(|c| &c.frames).all(|f| f.ms == 50));
    assert_eq!(spark.book.length_ms(0), 600);
    assert!(
        t.sheets["arrow"]
            .book
            .clips
            .iter()
            .all(|c| c.repeat == Repeat::Loop)
    );
    assert_eq!(spark.glyph.marks, "*+");
    for (name, motion) in moving_rows(&t) {
        assert_eq!(motion.drawn(GraphicsTier::Full), Drawn::Moving, "{name}");
        // A burst is gone below Full; a mark holds its first frame (1536).
        let still = if name.starts_with("mark") {
            Show::FirstFrame
        } else {
            Show::Nothing
        };
        for tier in [GraphicsTier::Reduced, GraphicsTier::Minimal] {
            assert_eq!(motion.drawn(tier), Drawn::Still(still), "{name}");
        }
    }
    // 11 for the strikes, 8 for the reactions (1536), and 6 marks.
    // 19 bursts, the map's 6 touches (1334) and 6 marks.
    assert_eq!(moving_rows(&t).len(), 31);
}

#[test]
fn a_table_naming_a_sheet_or_row_it_hasnt_is_refused() {
    let source = r#"(
        sheets: {
            "a": (frames: (image: "a.png", frame_px: (8, 8), ms: 50, anchor: (4, 4), rows: [2]),
                  glyph: (marks: "*", color: "white"), motion: ()),
        },
        weapons: {Sword: [(sheet: "b", at: Edge)]},
        spells: {},
        flights: {Bow: (sheet: "a", rows: (0, 4), ms: 100)},
        crit: [], miss: [], absorb: [(sheet: "a", at: Feet)],
    )"#;
    let errors = from_source("t.ron", source, &ImageTable::default()).expect_err("refused");
    let texts: Vec<String> = errors.iter().map(|e| format!("{e}")).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts[0].contains("no sheet \"b\""), "{texts:?}");
    assert!(texts[1].contains("sheet \"a\": no row 4"), "{texts:?}");
    let bad_sheet = source.replace("ms: 50", "ms: 0").replace("\"b\"", "\"a\"");
    let errors = from_source("t.ron", &bad_sheet, &ImageTable::default()).expect_err("refused");
    let texts: Vec<String> = errors.iter().map(|e| format!("{e}")).collect();
    assert!(texts[0].contains("sheet \"a\": frame_px, ms"), "{texts:?}");
}

#[test]
fn each_reaction_throws_its_burst_and_each_element_has_its_mark() {
    let t = game();
    let picked = [
        ("melt", ("melt", Spot::Feet)),
        ("vaporize", ("vaporize", Spot::Edge)),
        ("overload", ("fire", Spot::Edge)),
        ("ignite", ("ignite", Spot::Edge)),
        ("frozen", ("frozen", Spot::Edge)),
        ("charged", ("charged", Spot::Edge)),
        ("brittle", ("brittle", Spot::Edge)),
        ("washed_off", ("washed_off", Spot::Edge)),
        ("swirl", ("swirl", Spot::Edge)),
    ];
    for (id, burst) in picked {
        assert_eq!(named(t.of_reaction(id)), [burst], "{id}");
    }
    assert_eq!(t.reactions.len(), picked.len());
    assert_eq!(t.of_reaction("no_such_reaction"), []);
    // The runes pack's 16 px marks: 8 frames of 80 ms, looping, anchored
    // at their centre.
    let elements = [
        Element::Fire,
        Element::Ice,
        Element::Lightning,
        Element::Water,
        Element::Wind,
        Element::Oil,
    ];
    assert_eq!(t.marks.keys().copied().collect::<Vec<_>>(), {
        let mut e = elements.to_vec();
        e.sort();
        e
    });
    for mark in t.marks.values() {
        assert_eq!((mark.book.frame_px, mark.book.anchor), ((16, 16), (8, 8)));
        assert_eq!(mark.book.length_ms(0), 640);
        assert_eq!(mark.book.clips[0].repeat, Repeat::Loop);
    }
}

#[test]
fn a_reaction_naming_a_sheet_the_table_hasnt_is_refused() {
    let source = bundle::file(BURSTS_PATH).unwrap();
    let broken = source.replace(
        r#""ignite": [(sheet: "ignite""#,
        r#""ignite": [(sheet: "nope""#,
    );
    let errors = from_source("bursts.ron", &broken, &ImageTable::default()).unwrap_err();
    assert!(
        errors
            .iter()
            .any(|e| e.to_string().contains("no sheet \"nope\"")),
        "{errors:?}"
    );
}

/// The touches of `touches`: their sheets, places, and whether each waits
/// for the one before.
fn touched(touches: &[Touch]) -> Vec<(&str, Spot, bool)> {
    touches
        .iter()
        .map(|t| (t.sheet.as_str(), t.at, t.then))
        .collect()
}

/// 1334, `look-and-feel.md`, *Under units' feet*: dust on plain and road,
/// dust and leaves in forest and thicket, a splash then a ripple in
/// water, nothing elsewhere; the heal's crosses and the level up's rays at
/// the feet; the small star's third frame for a tenth of a second.
#[test]
fn the_maps_touches_are_what_the_design_picked() {
    let t = game();
    let map = &t.map;
    let dust = ("dust_small", Spot::Feet, false);
    for terrain in ["plain", "road"] {
        assert_eq!(touched(map.of_step(terrain)), [dust], "{terrain}");
    }
    for terrain in ["forest", "thicket"] {
        let leaves = ("leaves", Spot::Edge, false);
        assert_eq!(touched(map.of_step(terrain)), [dust, leaves], "{terrain}");
    }
    let water = map.of_step("water");
    let wade = [("splash", Spot::Feet, false), ("ripple", Spot::Feet, true)];
    assert_eq!(touched(water), wade);
    // The ripple starts as the splash's 9 frames of 60 ms end.
    assert_eq!(touches::starts(water, &t.sheets), [0, 540]);
    for terrain in [
        "bridge", "floor", "fort", "mountain", "peak", "sea", "house",
    ] {
        assert!(map.of_step(terrain).is_empty(), "{terrain}");
    }
    assert_eq!(touched(&map.heal), [("heal", Spot::Feet, false)]);
    assert_eq!(touched(&map.level_up), [("levelup", Spot::Feet, false)]);
    let hit = map.hit.as_ref().expect("the map's hit star");
    assert_eq!(
        (hit.sheet.as_str(), hit.frame, hit.ms),
        ("hit_star", 2, 100)
    );
    // The pack's numbers: the 24 px dust plays 10 frames of 80 ms.
    let dust = &t.sheets["dust_small"].book;
    assert_eq!(
        (dust.frame_px, dust.anchor, dust.length_ms(0)),
        ((24, 24), (12, 20), 800)
    );
    assert_eq!(t.sheets["leaves"].book.length_ms(0), 1600);
    assert_eq!(t.sheets["levelup"].book.length_ms(0), 16 * 67);
}

/// Every terrain the steps name is one of the game's: a new terrain is a
/// row, and a misspelt one would leave nothing.
#[test]
fn each_terrain_the_steps_name_is_a_terrain() {
    let terrain = crate::terrain::TerrainDef::load(None).expect("the terrain loads");
    for id in game().map.steps.keys() {
        assert!(terrain.display.id_of(id).is_some(), "{id}");
    }
}

#[test]
fn a_map_touch_naming_a_sheet_or_frame_the_table_hasnt_is_refused() {
    let source = bundle::file(BURSTS_PATH).unwrap();
    let broken = source
        .replace(
            r#""road": [(sheet: "dust_small""#,
            r#""road": [(sheet: "nope""#,
        )
        .replace("frame: 2, ms: 100", "frame: 6, ms: 100");
    let errors = from_source("bursts.ron", &broken, &ImageTable::default()).unwrap_err();
    let texts: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(texts.len(), 2, "{texts:?}");
    assert!(texts[0].contains("map: no sheet \"nope\""), "{texts:?}");
    assert!(
        texts[1].contains("sheet \"hit_star\" has no frame 6"),
        "{texts:?}"
    );
}
