//! A backdrop picture across an area wider than it (the title's, a
//! fight's; ADR-0056): the picture in the middle, and a strip at each of
//! its edges again, mirrored, out to the area's edges, so a mirrored edge
//! continues the picture without a seam whatever the console's width
//! (ticket 0267).

use crate::glyph_buffer::{Layer, PxRect, Sprite};
use trpg_content::ImageId;

/// The sprites of `src` of `image` at `zoom` across `area` (console
/// pixels): the picture centred in it, `area`'s height, and a mirrored
/// strip each side, as wide as it takes to reach the area's edge (a
/// leftover odd pixel past it).
pub fn mirrored(image: ImageId, src: PxRect, area: PxRect, zoom: i32) -> [Sprite; 3] {
    let zoom = zoom.max(1);
    let middle = PxRect::new(
        area.x + (area.w - src.w * zoom) / 2,
        area.y,
        src.w * zoom,
        area.h,
    );
    // Backdrop pixels a strip takes: the side's width, rounded up.
    let side = (middle.x - area.x).max(0);
    let strip_w = (side + zoom - 1) / zoom;
    let strip = |src_x: i32, dest_x: i32| {
        let mut s = Sprite::new(
            image,
            PxRect::new(src_x, src.y, strip_w, src.h),
            PxRect::new(dest_x, area.y, strip_w * zoom, area.h),
            Layer::Under,
        );
        s.flip_x = true;
        s
    };
    [
        Sprite::new(image, src, middle, Layer::Under),
        strip(src.x, middle.x - strip_w * zoom),
        strip(src.x + src.w - strip_w, middle.x + middle.w),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The picture is centred and the strips reach both edges, at the
    /// old 800-pixel console and the 16:9 one's 912.
    #[test]
    fn the_strips_reach_the_edges_of_any_width() {
        let c = crate::screen::tests::ctx();
        let image = c.game.content.battlers.backdrops.default.unwrap();
        let src = PxRect::new(0, 40, 336, 192);
        for width in [800, 912] {
            let area = PxRect::new(0, 0, width, 384);
            let [middle, left, right] = mirrored(image, src, area, 2);
            assert_eq!(middle.dest.w, 672);
            assert_eq!(
                middle.dest.x - area.x,
                area.x + area.w - (middle.dest.x + middle.dest.w)
            );
            assert!(left.dest.x <= 0 && left.dest.x > -2, "{width}");
            assert_eq!(left.dest.x + left.dest.w, middle.dest.x);
            assert_eq!(right.dest.x, middle.dest.x + middle.dest.w);
            assert!(
                right.dest.x + right.dest.w >= width && right.dest.x + right.dest.w < width + 2
            );
            assert!(left.flip_x && right.flip_x && !middle.flip_x);
            // The left strip is the picture's left edge, the right its right.
            assert_eq!(left.src.x, src.x);
            assert_eq!(right.src.x + right.src.w, src.x + src.w);
            assert_eq!((left.src.y, left.src.h), (src.y, src.h));
        }
    }

    /// An area that doesn't start at the console's edge: the strips reach
    /// its own edges, measured from where it starts.
    #[test]
    fn the_strips_reach_the_edges_of_an_area_inset_from_the_console() {
        let c = crate::screen::tests::ctx();
        let image = c.game.content.battlers.backdrops.default.unwrap();
        let src = PxRect::new(0, 40, 336, 192);
        let area = PxRect::new(40, 16, 912, 384);
        let [middle, left, right] = mirrored(image, src, area, 2);
        assert_eq!(middle.dest, PxRect::new(160, 16, 672, 384));
        assert_eq!(left.dest, PxRect::new(40, 16, 120, 384));
        assert_eq!(left.src.w, 60);
        assert_eq!(right.dest, PxRect::new(832, 16, 120, 384));
    }
}
