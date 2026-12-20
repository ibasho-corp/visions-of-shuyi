//! The battle map's small touches in the glyph look (ticket 1334): their
//! marks in the map's cells, darkening as they play.

use super::*;

use trpg_content::effect::bursts::Spot;
use trpg_core::Pos;

use crate::color::Rgb;
use crate::glyph_buffer::Rect;
use crate::map_view::scene::{MapScene, TouchKind};
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::tests::ctx;

/// A touch of `kind` and sheet `sheet` on `pos`, `ms` in.
fn touch(kind: TouchKind, sheet: &str, pos: Pos, ms: u64) -> TouchView {
    TouchView {
        kind,
        sheet: sheet.into(),
        pos,
        at: Spot::Feet,
        ms,
        frame: (kind == TouchKind::Hit).then_some(2),
    }
}

/// 5 × 4 tiles of grass with the brigand on (1, 1), painted in the glyph
/// look with `touches`.
fn painted(c: &Ctx, touches: &[TouchView]) -> GlyphBuffer {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let mut buf = blank();
    let over = MapOver {
        drifts: &[],
        touches,
        reactions: &[],
        critters: &[],
    };
    let area = Rect::new(0, 0, 10, 4);
    MapSkin::glyph().paint_battle(c, &scene, None, over, area, &mut buf);
    buf
}

/// The glyph and ink of cell `(x, y)`.
fn cell(buf: &GlyphBuffer, x: i32, y: i32) -> (char, Rgb) {
    let c = buf.get(x, y).expect("in the buffer");
    (c.glyph, c.fg)
}

#[test]
fn a_steps_marks_go_on_its_tile_and_the_others_over_the_unit() {
    let c = ctx();
    let ink = |name: &str| c.palette.lookup(name).unwrap();
    // A step's dust on (0, 2): `°` in both its cells, at full brightness
    // as it starts.
    let buf = painted(&c, &[touch(TouchKind::Step, "dust_small", p(0, 2), 0)]);
    assert_eq!(cell(&buf, 0, 2), ('°', ink("text_dim")));
    assert_eq!(cell(&buf, 1, 2), ('°', ink("text_dim")));
    // The heal on the brigand at (1, 1): its crosses on the row over it,
    // the brigand's label left as it was.
    let plain = painted(&c, &[]);
    let buf = painted(&c, &[touch(TouchKind::Heal, "heal", p(1, 1), 0)]);
    assert_eq!(cell(&buf, 2, 0), ('+', ink("hp_high")));
    assert_eq!(cell(&buf, 3, 0), ('+', ink("hp_high")));
    assert_eq!(cell(&buf, 2, 1), cell(&plain, 2, 1));
    // A step's dust on the tile the brigand stands on (a walk's last):
    // over it too.
    let buf = painted(&c, &[touch(TouchKind::Step, "dust_small", p(1, 1), 0)]);
    assert_eq!(cell(&buf, 2, 0), ('°', ink("text_dim")));
    assert_eq!(cell(&buf, 2, 1), cell(&plain, 2, 1));
    // A heal on the bottom row: on the row over it.
    let buf = painted(&c, &[touch(TouchKind::Heal, "heal", p(2, 3), 0)]);
    assert_eq!(cell(&buf, 4, 2), ('+', ink("hp_high")));
    // A step's dust on the top row: on its own tile.
    let buf = painted(&c, &[touch(TouchKind::Step, "dust_small", p(0, 0), 0)]);
    assert_eq!(cell(&buf, 0, 0), ('°', ink("text_dim")));
    // A splash's two marks, one in each cell.
    let buf = painted(&c, &[touch(TouchKind::Step, "splash", p(3, 3), 0)]);
    assert_eq!((cell(&buf, 6, 3).0, cell(&buf, 7, 3).0), ('°', '•'));
    // On the map's top row, a touch over a unit has no row to go on.
    let buf = painted(&c, &[touch(TouchKind::Hit, "hit_star", p(1, 0), 0)]);
    assert_eq!(buf.items(), plain.items());
    for x in 0..10 {
        for y in 0..4 {
            assert_eq!(cell(&buf, x, y), cell(&plain, x, y), "({x}, {y})");
        }
    }
}

#[test]
fn the_marks_of_a_touch_darken_as_it_plays_and_go() {
    let c = ctx();
    let dust = |ms| {
        let buf = painted(&c, &[touch(TouchKind::Step, "dust_small", p(0, 2), ms)]);
        cell(&buf, 0, 2)
    };
    let full = c.palette.lookup("text_dim").unwrap();
    // Half way through its 800 ms: darker, not gone.
    let (glyph, half) = dust(400);
    assert_eq!(glyph, '°');
    assert_eq!(half, full.scale(1.0 - 0.5 * (1.0 - MARK_GONE)));
    // Played: the grass's own cell again.
    let plain = painted(&c, &[]);
    assert_eq!(dust(800), cell(&plain, 0, 2));
    // The held star doesn't darken.
    let buf = painted(&c, &[touch(TouchKind::Hit, "hit_star", p(1, 2), 90)]);
    assert_eq!(cell(&buf, 2, 1), ('*', c.palette.lookup("white").unwrap()));
}

/// One snapshot of the glyph look: a step's dust, a heal and a star.
#[test]
fn the_touches_in_the_glyph_look_snapshot() {
    let c = ctx();
    let buf = painted(
        &c,
        &[
            touch(TouchKind::Step, "dust_small", p(0, 2), 240),
            touch(TouchKind::Heal, "heal", p(1, 1), 450),
            touch(TouchKind::Hit, "hit_star", p(3, 2), 50),
            touch(TouchKind::Step, "leaves", p(4, 3), 100),
        ],
    );
    let rows: Vec<String> = (0..4)
        .map(|y| (0..10).map(|x| cell(&buf, x, y).0).collect())
        .collect();
    insta::assert_snapshot!(rows.join("\n"));
}
