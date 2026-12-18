//! Tests of how the skins paint the element states and the marks (ticket
//! 1440): tests of a look, so they read cells, colours and items.

use super::*;
use crate::glyph_buffer::Item;
use crate::map_view::MapSkin;
use crate::map_view::scene::states;
use crate::map_view::sprite::tests::{p, painted, plains};
use crate::screen::Ctx;
use crate::screen::tests::ctx;

/// [`plains`] with (0, 0) wet, (1, 0) oily and (2, 1) steaming.
fn stately(c: &Ctx) -> MapScene {
    let mut scene = plains(c);
    scene.tint([p(0, 0)], states::WET);
    scene.tint([p(1, 0)], states::OILY);
    scene.tint([p(2, 1)], states::STEAM);
    scene
}

/// The two cells of tile `(dx, dy)` of a glyph map painted at (2, 1).
fn cells(buf: &GlyphBuffer, dx: i32, dy: i32) -> [Cell; 2] {
    let x = 2 + dx * TILE_W_CELLS;
    [0, 1].map(|i| *buf.get(x + i, 1 + dy).unwrap())
}

#[test]
fn the_states_come_off_the_scene_by_their_ids_and_a_plain_scene_has_none() {
    let c = ctx();
    let mut scene = stately(&c);
    let grounds = Grounds::take(&mut scene).unwrap();
    assert_eq!(scene.ranges, []);
    let mut got = grounds.0.clone();
    got.sort();
    assert_eq!(
        got,
        [(p(0, 0), "wet"), (p(1, 0), "oily"), (p(2, 1), "steam")]
    );
    assert_eq!(Grounds::take(&mut plains(&c)), None);
}

#[test]
fn each_state_has_a_glyph_and_a_colour_of_the_palette() {
    let c = ctx();
    for (id, _) in states::ALL {
        let ink = ink(id).unwrap();
        assert!(c.palette.lookup(ink.color).is_some(), "{id}: {}", ink.color);
        assert!(
            c.game.content.font.glyphs.contains_key(&ink.glyph),
            "{id}: {}",
            ink.glyph
        );
    }
    assert_eq!(ink("mud"), None);
}

#[test]
fn the_glyph_look_draws_a_state_on_both_cells_its_ground_washed_towards_it() {
    let c = ctx();
    let skin = MapSkin::glyph();
    let plain = painted(&c, &skin, &plains(&c));
    let wet = painted(&c, &skin, &stately(&c));
    let water = c.palette.lookup("water").unwrap();
    for (before, after) in cells(&plain, 0, 0).into_iter().zip(cells(&wet, 0, 0)) {
        assert_eq!((after.glyph, after.fg), ('~', water));
        assert_eq!(after.bg, before.bg.lerp(water, GROUND_BLEND));
    }
    let oily = cells(&wet, 1, 0)[0];
    assert_eq!(
        (oily.glyph, oily.fg),
        ('•', c.palette.lookup("text_dim").unwrap())
    );
    assert_eq!(cells(&wet, 2, 1)[1].glyph, '░');
    // A tile with no state is as it was.
    assert_eq!(cells(&wet, 1, 1), cells(&plain, 1, 1));
}

#[test]
fn the_playdate_changes_only_the_glyph() {
    use crate::map_view::playdate::tests::{painted, plains};
    let c = ctx();
    let plain = painted(&c, &plains(&c));
    let mut scene = plains(&c);
    scene.tint([p(3, 2)], states::WET);
    let wet = painted(&c, &scene);
    let mut changed = 0;
    for y in 0..60 {
        for x in 0..120 {
            let (Some(&a), Some(&b)) = (plain.get(x, y), wet.get(x, y)) else {
                continue;
            };
            if a != b {
                assert_eq!(b, Cell { glyph: '~', ..a });
                changed += 1;
            }
        }
    }
    assert_eq!(changed, TILE_W_CELLS);
}

#[test]
fn a_unit_on_a_state_has_its_letters_over_the_states_ground() {
    let c = ctx();
    let skin = MapSkin::glyph();
    let mut scene = stately(&c);
    scene
        .units
        .push(crate::map_view::sprite::tests::brigand(p(0, 0)));
    let buf = painted(&c, &skin, &scene);
    let water = c.palette.lookup("water").unwrap();
    let [left, _] = cells(&buf, 0, 0);
    assert_eq!(left.glyph, 'B');
    let plain = cells(&painted(&c, &skin, &plains(&c)), 0, 0)[0];
    assert_eq!(left.bg, plain.bg.lerp(water, GROUND_BLEND));
}

/// The overlays painted on the mark's square of the tile at (2, 1).
fn mark_overlays(buf: &GlyphBuffer) -> Vec<Rgb> {
    let square = mark_rect((2, 1));
    buf.items()
        .iter()
        .filter_map(|i| match i {
            Item::Rect(o) if o.rect == square => Some(o.color),
            _ => None,
        })
        .collect()
}

#[test]
fn a_marked_unit_has_a_square_of_its_marks_colour_in_its_tiles_corner() {
    let c = ctx();
    let mut scene = plains(&c);
    scene
        .units
        .push(crate::map_view::sprite::tests::brigand(p(0, 0)));
    let glyph = MapSkin::glyph();
    assert_eq!(mark_overlays(&painted(&c, &glyph, &scene)), []);
    let elements = [
        Element::Fire,
        Element::Ice,
        Element::Water,
        Element::Lightning,
        Element::Wind,
        Element::Oil,
    ];
    for e in elements {
        scene.units[0].mark = Some(e);
        let color = c.palette.lookup(mark_color(e).unwrap()).unwrap();
        assert_eq!(
            mark_overlays(&painted(&c, &glyph, &scene)),
            [color],
            "{e:?}"
        );
    }
    // The Playdate: a square in the letters' ink, whatever the element.
    let squares = |buf: &GlyphBuffer| {
        let items = buf.items().iter();
        let square = |o: &&crate::glyph_buffer::Overlay| (o.rect.w, o.rect.h) == (MARK_PX, MARK_PX);
        items
            .filter_map(|i| match i {
                Item::Rect(o) => Some(o),
                _ => None,
            })
            .filter(square)
            .count()
    };
    let mut one_bit = crate::map_view::playdate::tests::plains(&c);
    one_bit
        .units
        .push(crate::map_view::sprite::tests::brigand(p(3, 2)));
    let pd = |s: &MapScene| crate::map_view::playdate::tests::painted(&c, s);
    assert_eq!(squares(&pd(&one_bit)), 0);
    one_bit.units[0].mark = Some(Element::Wind);
    assert_eq!(squares(&pd(&one_bit)), 1);
    // None for no element, nor for someone on no side.
    scene.units[0].mark = Some(Element::None);
    assert_eq!(mark_overlays(&painted(&c, &glyph, &scene)), []);
    scene.units[0].mark = Some(Element::Fire);
    scene.units[0].sided = false;
    assert_eq!(mark_overlays(&painted(&c, &glyph, &scene)), []);
}

#[test]
fn a_marks_square_is_three_pixels_one_in_from_its_tiles_corner() {
    // The tile whose left cell is (2, 1): 8 × 16 px cells.
    assert_eq!(mark_rect((2, 1)), Rect::new(17, 17, MARK_PX, MARK_PX));
    assert_eq!(mark_rect((0, 0)), Rect::new(1, 1, 3, 3));
}

#[test]
fn an_own_elements_square_is_three_pixels_a_pixel_over_the_hp_bar() {
    // The tile whose left cell is (2, 1): its bottom at 32 px, its 2 px
    // HP bar from 30, a pixel clear above it.
    assert_eq!(own_mark_rect((2, 1)), Rect::new(17, 26, MARK_PX, MARK_PX));
    assert_eq!(own_mark_rect((0, 0)), Rect::new(1, 10, 3, 3));
}

/// Ticket 1537: a unit's own element is a square of its colour in its
/// tile's bottom-left corner in the glyph look, and of the letters' ink on
/// the Playdate; beside a hit's mark, each in its corner.
#[test]
fn a_units_own_element_has_a_square_in_its_tiles_bottom_left() {
    let c = ctx();
    let glyph = MapSkin::glyph();
    let mut scene = plains(&c);
    scene
        .units
        .push(crate::map_view::sprite::tests::brigand(p(0, 0)));
    let at = |buf: &GlyphBuffer, square: PxRect| -> Vec<Rgb> {
        let items = buf.items().iter();
        let colors = items.filter_map(|i| match i {
            Item::Rect(o) if o.rect == square => Some(o.color),
            _ => None,
        });
        colors.collect()
    };
    let own = own_mark_rect((2, 1));
    assert_eq!(at(&painted(&c, &glyph, &scene), own), []);
    scene.units[0].own_element = Some(Element::Ice);
    scene.units[0].mark = Some(Element::Fire);
    let buf = painted(&c, &glyph, &scene);
    let ink = |e| c.palette.lookup(mark_color(e).unwrap()).unwrap();
    assert_eq!(at(&buf, own), [ink(Element::Ice)]);
    assert_eq!(at(&buf, mark_rect((2, 1))), [ink(Element::Fire)]);
    // None for no element.
    scene.units[0].own_element = Some(Element::None);
    assert_eq!(at(&painted(&c, &glyph, &scene), own), []);
    // The Playdate: the letters' ink, at the same place on its tile.
    let mut one_bit = crate::map_view::playdate::tests::plains(&c);
    one_bit
        .units
        .push(crate::map_view::sprite::tests::brigand(p(3, 2)));
    let pd = |s: &MapScene| crate::map_view::playdate::tests::painted(&c, s);
    let squares = |buf: &GlyphBuffer| {
        let rects = buf.items().iter().filter_map(|i| match i {
            Item::Rect(o) if (o.rect.w, o.rect.h) == (MARK_PX, MARK_PX) => Some(o.rect),
            _ => None,
        });
        rects.collect::<Vec<_>>()
    };
    assert_eq!(squares(&pd(&one_bit)), []);
    one_bit.units[0].own_element = Some(Element::Oil);
    let drawn = squares(&pd(&one_bit));
    assert_eq!(drawn.len(), 1);
    // In some tile's bottom-left corner, as on the PC.
    let tile = ((drawn[0].x - 1) / 8, (drawn[0].y - 10) / 16);
    assert_eq!(drawn[0], own_mark_rect(tile));
}

#[test]
fn the_units_painter_still_paints_over_the_states() {
    // What the units' painter draws over everything (the edge arrows) is
    // the same with states on the ground: only the states' tiles differ.
    let c = ctx();
    let skin = MapSkin::glyph();
    let mut plain = plains(&c);
    plain.more = crate::map_view::sprite::tests::every_edge();
    let mut stately = stately(&c);
    stately.more = plain.more;
    let (a, b) = (painted(&c, &skin, &plain), painted(&c, &skin, &stately));
    let state_cells = [(2, 1), (3, 1), (4, 1), (5, 1), (6, 2), (7, 2)];
    let mut same = 0;
    for y in 0..8 {
        for x in 0..12 {
            if !state_cells.contains(&(x, y)) {
                assert_eq!(a.get(x, y), b.get(x, y), "({x}, {y})");
                same += 1;
            }
        }
    }
    assert!(same > 0);
    assert_eq!(a.items(), b.items());
}
