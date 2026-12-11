//! The engine's picture set is tested there (engine#2246): its id, its
//! missing names, its images, their sizes and order. These hold the
//! game's rules and its files.
use super::*;

#[test]
fn the_rules_are_the_five_expressions_in_a_256_px_frame() {
    assert_eq!(
        RULES.required,
        ["neutral", "happy", "angry", "sad", "surprised"]
    );
    assert_eq!(RULES.max_px, (256, 256));
}

#[test]
fn embedded_placeholders_load() {
    let images = crate::image::load().unwrap();
    let portraits = load_all(&images).unwrap();
    for id in ["lead_f", "lead_m", "test_knight", "test_lord"] {
        let p = &portraits[id];
        assert_eq!(p.id, id);
        let names: Vec<&str> = p.pictures.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, EXPRESSIONS, "{id}");
        for e in &p.pictures {
            assert_eq!(e.image.path(), format!("portraits/{id}/{}.png", e.name));
            assert_eq!((e.size.width, e.size.height), (32, 32));
        }
    }
    // Only sidecars are portraits: not the images.
    assert_eq!(portraits.len(), 4);
}

#[test]
fn load_all_reports_each_error_with_its_sidecar() {
    // Without the images, every expression of every sidecar is wrong.
    let errs = load_all(&ImageTable::default()).unwrap_err();
    assert_eq!(errs.len(), 4 * EXPRESSIONS.len());
    assert_eq!(
        errs[0].to_string(),
        "assets/portraits/lead_f.ron:9: picture \"angry\": assets/portraits/lead_f/angry.png is not an image in the assets"
    );
    assert!(
        errs.iter()
            .any(|e| e.file == "assets-test/portraits/test_lord.ron")
    );
}
