//! The scene camera (debug builds, ticket 0228): the test map as a
//! backdrop (ADR-0048) behind a window of the console, panned by the pixel
//! and zoomed in whole steps, with a caption and a text box over it. For
//! checking by eye that a renderer keeps the scene sharp and seamless.
//!
//! The screen is the engine's (`shuyi_ui::debug::camera`, ticket 1154);
//! this game gives it the test map as its map skin paints it, where the
//! window and the box go, and what to say without the map.

use crate::prelude::*;
use alloc::rc::Rc;

use trpg_content::bundle::display_path;
use trpg_core::Pos;

use shuyi_ui::debug::CameraLayout;
pub use shuyi_ui::debug::SceneCameraScreen;

use crate::cinematic::MapPicture;
use crate::glyph_buffer::{GlyphBuffer, Rect};
use crate::map_view::{CursorStyle, CursorView, MapScene};
use crate::screen::Ctx;

/// The map shown: `assets-test/maps/test_small.map`.
const MAP: &str = "test_small";
/// The window the scene shows through: 384 × 224 console pixels, so the
/// test map in glyphs (224 × 128) is smaller than it at 1× and bigger from
/// 2× up; and the text box drawn over its bottom-right corner.
const LAYOUT: CameraLayout = CameraLayout::new(Rect::new(26, 4, 48, 14), Rect::new(62, 15, 24, 5));

/// The camera at 1× over the middle of the test map, as `ctx`'s map skin
/// paints it.
pub fn scene_camera(ctx: &Ctx) -> SceneCameraScreen {
    let missing = format!("No {}", display_path(&format!("maps/{MAP}.map")));
    SceneCameraScreen::new(ctx.console, map_picture(ctx), LAYOUT, missing)
}

/// The whole test map with a path and the cursor on it (pixel-placed
/// rectangles, to see them scale), painted by `ctx`'s map skin into a
/// buffer just big enough. `None` without the map.
fn map_picture(ctx: &Ctx) -> Option<Rc<GlyphBuffer>> {
    let map = ctx.game.content.maps.get(MAP)?;
    let tiles = &map.map.tiles;
    let size = (i32::from(tiles.width()), i32::from(tiles.height()));
    let mut scene = MapScene::new(Pos::new(0, 0), size);
    scene.set_terrain(|pos| tiles.get(pos).copied());
    scene.look.clone_from(&map.look);
    scene.path = [(2, 3), (3, 3), (4, 3), (4, 4), (5, 4)]
        .map(|(x, y)| Pos::new(x, y))
        .to_vec();
    scene.cursor = Some(CursorView::new(Pos::new(7, 3), 1.0, CursorStyle::Corners));
    MapPicture::paint(ctx, &ctx.game.map_skin, &scene).map(|picture| picture.0.scene)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::UiColor;
    use crate::console::{ConsoleSizes, ConsoleSpec};
    use crate::glyph_buffer::Cell;
    use crate::input::Action;
    use crate::map_view::skin_named;
    use crate::screen::tests::ctx;
    use crate::screen::{FrameInput, Screen, Shuyi, Transition};

    const WINDOW: Rect = LAYOUT.window;
    const TEXT_BOX: Rect = LAYOUT.text_box;

    fn update(screen: &mut SceneCameraScreen, ctx: &mut Ctx, input: &FrameInput) -> Transition {
        Screen::<Shuyi>::update(screen, ctx, input)
    }

    fn draw(ctx: &Ctx, screen: &SceneCameraScreen) -> GlyphBuffer {
        let p = &ctx.palette;
        let mut buf = GlyphBuffer::with_spec(
            ConsoleSpec::PC,
            Cell::new('x', p.get(UiColor::Text), p.get(UiColor::PanelBg)),
        );
        Screen::<Shuyi>::draw(screen, ctx, &mut buf);
        buf
    }

    /// One frame of `dt` seconds with `pressed` pressed and `held` down.
    fn frame(pressed: &[Action], dt: f32, held: &[Action]) -> FrameInput {
        FrameInput::new(pressed.to_vec(), dt, held.to_vec())
    }

    fn near(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3
    }

    #[test]
    fn the_sizes_are_the_windows_and_the_buffers_pixels() {
        assert_eq!(scene_camera(&ctx()).window_px(), (384, 224));
        // The text box overlaps the window's corner and sticks out of it.
        let overlap = WINDOW.intersect(&TEXT_BOX).unwrap();
        assert_eq!(overlap, Rect::new(62, 15, 12, 3));
    }

    #[test]
    fn the_scene_is_the_whole_test_map_as_the_skin_paints_it() {
        let mut ctx = ctx();
        let screen = scene_camera(&ctx);
        assert_eq!(Screen::<Shuyi>::name(&screen), "scene_camera");
        // 14 × 8 tiles of two cells by one.
        let scene = screen.picture().unwrap();
        assert_eq!((scene.width(), scene.height()), (28, 8));
        assert_ne!(scene.get(0, 0).unwrap().glyph, ' ');
        assert!(scene.backdrop().is_none());
        // The path and the cursor are rectangles on it.
        assert_ne!(scene.overlays(), [] as [shuyi_ui::frame::Overlay; 0]);
        assert!(near(screen.center(), (112.0, 64.0)));
        assert_eq!(screen.zoom(), 1);
        // The test tileset's tiles are 24 px: 336 × 192, in whole cells.
        ctx.game.map_skin = skin_named(&ctx.game.content, "sprite").unwrap();
        let screen = scene_camera(&ctx);
        let scene = screen.picture().unwrap();
        assert_eq!((scene.width(), scene.height()), (42, 12));
        assert_ne!(scene.sprites(), [] as [shuyi_ui::frame::Sprite; 0]);
        assert!(near(screen.center(), (168.0, 96.0)));
    }

    #[test]
    fn says_so_when_the_map_is_missing() {
        let mut ctx = ctx();
        ctx.game.content.maps.clear();
        let mut screen = scene_camera(&ctx);
        assert!(screen.picture().is_none());
        update(
            &mut screen,
            &mut ctx,
            &frame(&[Action::Confirm], 0.5, &[Action::CursorRight]),
        );
        let buf = draw(&ctx, &screen);
        assert!(buf.backdrop().is_none());
        let row: String = (0..40).map(|x| buf.get(x, 2).unwrap().glyph).collect();
        assert_eq!(row.trim(), "No assets-test/maps/test_small.map");
        assert!(!buf.get(WINDOW.x, WINDOW.y).unwrap().see_through);
    }
}
