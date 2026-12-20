use super::*;

use crate::image::png_header;
use crate::motion::{Drawn, GraphicsTier, Show};

/// An image table with one `w × h` sheet at `effects/critters/a.png`.
fn images(w: u32, h: u32) -> ImageTable {
    let png = png_header(w, h);
    let files = [("effects/critters/a.png", png.as_slice())];
    crate::image::from_files(files).expect("the sheet")
}

/// A table of one critter, `a`, with `extra` fields.
fn table(extra: &str) -> String {
    format!(
        r#"(critters: {{"a": (
            image: "effects/critters/a.png",
            idle: [100, 200], walk: [50, 50, 50], run: [40, 40], startle: [30, 60, 90],
            idle_ms: (1000, 2000), speed: 16, run_speed: 64, flees: 3,
            glyph: (marks: "r", color: "white"),
            motion: (stills: {{Reduced: (show: Nothing), Minimal: (show: Nothing)}}),
            {extra}
        )}})"#
    )
}

fn loaded(extra: &str) -> Critter {
    let kinds = from_source("critters.ron", &table(extra), &images(128, 480));
    let mut kinds = kinds.unwrap_or_else(|e| panic!("{e:?}"));
    kinds.remove("a").expect("the critter")
}

#[test]
fn a_critter_loads_with_its_rows_speeds_and_tiers() {
    let a = loaded("");
    assert_eq!(a.image, images(128, 480).id("effects/critters/a.png"));
    assert_eq!((a.speed, a.run_speed, a.flees), (16, 64, 3));
    assert_eq!(a.idle_ms, (1000, 2000));
    assert!(!a.flies && !a.by_water);
    assert_eq!(a.glyph.marks, "r");
    // Moves at Full only; none on the Playdate's tier.
    assert_eq!(a.motion.drawn(GraphicsTier::Full), Drawn::Moving);
    let reduced = a.motion.drawn(GraphicsTier::Reduced);
    assert_eq!(reduced, Drawn::Still(Show::Nothing));
    let flier = loaded("flies: true, by_water: true,");
    assert!(flier.flies && flier.by_water);
}

#[test]
fn each_act_plays_its_frames_at_their_own_times() {
    let a = loaded("");
    let at = |act, t| a.frame_at(act, t);
    // The idle row loops: 100 ms, then 200 ms, then again.
    let idle = [at(Act::Idle, 0), at(Act::Idle, 99), at(Act::Idle, 100)];
    assert_eq!(idle, [0, 0, 1]);
    assert_eq!([at(Act::Idle, 299), at(Act::Idle, 300)], [1, 0]);
    assert_eq!([at(Act::Walk, 149), at(Act::Run, 40)], [2, 1]);
    // The startle plays once and holds its last frame.
    let startle = [
        at(Act::Startle, 29),
        at(Act::Startle, 30),
        at(Act::Startle, 10_000),
    ];
    assert_eq!(startle, [0, 1, 2]);
    assert_eq!(
        [a.length_ms(Act::Startle), a.length_ms(Act::Idle)],
        [180, 300]
    );
}

#[test]
fn a_frame_is_the_packs_cell_for_its_act_and_facing() {
    let cell = |act, facing, frame| {
        let r = rect(act, facing, frame);
        (r.x, r.y, r.w, r.h)
    };
    // The side's rows first, each facing's ten after the one before.
    assert_eq!(cell(Act::Idle, Facing::Right, 0), (0, 0, 16, 16));
    assert_eq!(cell(Act::Walk, Facing::Left, 3), (48, 16, 16, 16));
    assert_eq!(cell(Act::Run, Facing::Front, 1), (16, 12 * 16, 16, 16));
    assert_eq!(cell(Act::Startle, Facing::Back, 2), (32, 25 * 16, 16, 16));
}

#[test]
fn a_critter_with_an_empty_row_slow_numbers_or_a_long_run_is_refused() {
    let broken = table("").replace("walk: [50, 50, 50]", "walk: []");
    let broken = broken.replace("speed: 16", "speed: 0");
    let broken = broken.replace("flees: 3", "flees: 5");
    let errors = from_source("critters.ron", &broken, &images(128, 480)).unwrap_err();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 3, "{messages:?}");
    assert!(
        messages[0].contains("each row needs frames"),
        "{messages:?}"
    );
    assert!(messages[1].contains("must be more than 0"), "{messages:?}");
    assert!(messages[2].contains("flees 5 tiles"), "{messages:?}");
}

#[test]
fn a_sheet_too_small_for_its_rows_is_refused() {
    // Three frames across and thirty rows down: 48 × 480 px.
    let errors = from_source("critters.ron", &table(""), &images(32, 480)).unwrap_err();
    let message = errors[0].to_string();
    assert!(
        message.contains("needs 48×480 px, and it is 32×480 px"),
        "{message}"
    );
}

/// The bundle's table loads, and the debug Quick Battle names one rabbit:
/// a test battle's critter.
#[test]
fn the_bundles_critters_load_and_the_quick_battle_names_a_rabbit() {
    let named = crate::battle::critters();
    let quick = named.get("quick").expect("the Quick Battle names critters");
    assert_eq!(quick.count.get("rabbit"), Some(&1));
    assert_eq!(quick.seed, 1);
    assert_eq!(named.get("test"), None);
    let critters = load(&ImageTable::default(), &named).expect("they load");
    for id in ["rabbit", "songbird", "duck", "butterfly"] {
        assert!(critters.kinds.contains_key(id), "{id}");
    }
    assert!(critters.kinds["butterfly"].flies);
    assert!(critters.kinds["duck"].by_water);
}

#[test]
fn a_battle_naming_a_critter_the_table_hasnt_is_refused() {
    let mut named = BTreeMap::new();
    let count = BTreeMap::from([("dragon".to_owned(), 1)]);
    named.insert("quick".to_owned(), BattleCritters { seed: 1, count });
    let errors = load(&ImageTable::default(), &named).unwrap_err();
    let message = errors[0].to_string();
    assert!(message.contains("no critter \"dragon\""), "{message}");
    assert!(message.contains("quick.ron"), "{message}");
}

#[test]
fn idle_times_that_run_backwards_or_from_nothing_are_refused() {
    for times in ["(2000, 1000)", "(0, 1000)"] {
        let broken = table("").replace("idle_ms: (1000, 2000)", &format!("idle_ms: {times}"));
        let errors = from_source("critters.ron", &broken, &images(128, 480)).unwrap_err();
        assert!(errors[0].to_string().contains("idle_ms"), "{times}");
    }
    // As long as long: fine.
    let even = table("").replace("idle_ms: (1000, 2000)", "idle_ms: (1000, 1000)");
    assert!(from_source("critters.ron", &even, &images(128, 480)).is_ok());
    // A sheet tall enough but too short a way down is refused too.
    let errors = from_source("critters.ron", &table(""), &images(128, 479)).unwrap_err();
    assert!(errors[0].to_string().contains("needs 48×480 px"));
}

#[test]
fn a_sheet_just_big_enough_loads_and_each_critter_has_its_stills() {
    // Three frames across and thirty rows down, exactly.
    let kinds = from_source("critters.ron", &table(""), &images(48, 480)).expect("it fits");
    let critters = Critters {
        kinds,
        battles: BTreeMap::new(),
    };
    let rows = moving_rows(&critters);
    let names: Vec<&str> = rows.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["critter \"a\""]);
    assert_eq!(rows[0].1, &critters.kinds["a"].motion);
}
