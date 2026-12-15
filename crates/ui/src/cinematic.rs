//! Plays a cinematic file (`assets/cinematics/`, ticket 0817, ADR-0060): a
//! [`Timeline`] says which shot a time falls in and how far through it,
//! and a [`CinematicPlayer`] draws that shot.
//!
//! The timeline, the easing, the pan and the player's skeleton are the
//! engine's (`shuyi_ui::cinematic`, ticket 1113), and so are the map's
//! picture and the pan's frame and paint (`shuyi_ui::grid::MapPicture`,
//! `PanFrame`, ticket 1154); this game's shot kinds, and how each is drawn
//! ([`ShotPainter`]), are here.
//!
//! **Every frame is drawn from the time alone**: nothing is carried from
//! one frame to the next. So whoever owns the clock can follow the music,
//! jump or loop (the title, 0819), and a test can draw any moment.
//!
//! A map shot may have an action (ticket 0827, ADR-0061): its units walk
//! and strike. [`CinematicPlayer::scene`] is the map scene at a time, with
//! each unit as [`action_state`] has it; the map skin paints it. Its clock
//! is the cinematic's time (ticket 0884, ADR-0144), so what the map skin
//! moves by the clock (flowing water, swaying trees, the dark's glow)
//! moves in every map shot as on the battle map.
//!
//! A combat shot (ticket 0832, ADR-0062) is the battle's own combat
//! scene for an attack the rules work out: [`CinematicPlayer::stage`] is
//! the stage at a time, and the combat scene's skin paints it.

use crate::prelude::*;
use alloc::collections::BTreeMap;
use alloc::rc::Rc;

use shuyi_ui::cinematic::{PanFrame, ShotPainter, paint_pan};
use shuyi_ui::grid::picture::ROOMY;
use trpg_content::{ImageId, Shot, ShotAction, Side, battle_campaign};
use trpg_core::{BattleDef, GameMode, LEAD_ID, LeadGender, LeadProfile, Pos};

use crate::color::UiColor;
use crate::console::ConsoleSpec;
use crate::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::map_view::{MapScene, MapSkin, UnitView};
use crate::screen::{Ctx, IdleMotion, Shuyi};
use crate::screens::battle::stage::{self, view::StageView};
use crate::screens::title::paint_logo;
use crate::settings::MapZoom;

mod action;
pub mod combat;
pub mod faces;
pub mod opening;
pub mod talk;

pub use action::{FALL_MS, FLASH_MS, LUNGE_MS, LUNGE_TILES, action_state, facing_of};
use combat::Duel;
use faces::{Face, FaceLook, draw_faces, first_x};
pub use shuyi_ui::cinematic::{Moment, Pan, Timeline, millis};
use talk::{TalkBox, talk_at};

/// A whole map as the map skin painted it, to pan over: the engine's
/// picture ([`shuyi_ui::grid::MapPicture`], ticket 1154), painted by this
/// game's [`MapSkin`].
#[derive(Debug, Clone, PartialEq)]
pub struct MapPicture(pub shuyi_ui::grid::MapPicture);

impl MapPicture {
    /// All of `scene` (a view of a whole map, from its first tile) painted
    /// by `skin` into a buffer just big enough. `None` if the skin can't
    /// place the scene's first tile (a scene of no tiles).
    pub fn paint(ctx: &Ctx, skin: &MapSkin, scene: &MapScene) -> Option<Self> {
        let tile = skin.tile_px(scene, ROOMY, scene.origin)?;
        let c = |u| ctx.palette.get(u);
        let blank = Cell::new(' ', c(UiColor::Text), c(UiColor::Black));
        let paint = |buf: &mut GlyphBuffer| skin.paint(ctx, scene, buf.bounds(), buf);
        let grid =
            shuyi_ui::grid::Grid::top_down(scene.origin, (tile.w, tile.h)).with_tiles(scene.size);
        let picture = shuyi_ui::grid::MapPicture::painted(&grid, ctx.console, blank, paint);
        Some(Self(picture))
    }
}

impl core::ops::Deref for MapPicture {
    type Target = shuyi_ui::grid::MapPicture;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// `ctx`'s map skin at the art's own size, whatever zoom the player has
/// the battle map at ([`MapZoom`]): a shot's zoom is then the only one.
pub fn shot_skin(ctx: &Ctx) -> MapSkin {
    let skin = &ctx.game.map_skin;
    skin.at_zoom(MapZoom::X1).unwrap_or_else(|| skin.clone())
}

/// The console width, in pixels, the shots' zooms were chosen for: the
/// PC's before it became 1280 × 720 (ticket 0267).
const SHOTS_WIDTH_PX: i32 = 800;

/// The biggest zoom a map shot is drawn at: the engine draws a frame's
/// backdrop at a whole zoom from 1 to 4.
const MAX_PAN_ZOOM: i32 = 4;

/// A map shot's zoom (`zoom` in its file, chosen for an 800-pixel console)
/// on `console`, so the shot shows about as much of the map:
///
/// - on a wider console (the PC's 1280 pixels), as many times bigger as
///   the console is wider, rounded down to an even zoom, at least 2 and at
///   most 4 (the engine's biggest backdrop zoom), so the map's pixels are whole screen pixels at
///   × 1.5 too (3× becomes 4×, 2× and 4× stay; ticket 0267);
/// - on a narrower one (the Playdate's 400), as many times smaller,
///   rounded half up, at least 1 and at most `zoom` (3× and 4× become 2×,
///   2× becomes 1×; ticket 1044).
pub fn console_zoom(console: ConsoleSpec, zoom: u8) -> u8 {
    let (made_for, here) = (SHOTS_WIDTH_PX, console.px().0);
    let zoom_i = i32::from(zoom.max(1));
    let scaled = if here > made_for {
        (zoom_i * here / (2 * made_for) * 2).clamp(2, MAX_PAN_ZOOM)
    } else {
        ((zoom_i * here + made_for / 2) / made_for.max(1)).clamp(1, zoom_i)
    };
    u8::try_from(scaled).unwrap_or(zoom)
}

/// The whole map of battle `def` with its units where they start: the
/// player's (as a battle played on its own has them, with `ctx`'s lead)
/// and the enemies. No cursor, ranges or reinforcements.
pub fn battle_scene(ctx: &Ctx, def: &BattleDef) -> MapScene {
    let tiles = &def.map.tiles;
    let size = (i32::from(tiles.width()), i32::from(tiles.height()));
    let mut scene = MapScene::new(Pos::new(0, 0), size);
    scene.set_terrain(|pos| tiles.get(pos).copied());
    scene.look = ctx.game.content.battle_look(def);
    let campaign = battle_campaign(
        &ctx.game.content,
        def,
        GameMode::Classic,
        ctx.game.lead.clone(),
    );
    for unit in &campaign.battle_setup(def, &ctx.game.content.tables()).units {
        scene.push_unit(UnitView::of(unit));
    }
    scene
}

/// A battle's map as its shots show it.
#[derive(Debug, Clone, PartialEq)]
struct Stage {
    /// The map with its units where they start: what is painted.
    scene: Rc<MapScene>,
    /// That scene, painted once: where a pan's points are, in its pixels,
    /// and what shows if a frame can't be painted.
    picture: MapPicture,
}

/// A shot with what it needs to be drawn, built once.
#[derive(Debug, Clone, PartialEq)]
enum Built {
    /// A pan over `stage`'s picture (`None`: the battle couldn't be
    /// painted, and the shot is blank), in the picture's pixels. The scene
    /// is painted anew each frame, at its clock ([`Built::scene`]); with an
    /// `action`, its units are as the action has them then.
    MapPan {
        stage: Option<Stage>,
        pan: Pan,
        action: Option<ShotAction>,
    },
    /// The title's logo.
    Logo,
    /// Text boxes of a scene, one after another.
    Talk { boxes: Vec<TalkBox> },
    /// Faces crossing the screen from `from`.
    Characters {
        faces: Vec<Face>,
        expression: String,
        from: Side,
    },
    /// A fight on the combat stage (`None`: the rules allow it no longer,
    /// and the shot is blank).
    Combat { duel: Option<Duel> },
}

/// What a frame of a cinematic shows, as plain data: for tests of what
/// plays, and for [`CinematicPlayer::draw`] to paint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Frame {
    /// A map behind the whole screen.
    MapPan {
        /// The picture's pixel at the screen's top-left ([`PanFrame`]).
        origin_px: (f32, f32),
        /// Screen pixels per picture pixel.
        zoom: u8,
    },
    /// The logo over the title's backdrop.
    Logo {
        /// The embers, as milliseconds since the cinematic's start; `None`
        /// when screens show no idle motion.
        embers: Option<u32>,
    },
    /// A text box of a scene in the dialogue screen's look.
    Talk {
        /// Which of the shot's boxes, counted from 0.
        index: usize,
        /// How many characters of its text are typed out.
        shown: usize,
    },
    /// Faces in frames with their names, side by side.
    Characters {
        /// The column of the first face's frame (off screen below 0 and
        /// from the screen's width on).
        x: i32,
        /// Columns from each face to the one after it; below 0 when they
        /// come from the left.
        step: i32,
    },
    /// The combat stage: a fight playing ([`CinematicPlayer::stage`]).
    Combat {
        /// Seconds into the fight: the time since the shot started, up to
        /// the fight's end, where it holds.
        seconds: f32,
    },
    /// Nothing: a shot whose map or scene isn't there.
    Blank,
}

/// What every shot of a [`CinematicPlayer`] is drawn with.
#[derive(Debug, Clone, PartialEq)]
struct Cast {
    /// The picture behind the logo.
    backdrop: Option<ImageId>,
    /// The lead the talk, characters and combat shots show.
    lead: LeadProfile,
}

impl Built {
    /// The map scene of a map shot at `moment` ([`CinematicPlayer::scene`]);
    /// `None` for another shot. The one place a shot's map gets its clock:
    /// the time since the cinematic started, never a real clock, so the
    /// same time is the same picture, and the water flows on across a cut
    /// between two shots of one map.
    fn scene(&self, moment: Moment) -> Option<MapScene> {
        let Built::MapPan {
            stage: Some(stage),
            action,
            ..
        } = self
        else {
            return None;
        };
        let mut scene = MapScene::clone(&stage.scene);
        scene.clock_ms = u64::from(moment.t_ms);
        if let Some(action) = action {
            let clock_ms = u64::from(action.from_ms) + u64::from(moment.into_ms);
            scene.units = action_state(&scene.units, &action.actions, clock_ms);
        }
        Some(scene)
    }
}

impl ShotPainter for Built {
    type Game = Shuyi;
    type Shared = Cast;
    type Frame = Frame;

    fn frame(&self, ctx: &Ctx, _: &Cast, moment: Moment, screen: Rect) -> Frame {
        match self {
            Built::MapPan {
                stage: Some(Stage { picture, .. }),
                pan,
                ..
            } => {
                let pan = Pan {
                    zoom: console_zoom(ctx.console, pan.zoom),
                    ..*pan
                };
                let PanFrame { origin_px, zoom } =
                    pan.frame(ctx.console, picture.size_px(), screen, moment.progress);
                Frame::MapPan { origin_px, zoom }
            }
            Built::Logo => Frame::Logo {
                embers: (ctx.idle_motion == IdleMotion::On).then_some(moment.t_ms),
            },
            Built::Talk { boxes } => {
                #[allow(clippy::cast_precision_loss)] // a shot is far below 2^24 ms
                let shot_s = moment.shot_ms as f32 / 1000.0;
                let lens: Vec<usize> = boxes.iter().map(TalkBox::chars).collect();
                let speed = ctx.settings().text_speed.chars_per_s();
                match talk_at(moment.progress, shot_s, &lens, speed) {
                    Some((index, shown)) => Frame::Talk { index, shown },
                    None => Frame::Blank,
                }
            }
            Built::Characters { faces, from, .. } if !faces.is_empty() => {
                let look = FaceLook::of(ctx);
                let (x, step) = first_x(moment.progress, faces.len(), *from, screen.w, look);
                Frame::Characters { x, step }
            }
            Built::Combat { duel: Some(duel) } => {
                #[allow(clippy::cast_precision_loss)] // a shot is far below 2^24 ms
                let into = moment.into_ms as f32 / 1000.0;
                Frame::Combat {
                    seconds: into.min(duel.seconds()),
                }
            }
            Built::MapPan { stage: None, .. }
            | Built::Characters { .. }
            | Built::Combat { duel: None } => Frame::Blank,
        }
    }

    fn paint(&self, ctx: &Ctx, cast: &Cast, moment: Moment, frame: Frame, buf: &mut GlyphBuffer) {
        match (frame, self) {
            (
                Frame::MapPan { origin_px, zoom },
                Built::MapPan {
                    stage: Some(stage), ..
                },
            ) => {
                // The map as it is now: its clock's frame, its units as
                // the action has them. As much as the battle paints a frame
                // (ADR-0144).
                let skin = shot_skin(ctx);
                let scene = self.scene(moment);
                let now = scene.and_then(|scene| MapPicture::paint(ctx, &skin, &scene));
                let picture = now.map_or_else(|| Rc::clone(&stage.picture.scene), |p| p.0.scene);
                paint_pan(&ctx.palette, picture, PanFrame { origin_px, zoom }, buf);
            }
            (Frame::Logo { embers }, _) => paint_logo(ctx, cast.backdrop, embers, buf),
            (Frame::Talk { index, shown }, Built::Talk { boxes }) => {
                if let Some(talk) = boxes.get(index) {
                    talk.draw(ctx, &cast.lead, shown, buf);
                }
            }
            (
                Frame::Characters { x, step },
                Built::Characters {
                    faces, expression, ..
                },
            ) => {
                draw_faces(ctx, buf, faces, expression, (x, step));
            }
            (Frame::Combat { seconds }, Built::Combat { duel: Some(duel) }) => {
                if let Some(view) = duel.view(ctx, &cast.lead, seconds) {
                    stage::SKINS.paint(ctx, &view, buf);
                }
            }
            _ => {}
        }
    }
}

/// Draws a cinematic at any time: the engine's player of this game's
/// shots, with the backdrop behind its logo and the lead its shots show.
#[derive(Debug, Clone, PartialEq)]
pub struct CinematicPlayer {
    player: shuyi_ui::cinematic::CinematicPlayer<Built>,
    cast: Cast,
}

impl CinematicPlayer {
    /// A player of the cinematic `id`, or `None` if the content has none
    /// of that name. Paints each battle its shots pan over once, with
    /// `ctx`'s map skin (at the art's own size, [`shot_skin`]), palette
    /// and lead as they are now, for where the pans' points are. (A map
    /// shot is painted again each frame, by the skin `ctx` has then: make
    /// the player again after a change of skin.) The logo is on
    /// no backdrop until [`with_backdrop`](Self::with_backdrop) gives one.
    ///
    /// `lead` is who the talk, characters and combat shots show as the
    /// lead, by name and look: the most recent save's
    /// ([`save::latest_lead`](crate::save::latest_lead)). `None`: the
    /// names table's name for the lead, and the male look
    /// (`docs/design/title-screen.md`, *Intro cinematic*). Their scenes,
    /// and the names on the combat stage, are in the player's language as
    /// it is now. Each combat shot's fight is worked out by the rules
    /// once, here.
    pub fn new(ctx: &Ctx, id: &str, lead: Option<LeadProfile>) -> Option<Self> {
        let def = ctx.game.content.cinematics.get(id)?;
        let lead = lead.unwrap_or_else(|| {
            let name = ctx.words().name(&ctx.game.content.names, LEAD_ID);
            LeadProfile::new(name, LeadGender::Male)
        });
        let skin = shot_skin(ctx);
        let mut stages: BTreeMap<&str, Option<Stage>> = BTreeMap::new();
        let player = shuyi_ui::cinematic::CinematicPlayer::of(def, |shot| match shot {
            Shot::MapPan {
                battle,
                from,
                to,
                zoom,
                action,
            } => {
                let stage = stages.entry(battle).or_insert_with(|| {
                    let scene = battle_scene(ctx, ctx.game.content.battles.get(battle)?);
                    let picture = MapPicture::paint(ctx, &skin, &scene)?;
                    let scene = Rc::new(scene);
                    Some(Stage { scene, picture })
                });
                let picture = stage.as_ref().map(|s| &s.picture);
                let px = |point: (f32, f32)| picture.map_or(point, |p| p.point_px(point));
                Built::MapPan {
                    pan: Pan {
                        from: px(from.tiles()),
                        to: px(to.tiles()),
                        zoom: *zoom,
                    },
                    stage: stage.clone(),
                    action: action.clone(),
                }
            }
            Shot::Logo => Built::Logo,
            Shot::Talk {
                scene,
                first,
                count,
            } => {
                let scene = ctx.game.content.dialogue.get(scene);
                let boxes = scene.map(|s| talk::boxes(ctx, s, &lead, *first, *count));
                Built::Talk {
                    boxes: boxes.unwrap_or_default(),
                }
            }
            Shot::Characters {
                who,
                expression,
                from,
            } => Built::Characters {
                faces: faces::faces(ctx, who, &lead),
                expression: expression.clone(),
                from: *from,
            },
            Shot::Combat(shot) => Built::Combat {
                duel: Duel::new(ctx, shot, &lead),
            },
        });
        Some(Self {
            player,
            cast: Cast {
                backdrop: None,
                lead,
            },
        })
    }

    /// The same player with `backdrop` behind the logo: the picture the
    /// title picked for this launch, so both show the same one.
    #[must_use]
    pub fn with_backdrop(mut self, backdrop: Option<ImageId>) -> Self {
        self.cast.backdrop = backdrop;
        self
    }

    /// The lead its talk and characters shots show.
    pub fn lead(&self) -> &LeadProfile {
        &self.cast.lead
    }

    /// The text boxes of shot `index`, if it is a talk shot.
    pub fn talk_boxes(&self, index: usize) -> Option<&[TalkBox]> {
        match self.player.shot(index) {
            Some(Built::Talk { boxes }) => Some(boxes),
            _ => None,
        }
    }

    /// The faces of shot `index`, if it is a characters shot.
    pub fn faces(&self, index: usize) -> Option<&[Face]> {
        match self.player.shot(index) {
            Some(Built::Characters { faces, .. }) => Some(faces),
            _ => None,
        }
    }

    /// When its shots start and how long it is.
    pub fn timeline(&self) -> &Timeline {
        self.player.timeline()
    }

    /// What is shown `t` seconds after the start (wrapped at the length),
    /// on a screen of `screen` cells.
    pub fn frame(&self, ctx: &Ctx, t: f32, screen: Rect) -> Frame {
        let frame = self.player.frame(ctx, &self.cast, t, screen);
        frame.unwrap_or(Frame::Blank)
    }

    /// The map scene shown `t` seconds after the start (wrapped at the
    /// length): the battle's whole map and its units, each where the
    /// shot's action has it by then ([`action_state`], on the action's
    /// clock: the shot's `action_from` plus the time since the shot
    /// started), or where it starts in a shot with no action. Its
    /// `clock_ms` is the time since the cinematic's start, in milliseconds
    /// (wrapped too). `None` when the shot isn't of a map.
    pub fn scene(&self, t: f32) -> Option<MapScene> {
        let (shot, moment) = self.player.at(t)?;
        shot.scene(moment)
    }

    /// The combat stage shown `t` seconds after the start (wrapped at the
    /// length): the fight of the shot then, as far into it as the shot
    /// has played (at its end from then on), as a battle shows it with
    /// combat animations on. `None` when the shot isn't a fight.
    pub fn stage(&self, ctx: &Ctx, t: f32) -> Option<StageView> {
        let Frame::Combat { seconds } = self.frame(ctx, t, Rect::new(0, 0, 0, 0)) else {
            return None;
        };
        let Some((Built::Combat { duel: Some(duel) }, _)) = self.player.at(t) else {
            return None;
        };
        duel.view(ctx, &self.cast.lead, seconds)
    }

    /// The sounds the cinematic plays after `from` seconds from its start
    /// and up to `to` (wrapped at the length; ticket 0843): the cues of
    /// the fight on screen at `to` that fall in that time, as the battle's
    /// combat scene plays them for the same attack. None when `to` isn't
    /// after `from` or the shot then isn't a fight.
    pub fn sounds(&self, from: f32, to: f32) -> Vec<&'static str> {
        let Some((Built::Combat { duel: Some(duel) }, moment)) = self.player.at(to) else {
            return Vec::new();
        };
        if to <= from {
            return Vec::new();
        }
        // In seconds from the shot's start, unrounded: one frame's end is
        // the next one's start.
        #[allow(clippy::cast_precision_loss)] // far below 2^24 ms
        let secs = |ms: u32| ms as f32 / 1000.0;
        let length = secs(self.timeline().length_ms());
        let now = to.rem_euclid(length) - secs(moment.t_ms - moment.into_ms);
        let since = now - (to - from);
        let due = duel
            .cues()
            .iter()
            .filter(|(at, _)| *at > since && *at <= now);
        due.map(|(_, cue)| *cue).collect()
    }

    /// Draws the cinematic as it is `t` seconds after its start (wrapped
    /// at the length) over the whole of `buf`, at `brightness` (1 = as it
    /// is, 0 = black: [`GlyphBuffer::fade`]). The same `t` always draws
    /// the same frame.
    pub fn draw(&self, ctx: &Ctx, t: f32, brightness: f32, buf: &mut GlyphBuffer) {
        self.player.draw(ctx, &self.cast, t, brightness, buf);
    }
}

#[cfg(test)]
mod clock_tests;
#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod shot_tests;
#[cfg(test)]
mod tests;
