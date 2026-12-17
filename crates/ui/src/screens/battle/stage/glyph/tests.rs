//! The combat stage's look: where the pictures and the plates go.

use trpg_content::image::ImageInfo;
use trpg_core::Faction;

use insta::assert_snapshot;

use super::*;
use crate::screen::tests::ctx;
use crate::screens::battle::layout;
use crate::screens::battle::stage::view::{BurstView, Numbers, Place};
use crate::settings::MapLook;

const WHITE: Rgb = Rgb::new(250, 250, 250);

/// A picture `w` × `h` px facing `faces` at `scale`, of the default image.
fn picture(c: &Ctx, (w, h): (u32, u32), faces: Facing, scale: (u32, u32)) -> Battler {
    Battler {
        id: "t".to_owned(),
        image: c.game.content.battlers.battlers["default"].image,
        size: ImageInfo::new(w, h),
        faces,
        scale,
    }
}

fn fighter(name: &str, faction: Faction, picture: Option<Battler>) -> FighterView {
    FighterView {
        name: name.to_owned(),
        faction,
        hp: 13,
        max: 20,
        lit: false,
        numbers: Some(Numbers {
            damage: 8,
            heals: false,
            hit: 96,
            crit: 3,
        }),
        picture,
        pose: Pose::default(),
    }
}

/// The lord (48×72, facing right) attacks a brigand (64×64 at 1.25×,
/// facing left), hand to hand, the lord on the left.
fn stage(c: &Ctx) -> StageView {
    let lord = picture(c, (48, 72), Facing::Right, (1, 1));
    let brigand = picture(c, (64, 64), Facing::Left, (5, 4));
    StageView {
        backdrop: c.game.content.battlers.backdrops.default,
        shade: trpg_content::Light::PLAIN,
        banner: None,
        fighters: [
            fighter("Ellery", Faction::Player, Some(lord)),
            fighter("Brigand", Faction::Enemy, Some(brigand)),
        ],
        left: 0,
        melee: true,
        striker: None,
        result: None,
        veil: false,
        bursts: Vec::new(),
    }
}

fn painted(c: &Ctx, view: &StageView) -> GlyphBuffer {
    let blank = Cell::new(
        '#',
        c.palette.get(UiColor::Text),
        c.palette.get(UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(
        <crate::console::ConsoleSpec as crate::console::ConsoleSizes>::PC,
        blank,
    );
    paint(c, view, &mut buf);
    buf
}

fn text(buf: &GlyphBuffer, x: i32, y: i32, n: i32) -> String {
    (x..x + n).map(|x| buf.get(x, y).unwrap().glyph).collect()
}

fn row(buf: &GlyphBuffer, y: i32) -> String {
    text(buf, STAGE.x, y, STAGE.w)
}

/// The scene's top, in console pixels.
const TOP: i32 = SCENE.y * CELL_H;
/// The lord's and the brigand's sprites as `stage` has them: at the
/// stage's 4×, centred on their middles, feet on the ground.
const LORD: (PxRect, PxRect) = (
    PxRect::new(0, 0, 48, 72),
    PxRect::new(MIDDLES[0] - 24 * Z, TOP + FEET_Y - 72 * Z, 48 * Z, 72 * Z),
);
const BRIGAND: (PxRect, PxRect) = (
    PxRect::new(0, 0, 64, 64),
    PxRect::new(MIDDLES[1] - 40 * Z, TOP + FEET_Y - 80 * Z, 80 * Z, 80 * Z),
);
/// The backdrop on the scene: its window, across the whole scene.
const BACK: (PxRect, PxRect) = (
    PxRect::new(8, 62, 320, 148),
    PxRect::new(0, TOP, SCENE.w * CELL_W, SCENE.h * CELL_H),
);

#[test]
fn the_stage_spans_the_map_view_and_the_side_panel_and_the_backdrop_fills_it() {
    let cols = crate::console::PC_COLS;
    // The map view's whole height (ticket 1522).
    assert_eq!(STAGE, Rect::new(0, MAP_VIEW.y, cols, MAP_VIEW.h));
    assert_eq!(SCENE, Rect::new(0, STAGE.y, cols, MAP_VIEW.h - 6));
    let scene_h = (MAP_VIEW.h - 6) * 16;
    assert_eq!(scene_px(), PxRect::new(0, STAGE.y * 16, cols * 8, scene_h));
    // A cell is 8×16 console pixels, as on the map grid.
    assert_eq!(px_rect(Rect::new(3, 5, 7, 2)), PxRect::new(24, 80, 56, 32));
    assert_eq!(PLATE, (cols / 2, 6));
    assert_eq!(SCENE.h + PLATE.1, STAGE.h);
    assert_eq!(PLATE.0 * 2, STAGE.w);
    // The map's zoom, and the moves' zoom with it.
    assert_eq!((ZOOM, Z), (4, 4));
    assert!((ZOOM_F - 4.0).abs() < f32::EPSILON);
    // The backdrop's window at 4× is the scene: its middle columns, and
    // rows inside the file round the ground.
    let (w, h) = trpg_content::battler::BACKDROP_PX;
    assert_eq!(BACKDROP_SRC.w * Z, scene_px().w);
    assert_eq!(BACKDROP_SRC.h * Z, scene_px().h);
    assert_eq!(BACKDROP_SRC.x * 2 + BACKDROP_SRC.w, int(w));
    assert!(BACKDROP_SRC.y + BACKDROP_SRC.h <= int(h));
    assert!((BACKDROP_SRC.y..BACKDROP_SRC.y + BACKDROP_SRC.h).contains(&GROUND_ROW));
    assert_eq!(FEET_Y, (GROUND_ROW - BACKDROP_SRC.y) * Z);
    // The fighters stand as far from the middle as each other.
    assert_eq!(MIDDLES[0] + MIDDLES[1], scene_px().w);
    assert_eq!(MIDDLES, [cols * 4 - 75 * Z, cols * 4 + 75 * Z]);
    // The game's tallest pictures (96 px once scaled) stand whole on the
    // ground inside the scene; the biggest one allowed is cut.
    const { assert!(96 * Z <= FEET_Y) };
    let (_, max_h) = trpg_content::battler::MAX_SCALED_PX;
    assert!(int(max_h * ZOOM) > FEET_Y, "the tallest pictures are cut");
    assert!(FEET_Y < scene_px().h);
}

#[test]
fn the_backdrop_is_its_window_across_the_scene() {
    let c = ctx();
    let image = c.game.content.battlers.backdrops.default.unwrap();
    let s = backdrop_sprite(image);
    assert_eq!((s.src, s.dest), BACK);
    assert!(!s.flip_x);
    assert_eq!((s.image, s.layer, s.opacity), (image, Layer::Under, 255));
    assert_eq!((s.clip, s.paint), (s.dest, Paint::Image));
}

#[test]
fn each_picture_stands_on_the_ground_at_four_times_its_size_facing_the_other() {
    let c = ctx();
    let view = stage(&c);
    let lord = fighter_sprite(&view, 0, WHITE).unwrap();
    // 48×72 at 4×, centred on the left middle, feet on the ground.
    assert_eq!((lord.src, lord.dest), LORD);
    assert_eq!(lord.clip, lord.dest);
    assert_eq!(
        (lord.flip_x, lord.opacity, lord.paint, lord.layer),
        (false, 255, Paint::Image, Layer::Under)
    );
    // 64×64 at 1.25× and 4× is 320×320, centred on the right; it looks left
    // as drawn, so it isn't mirrored on the right.
    let brigand = fighter_sprite(&view, 1, WHITE).unwrap();
    assert_eq!((brigand.src, brigand.dest), BRIGAND);
    assert!(!brigand.flip_x);
    // Swapped: each takes the other's place and is mirrored.
    let swapped = StageView { left: 1, ..view };
    let lord = fighter_sprite(&swapped, 0, WHITE).unwrap();
    assert_eq!(
        lord.dest,
        PxRect::new(MIDDLES[1] - 24 * Z, LORD.1.y, 48 * Z, 72 * Z)
    );
    assert!(lord.flip_x);
    let brigand = fighter_sprite(&swapped, 1, WHITE).unwrap();
    assert_eq!(
        brigand.dest,
        PxRect::new(MIDDLES[0] - 40 * Z, BRIGAND.1.y, 80 * Z, 80 * Z)
    );
    assert!(brigand.flip_x);
    assert_eq!(fighter_sprite(&swapped, 2, WHITE), None);
}

#[test]
fn a_fighter_without_a_picture_has_no_sprite() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[1].picture = None;
    assert_eq!(fighter_sprite(&view, 1, WHITE), None);
    assert!(fighter_sprite(&view, 0, WHITE).is_some());
    // The other's reach counts its own width only: 600 - 96 + 48.
    assert_eq!(reach_px(&view, 0), 552);
    // And its result sits high in the scene: the row over the ground's.
    assert_eq!(result_row(&view, 1), SCENE.y + FEET_Y / CELL_H - 1);
}

#[test]
fn a_run_up_reaches_until_the_pictures_overlap_or_only_steps() {
    let c = ctx();
    let mut view = stage(&c);
    // 600 between the middles, half of 192 + 320 between the edges, 48 in.
    assert_eq!(reach_px(&view, 0), 392);
    assert_eq!(reach_px(&view, 1), 392);
    view.melee = false;
    assert_eq!((reach_px(&view, 0), reach_px(&view, 1)), (STEP_PX, STEP_PX));
    // Pictures so wide they already overlap: a step at least.
    view.melee = true;
    let wide = picture(&c, (240, 72), Facing::Right, (1, 1));
    view.fighters[0].picture = Some(wide.clone());
    view.fighters[1].picture = Some(wide);
    assert_eq!(reach_px(&view, 0), STEP_PX);
    // A little narrower: 600 - 584 + 48 is a step; a pixel less wide,
    // two pixels more (half of 4).
    view.fighters[1].picture = Some(picture(&c, (52, 72), Facing::Right, (1, 1)));
    assert_eq!(reach_px(&view, 0), 64);
    view.fighters[1].picture = Some(picture(&c, (51, 72), Facing::Right, (1, 1)));
    assert_eq!(reach_px(&view, 0), 66);
}

#[test]
fn a_pose_moves_the_picture_toward_or_away_from_the_opponent() {
    let pose = |lunge, dodge, shake, fade| Pose {
        lunge,
        dodge,
        shake,
        flash: false,
        fade,
    };
    // At the stage's 4×: the moves' distances in the pictures' pixels,
    // four times over.
    assert_eq!(offset_px(&Pose::default(), 152), (0, 0));
    assert_eq!(offset_px(&pose(1.0, 0.0, 0.0, 0.0), 152), (152, 0));
    assert_eq!(offset_px(&pose(0.75, 0.0, 0.0, 0.0), 152), (114, 0));
    // Leaning back is its own, short distance.
    assert_eq!(offset_px(&pose(-1.0, 0.0, 0.0, 0.0), 152), (-32, 0));
    assert_eq!(offset_px(&pose(-0.5, 0.0, 0.0, 0.0), 152), (-16, 0));
    assert_eq!(offset_px(&pose(0.0, 1.0, 0.0, 0.0), 152), (-56, 0));
    assert_eq!(offset_px(&pose(0.0, 0.5, 0.0, 0.0), 152), (-28, 0));
    // Shaken away, then toward; twice as far for a critical.
    assert_eq!(offset_px(&pose(0.0, 0.0, 1.0, 0.0), 152), (-10, 0));
    assert_eq!(offset_px(&pose(0.0, 0.0, -1.0, 0.0), 152), (10, 0));
    assert_eq!(offset_px(&pose(0.0, 0.0, 2.0, 0.0), 152), (-20, 0));
    assert_eq!(offset_px(&pose(0.0, 0.0, 0.0, 0.5), 152), (0, 12));
    assert_eq!(offset_px(&pose(0.0, 0.0, 0.0, 1.0), 152), (0, 24));
    assert_eq!(offset_px(&pose(1.0, 1.0, 1.0, 1.0), 100), (34, 24));
    // At 2× (the Playdate's stage), half of that; a lunge is its reach.
    assert_eq!(offset_at(&pose(-1.0, 0.0, 0.0, 0.0), 152, 2.0), (-16, 0));
    assert_eq!(offset_at(&pose(0.0, 1.0, 0.0, 0.0), 152, 2.0), (-28, 0));
    assert_eq!(offset_at(&pose(0.0, 0.0, 1.0, 0.0), 152, 2.0), (-5, 0));
    assert_eq!(offset_at(&pose(1.0, 1.0, 1.0, 1.0), 100, 2.0), (67, 12));
}

#[test]
fn the_left_fighter_moves_right_and_the_right_one_left() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[0].pose.lunge = 1.0;
    view.fighters[1].pose.lunge = 1.0;
    let x = |view: &StageView, i| fighter_sprite(view, i, WHITE).unwrap().dest.x;
    let (lord, brigand) = (LORD.1.x, BRIGAND.1.x);
    assert_eq!((x(&view, 0), x(&view, 1)), (lord + 392, brigand - 392));
    view.melee = false;
    assert_eq!((x(&view, 0), x(&view, 1)), (lord + 64, brigand - 64));
    view.left = 1;
    let (lord, brigand) = (MIDDLES[1] - 24 * Z, MIDDLES[0] - 40 * Z);
    assert_eq!((x(&view, 0), x(&view, 1)), (lord - 64, brigand + 64));
}

#[test]
fn a_hit_picture_is_a_white_shape_and_a_falling_one_fades_and_sinks() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[1].pose.flash = true;
    let hit = fighter_sprite(&view, 1, WHITE).unwrap();
    assert_eq!(hit.paint, Paint::Solid(WHITE));
    assert_eq!(hit.opacity, 255);
    view.fighters[1].pose = Pose {
        fade: 0.5,
        ..Pose::default()
    };
    let falling = fighter_sprite(&view, 1, WHITE).unwrap();
    assert_eq!(falling.opacity, 128);
    let sunk = BRIGAND.1.y + 12;
    assert_eq!(falling.dest, PxRect::new(BRIGAND.1.x, sunk, 320, 320));
    assert_eq!(falling.paint, Paint::Image);
    view.fighters[1].pose.fade = 1.0;
    assert_eq!(fighter_sprite(&view, 1, WHITE).unwrap().opacity, 0);
}

#[test]
fn a_picture_is_cut_at_the_scenes_edges() {
    let c = ctx();
    let mut view = stage(&c);
    // A dodge `px` console pixels back.
    let back = |px: i32| f32::from(i16::try_from(px).unwrap()) / (art::DODGE * ZOOM_F);
    // Thrown past the left edge: what is left of it inside.
    view.fighters[0].pose.dodge = back(LORD.1.x + 22);
    let lord = fighter_sprite(&view, 0, WHITE).unwrap();
    assert_eq!(lord.dest, PxRect::new(-22, LORD.1.y, 192, 288));
    assert_eq!(lord.clip, PxRect::new(0, LORD.1.y, 170, 288));
    view.fighters[0].pose.dodge = back(LORD.1.x + 200);
    assert_eq!(fighter_sprite(&view, 0, WHITE), None);
}

#[test]
fn the_result_sits_over_its_targets_head() {
    let c = ctx();
    let mut view = stage(&c);
    // The lord's top is 176 px down the scene: its row 11; the label one
    // above.
    let row = |n| SCENE.y + n;
    assert_eq!(result_row(&view, 0), row(10));
    // The brigand's at 144 px: row 9.
    assert_eq!(result_row(&view, 1), row(8));
    // A picture as tall as the scene has room for: never above row 1.
    view.fighters[0].picture = Some(picture(&c, (48, 130), Facing::Right, (1, 1)));
    assert_eq!(result_row(&view, 0), row(1));
    view.fighters[0].picture = Some(picture(&c, (48, 144), Facing::Right, (1, 1)));
    assert_eq!(result_row(&view, 0), row(1));
    view.fighters[0].picture = Some(picture(&c, (48, 114), Facing::Right, (1, 1)));
    assert_eq!(result_row(&view, 0), row(1));
    view.fighters[0].picture = Some(picture(&c, (48, 104), Facing::Right, (1, 1)));
    assert_eq!(result_row(&view, 0), row(2));
}

#[test]
fn the_backdrop_then_the_target_then_the_striker_are_drawn() {
    let c = ctx();
    let mut view = stage(&c);
    let images = |view: &StageView| -> Vec<(PxRect, PxRect)> {
        painted(&c, view)
            .sprites()
            .iter()
            .map(|s| (s.src, s.dest))
            .collect()
    };
    let with = |fighters: [(PxRect, PxRect); 2]| [&[BACK][..], &fighters[..]].concat();
    assert_eq!(images(&view), with([LORD, BRIGAND]));
    view.striker = Some(1);
    assert_eq!(images(&view), with([LORD, BRIGAND]));
    view.striker = Some(0);
    assert_eq!(images(&view), with([BRIGAND, LORD]));
    // Every sprite lies under the glyphs.
    let sprites = painted(&c, &view).sprites();
    assert!(sprites.iter().all(|s| s.layer == Layer::Under));
    // No backdrop: the pictures on the panel colour, and no veil.
    view.backdrop = None;
    view.veil = true;
    assert_eq!(images(&view), [BRIGAND, LORD]);
}

#[test]
fn a_backdrop_still_to_be_shaded_is_shaded_and_the_fighters_are_not() {
    let c = ctx();
    let mut view = stage(&c);
    let plain = painted(&c, &view);
    let dusk = c.game.content.lighting.get("dusk").unwrap();
    view.shade = dusk;
    view.veil = true;
    let lit = painted(&c, &view);
    let sprites = lit.sprites();
    assert_eq!(sprites.len(), 4);
    // The backdrop, shaded; the two fighters as they were.
    assert_eq!(sprites[0], plain.sprites()[0].painted(Paint::Shaded(dusk)));
    assert_eq!(sprites[1..3], plain.sprites()[1..3]);
    // The veil is white whatever the light.
    for piece in &sprites[3..] {
        assert_eq!(piece.paint, Paint::Solid(c.palette.get(UiColor::White)));
    }
}

#[test]
fn a_critical_veils_the_stage_in_white_over_the_pictures() {
    let c = ctx();
    let mut view = stage(&c);
    assert_eq!(painted(&c, &view).sprites().len(), 3);
    view.veil = true;
    let sprites = painted(&c, &view).sprites();
    assert_eq!(sprites.len(), 4);
    let veil: Vec<(PxRect, PxRect)> = sprites[3..].iter().map(|s| (s.src, s.dest)).collect();
    assert_eq!(veil, [BACK]);
    for (piece, under) in sprites[3..].iter().zip(&sprites[..1]) {
        assert_eq!(piece.paint, Paint::Solid(c.palette.get(UiColor::White)));
        assert_eq!(piece.opacity, VEIL_OPACITY);
        assert_eq!(piece.flip_x, under.flip_x);
        assert_eq!((under.paint, under.opacity), (Paint::Image, 255));
    }
}

#[test]
fn the_plates_show_names_hp_and_numbers_left_and_right() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[1].numbers = None;
    let buf = painted(&c, &view);
    let p = |u| c.palette.get(u);
    // The plates' top row, and the right one's first column.
    let (top, right) = (SCENE.y + SCENE.h, PLATE.0);
    assert_eq!(text(&buf, 2, top + 1, 6), "Ellery");
    assert_eq!(text(&buf, right + 2, top + 1, 7), "Brigand");
    assert_eq!(buf.get(2, top + 1).unwrap().fg, p(UiColor::Player));
    assert_eq!(buf.get(right + 2, top + 1).unwrap().fg, p(UiColor::Enemy));
    assert_eq!(buf.get(2, top + 1).unwrap().bg, p(UiColor::PanelBg));
    // 13 of 20 HP: 13 of the bar's 20 cells, in the middle colour.
    let hp = text(&buf, 2, top + 2, 31);
    assert_eq!(hp, "HP 13 █████████████░░░░░░░ /20 ");
    assert_eq!(text(&buf, right + 2, top + 2, 5), "HP 13");
    assert_eq!(buf.get(8, top + 2).unwrap().fg, p(UiColor::HpMid));
    assert_eq!(buf.get(21, top + 2).unwrap().fg, p(UiColor::TextDim));
    assert_eq!(text(&buf, 2, top + 4, 22), "8 dmg  Hit 96  Crit 3 ");
    assert_eq!(text(&buf, right + 2, top + 4, 11), "no counter ");
    // Each plate is a box in its side's colour, under the scene.
    let corner = |x, y| buf.get(x, y).unwrap().glyph;
    assert_eq!(corner(0, top), '┌');
    assert_eq!(corner(right - 1, top + 5), '┘');
    assert_eq!(corner(right, top), '┌');
    assert_eq!(corner(STAGE.w - 1, top + 5), '┘');
    assert_eq!(buf.get(0, top).unwrap().fg, p(UiColor::Player));
    assert_eq!(buf.get(right, top).unwrap().fg, p(UiColor::Enemy));
    // The scene's cells are blank over the pictures, top to bottom of the
    // map view; the help bar's are untouched.
    let blank = " ".repeat(STAGE.w.cast_unsigned() as usize);
    assert_eq!(row(&buf, SCENE.y), blank);
    assert_eq!(row(&buf, SCENE.y + SCENE.h - 1), blank);
    assert_eq!(
        (SCENE.y, STAGE.y + STAGE.h),
        (MAP_VIEW.y, MAP_VIEW.y + MAP_VIEW.h)
    );
    let help = "#".repeat(STAGE.w.cast_unsigned() as usize);
    assert_eq!(row(&buf, MAP_VIEW.y + MAP_VIEW.h), help);
    // Swapped sides: the defender's plate on the left.
    view.left = 1;
    let buf = painted(&c, &view);
    assert_eq!(text(&buf, 2, top + 1, 7), "Brigand");
    assert_eq!(text(&buf, right + 2, top + 1, 6), "Ellery");
}

#[test]
fn a_lit_name_is_inverted_and_a_heal_reads_as_one() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[0].lit = true;
    view.fighters[0].numbers = Some(Numbers {
        damage: 5,
        heals: true,
        hit: 100,
        crit: 0,
    });
    let buf = painted(&c, &view);
    let p = |u| c.palette.get(u);
    let top = SCENE.y + SCENE.h;
    let name = buf.get(2, top + 1).unwrap();
    assert_eq!(
        (name.fg, name.bg),
        (p(UiColor::PanelBg), p(UiColor::Player))
    );
    let other = buf.get(PLATE.0 + 2, top + 1).unwrap();
    assert_eq!(
        (other.fg, other.bg),
        (p(UiColor::Enemy), p(UiColor::PanelBg))
    );
    assert_eq!(text(&buf, 2, top + 4, 24), "+5 hp  Hit 100  Crit 0  ");
}

#[test]
fn long_names_and_numbers_stay_inside_their_plate() {
    let c = ctx();
    let mut view = stage(&c);
    // The cells inside the border and its margins.
    let inner = PLATE.0 - 4;
    let n = |cells: i32| "N".repeat(cells.cast_unsigned() as usize);
    view.fighters[0].name = n(inner + 7);
    let buf = painted(&c, &view);
    // The cells inside, then the margin and the border.
    let name = text(&buf, 2, SCENE.y + SCENE.h + 1, inner + 2);
    assert_eq!(name, format!("{} │", n(inner)));
}

#[test]
fn the_result_and_the_banner_are_labels_over_the_scene() {
    let c = ctx();
    let mut view = stage(&c);
    view.result = Some((1, "HIT -8".to_owned()));
    view.banner = Some("Pinning Shot".to_owned());
    let buf = painted(&c, &view);
    // Over the brigand: centred on its middle's column, one row above
    // its head.
    let (left, right) = (MIDDLES[0] / CELL_W, MIDDLES[1] / CELL_W);
    assert_eq!(text(&buf, right - 5, SCENE.y + 8, 10), "  HIT -8  ");
    let cell = buf.get(right - 3, SCENE.y + 8).unwrap();
    let p = |u| c.palette.get(u);
    assert_eq!(
        (cell.fg, cell.bg),
        (p(UiColor::TextHighlight), p(UiColor::PanelBg))
    );
    // The banner in the middle of the top row.
    let banner = text(&buf, SCENE.w / 2 - 8, SCENE.y, 16);
    assert_eq!(banner, "  Pinning Shot  ");
    // The labels cut the backdrop under them into more pieces.
    assert!(buf.sprites().len() > 3);
    // Over the lord when he is the target; over the right fighter when
    // the sides are swapped.
    view.result = Some((0, "MISS".to_owned()));
    let buf = painted(&c, &view);
    assert_eq!(text(&buf, left - 4, SCENE.y + 10, 8), "  MISS  ");
    view.left = 1;
    let buf = painted(&c, &view);
    assert_eq!(text(&buf, right - 4, SCENE.y + 10, 8), "  MISS  ");
}

#[test]
fn a_long_label_stays_inside_the_scene() {
    let c = ctx();
    let mut view = stage(&c);
    let r = |cells: i32| "R".repeat(cells.cast_unsigned() as usize);
    let y = SCENE.y + 8;
    view.result = Some((1, r(SCENE.w + 6)));
    let buf = painted(&c, &view);
    assert_eq!(row(&buf, y), format!(" {} ", r(SCENE.w - 2)));
    // A label near an edge is pushed back in.
    view.result = Some((1, r(SCENE.w - 24)));
    let buf = painted(&c, &view);
    let gap = " ".repeat(22);
    assert_eq!(row(&buf, y), format!("{gap} {} ", r(SCENE.w - 24)));
    view.left = 1;
    let buf = painted(&c, &view);
    assert_eq!(row(&buf, y), format!(" {} {gap}", r(SCENE.w - 24)));
}

// The bursts (ticket 1333).

/// Where a blow on the brigand lands, in console pixels: a quarter in
/// from its picture's left, two fifths down.
fn blow() -> (i32, i32) {
    (BRIGAND.1.x + 80, BRIGAND.1.y + 128)
}

/// `stage` with `bursts` playing.
fn bursting(c: &Ctx, bursts: Vec<BurstView>) -> StageView {
    StageView { bursts, ..stage(c) }
}

/// Frame `frame` of `sheet`'s row `row`, `part` through it, on the
/// brigand (fighter 1, on the right) at `at`.
fn burst(sheet: &str, (row, frame): (u32, u32), part: f32, at: Place) -> BurstView {
    BurstView {
        sheet: sheet.to_owned(),
        row,
        frame,
        part,
        fighter: 1,
        at,
    }
}

/// `ctx()` with the sparks' and the crit's sheets standing in as the
/// default picture: the gates never read the bought art.
fn with_sheets() -> Ctx {
    let mut c = ctx();
    let image = c.game.content.battlers.battlers["default"].image;
    for id in ["spark", "crit"] {
        let sheet = c.game.content.effects.bursts.sheets.get_mut(id).unwrap();
        sheet.book.image = Some(image);
    }
    c
}

#[test]
fn a_burst_plays_at_its_targets_near_edge_its_feet_or_on_its_way() {
    let c = ctx();
    let view = stage(&c);
    // The brigand's picture is 320 × 320: a quarter in from its left, two
    // fifths down.
    let (lord, brigand) = (LORD.1, BRIGAND.1);
    let on_brigand = (brigand.x + 80, brigand.y + 128);
    assert_eq!(
        bursts::point(&view, &burst("spark", (0, 0), 0.0, Place::Edge)),
        on_brigand
    );
    assert_eq!(
        bursts::point(&view, &burst("dust", (0, 0), 0.0, Place::Feet)),
        (MIDDLES[1], TOP + FEET_Y)
    );
    // The lord's (192 × 288): a quarter in from its right, two fifths
    // down.
    let on_lord_edge = (lord.x + 144, lord.y + 115);
    // Half way from the lord's near edge: 472 across and 19 up, halved.
    let arrow = burst("arrow", (0, 1), 0.3, Place::Flying(0.5));
    assert_eq!(on_brigand.0 - on_lord_edge.0, 472);
    assert_eq!(on_brigand.1 - on_lord_edge.1, -19);
    let half_way = (on_lord_edge.0 + 236, on_lord_edge.1 - 10);
    assert_eq!(bursts::point(&view, &arrow), half_way);
    let mut on_lord = arrow;
    on_lord.fighter = 0;
    on_lord.at = Place::Flying(0.0);
    assert_eq!(bursts::point(&view, &on_lord), on_brigand);
    // On the left, a quarter in from its right.
    on_lord.at = Place::Edge;
    assert_eq!(bursts::point(&view, &on_lord), on_lord_edge);
}

#[test]
fn in_the_picture_look_a_burst_is_its_sheets_frame_at_four_times_its_size() {
    let c = with_sheets();
    let image = c.game.content.battlers.battlers["default"].image;
    let view = bursting(
        &c,
        vec![
            burst("crit", (0, 3), 0.4, Place::Edge),
            burst("spark", (1, 5), 0.4, Place::Edge),
        ],
    );
    let buf = painted(&c, &view);
    let sprites = buf.sprites();
    // The backdrop, the two fighters, then the crit's star under the
    // sparks: their anchors (32, 32) on the blow's point, 256 px wide.
    assert_eq!(sprites.len(), 5);
    let shown: Vec<(PxRect, PxRect)> = sprites[3..].iter().map(|s| (s.src, s.dest)).collect();
    let (x, y) = blow();
    let dest = PxRect::new(x - 128, y - 128, 256, 256);
    assert_eq!(
        shown,
        [
            (PxRect::new(192, 0, 64, 64), dest),
            (PxRect::new(320, 64, 64, 64), dest)
        ]
    );
    assert!(
        sprites[3..]
            .iter()
            .all(|s| s.image == image && s.layer == Layer::Under)
    );
    // Over the fighters and under the veil.
    let veiled = painted(&c, &StageView { veil: true, ..view });
    assert_eq!(veiled.sprites()[3..5], sprites[3..5]);
    assert_eq!(veiled.sprites().len(), 6);
    assert_snapshot!(layout::snap(&buf, &c, SCENE));
}

#[test]
fn in_the_glyph_look_a_burst_is_marks_that_spread_and_darken() {
    let mut c = with_sheets();
    c.change_settings(|s| s.game.map_look = MapLook::Glyphs)
        .unwrap();
    let at_peak = bursting(&c, vec![burst("spark", (1, 0), 0.0, Place::Edge)]);
    let buf = painted(&c, &at_peak);
    // No sprite of the sheet: the backdrop and the fighters alone.
    assert_eq!(buf.sprites().len(), 3);
    let (cx, cy) = (blow().0 / CELL_W, blow().1 / CELL_H);
    let cell = buf.get(cx, cy).unwrap();
    assert_eq!(
        (cell.glyph, cell.fg),
        ('*', c.palette.get(UiColor::TextHighlight))
    );
    // Its first ring, one step out: `+` and `*` in turn.
    assert_eq!(buf.get(cx + 2, cy).unwrap().glyph, '+');
    assert_eq!(buf.get(cx - 2, cy).unwrap().glyph, '*');
    assert_eq!(buf.get(cx, cy + 1).unwrap().glyph, '*');
    assert_snapshot!(layout::snap(&buf, &c, SCENE));
    // Half way through, three steps out and darker.
    let half = bursts::marks(
        &at_peak,
        &burst("spark", (1, 6), 0.5, Place::Edge),
        &glyph("*+"),
        4,
    );
    assert_eq!(half.len(), 9);
    assert_eq!((half[1].x, half[1].y), (cx + 6, cy));
    assert_eq!((half[7].x, half[7].y), (cx, cy - 3));
    assert!(close(half[0].brightness, 0.65));
    // Gone before its sheet ends.
    assert_eq!(
        bursts::marks(
            &at_peak,
            &burst("spark", (1, 11), 1.0, Place::Edge),
            &glyph("*+"),
            4
        ),
        []
    );
    // Dust at the feet keeps to the ground and the row over it.
    let dust = bursts::marks(
        &at_peak,
        &burst("dust", (0, 2), 0.2, Place::Feet),
        &glyph("°"),
        2,
    );
    assert_eq!(dust.len(), 6);
    assert!(
        dust.iter()
            .all(|m| m.y == SCENE.y + FEET_Y / CELL_H || m.y == SCENE.y + FEET_Y / CELL_H - 1)
    );
    // An arrow in flight is one mark.
    let arrow = burst("arrow", (0, 1), 0.3, Place::Flying(0.5));
    assert_eq!(bursts::marks(&at_peak, &arrow, &glyph("•"), 2).len(), 1);
}

#[test]
fn in_the_glyph_look_the_marks_spread_by_the_sheets_size() {
    let mut c = with_sheets();
    c.change_settings(|s| s.game.map_look = MapLook::Glyphs)
        .unwrap();
    // Half way through a 64 px sheet, 256 px at the stage's 4×: 1 + 0.5 ×
    // 8 steps out.
    let view = bursting(&c, vec![burst("spark", (1, 6), 0.5, Place::Edge)]);
    let buf = painted(&c, &view);
    let (cx, cy) = (blow().0 / CELL_W, blow().1 / CELL_H);
    assert_eq!(buf.get(cx + 10, cy).unwrap().glyph, '+');
    assert_eq!(buf.get(cx, cy - 5).unwrap().glyph, '+');
    let fg = buf.get(cx, cy).unwrap().fg;
    assert_eq!(fg, c.palette.get(UiColor::TextHighlight).scale(0.65));
}

#[test]
fn marks_go_only_on_the_pictures_part_of_the_stage() {
    let (right, bottom) = (SCENE.x + SCENE.w, SCENE.y + SCENE.h);
    assert!(bursts::in_scene(SCENE.x, SCENE.y));
    assert!(bursts::in_scene(right - 1, bottom - 1));
    assert!(!bursts::in_scene(right, SCENE.y));
    assert!(!bursts::in_scene(SCENE.x, bottom));
    assert!(!bursts::in_scene(SCENE.x - 1, SCENE.y));
    assert!(!bursts::in_scene(SCENE.x, SCENE.y - 1));
}

#[test]
fn a_fighter_without_a_picture_takes_its_blow_where_it_would_stand() {
    let c = ctx();
    let mut view = stage(&c);
    view.fighters[1].picture = None;
    // A box 32 × 64 at 4×, 128 × 256, on the right's middle: a quarter
    // in, two fifths down.
    let edge = bursts::point(&view, &burst("spark", (0, 0), 0.0, Place::Edge));
    assert_eq!(edge, (MIDDLES[1] - 32, TOP + FEET_Y - 256 + 102));
    let feet = bursts::point(&view, &burst("dust", (0, 0), 0.0, Place::Feet));
    assert_eq!(feet, (MIDDLES[1], TOP + FEET_Y));
}

#[test]
fn without_its_sheet_a_burst_shows_its_marks_in_the_picture_look_too() {
    let c = ctx();
    let view = bursting(&c, vec![burst("spark", (0, 0), 0.0, Place::Edge)]);
    let buf = painted(&c, &view);
    assert_eq!(buf.sprites().len(), 3);
    let (x, y) = blow();
    assert_eq!(buf.get(x / CELL_W, y / CELL_H).unwrap().glyph, '*');
}

fn glyph(marks: &str) -> trpg_content::effect::bursts::Glyph {
    trpg_content::effect::bursts::Glyph {
        marks: marks.to_owned(),
        color: "white".to_owned(),
    }
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn every_bursts_glyph_colour_is_a_palette_colour() {
    let c = ctx();
    for (id, sheet) in &c.game.content.effects.bursts.sheets {
        let color = &sheet.glyph.color;
        assert!(
            UiColor::ALL.iter().any(|u| u.name() == color),
            "{id}: {color}"
        );
        assert!(!sheet.glyph.marks.is_empty(), "{id}");
    }
}
