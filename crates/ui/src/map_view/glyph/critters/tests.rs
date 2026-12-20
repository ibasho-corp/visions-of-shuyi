//! The battle map's critters in the glyph look (ticket 1547): each its
//! critter's mark, on the cell of its tile its feet are over.

use super::*;

use trpg_content::effect::critters::{Act, Facing};
use trpg_core::Pos;

use crate::color::Rgb;
use crate::glyph_buffer::Rect;
use crate::map_view::scene::MapScene;
use crate::map_view::sprite::tests::{blank, brigand, p};
use crate::map_view::{MapOver, MapSkin};
use crate::screen::tests::ctx;

/// A critter `kind` on `pos`, its feet at `feet`.
fn critter(kind: &str, pos: Pos, feet: (i32, i32)) -> CritterView {
    CritterView {
        kind: kind.into(),
        pos,
        feet,
        act: Act::Idle,
        facing: Facing::Right,
        frame: 0,
        flies: kind == "butterfly",
    }
}

/// 5 × 4 tiles of grass with the brigand on (1, 1), painted in the glyph
/// look with `critters`.
fn painted(c: &Ctx, critters: &[CritterView]) -> GlyphBuffer {
    let id = c.game.content.terrain.display.id_of("plain");
    let mut scene = MapScene::new(p(0, 0), (5, 4));
    scene.set_terrain(|_| id);
    scene.push_unit(brigand(p(1, 1)));
    let mut buf = blank();
    let over = MapOver {
        drift: None,
        touches: &[],
        reactions: &[],
        critters,
    };
    let area = Rect::new(0, 0, 10, 4);
    MapSkin::glyph().paint_battle(c, &scene, None, over, area, &mut buf);
    buf
}

/// The glyph and ink of cell `(x, y)`.
fn cell_at(buf: &GlyphBuffer, x: i32, y: i32) -> (char, Rgb) {
    let c = buf.get(x, y).expect("in the buffer");
    (c.glyph, c.fg)
}

/// The glyphs of `buf`'s 4 rows of 10 cells.
fn rows(buf: &GlyphBuffer) -> Vec<String> {
    let row = |y| (0..10).map(|x| cell_at(buf, x, y).0).collect();
    (0..4).map(row).collect()
}

#[test]
fn a_critters_mark_goes_on_the_cell_its_feet_are_over_in_its_colour() {
    let c = ctx();
    let ink = |name: &str| c.palette.lookup(name).unwrap();
    let bare = painted(&c, &[]);
    // A rabbit on (0, 2), its feet on the tile's left half: the left cell.
    let buf = painted(&c, &[critter("rabbit", p(0, 2), (5, 14))]);
    assert_eq!(cell_at(&buf, 0, 2), ('"', ink("white")));
    assert_eq!(buf.get(1, 2), bare.get(1, 2), "the right cell as it was");
    // On its own background.
    assert_eq!(buf.get(0, 2).unwrap().bg, bare.get(0, 2).unwrap().bg);
    // A songbird on (3, 0), its feet on the right half: the right cell.
    let buf = painted(&c, &[critter("songbird", p(3, 0), (8, 12))]);
    assert_eq!(cell_at(&buf, 7, 0), ('\'', ink("text_highlight")));
    assert_eq!(buf.get(6, 0), bare.get(6, 0));
    // Off the view: nothing.
    let off = painted(&c, &[critter("duck", p(9, 9), (8, 14))]);
    assert_eq!(rows(&off), rows(&bare));
}

/// One snapshot of the glyph look: a rabbit, a songbird, a duck and a
/// butterfly on the grass.
#[test]
fn the_critters_in_the_glyph_look_snapshot() {
    let c = ctx();
    let critters = [
        critter("rabbit", p(0, 2), (5, 14)),
        critter("songbird", p(3, 0), (10, 12)),
        critter("duck", p(4, 3), (4, 14)),
        critter("butterfly", p(2, 2), (12, 9)),
    ];
    insta::assert_snapshot!(rows(&painted(&c, &critters)).join("\n"));
}
