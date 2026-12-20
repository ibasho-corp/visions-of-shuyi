use super::*;

/// A puff that neither swells nor wanders.
fn still(x: f64, y: f64, r: f64) -> Puff {
    Puff(x, y, r, 0, 0.0, 0.0, 0, 0.0)
}

fn clouds(threshold: f64, puffs: &[Puff]) -> Clouds {
    Clouds {
        ink: (20, 24, 38),
        alpha: 62,
        threshold,
        puffs: puffs.to_vec(),
    }
}

/// A 96 × 96 frame of a 96-frame loop: the sky drifts a pixel a frame,
/// and a puff of radius 10 or less is added over part of the frame only.
const SIDE: u32 = 96;

fn frame(clouds: &Clouds, frame: u32) -> Vec<bool> {
    clouds.shade(frame, SIDE, (SIDE, SIDE))
}

fn at(shade: &[bool], x: u32, y: u32) -> bool {
    shade[to_usize(y * SIDE + x)]
}

/// `shade` moved `dx` right and `dy` down, wrapping.
fn moved(shade: &[bool], dx: u32, dy: u32) -> Vec<bool> {
    let cells = (0..SIDE).flat_map(|y| (0..SIDE).map(move |x| (x, y)));
    cells
        .map(|(x, y)| at(shade, (x + SIDE - dx) % SIDE, (y + SIDE - dy) % SIDE))
        .collect()
}

fn count(shade: &[bool]) -> usize {
    shade.iter().filter(|&&s| s).count()
}

#[test]
fn a_puff_shades_a_disc_round_its_middle() {
    // At half its middle's field: out to r·√ln 2 = 8.3 pixels.
    let shade = frame(&clouds(0.5, &[still(16.0, 12.0, 10.0)]), 0);
    assert_eq!(shade.len(), 96 * 96);
    assert!(at(&shade, 16, 12));
    assert!(at(&shade, 24, 12) && !at(&shade, 25, 12));
    assert!(at(&shade, 8, 12) && !at(&shade, 7, 12));
    assert!(at(&shade, 16, 20) && !at(&shade, 16, 21));
    assert!(at(&shade, 16, 4) && !at(&shade, 16, 3));
    // A disc: 6 across and 6 down is 8.5 away.
    assert!(at(&shade, 21, 18) && !at(&shade, 22, 18));
    assert_eq!(count(&shade), 221);
}

#[test]
fn two_puffs_fields_add_up_between_them() {
    // Alone neither reaches the pixel half way; together they do.
    let (left, right) = (still(8.0, 16.0, 6.0), still(20.0, 16.0, 6.0));
    assert!(!at(&frame(&clouds(0.5, &[left]), 0), 14, 16));
    assert!(!at(&frame(&clouds(0.5, &[right]), 0), 14, 16));
    assert!(at(&frame(&clouds(0.5, &[left, right]), 0), 14, 16));
}

#[test]
fn a_frame_tiles_in_every_direction() {
    // A puff on the corner shades all four corners alike.
    let shade = frame(&clouds(0.5, &[still(0.0, 0.0, 6.0)]), 0);
    for (x, y) in [(3, 2), (0, 4), (4, 0), (1, 1)] {
        assert!(at(&shade, x, y), "({x}, {y})");
        assert!(at(&shade, (SIDE - x) % SIDE, y), "(-{x}, {y})");
        assert!(at(&shade, x, (SIDE - y) % SIDE), "({x}, -{y})");
        assert!(at(&shade, (SIDE - x) % SIDE, (SIDE - y) % SIDE));
    }
    assert!(!at(&shade, 48, 48) && !at(&shade, 5, 0) && !at(&shade, 91, 0));
    // A puff whose middle is off the frame is the same puff a frame over.
    let off = frame(&clouds(0.5, &[still(-96.0, 192.0, 6.0)]), 0);
    assert_eq!(off, shade);
}

#[test]
fn the_sky_drifts_right_one_frames_width_a_loop() {
    let sky = clouds(0.5, &[still(5.0, 9.0, 4.0), still(20.0, 24.0, 7.0)]);
    let first = frame(&sky, 0);
    for f in [1, 7, 95] {
        assert_eq!(frame(&sky, f), moved(&first, f, 0), "frame {f}");
    }
    // The loop's end is its start.
    assert_eq!(frame(&sky, SIDE), first);
    // A loop of 192 frames drifts half a pixel a frame.
    assert_eq!(sky.shade(16, 192, (SIDE, SIDE)), moved(&first, 8, 0));
}

#[test]
fn a_puff_swells_and_shrinks_on_its_cycle() {
    // One swell a loop: biggest a quarter in, smallest three quarters in.
    let puff = Puff(16.0, 16.0, 8.0, 1, 0.0, 0.0, 0, 0.0);
    let sky = clouds(0.5, &[puff]);
    let plain = clouds(0.5, &[still(16.0, 16.0, 8.0)]);
    assert_eq!(frame(&sky, 0), frame(&plain, 0));
    // 22% wider and narrower: a radius of 9.76, then 6.24.
    let big = clouds(0.5, &[still(16.0, 16.0, 9.76)]);
    let small = clouds(0.5, &[still(16.0, 16.0, 6.24)]);
    assert_eq!(frame(&sky, 24), frame(&big, 24));
    assert_eq!(frame(&sky, 72), frame(&small, 72));
    assert!(count(&frame(&small, 0)) < count(&frame(&plain, 0)));
    // Two swells a loop, starting a quarter cycle in: biggest at once.
    let ahead = Puff(
        16.0,
        16.0,
        8.0,
        2,
        core::f64::consts::FRAC_PI_2,
        0.0,
        0,
        0.0,
    );
    assert_eq!(frame(&clouds(0.5, &[ahead]), 0), frame(&big, 0));
    assert_eq!(frame(&clouds(0.5, &[ahead]), 24), frame(&small, 24));
}

#[test]
fn a_puff_wanders_round_its_place() {
    // Five pixels across and three down, once a loop.
    let puff = Puff(16.0, 16.0, 6.0, 0, 0.0, 5.0, 1, 0.0);
    let sky = clouds(0.5, &[puff]);
    let plain = frame(&clouds(0.5, &[still(16.0, 16.0, 6.0)]), 0);
    // At the start it is right of its place; a quarter in, below it (and
    // the sky has drifted 24 pixels); half in, left of it.
    assert_eq!(frame(&sky, 0), moved(&plain, 5, 0));
    assert_eq!(frame(&sky, 24), moved(&plain, 24, 3));
    assert_eq!(frame(&sky, 48), moved(&plain, 48 - 5, 0));
    assert_eq!(frame(&sky, 72), moved(&plain, 72, SIDE - 3));
    // Twice a loop, starting half a cycle in.
    let twice = Puff(16.0, 16.0, 6.0, 0, 0.0, 5.0, 2, core::f64::consts::PI);
    assert_eq!(frame(&clouds(0.5, &[twice]), 0), moved(&plain, SIDE - 5, 0));
    assert_eq!(frame(&clouds(0.5, &[twice]), 24), moved(&plain, 24 + 5, 0));
}

#[test]
fn a_low_thresholds_wide_shade_is_whole() {
    // A twentieth of the middle's field is 1.73 radii out: well within
    // the reach a puff is added over, and far past its radius. The same
    // disc on a frame the reach fits in (96 pixels, of which it takes 81)
    // and on one it fills (64).
    for side in [96_u32, 64] {
        let sky = clouds(0.05, &[still(32.0, 32.0, 10.0)]);
        let shade = sky.shade(0, 8, (side, side));
        let at = |x: u32, y: u32| shade[to_usize(y * side + x)];
        assert!(at(49, 32) && !at(50, 32), "{side}");
        assert!(at(15, 32) && !at(14, 32), "{side}");
        assert!(at(32, 49) && !at(32, 50), "{side}");
        assert!(at(32, 15) && !at(32, 14), "{side}");
        assert_eq!(count(&shade), 949, "{side}");
    }
}

/// A puff between two pixels, its reach across the frame's edge: every
/// pixel's field is the one its distance gives, worked out one by one
/// here.
#[test]
fn every_pixel_near_a_puff_has_the_field_of_its_distance() {
    let (x, y, r) = (3.3, 90.75, 9.5);
    for threshold in [0.9, 0.5, 0.1, 0.01, 0.000_1] {
        let shade = frame(&clouds(threshold, &[still(x, y, r)]), 0);
        let mut shaded = 0;
        for py in 0..SIDE {
            for px in 0..SIDE {
                let dx = wrapped(f64::from(px), x, 96.0);
                let dy = wrapped(f64::from(py), y, 96.0);
                let field = libm::exp(-(dx * dx + dy * dy) / (r * r));
                // Clear of the threshold's own rounding.
                if (field - threshold).abs() > threshold * 1e-4 {
                    assert_eq!(at(&shade, px, py), field >= threshold, "({px}, {py})");
                }
                shaded += u32::from(field >= threshold);
            }
        }
        assert!(shaded > 20, "{threshold}: {shaded}");
    }
}

#[test]
fn a_puff_wider_than_the_frame_counts_each_pixel_once() {
    // Its reach wraps past itself; the far corner's field is e^-1.28 =
    // 0.28, under the threshold unless it is added twice.
    let shade = clouds(0.3, &[still(0.0, 0.0, 20.0)]).shade(0, 8, (32, 32));
    let at = |x: usize, y: usize| shade[y * 32 + x];
    assert!(!at(16, 16));
    assert!(at(16, 0) && at(0, 16) && at(10, 10));
    // On a frame that isn't square, each side wraps at its own length.
    let wide = clouds(0.5, &[still(0.0, 0.0, 6.0)]).shade(0, 8, (40, 16));
    assert_eq!(wide.len(), 40 * 16);
    let at = |x: usize, y: usize| wide[y * 40 + x];
    assert!(at(4, 0) && at(36, 0) && !at(5, 0) && !at(35, 0) && !at(32, 0));
    assert!(at(0, 4) && at(0, 12) && !at(0, 5) && !at(0, 11));
    // Off the frame's corner and its middle, each pixel is as far from
    // the puff as it is, round the edge too: 4 pixels away is in shade,
    // 5 isn't.
    let aside = clouds(0.5, &[still(10.0, 3.0, 6.0)]).shade(0, 8, (40, 16));
    let at = |x: usize, y: usize| aside[y * 40 + x];
    assert!(at(14, 3) && at(6, 3) && !at(15, 3) && !at(5, 3));
    assert!(at(10, 7) && at(10, 15) && !at(10, 8) && !at(10, 14));
}

#[test]
fn a_frame_of_no_pixels_is_empty() {
    let sky = clouds(0.5, &[still(0.0, 0.0, 6.0)]);
    assert_eq!(sky.shade(0, 8, (0, 0)), [] as [bool; 0]);
    // A loop of no frames stands still.
    assert_eq!(sky.shade(3, 0, (SIDE, SIDE)), frame(&sky, 0));
}

#[test]
fn numbers_that_make_no_shade_are_problems() {
    assert_eq!(clouds(0.55, &[still(1.0, 2.0, 3.0)]).problems(), [""; 0]);
    let none = clouds(0.0, &[]).problems();
    assert_eq!(
        none,
        [
            "clouds: threshold must be more than 0",
            "clouds: puffs must not be empty"
        ]
    );
    assert_eq!(
        clouds(f64::NAN, &[still(1.0, 2.0, 3.0)]).problems().len(),
        1
    );
    assert_eq!(
        clouds(f64::INFINITY, &[still(1.0, 2.0, 3.0)])
            .problems()
            .len(),
        1
    );
    let bad = [
        still(1.0, 2.0, 3.0),
        still(1.0, 2.0, 0.0),
        still(1.0, 2.0, -3.0),
        still(f64::NAN, 2.0, 3.0),
        still(1.0, f64::INFINITY, 3.0),
        Puff(1.0, 2.0, 3.0, 1, f64::NAN, 0.0, 1, 0.0),
        Puff(1.0, 2.0, 3.0, 1, 0.0, f64::NEG_INFINITY, 1, 0.0),
        Puff(1.0, 2.0, 3.0, 1, 0.0, 0.0, 1, f64::NAN),
        still(1.0, 2.0, f64::NAN),
    ];
    assert_eq!(
        clouds(0.55, &bad).problems(),
        [
            "clouds: puff 1: a radius must be more than 0",
            "clouds: puff 2: a radius must be more than 0",
            "clouds: puff 3: every number must be finite",
            "clouds: puff 4: every number must be finite",
            "clouds: puff 5: every number must be finite",
            "clouds: puff 6: every number must be finite",
            "clouds: puff 7: every number must be finite",
            "clouds: puff 8: every number must be finite",
        ]
    );
}
