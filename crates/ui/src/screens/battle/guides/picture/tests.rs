use super::*;

use trpg_content::guide_picture::Topic;

use crate::Rgb;
use crate::console::ConsoleSpec;
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::input::Action;
use crate::screens::battle::BattleScreen;

/// A region of the staged screen.
fn region(x: i32, y: i32, w: i32, h: i32) -> Region {
    Region { x, y, w, h }
}

/// A picture staged in the test battle `quick`, about the tile at cells
/// (18, 13): a tenth of a second, the cursor up, a tenth of a second.
fn def() -> GuidePicture {
    GuidePicture {
        topic: Topic::Lesson("cursor".into()),
        battle: "quick".into(),
        show: region(18, 13, 4, 2),
        steps: vec![
            Step::Wait(100),
            Step::Act(Action::CursorUp),
            Step::Wait(100),
        ],
    }
}

/// The tile under the staged battle's cursor, read from its map scene.
fn cursor(p: &Picture) -> Option<trpg_core::Pos> {
    let game = p.game()?;
    game.screen::<BattleScreen>()?
        .scene(game.ctx())
        .cursor_tile()
}

#[test]
fn a_picture_plays_its_steps_at_their_times_and_starts_over() {
    let ctx = crate::screen::tests::ctx();
    let mut p = Picture::new(&ctx, &def()).unwrap();
    assert_eq!(
        p.game().and_then(Game::top_screen),
        Some(BattleScreen::NAME)
    );
    let start = cursor(&p).unwrap();
    // Not yet: the first wait hasn't run out.
    p.tick(0.05);
    assert_eq!(cursor(&p), Some(start));
    assert!(!p.at_end());
    // It has: the cursor went up, and the last wait is under way.
    p.tick(0.06);
    assert_eq!(cursor(&p), Some(trpg_core::Pos::new(start.x, start.y - 1)));
    assert!(p.at_end());
    // The loop is over: the battle starts afresh, the cursor where it was.
    p.tick(0.1);
    assert_eq!(cursor(&p), Some(start));
    assert!(!p.at_end());
}

/// Ticket 1522: the staged map is drawn at 2× whatever the player's zoom,
/// by the player's skin, and the player's own zoom is left as it was.
#[test]
fn a_picture_is_staged_at_two_times_whatever_the_players_zoom() {
    let mut ctx = crate::screen::tests::ctx();
    let sprite = crate::map_view::skin_named(&ctx.game.content, "sprite").unwrap();
    crate::screen::ShuyiCtx::set_map_skin(&mut ctx, sprite);
    for zoom in MapZoom::ALL {
        ctx.change_settings(|s| s.game.map_zoom = zoom).unwrap();
        let p = Picture::new(&ctx, &def()).unwrap();
        let staged = p.game().unwrap().ctx();
        assert_eq!(staged.game.map_skin.zoom(), Some(PICTURE_ZOOM), "{zoom:?}");
        assert_eq!(staged.settings().game.map_zoom, PICTURE_ZOOM);
        assert_eq!(staged.game.map_skin.tileset_id(), Some("test"));
        // Its painted pictures take names of their own (1550).
        assert_eq!(staged.game.staging, crate::screen::Staging::Picture);
        assert_eq!(ctx.game.staging, crate::screen::Staging::Players);
        assert_eq!(ctx.settings().game.map_zoom, zoom);
        assert_eq!(ctx.game.map_skin.zoom(), Some(zoom));
    }
    // A skin that can't zoom is the player's as it is.
    let glyphs = crate::screen::tests::ctx();
    let p = Picture::new(&glyphs, &def()).unwrap();
    assert_eq!(p.game().unwrap().ctx().game.map_skin.name(), "glyph");
}

#[test]
fn no_picture_below_the_full_graphics_tier_or_in_the_playdates_skins() {
    let mut ctx = crate::screen::tests::ctx();
    assert!(shown(&ctx));
    ctx.platform = ctx.platform.clone().with_graphics(GraphicsTier::Reduced);
    assert!(!shown(&ctx));
    assert!(Picture::new(&ctx, &def()).is_none());
    let mut ctx = crate::screen::tests::ctx();
    ctx.game.skin_set = SkinSet::Playdate;
    assert!(Picture::new(&ctx, &def()).is_none());
}

/// The `w` × `h` cells of `frame` from `(x, y)`, cut by hand.
fn cut(frame: &GlyphBuffer, (x, y): (i32, i32), (w, h): (u16, u16)) -> GlyphBuffer {
    let spec = ConsoleSpec {
        cols: w,
        rows: h,
        ..frame.spec()
    };
    let blank = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let mut out = GlyphBuffer::with_spec(spec, blank).with_widths(frame.widths().clone());
    out.blit(frame, -x, -y);
    out
}

/// Every cell of a buffer, row by row.
fn cells(b: &GlyphBuffer) -> Vec<Option<Cell>> {
    let (w, h) = (i32::from(b.width()), i32::from(b.height()));
    (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| b.get(x, y).copied())
        .collect()
}

/// Ticket 1459: each box's frame is its size, at 1:1, centred on the
/// region: Guides' 32 × 12 and Vix's 22 × 12 hold the region whole, and
/// the 32 × 12 is the crop 0469 cut around the region's middle cell.
#[test]
fn the_frame_is_its_size_centred_on_the_region_and_stays_on_the_screen() {
    let ctx = crate::screen::tests::ctx();
    let at = |show, (w, h): (u16, u16)| {
        let p = Picture::new(&ctx, &GuidePicture { show, ..def() }).unwrap();
        let screen = p.game().unwrap().buffer().clone();
        let frame = p.frame(i32::from(w), i32::from(h)).unwrap();
        assert_eq!((frame.width(), frame.height()), (w, h));
        (frame, screen)
    };
    // Around (18..22, 13..15): Guides' from (4, 8), as 0469's crop around
    // (20, 14) was, and not from elsewhere; Vix's from (9, 8).
    let (frame, screen) = at(region(18, 13, 4, 2), (32, 12));
    assert_eq!(cells(&frame), cells(&cut(&screen, (4, 8), (32, 12))));
    assert_ne!(cells(&frame), cells(&cut(&screen, (36, 20), (32, 12))));
    let (frame, screen) = at(region(18, 13, 4, 2), (22, 12));
    assert_eq!(cells(&frame), cells(&cut(&screen, (9, 8), (22, 12))));
    // A region as big as Vix's box is all of it.
    let (frame, screen) = at(region(40, 3, 22, 12), (22, 12));
    assert_eq!(cells(&frame), cells(&cut(&screen, (40, 3), (22, 12))));
    // At a corner it stays on the 114 × 32 screen: from (0, 0), or from
    // (82, 20) at the other corner.
    let (corner, screen) = at(region(0, 0, 4, 2), (32, 12));
    assert_eq!(cells(&corner), cells(&cut(&screen, (0, 0), (32, 12))));
    let (corner, screen) = at(region(110, 30, 4, 2), (32, 12));
    assert_eq!(cells(&corner), cells(&cut(&screen, (82, 20), (32, 12))));
}

/// Ticket 1459: a region that fits a box is whole in its frame,
/// centred (the odd cell after); one at the screen's edge pushes the frame
/// back on; one bigger than the box shows its middle.
#[test]
fn a_frame_holds_a_region_that_fits_whole() {
    let screen = (100, 32);
    assert_eq!(frame_at(region(18, 13, 4, 2), (22, 12), screen), (9, 8));
    // An odd room: 11 columns, 5 before and 6 after; 9 rows, 4 and 5.
    assert_eq!(frame_at(region(20, 10, 11, 3), (22, 12), screen), (15, 6));
    assert_eq!(frame_at(region(0, 0, 22, 12), (22, 12), screen), (0, 0));
    assert_eq!(frame_at(region(1, 1, 2, 2), (22, 12), screen), (0, 0));
    assert_eq!(frame_at(region(97, 29, 3, 3), (22, 12), screen), (78, 20));
    // Too big: its middle, 30 wide in 22, 4 in from each side.
    assert_eq!(frame_at(region(40, 0, 30, 12), (22, 12), screen), (44, 0));
    // A box bigger than the screen starts at its corner.
    assert_eq!(frame_at(region(10, 10, 4, 4), (120, 40), screen), (0, 0));
}

proptest::proptest! {
    /// Ticket 1459: every region on the screen that fits a box is whole
    /// in its frame, and the frame is on the screen.
    #[test]
    fn every_region_that_fits_is_whole_in_its_frame(
        (cols, rows) in (1..=40i32, 1..=32i32),
        (w, h) in (1..=40i32, 1..=32i32),
        (fx, fy) in (0.0..=1.0f64, 0.0..=1.0f64),
    ) {
        let (w, h) = (w.min(cols), h.min(rows));
        // Somewhere on a screen of 100 cells by 32 (`frame_at` takes any).
        #[expect(clippy::cast_possible_truncation)]
        let at = |room: i32, f: f64| (f64::from(room) * f) as i32;
        let r = region(at(100 - w, fx), at(32 - h, fy), w, h);
        let (x, y) = frame_at(r, (cols, rows), (100, 32));
        proptest::prop_assert!(x >= 0 && y >= 0 && x + cols <= 100 && y + rows <= 32);
        proptest::prop_assert!(x <= r.x && r.x + r.w <= x + cols, "{r:?} {x}");
        proptest::prop_assert!(y <= r.y && r.y + r.h <= y + rows, "{r:?} {y}");
    }
}

#[test]
fn its_debug_names_it_and_its_topic() {
    let ctx = crate::screen::tests::ctx();
    let p = Picture::new(&ctx, &def()).unwrap();
    let shown = format!("{p:?}");
    assert!(shown.starts_with("Picture"), "{shown}");
    assert!(shown.contains("cursor"), "{shown}");
}

/// A battle that doesn't exist (the file is checked, but a picture made
/// by hand isn't) shows nothing, and playing it does nothing.
#[test]
fn a_picture_whose_battle_wont_start_shows_nothing() {
    let ctx = crate::screen::tests::ctx();
    let mut p = Picture::new(
        &ctx,
        &GuidePicture {
            battle: "no_such_battle".into(),
            ..def()
        },
    )
    .unwrap();
    p.tick(1.0);
    assert!(p.game().is_none());
    assert!(p.frame(32, 12).is_none());
}

#[test]
fn show_moves_the_frame_until_the_loop_starts_again() {
    let ctx = crate::screen::tests::ctx();
    let forecast = region(78, 5, 4, 2);
    let def = GuidePicture {
        steps: vec![Step::Wait(100), Step::Show(forecast), Step::Wait(100)],
        ..def()
    };
    let mut p = Picture::new(&ctx, &def).unwrap();
    let at = |p: &Picture, x: i32, y: i32| p.game().unwrap().buffer().get(x, y).copied();
    let corner = |p: &Picture| p.frame(32, 12).unwrap().get(0, 0).copied();
    // About (18, 13), then (78, 5): kept on the screen, from (68, 0).
    assert_eq!(corner(&p), at(&p, 4, 8));
    assert_eq!(p.region(), def.show);
    p.tick(0.11);
    assert_eq!(corner(&p), at(&p, 68, 0));
    assert_eq!(p.region(), forecast);
    p.tick(0.1);
    assert_eq!(corner(&p), at(&p, 4, 8));
}

/// A loop that opens with an action plays it at once, before any time
/// passes, and again at once when it starts over.
#[test]
fn an_action_at_the_start_plays_before_any_time_passes() {
    let ctx = crate::screen::tests::ctx();
    let start = cursor(&Picture::new(&ctx, &def()).unwrap()).unwrap();
    let def = GuidePicture {
        steps: vec![Step::Act(Action::CursorUp), Step::Wait(100)],
        ..def()
    };
    let up = Some(trpg_core::Pos::new(start.x, start.y - 1));
    let mut p = Picture::new(&ctx, &def).unwrap();
    assert_eq!(cursor(&p), up);
    p.tick(0.1);
    assert_eq!(cursor(&p), up);
}
