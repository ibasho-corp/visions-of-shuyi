//! Headless test driver for screens (ADR-0007 layer 4): scripted key and
//! controller-button presses in, screen names and snapshots out. No window,
//! no clock.
//!
//! The scripts, the waits, the audio recorded and the music player's
//! stand-in are the engine's (`shuyi_platform::harness`, ticket 1111,
//! moved by engine ticket 3003); this
//! [`Harness`] wraps it with this game's start-up (the embedded content,
//! the test chapter, the title) and its lookups (the game flow, the
//! battle and its map). Every method of the engine's Harness works on it.
//!
//! Available to unit tests and, with the `harness` feature, to integration
//! tests in `crates/ui/tests/`. See `crates/ui/README.md`.
//!
//! ```
//! use trpg_ui::harness::Harness;
//! use trpg_ui::input::RIGHT_HANDED;
//!
//! let mut h = Harness::with_layout(RIGHT_HANDED);
//! h.keys("f");
//! assert_eq!(h.top_screen(), "mode_select");
//! h.keys("d");
//! assert_eq!(h.top_screen(), "title");
//! ```

use core::ops::{Deref, DerefMut};

use crate::color::{Palette, Rgb};
use crate::console::ConsoleSpec;
use crate::flow::FlowScreen;
use crate::game::system_menu::SystemMenuEntry;
use crate::game::{Game, RawInputEvent};
use crate::glyph_buffer::{Cell, GlyphBuffer, Rect};
use crate::input::{Layout, PadKind, RIGHT_HANDED};
use crate::map_view::{MapScene, RangeName, TerrainLooks, UnitView, skin_named};
use crate::profiles::ProfileId;
use crate::screen::{Ctx, Screen, Shuyi, ShuyiCtx};
use crate::screens::BattleScreen;
use crate::settings::{SETTINGS_KEY, Settings};
use crate::storage::{MemoryStorage, Storage};
use trpg_core::Pos;

pub use shuyi_platform::prelude::test::FRAME_DT;

/// The engine's Harness on this game.
pub type Core = shuyi_platform::harness::Harness<Shuyi>;

/// Drives a [`Game`] with simulated key presses and time: the engine's
/// Harness ([`Core`], which it derefs to) with this game's start-up and
/// lookups. The scripts are forwarded, so they chain with this game's
/// methods (`h.use_pad(kind).with_tips()`) and take arguments that read
/// the Harness (`h.wait(2.0 - time(&h))`).
///
/// Its New Game starts the small test chapter
/// ([`NewGameDef::test_chapter`](trpg_content::NewGameDef::test_chapter)),
/// so tests of the game flow don't depend on the story's content;
/// [`Harness::with_shipped_story`] starts the story.
pub struct Harness(Core);

/// The button a test names, by its place on the pad (`RightTrigger`).
fn parse_pad_button(name: &str) -> crate::input::Button {
    crate::input::Button::parse(name).unwrap_or_else(|e| panic!("bad button in test: {e}"))
}

impl Deref for Harness {
    type Target = Core;

    fn deref(&self) -> &Core {
        &self.0
    }
}

impl DerefMut for Harness {
    fn deref_mut(&mut self) -> &mut Core {
        &mut self.0
    }
}

impl Harness {
    /// A first launch: the embedded content and empty storage, so no
    /// layout is chosen and the first key opens the layout picker.
    ///
    /// # Panics
    ///
    /// If the embedded content fails to load (the content tests catch that
    /// first).
    pub fn new() -> Self {
        Self::with_storage(Box::new(MemoryStorage::new()))
    }

    /// [`new`](Self::new), with `setup` changing the context before the
    /// game starts: e.g. a platform without a keyboard (the Playdate).
    pub fn first_launch_and(setup: impl FnOnce(&mut Ctx)) -> Self {
        let mut ctx = embedded_ctx().with_storage(Box::new(MemoryStorage::new()));
        setup(&mut ctx);
        Self::from_game(crate::game::start(ctx))
    }

    /// A later launch where `layout` was picked before: at the title screen
    /// with that layout's keys.
    pub fn with_layout(layout: Layout) -> Self {
        Self::with_layout_and(layout, |_| {})
    }

    /// [`with_layout`](Self::with_layout), with `setup` changing the
    /// context once the settings are read, before the game starts: e.g.
    /// the Playdate's console and palette (`cargo shuyi frame-png
    /// --playdate`).
    pub fn with_layout_and(layout: Layout, setup: impl FnOnce(&mut Ctx)) -> Self {
        let started = Self::with_layout_starting(layout, setup, |ctx| Ok(crate::game::start(ctx)));
        started.unwrap_or_else(|e| panic!("{e}"))
    }

    /// [`with_layout_and`](Self::with_layout_and), the game started by
    /// `start` instead of at the title: on a battle
    /// ([`start_on_battle`](crate::game::start_on_battle)) or a scene, as
    /// `cargo shuyi bench`'s scenarios start (ticket 1244).
    ///
    /// # Errors
    ///
    /// `start`'s.
    pub fn with_layout_starting(
        layout: Layout,
        setup: impl FnOnce(&mut Ctx),
        start: impl FnOnce(Ctx) -> Result<Game, String>,
    ) -> Result<Self, String> {
        let mut storage = MemoryStorage::new();
        let settings = Settings::default().with_layout(layout);
        if let Err(e) = storage.write(&ProfileId::FIRST.key(SETTINGS_KEY), &settings.to_ron()) {
            panic!("saving the layout: {e}");
        }
        let mut ctx = embedded_ctx().with_storage(Box::new(storage));
        setup(&mut ctx);
        start(ctx).map(Self::from_game)
    }

    /// Makes New Game start the story as the game ships it
    /// (`data/new_game.ron`), not the test chapter (see [`Harness`]'s
    /// docs), with the game's own tips, not the tests' ([`with_test_tips`]).
    #[must_use]
    pub fn with_shipped_story(mut self) -> Self {
        match trpg_content::load_embedded() {
            Ok(content) => {
                let game = &mut self.ctx_mut().game.content;
                game.new_game = content.new_game;
                game.tips = content.tips;
            }
            Err(e) => panic!("embedded content failed to load: {e}"),
        }
        self
    }

    /// Like [`new`](Self::new), as `app` launches the game: the title
    /// waits for a key or button press ([`Ctx::key_prompt`]).
    pub fn at_prompt() -> Self {
        Self::new().waiting()
    }

    /// Like [`with_layout`](Self::with_layout), as `app` launches the game
    /// ([`at_prompt`](Self::at_prompt)).
    pub fn at_prompt_with_layout(layout: Layout) -> Self {
        Self::with_layout(layout).waiting()
    }

    /// [`at_prompt_with_layout`](Self::at_prompt_with_layout), with
    /// `setup` as in [`with_layout_and`](Self::with_layout_and).
    pub fn at_prompt_with_layout_and(layout: Layout, setup: impl FnOnce(&mut Ctx)) -> Self {
        Self::with_layout_and(layout, setup).waiting()
    }

    /// Waits for a key ([`Core::at_prompt`]).
    fn waiting(self) -> Self {
        Self(self.0.at_prompt())
    }

    /// A launch with `storage` (e.g. from [`into_storage`](Self::into_storage)
    /// of an earlier run), starting as the real game does.
    pub fn with_storage(storage: Box<dyn Storage>) -> Self {
        Self::from_game(crate::game::start(embedded_ctx().with_storage(storage)))
    }

    /// The game with the embedded content and the right-handed layout,
    /// showing only `root`, for testing a screen on its own.
    pub fn with_screen(root: Box<dyn Screen<Shuyi>>) -> Self {
        let ctx = embedded_ctx().with_layout(RIGHT_HANDED);
        Self::from_game(crate::game::new(ctx, root))
    }

    /// Wraps `game`. Debug screens are always on, so F2 behaves the same
    /// in debug and release test runs.
    pub fn from_game(game: Game) -> Self {
        let crank = game.ctx().game.content.keymap.crank;
        let core = Core::new(game.with_debug_screens(true));
        // Where an exported file went reaches its screen, as in the game
        // (`start::start`).
        #[cfg(feature = "std")]
        let core = core.with_system_hook(crate::save_files::hear);
        let mut core = core;
        core.set_crank(crank);
        Self(core)
    }

    /// The same Harness with `hook` as the game's system hook, in place of
    /// the game's own ([`save_files::hear`](crate::save_files::hear)): the
    /// script preview's ([`story_preview::hear`](crate::story_preview::hear)),
    /// say, which puts a dropped `.dlg` file in its folder.
    #[cfg(feature = "std")]
    #[must_use]
    pub fn hearing(self, hook: shuyi_platform::SystemHook<Shuyi>) -> Self {
        Self(self.0.with_system_hook(hook))
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::music_load_delay`].
    pub fn music_load_delay(&mut self, seconds: f32) -> &mut Self {
        self.0.music_load_delay(seconds);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::without_music`].
    pub fn without_music(&mut self) -> &mut Self {
        self.0.without_music();
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::use_pad`].
    pub fn use_pad(&mut self, kind: PadKind) -> &mut Self {
        self.0.use_pad(kind);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::keys`].
    pub fn keys(&mut self, script: &str) -> &mut Self {
        self.0.keys(script);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::type_text`].
    pub fn type_text(&mut self, text: &str) -> &mut Self {
        self.0.type_text(text);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::hold`].
    pub fn hold(&mut self, chord: &str, seconds: f32) -> &mut Self {
        self.0.hold(chord, seconds);
        self
    }

    /// The player chose `entry` in the platform's own menu (the Playdate's
    /// system menu, ticket 1035; [`Core::act`] with its action): the menu
    /// closes and the game goes on.
    pub fn system_menu(&mut self, entry: SystemMenuEntry) -> &mut Self {
        self.0.act(entry.action());
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::pad`].
    pub fn pad(&mut self, script: &str) -> &mut Self {
        self.0.pad(script);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::hold_pad`].
    pub fn hold_pad(&mut self, button: &str, seconds: f32) -> &mut Self {
        self.0.hold_pad(button, seconds);
        self
    }

    /// Puts the controller button `button` down on a pad of `kind` (pad 0,
    /// as [`pad`](Self::pad)'s) and runs one frame, leaving it held: a
    /// layer button held while other buttons are pressed (ticket 1538).
    /// [`pad_up`](Self::pad_up) lets it go.
    ///
    /// # Panics
    ///
    /// On a button [`Button::parse`](crate::input::Button::parse) rejects.
    pub fn pad_down(&mut self, button: &str, kind: PadKind) -> &mut Self {
        let button = parse_pad_button(button);
        self.0
            .frame(&[RawInputEvent::PadDown(button, kind, 0)], FRAME_DT);
        self
    }

    /// Lets the controller button `button` go (pad 0) and runs one frame.
    ///
    /// # Panics
    ///
    /// On a button [`Button::parse`](crate::input::Button::parse) rejects.
    pub fn pad_up(&mut self, button: &str) -> &mut Self {
        let button = parse_pad_button(button);
        self.0.frame(&[RawInputEvent::PadUp(button, 0)], FRAME_DT);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::wait`].
    pub fn wait(&mut self, seconds: f32) -> &mut Self {
        self.0.wait(seconds);
        self
    }

    // engine-friction: engine#3204, moves (game 1214 deletes it)
    /// [`Core::clear_audio`].
    pub fn clear_audio(&mut self) -> &mut Self {
        self.0.clear_audio();
        self
    }

    /// The game flow on the stack (New Game or Quick Battle), if any.
    pub fn flow(&self) -> Option<&FlowScreen> {
        self.screen()
    }

    /// The battle on the stack (the game flow's, or one put there itself);
    /// `None` with no battle.
    pub fn battle(&self) -> Option<&BattleScreen> {
        self.screen()
    }

    /// The battle on the stack, to play it with scripted commands
    /// ([`BattleScreen::send`]).
    pub fn battle_mut(&mut self) -> Option<&mut BattleScreen> {
        self.screen_mut()
    }

    /// The cells `area` of the current frame cover, in the snapshot format
    /// ([`snapshot_of`]): a snapshot of what a test is about, which a
    /// change elsewhere on the screen leaves alone (1290).
    pub fn snapshot_of(&self, area: Rect) -> String {
        let game = self.game();
        snapshot_of(game.buffer(), area, &game.ctx().palette)
    }

    /// The current frame without the top screen's help rows, in the
    /// snapshot format: what most snapshots show, so a change to the help
    /// bar re-blesses only its own look tests (1290). It shadows the
    /// engine's [`Core::snapshot`]; [`snapshot_whole`](Self::snapshot_whole)
    /// takes the whole frame.
    pub fn snapshot(&self) -> String {
        let buf = self.game().buffer();
        let rows = i32::from(buf.height()) - help_rows(&self.0);
        self.snapshot_of(Rect::new(0, 0, i32::from(buf.width()), rows))
    }

    /// The whole frame, help bar and all: for a test of the whole screen,
    /// which says why.
    pub fn snapshot_whole(&self) -> String {
        self.0.snapshot()
    }

    /// The current frame's sprites in the sprite snapshot form
    /// ([`sprites_of`]): for a test of the picture look, beside the cells
    /// (ticket 1516).
    pub fn sprite_snapshot(&self) -> String {
        sprites_of(self.game().buffer())
    }

    /// What the battle on the stack shows on its map (ADR-0038), as
    /// [`battle`](Self::battle) finds it. Assert on this (or on the
    /// battle's state), not on cells and colours, to check what happened.
    pub fn map_scene(&self) -> Option<MapScene> {
        map_scene(self)
    }

    /// [`map_scene`](Self::map_scene) for the tiles the map skin fits in
    /// `area` (cells) rather than in the battle's map area.
    pub fn map_scene_in(&self, area: Rect) -> Option<MapScene> {
        map_scene_in(self, area)
    }

    /// Paints battle maps with the skin called `name` from the next frame
    /// on (`"glyph"`, or `"sprite"` for the test tileset; ADR-0038), as
    /// the debug menu's "Map skin" does.
    ///
    /// # Panics
    ///
    /// If there is no such skin.
    pub fn with_map_skin(&mut self, name: &str) -> &mut Self {
        let ctx = self.ctx_mut();
        let skin = skin_named(&ctx.game.content, name);
        ctx.set_map_skin(skin.unwrap_or_else(|| panic!("no map skin {name:?}")));
        self
    }

    /// [`map_scene`](Self::map_scene) as text ([`MapScene::to_text`]);
    /// empty with no battle.
    pub fn map_text(&self) -> String {
        map_text(self)
    }

    /// The tile under the battle map's cursor, if one is shown
    /// ([`MapScene::cursor_tile`]).
    pub fn cursor_tile(&self) -> Option<Pos> {
        self.map_scene()?.cursor_tile()
    }

    /// The unit the battle map shows on `pos` ([`MapScene::unit_at`]).
    pub fn unit_at(&self, pos: Pos) -> Option<UnitView> {
        self.map_scene()?.unit_at(pos).cloned()
    }

    /// The ranges the battle map shows on `pos` ([`MapScene::tints_at`]).
    pub fn tints_at(&self, pos: Pos) -> Vec<RangeName> {
        let scene = self.map_scene();
        scene.map_or_default(|s| s.tints_at(pos))
    }

    /// The selected unit's path on the battle map, its own tile first;
    /// empty with none.
    pub fn path(&self) -> Vec<Pos> {
        self.map_scene().map_or_default(|s| s.path)
    }

    /// The title, with Nick's right-handed keys, to the debug Quick
    /// Battle on its first panel: Quick Battle (`Down f`), then
    /// Preparations' `Fight!` (`Left f`, Left wraps to it). The keys are
    /// [`RIGHT_HANDED`]'s, which every caller uses (ticket 1289).
    ///
    /// # Panics
    ///
    /// If the title isn't on top, or a screen on the way isn't the one
    /// expected.
    pub fn to_quick_battle(&mut self) -> &mut Self {
        assert_eq!(self.top_screen(), "title", "{:?}", self.screens());
        self.0.keys("Down f");
        assert_eq!(self.screens(), ["title", "game_flow", "preparations"]);
        self.0.keys("Left f");
        assert_eq!(self.screens(), ["title", "game_flow", "battle"]);
        self
    }

    /// Presses Confirm through the battle's start panels (its objective,
    /// its notes, the phase banner, a tip or lesson) until the map takes
    /// input ([`BattleScreen::takes_map_input`]). It never counts the
    /// panels, so a new one changes no caller.
    ///
    /// # Panics
    ///
    /// If no battle is on top, or the map still waits after 8 presses.
    pub fn dismiss_battle_start(&mut self) -> &mut Self {
        for _ in 0..8 {
            let ready = self.top_screen() == "battle"
                && self.battle().is_some_and(BattleScreen::takes_map_input);
            if ready {
                return self;
            }
            self.0.keys("f");
        }
        panic!(
            "the battle never takes map input: {:?}\n{}",
            self.screens(),
            self.snapshot()
        );
    }

    /// The debug Quick Battle, with the map taking input: the title with
    /// [`RIGHT_HANDED`], [`to_quick_battle`](Self::to_quick_battle), then
    /// [`dismiss_battle_start`](Self::dismiss_battle_start).
    pub fn quick_battle() -> Self {
        let mut h = Self::with_layout(RIGHT_HANDED);
        h.to_quick_battle().dismiss_battle_start();
        h
    }

    /// The battle on the stack's view, as its skin paints it; `None` with
    /// no battle.
    pub fn battle_view(&self) -> Option<crate::screens::battle::view::BattleView> {
        Some(self.battle()?.view(self.game().ctx()))
    }

    /// Whether the battle's view ([`battle_view`](Self::battle_view))
    /// shows `text` in one of its lines (`BattleView::shows`); false with
    /// no battle. Read this, not cells, for text the battle carries
    /// (AGENTS.md rule 8).
    ///
    /// # Panics
    ///
    /// If another screen is over the battle (a scene, the rewind list):
    /// the battle's view isn't what is on screen then, and a "doesn't
    /// show" would pass for nothing.
    #[track_caller]
    pub fn battle_shows(&self, text: &str) -> bool {
        let Some(view) = self.battle_view() else {
            return false;
        };
        let top = self.top_screen();
        assert_eq!(top, "battle", "{top} is over the battle: read its own text");
        view.shows(text)
    }

    /// Draws a hint's keys as key caps, as the game does (they are words
    /// in tests by default, ticket 0254).
    pub fn with_key_caps(&mut self) -> &mut Self {
        self.ctx_mut().game.key_caps = true;
        // The frame on screen too, not only the next one: `snapshot_as`
        // is the engine harness's public call that redraws, here with the
        // same device, no time passing.
        let device = self.ctx().device;
        let _ = self.snapshot_as(device);
        self
    }

    /// Turns the one-time tips on (they are off in tests by default).
    pub fn with_tips(&mut self) -> &mut Self {
        self.ctx_mut().game.tips_enabled = true;
        self
    }

    /// Takes Guides' pictures away, so the guide's box has none (1321): a
    /// snapshot of the box shows its text alone, and never Chapter 1's map
    /// that the game's own pictures are staged on (ADR-0118).
    pub fn without_guide_pictures(&mut self) -> &mut Self {
        self.ctx_mut().game.content.guide_pictures =
            trpg_content::guide_picture::GuidePictures::default();
        self
    }

    /// Turns the checklist lessons on (they are off in tests by default,
    /// so a test can end its turns).
    pub fn with_lessons(&mut self) -> &mut Self {
        self.ctx_mut().game.lessons = crate::screen::Lessons::On;
        self
    }

    /// Ends the run, handing back its storage, to start the next launch
    /// with [`with_storage`](Self::with_storage).
    pub fn into_storage(self) -> Box<dyn Storage> {
        self.0.into_storage()
    }

    /// The engine's Harness it wraps, to hand to the engine's tools (the
    /// MCP session's `Headless`, ticket 1181).
    pub fn into_core(self) -> Core {
        self.0
    }
}

/// The cells of `buf` that `area` covers, in the snapshot format of
/// [`GlyphBuffer::to_snapshot`], their top-left cell at `(0, 0)`: a buffer
/// the size of `area`, with `buf`'s cell size and wide characters, that
/// `buf` is copied into ([`GlyphBuffer::blit`]). Sprites, rectangles and
/// painted items come along, clipped and moved by `area`'s corner; a
/// wide character the edge cuts becomes a space. A backdrop comes along
/// only when `area` starts at the frame's top-left (as
/// [`Harness::snapshot`]'s does), cut to `area`; elsewhere a test of one
/// keeps the whole frame. The part of `area` off `buf` is blank.
pub fn snapshot_of(buf: &GlyphBuffer, area: Rect, palette: &Palette) -> String {
    const BLANK: Cell = Cell::new(' ', Rgb::new(0, 0, 0), Rgb::new(0, 0, 0));
    let spec = buf.spec();
    let size = |v: i32| u16::try_from(v.max(0)).unwrap_or(u16::MAX);
    let crop = ConsoleSpec {
        cols: size(area.w),
        rows: size(area.h),
        ..spec
    };
    let mut out = GlyphBuffer::with_spec(crop, BLANK).with_widths(buf.widths().clone());
    out.blit(buf, -area.x, -area.y);
    if let Some(b) = buf.backdrop().filter(|_| (area.x, area.y) == (0, 0)) {
        let scene = alloc::rc::Rc::new(b.scene().clone());
        out.set_backdrop_scaled(scene, b.clip(), b.origin_px(), b.scale());
    }
    out.to_snapshot(palette)
}

/// The sprites of `buf`, one line each in drawing order (ticket 1516): the
/// layer, the image's path (a name only: bought art is never in a
/// snapshot, ADR-0040), `src` in image pixels and `dest` in console pixels,
/// then, only when not the default, ` clip=`, ` flip`, ` opacity=`,
/// ` bright=` and the paint. A text run's glyphs are left out. With a
/// backdrop, a `--- backdrop` line (its window, origin and zoom) and the
/// scene's sprites that the window shows, in the scene's pixels. A change
/// to a picture the cells don't show (a tile's frame, a frame's size at
/// the screen's edge, a key cap) is a line of this.
pub fn sprites_of(buf: &GlyphBuffer) -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    sprite_lines(buf, None, &mut out);
    if let Some(b) = buf.backdrop() {
        let clip = b.clip_px();
        let (ox, oy) = b.origin_px();
        let zoom = i32::from(b.zoom().max(1));
        let _ = writeln!(
            out,
            "--- backdrop: clip {}  origin {ox:.1},{oy:.1}  zoom {zoom} ---",
            px(clip)
        );
        // The scene's pixels the window covers, any it shows part of.
        #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
        let shown = {
            let (x, y) = (ox.floor() as i32, oy.floor() as i32);
            let end = |o: f32, len: i32| (o + len as f32 / zoom as f32).ceil() as i32;
            Rect::new(x, y, end(ox, clip.w) - x, end(oy, clip.h) - y)
        };
        sprite_lines(b.scene(), Some(shown), &mut out);
    }
    out
}

/// `buf`'s sprites in [`sprites_of`]'s lines, those within `shown` only
/// when it is given.
fn sprite_lines(buf: &GlyphBuffer, shown: Option<Rect>, out: &mut String) {
    use crate::glyph_buffer::Paint;
    use core::fmt::Write as _;
    let seen =
        |s: &crate::glyph_buffer::Sprite| shown.is_none_or(|r| s.clip.intersect(&r).is_some());
    for s in buf.sprites().iter().filter(|s| s.text.is_none() && seen(s)) {
        let (layer, image) = (s.layer.name(), s.image.path());
        let _ = write!(out, "{layer:<5} {image} {} -> {}", px(s.src), px(s.dest));
        if s.clip != s.dest {
            let _ = write!(out, " clip={}", px(s.clip));
        }
        if s.flip_x {
            out.push_str(" flip");
        }
        if s.opacity != u8::MAX {
            let _ = write!(out, " opacity={}", s.opacity);
        }
        if s.brightness != u8::MAX {
            let _ = write!(out, " bright={}", s.brightness);
        }
        if s.paint != Paint::Image {
            let _ = write!(out, " {:?}", s.paint);
        }
        out.push('\n');
    }
}

/// `x,y wxh`, as the engine's snapshots write a rectangle.
fn px(r: Rect) -> String {
    format!("{},{} {}x{}", r.x, r.y, r.w, r.h)
}

/// Makes `ctx` show the picture look with the files tests have (ticket
/// 1516): the test tileset whose water flows (`test_auto`) as the map's
/// skin, the bought frames' stand-ins ([`bought_frames`]), key caps, and
/// idle motion, so a moving tile shows its frame for the time. For
/// [`Harness::with_layout_and`], before the game starts: a cinematic
/// paints its maps with the skin it starts with.
pub fn with_picture_look(ctx: &mut Ctx) {
    if let Some(skin) = skin_named(&ctx.game.content, "test_auto") {
        ctx.set_map_skin(skin);
    }
    ctx.game.content.frames = bought_frames();
    ctx.game.key_caps = true;
    ctx.idle_motion = crate::screen::IdleMotion::On;
}

/// The bought frames' stand-ins: the embedded `frames.ron` read over
/// images of the bought pictures' sizes, so a test sees what a build with
/// the art sees (never the art itself).
///
/// # Panics
///
/// If the embedded `frames.ron` doesn't load over them.
pub fn bought_frames() -> trpg_content::frames::UiFrames {
    use shuyi_assets::image::{ImageInfo, ImageTable};
    let panel = ImageInfo::new(96, 96);
    let icon = ImageInfo::new(16, 16);
    let images = ImageTable::new(
        [
            ("ui/panel.png", panel),
            ("ui/menu.png", panel),
            ("ui/map_menu.png", panel),
            ("ui/options.png", panel),
            ("ui/dialogue.png", panel),
            ("ui/portrait.png", ImageInfo::new(144, 144)),
            ("ui/plate.png", ImageInfo::new(33, 32)),
            ("ui/focus.png", ImageInfo::new(78, 18)),
            ("ui/hand.png", ImageInfo::new(28, 20)),
            ("ui/gauge.png", ImageInfo::new(142, 26)),
            ("ui/gauge_green.png", ImageInfo::new(1, 4)),
            ("ui/gauge_gold.png", ImageInfo::new(1, 4)),
            ("ui/gauge_red.png", ImageInfo::new(1, 4)),
            ("ui/icons/sword.png", icon),
            ("ui/icons/spear.png", icon),
            ("ui/icons/axe.png", icon),
            ("ui/icons/bow.png", icon),
            ("ui/icons/gauntlet.png", icon),
            ("ui/icons/armor.png", icon),
            ("ui/icons/accessory.png", icon),
            ("ui/icons/consumable.png", icon),
            ("ui/icons/seal.png", icon),
        ]
        .into(),
    );
    trpg_content::frames::load(&images).unwrap_or_else(|e| panic!("the frames: {e:?}"))
}

/// How many rows at the bottom of `h`'s frame are the top screen's help
/// bar: the battle's two (its message row and its keys) on the battle and
/// the rewind over it; none where the bottom holds something else (a
/// conversation's or a cinematic's text box, the title's own cinematic
/// before its menu) or on the Playdate, whose screens draw no bar; else
/// the bottom row, where every other screen puts its help line.
fn help_rows(h: &Core) -> i32 {
    use crate::screen::SkinSet;
    use crate::screens::TitleScreen;
    if h.ctx().game.skin_set == SkinSet::Playdate {
        return 0;
    }
    match h.top_screen() {
        "battle" | "rewind" => crate::screens::battle::layout::HELP_BAR.h,
        "dialogue" | "cinematic" | "scene_preview" | "story_preview" => 0,
        "title" => {
            let title = h.screen::<TitleScreen>();
            i32::from(title.is_some_and(|t| t.view(h.ctx()).help.is_some()))
        }
        _ => 1,
    }
}

/// [`Harness::map_scene`] on the engine's Harness, for the tools that
/// hold one (ticket 1181).
pub fn map_scene(h: &Core) -> Option<MapScene> {
    Some(h.screen::<BattleScreen>()?.scene(h.ctx()))
}

/// [`Harness::map_scene_in`] on the engine's Harness.
pub fn map_scene_in(h: &Core, area: Rect) -> Option<MapScene> {
    let ctx = h.ctx();
    let size = ctx.game.map_skin.view_tiles(area);
    Some(h.screen::<BattleScreen>()?.scene_of_size(ctx, size))
}

/// [`Harness::map_text`] on the engine's Harness.
pub fn map_text(h: &Core) -> String {
    let terrains = TerrainLooks(&h.ctx().game.content.terrain.display);
    map_scene(h).map_or_else(String::new, |scene| scene.to_text(&terrains))
}

impl Default for Harness {
    fn default() -> Self {
        Self::new()
    }
}

/// [`Ctx::embedded`]. In this crate's unit tests, its content is loaded
/// and checked once per bundle and cloned for each call (ticket 0128):
/// loading parses every file of the game, and a proptest that started a
/// context in each of its 256 cases spent most of its time there. A
/// bundle's files never change once it is made, so each load of one gives
/// the same content; the cache is kept by bundle, since a thread may read
/// another build's ([`bundle::reading`](trpg_content::bundle::reading)).
/// Elsewhere (the integration tests, and `cargo shuyi bench` and
/// `frame-png`, which measure the heap) it loads each time, as the game
/// does, and keeps no second copy.
///
/// # Errors
///
/// [`Ctx::embedded`]'s.
pub(crate) fn embedded() -> Result<Ctx, crate::screen::LoadError> {
    #[cfg(all(test, feature = "std"))]
    let ctx = {
        use crate::screen::LoadError;
        use std::collections::BTreeMap;
        use std::sync::{Arc, Mutex, PoisonError};
        use trpg_content::{Content, ContentErrors};
        type Loaded = Arc<Result<Content, ContentErrors>>;
        static CONTENT: Mutex<BTreeMap<usize, Loaded>> = Mutex::new(BTreeMap::new());
        let bundle = core::ptr::from_ref(trpg_content::bundle::install()).addr();
        let cached = CONTENT
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&bundle)
            .cloned();
        let loaded = cached.unwrap_or_else(|| {
            let loaded = Arc::new(crate::screen::embedded_content());
            let mut cache = CONTENT.lock().unwrap_or_else(PoisonError::into_inner);
            Arc::clone(cache.entry(bundle).or_insert(loaded))
        });
        match &*loaded {
            Ok(content) => Ctx::from_content(content.clone()),
            Err(e) => Err(LoadError::Content(e.clone())),
        }
    };
    #[cfg(not(all(test, feature = "std")))]
    let ctx = Ctx::embedded();
    ctx
}

fn embedded_ctx() -> Ctx {
    match embedded() {
        Ok(mut ctx) => {
            ctx.debug_tools = true;
            // A hint's keys as their words, not caps: tests read what it
            // says ([`Harness::with_key_caps`] for its look).
            ctx.game.key_caps = false;
            // New Game plays the small test chapter, not the story.
            ctx.game.content.new_game = trpg_content::NewGameDef::test_chapter();
            with_test_tips(&mut ctx.game.content.tips);
            ctx
        }
        Err(e) => panic!("embedded content failed to load: {e}"),
    }
}

/// Adds the tests' tips (`harness_tips.ron`, ticket 1304) to `tips`, where
/// the game had them: the start tip, zooming, moving a unit and an enemy in
/// reach first, swapping weapons after weapon kinds (last, without it).
/// The tests of the tips' mechanism show them; one whose trigger the game's
/// tips have already is left out (a trigger has one tip).
pub fn with_test_tips(tips: &mut trpg_content::TipTable) {
    let file = "crates/ui/src/harness_tips.ron";
    let extra = trpg_content::tip::from_source(file, include_str!("harness_tips.ron"), None);
    let extra = extra.unwrap_or_else(|e| panic!("{file}: {e:?}")).tips;
    let mut front = 0;
    for tip in extra {
        if tips.tips.iter().any(|t| t.trigger == tip.trigger) {
            continue;
        }
        let after_kinds = tips.tips.iter().position(|t| t.id == "weapon_kinds");
        let at = match (tip.id.as_str(), after_kinds) {
            ("weapon_swap", Some(i)) => i + 1,
            ("weapon_swap", None) => tips.tips.len(),
            _ => {
                front += 1;
                front - 1
            }
        };
        tips.tips.insert(at, tip);
    }
}

/// The scripts, the audio and the music clock are tested on the engine's
/// toy game (Shuyi Engine's `crates/ui/tests/it`); these are this game's start-up,
/// its lookups and its title's music through them.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::console::ConsoleSizes;
    use crate::input::Device;
    use crate::input::LEFT_HANDED;
    use crate::map_view::range;
    use crate::screen::KeyPrompt;
    use crate::screens::battle::mode::Mode;
    use std::time::Duration;

    /// Ticket 1516: the sprite form lists each sprite on a line, in
    /// drawing order, its defaults left out; a backdrop's scene only
    /// where its window shows it.
    #[test]
    fn the_sprite_form_lists_each_sprite_in_drawing_order() {
        use crate::glyph_buffer::{Layer, Sprite};
        use shuyi_assets::image::{ImageInfo, ImageTable};
        let table = ImageTable::new([("a.png", ImageInfo::new(32, 16))].into());
        let a = table.id("a.png").unwrap();
        let dark = Rgb::new(0, 0, 0);
        let blank = || GlyphBuffer::with_spec(ConsoleSpec::PC, Cell::new(' ', dark, dark));
        let mut buf = blank();
        let tile = Rect::new(0, 0, 16, 16);
        let mut cut = Sprite::new(
            a,
            Rect::new(16, 0, 16, 16),
            Rect::new(-8, 4, 16, 16),
            Layer::Over,
        );
        cut.clip = Rect::new(0, 4, 8, 16);
        cut.flip_x = true;
        cut.brightness = 128;
        buf.add_sprite(Sprite::new(a, tile, Rect::new(8, 8, 32, 32), Layer::Under));
        buf.add_sprite(cut);
        assert_eq!(
            sprites_of(&buf),
            "under a.png 0,0 16x16 -> 8,8 32x32\n\
             over  a.png 16,0 16x16 -> -8,4 16x16 clip=0,4 8x16 flip bright=128\n"
        );
        // A scene behind, at 2× from its pixel (40, 20), its window 4 × 2
        // cells: the sprites with a pixel in the window, none past an edge.
        let (cw, ch) = ConsoleSpec::PC.cell_px();
        let (right, bottom) = (40 + 2 * cw, 20 + ch);
        let mut scene = blank();
        for (x, y) in [
            (40, 4),
            (40, 5),
            (24, 20),
            (25, 20),
            (right - 1, 20),
            (right, 20),
            (40, bottom - 1),
            (40, bottom),
        ] {
            scene.add_sprite(Sprite::new(a, tile, Rect::new(x, y, 16, 16), Layer::Under));
        }
        let mut front = blank();
        front.set_backdrop(
            alloc::rc::Rc::new(scene),
            Rect::new(0, 0, 4, 2),
            (40.0, 20.0),
            2,
        );
        let line = |x: i32, y: i32| format!("under a.png 0,0 16x16 -> {x},{y} 16x16\n");
        assert_eq!(
            sprites_of(&front),
            format!(
                "--- backdrop: clip 0,0 {}x{}  origin 40.0,20.0  zoom 2 ---\n{}{}{}{}",
                4 * cw,
                2 * ch,
                line(40, 5),
                line(25, 20),
                line(right - 1, 20),
                line(40, bottom - 1),
            )
        );
    }

    /// Ticket 1304: the tests' tips go where the game had them, after
    /// weapon kinds or last; a trigger the game's tips have keeps its tip.
    #[test]
    fn the_tests_tips_go_where_the_game_had_them_once_per_trigger() {
        use trpg_content::{TipTable, TipTrigger};
        let ids = |t: &TipTable| t.tips.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        let mut alone = TipTable::default();
        with_test_tips(&mut alone);
        let all = [
            "battle_start",
            "zoom",
            "unit_selected",
            "enemy_in_range",
            "weapon_swap",
        ];
        assert_eq!(ids(&alone), all);
        let tip = |id: &str, trigger| {
            let mut t = alone.tips[1].clone();
            t.id = id.into();
            t.trigger = trigger;
            t
        };
        let mut game = TipTable::new(vec![
            tip("own_start", TipTrigger::FirstBattleStart),
            tip("weapon_kinds", TipTrigger::FirstEffective),
            tip("low_hp", TipTrigger::FirstLowHp),
        ]);
        with_test_tips(&mut game);
        let want = [
            "zoom",
            "unit_selected",
            "enemy_in_range",
            "own_start",
            "weapon_kinds",
            "weapon_swap",
            "low_hp",
        ];
        assert_eq!(ids(&game), want);
        // No weapon kinds: swapping goes last, after the game's own.
        let mut game = TipTable::new(vec![tip("low_hp", TipTrigger::FirstLowHp)]);
        with_test_tips(&mut game);
        let want = [
            "battle_start",
            "zoom",
            "unit_selected",
            "enemy_in_range",
            "low_hp",
            "weapon_swap",
        ];
        assert_eq!(ids(&game), want);
    }

    #[test]
    fn snapshot_of_crops_cells_and_moves_sprites() {
        use crate::glyph_buffer::{Layer, Sprite};
        let (ink, ground) = (Rgb::new(255, 255, 255), Rgb::new(0, 0, 64));
        let mut buf = GlyphBuffer::new(6, 4, Cell::new('.', ink, ground));
        buf.print(2, 1, "abc", ink, ground);
        buf.print(2, 2, "def", ink, ground);
        // A one-cell sprite on `e`, at (3, 2): (24, 32) in pixels.
        let ctx = crate::screen::tests::ctx();
        let image = ctx
            .game
            .content
            .images
            .id(trpg_content::image::TEST_CARD_PATH)
            .unwrap();
        let cell = Rect::new(0, 0, 8, 16);
        buf.add_sprite(Sprite::new(
            image,
            cell,
            Rect::new(24, 32, 8, 16),
            Layer::Over,
        ));
        let palette = &ctx.palette;
        let crop = snapshot_of(&buf, Rect::new(2, 1, 3, 2), palette);
        let mut want = GlyphBuffer::new(3, 2, Cell::new('.', ink, ground));
        want.print(0, 0, "abc", ink, ground);
        want.print(0, 1, "def", ink, ground);
        // Moved by the area's corner: (1, 1) in cells, (8, 16) in pixels.
        want.add_sprite(Sprite::new(
            image,
            cell,
            Rect::new(8, 16, 8, 16),
            Layer::Over,
        ));
        assert_eq!(crop, want.to_snapshot(palette));
        assert!(
            crop.starts_with(
                "abc
def
"
            ),
            "{crop}"
        );
        assert!(crop.contains("8,16"), "{crop}");
    }

    #[test]
    fn use_pad_sets_the_kind_of_pad_pressed_and_snapshot_as_only_looks() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        let keys = h.snapshot_whole();
        assert_eq!(h.game().ctx().device, Device::Keyboard);
        h.pad("LeftStickPress");
        // Unbound: still the keyboard.
        assert_eq!(h.game().ctx().device, Device::Keyboard);
        h.pad("DpadDown DpadUp");
        assert_eq!(h.game().ctx().device, Device::Pad(PadKind::Generic));
        let pad = h.snapshot_whole();
        assert_ne!(pad, keys);
        assert_eq!(h.snapshot_as(Device::Keyboard), keys);
        // Looking doesn't change the device or the frame.
        assert_eq!(h.game().ctx().device, Device::Pad(PadKind::Generic));
        assert_eq!(h.snapshot_whole(), pad);
        h.use_pad(PadKind::PlayStation).pad("DpadDown DpadUp");
        assert_eq!(h.game().ctx().device, Device::Pad(PadKind::PlayStation));
        assert_ne!(h.snapshot_whole(), pad);
        h.use_pad(PadKind::Nintendo).hold_pad("DpadDown", 0.0);
        assert_eq!(h.game().ctx().device, Device::Pad(PadKind::Nintendo));
        h.keys("Up");
        assert_eq!(h.game().ctx().device, Device::Keyboard);
        assert_eq!(h.snapshot_whole(), keys);
    }

    /// `hearing` keeps the game it wraps and gives it the hook: a `.dlg`
    /// file dropped on the script preview joins its folder (ticket 0767).
    #[test]
    fn hearing_gives_the_game_the_preview_hook() {
        use crate::story_preview::{self, StoryPreview};
        use shuyi_platform::prelude::Layer;
        let folder = Layer::owned("dialogue".to_owned(), std::collections::BTreeMap::new())
            .unwrap_or_else(|e| panic!("{e:?}"));
        let ctx = story_preview::ctx().unwrap_or_else(|e| panic!("{e}"));
        let game = story_preview::game(ctx, folder).unwrap_or_else(|e| panic!("{e}"));
        let mut h = Harness::from_game(game).hearing(story_preview::hear);
        h.drop_file("a.dlg", b"@scene a\n> Hello.\n@end\n".to_vec());
        let scenes = h
            .screen::<StoryPreview>()
            .map(|s| s.preview().view(h.ctx()).scenes.len());
        assert_eq!(scenes, Some(1));
    }

    #[test]
    fn new_is_a_first_launch_and_with_layout_a_later_one() {
        let h = Harness::default();
        assert_eq!(h.screens(), ["title"]);
        assert_eq!(h.game().ctx().layout(), None);
        let h = Harness::with_layout(LEFT_HANDED);
        assert_eq!(h.screens(), ["title"]);
        assert_eq!(h.game().ctx().layout(), Some(LEFT_HANDED));
    }

    #[test]
    fn storage_carries_over_between_runs() {
        let mut h = Harness::new();
        h.keys("z Enter");
        let h = Harness::with_storage(h.into_storage());
        assert_eq!(h.screens(), ["title"]);
        assert_eq!(h.game().ctx().layout(), Some(RIGHT_HANDED));
    }

    #[test]
    fn a_snapshot_leaves_out_the_help_bar() {
        let rows = |s: &str| {
            s.split("--- colours ---")
                .next()
                .map_or(0, |t| t.lines().count())
        };
        // The title: its help line, the bottom row.
        let (cols, all) = (crate::console::PC_COLS, crate::console::PC_ROWS);
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(rows(&h.snapshot_whole()), usize::try_from(all).unwrap());
        assert_eq!(h.snapshot(), h.snapshot_of(Rect::new(0, 0, cols, all - 1)));
        // The battle: its message row and its keys.
        h.keys("Down f").keys("Left f");
        assert_eq!(h.top_screen(), "battle");
        assert_eq!(h.snapshot(), h.snapshot_of(Rect::new(0, 0, cols, all - 2)));
        assert!(h.snapshot_whole().contains("F2 debug"));
        assert!(!h.snapshot().contains("F2 debug"));
    }

    #[test]
    fn reports_game_state() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(h.top_screen(), "title");
        assert_eq!(
            h.snapshot_whole(),
            h.game().buffer().to_snapshot(&h.game().ctx().palette)
        );
        h.keys("Up f");
        assert!(h.quit_requested());
        let mut h = Harness::with_screen(Box::new(crate::screens::ModeSelectScreen::new(
            &crate::screen::tests::ctx(),
        )));

        h.keys("d");
        assert_eq!(h.top_screen(), "");
        assert_eq!(h.screens(), [] as [&str; 0]);
        assert!(h.quit_requested());
    }

    #[test]
    fn map_scene_is_the_battle_on_the_stack() {
        use crate::screens::BattleScreen;
        use crate::screens::battle::quick_battle;
        // No battle: no scene, no text.
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(h.map_scene(), None);
        assert_eq!(h.map_text(), "");
        // The Quick Battle, inside the game flow: no map on its
        // Preparations, then the battle's (Left wraps to `Fight!`).
        h.keys("Down f");
        assert_eq!(h.screens(), ["title", "game_flow", "preparations"]);
        assert_eq!(h.map_scene(), None);
        h.keys("Left f");
        assert_eq!(h.screens(), ["title", "game_flow", "battle"]);
        let scene = h.map_scene().unwrap();
        let battle = h.battle().unwrap();
        assert_eq!(scene, battle.scene(h.game().ctx()));
        assert_eq!(scene.units.len(), 8);
        let terrains = TerrainLooks(&h.game().ctx().game.content.terrain.display);
        assert_eq!(h.map_text(), scene.to_text(&terrains));
        // `test_small` (14 × 8) centred in the glyph skin's view.
        let view = crate::screens::battle::layout::MAP_VIEW;
        let (w, h_tiles) = (view.w / 2, view.h);
        let head = format!(
            "origin ({},{}) size {w}x{h_tiles}\n",
            -(w - 14) / 2,
            -(h_tiles - 8) / 2
        );
        assert!(h.map_text().starts_with(&head), "{}", h.map_text());
        // A battle screen on the stack itself.
        let state = quick_battle(&embedded_ctx().game.content).unwrap();
        let h = Harness::with_screen(Box::new(BattleScreen::new(state)));
        let bare = h.map_scene().unwrap();
        // The same map, with the cursor on the same tile.
        assert_eq!((bare.tiles, bare.units), (scene.tiles, scene.units));
        assert_eq!(bare.cursor.map(|c| c.pos), scene.cursor.map(|c| c.pos));
        assert!(h.battle().is_some());
    }

    #[test]
    fn the_map_skin_can_be_switched_by_name() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert!(h.battle().is_none());
        h.to_quick_battle();
        assert_eq!(h.battle().map(|b| b.state().units().len()), Some(8));
        h.with_map_skin("sprite").wait(FRAME_DT);
        assert_eq!(h.game().ctx().game.map_skin.name(), "sprite");
        // The test tileset's 24 px tiles at the zoom a new player has
        // (4×, 96 px), as many as the map view's pixels hold.
        let view = crate::map_view::grid::px_rect(crate::screens::battle::layout::MAP_VIEW);
        let size = format!(" size {}x{}\n", view.w / 96, view.h / 96);
        assert!(h.map_text().contains(&size), "{}", h.map_text());
        h.with_map_skin("glyph");
        assert_eq!(h.game().ctx().game.map_skin.name(), "glyph");
    }

    #[test]
    #[should_panic(expected = "no map skin \"ascii\"")]
    fn an_unknown_map_skin_panics() {
        Harness::with_layout(RIGHT_HANDED).with_map_skin("ascii");
    }

    /// A scene of the map alone, as many tiles as the skin fits in an
    /// area, centred on the cursor.
    #[test]
    fn map_scene_in_is_sized_for_the_area() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(h.map_scene_in(Rect::new(0, 0, 10, 4)), None);
        h.to_quick_battle().dismiss_battle_start();
        let lord = Pos::new(3, 5);
        let small = h.map_scene_in(Rect::new(0, 0, 10, 4)).unwrap();
        assert_eq!(small.size, (5, 4));
        assert_eq!(small.cursor_tile(), Some(lord));
        assert_eq!(small.unit_at(lord).map(|u| u.label.as_str()), Some("Lo"));
        // The battle's own scene is unchanged.
        let own = h.map_scene().unwrap();
        assert_ne!(own.size, small.size);
        let area = crate::screens::battle::layout::MAP_VIEW;
        assert_eq!(h.map_scene_in(area), Some(own));
        h.with_map_skin("playdate");
        let pd = h.map_scene_in(Rect::new(0, 0, 50, 15)).unwrap();
        assert_eq!(pd.size, (24, 15));
        assert_eq!(pd.cursor_tile(), Some(lord));
    }

    #[test]
    fn scene_helpers_read_the_battle_map() {
        // No battle: nothing.
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(h.cursor_tile(), None);
        assert_eq!(h.unit_at(Pos::new(3, 5)), None);
        assert_eq!(
            h.tints_at(Pos::new(3, 5)),
            [] as [shuyi_ui::grid::RangeName; 0]
        );
        assert_eq!(h.path(), [] as [trpg_core::Pos; 0]);
        // The Quick Battle: the cursor on the lord, nothing selected.
        h.to_quick_battle().dismiss_battle_start();
        let (lord, plain, fort) = (Pos::new(3, 5), Pos::new(4, 5), Pos::new(5, 5));
        assert_eq!(h.cursor_tile(), Some(lord));
        let unit = h.unit_at(lord).unwrap();
        assert_eq!((unit.label.as_str(), unit.pos), ("Lo", lord));
        assert_eq!(h.unit_at(plain), None);
        assert_eq!(h.tints_at(plain), [] as [shuyi_ui::grid::RangeName; 0]);
        assert!(h.path().len() <= 1, "{:?}", h.path());
        // The lord selected and steered to the fort: its ranges and path.
        h.keys("f Right Right");
        assert_eq!(h.tints_at(plain), [range::MOVE]);
        assert_eq!(h.path(), [lord, plain, fort]);
        assert_eq!(h.cursor_tile(), None, "no cursor on the path's end");
        // Back on its own tile: the cursor shows again.
        h.keys("Left Left");
        assert_eq!(h.cursor_tile(), Some(lord));
    }

    /// Ticket 0923: the scene says where and when the selected unit's
    /// ranges opened, for a skin that spreads them out from it: the
    /// lord's tile, kept while the cursor steers the path, gone once the
    /// selection is cancelled. Without idle motion (the clock stands
    /// still) they show at once.
    #[test]
    fn the_scene_says_where_the_ranges_opened() {
        let mut h = Harness::quick_battle();
        let lord = Pos::new(3, 5);
        let shown = |h: &Harness| h.map_scene().and_then(|s| s.ranges_shown);
        h.keys("f");
        assert_eq!(h.tints_at(lord), [range::MOVE]);
        assert_eq!(shown(&h), None, "no idle motion");
        h.keys("d");
        h.ctx_mut().idle_motion = crate::screen::IdleMotion::On;
        assert_eq!(shown(&h), None);
        h.keys("f");
        let opened = shown(&h).expect("the lord's ranges opened");
        assert_eq!(opened.from, lord);
        h.keys("Right Right");
        assert_eq!(shown(&h), Some(opened));
        h.keys("d");
        assert_eq!(shown(&h), None);
    }

    /// Ticket 1289: `dismiss_battle_start` closes whatever start panels
    /// are left, the objective page and the `PLAYER PHASE` banner or the
    /// banner alone, to the map browsing with the cursor on the lord.
    #[test]
    fn dismiss_battle_start_reaches_the_map_from_any_start_panel() {
        let lord = Pos::new(3, 5);
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.to_quick_battle();
        let battle = |h: &Harness| h.battle().map(|b| (b.mode().clone(), b.takes_map_input()));
        assert!(h.battle_shows("OBJECTIVE"));
        assert_eq!(battle(&h).map(|(_, t)| t), Some(false));
        h.dismiss_battle_start();
        assert!(!h.battle_shows("OBJECTIVE"));
        assert!(!h.battle_shows("PLAYER PHASE"));
        assert!(matches!(battle(&h), Some((Mode::Idle { .. }, true))));
        assert_eq!(h.cursor_tile(), Some(lord));
        // From the banner: the objective closed by hand first.
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.to_quick_battle().keys("f");
        assert!(h.battle_shows("PLAYER PHASE"));
        assert_eq!(battle(&h).map(|(_, t)| t), Some(false));
        h.dismiss_battle_start();
        assert!(!h.battle_shows("PLAYER PHASE"));
        assert!(matches!(battle(&h), Some((Mode::Idle { .. }, true))));
        assert_eq!(h.cursor_tile(), Some(lord));
        // Already there: no press, so the lord isn't selected.
        h.dismiss_battle_start();
        assert!(matches!(battle(&h), Some((Mode::Idle { .. }, true))));
        assert_eq!(Harness::quick_battle().cursor_tile(), Some(lord));
    }

    /// A selected unit isn't the map browsing: `takes_map_input` is false.
    #[test]
    fn takes_map_input_is_false_once_a_unit_is_selected() {
        let mut h = Harness::quick_battle();
        assert!(h.battle().is_some_and(BattleScreen::takes_map_input));
        h.keys("f");
        assert!(!h.battle().is_some_and(BattleScreen::takes_map_input));
    }

    #[test]
    #[should_panic(expected = "the battle never takes map input")]
    fn dismiss_battle_start_panics_with_no_battle() {
        Harness::with_layout(RIGHT_HANDED).dismiss_battle_start();
    }

    /// `battle_shows` reads the battle's view, and is false with none.
    #[test]
    fn battle_shows_reads_the_view() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert!(h.battle_view().is_none());
        assert!(!h.battle_shows("OBJECTIVE"));
        h.to_quick_battle();
        assert!(h.battle_shows("OBJECTIVE"));
        assert!(!h.battle_shows("no such text"));
    }

    /// A scene over the battle: its view isn't on screen, so asking it
    /// panics rather than answer for what the frame doesn't show.
    #[test]
    #[should_panic(expected = "dialogue is over the battle")]
    fn battle_shows_panics_under_another_screen() {
        let mut h = Harness::quick_battle();
        h.keys("F2 Down Down Down f");
        assert_eq!(h.top_screen(), "dialogue");
        h.battle_shows("Vix");
    }

    #[test]
    fn debug_screens_are_always_on() {
        let ctx = embedded_ctx().with_layout(RIGHT_HANDED);
        let game = crate::game::start(ctx).with_debug_screens(false);
        let mut h = Harness::from_game(game);
        h.keys("F2");
        assert_eq!(h.top_screen(), "debug_menu");
    }

    /// The clock's cue and position, if the music sounds.
    fn clock(h: &Harness) -> Option<(&str, f32)> {
        h.music_clock().map(|c| (c.cue.as_str(), c.position))
    }

    /// Whether the title track sounds, `expected` seconds in (to 10 ms:
    /// frame times are `f32`s).
    fn title_at(h: &Harness, expected: f32) -> bool {
        clock(h).is_some_and(|(cue, at)| cue == "title" && (at - expected).abs() < 0.01)
    }

    /// Ticket 0227: the title's music clock.
    #[test]
    fn the_title_music_clock_counts_up_and_wraps_at_the_track_length() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        assert_eq!(h.music_clock(), None);
        // The title asks for its music in its first frame; the track
        // sounds from then, so the next frame is the first to see a clock.
        h.wait(0.0);
        assert_eq!(h.music_clock(), None);
        h.wait(1.0);
        assert!(title_at(&h, 1.0), "{:?}", h.music_clock());
        let length_ms = h.game().ctx().game.content.audio.music["title"].length_ms;
        let length = Duration::from_millis(length_ms.into()).as_secs_f32();
        assert!(length > 60.0, "{length}");
        let clock_length = h.music_clock().map(|c| c.length).unwrap();
        assert!((clock_length - length).abs() < 1e-4, "{clock_length}");
        // Key presses are frames too.
        h.wait(2.5).keys("Down Up");
        let so_far = 3.5 + 4.0 * FRAME_DT;
        assert!(title_at(&h, so_far), "{:?}", h.music_clock());
        // To a quarter of a second before the end of the track ...
        let mut left = length - 0.25 - so_far;
        while left > 0.0 {
            let step = left.min(30.0);
            h.wait(step);
            left -= step;
        }
        assert!(title_at(&h, length - 0.25), "{:?}", h.music_clock());
        // ... and round to its start again.
        h.wait(1.0);
        assert!(title_at(&h, 0.75), "{:?}", h.music_clock());
    }

    #[test]
    fn a_music_load_delay_starts_the_clock_late() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.music_load_delay(2.0).wait(0.0);
        h.wait(1.5);
        assert_eq!(h.music_clock(), None);
        h.wait(1.0);
        assert!(title_at(&h, 0.5), "{:?}", h.music_clock());
        // A negative or NaN delay is none.
        for delay in [-1.0, f32::NAN] {
            let mut h = Harness::with_layout(RIGHT_HANDED);
            h.music_load_delay(2.0).music_load_delay(delay).wait(0.0);
            h.wait(0.5);
            assert!(title_at(&h, 0.5), "{delay}: {:?}", h.music_clock());
        }
    }

    #[test]
    fn without_music_the_clock_never_starts() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.without_music().wait(0.0);
        h.wait(3.0);
        assert_eq!(h.music_clock(), None);
        // The game asked for its music all the same.
        let start = crate::audio::MusicCommand::start("title", 1.0);
        assert!(h.music_commands().contains(&start));
    }

    /// Ticket 1032: the setup changes the context before the game starts,
    /// so its frame is made with the setup's console; at the prompt too.
    #[test]
    fn a_setup_changes_the_context_before_the_game_starts() {
        let playdate = |ctx: &mut Ctx| ctx.console = crate::ConsoleSpec::PLAYDATE;
        let h = Harness::with_layout_and(RIGHT_HANDED, playdate);
        assert_eq!(h.game().buffer().spec(), crate::ConsoleSpec::PLAYDATE);
        assert_eq!(h.game().ctx().key_prompt, KeyPrompt::Off);
        let h = Harness::at_prompt_with_layout_and(RIGHT_HANDED, playdate);
        assert_eq!(h.game().buffer().spec(), crate::ConsoleSpec::PLAYDATE);
        assert_eq!(h.game().ctx().key_prompt, KeyPrompt::Waiting);
        assert_eq!(h.top_screen(), "title");
    }

    /// The waiting title asks for its music at the first key press
    /// (`docs/design/title-screen.md`), so its clock starts there.
    #[test]
    fn at_the_prompt_the_clock_starts_at_the_first_key_press() {
        let mut h = Harness::at_prompt_with_layout(RIGHT_HANDED);
        h.wait(1.0);
        assert_eq!(h.music_clock(), None);
        // The press starts the music; the release is one frame later.
        h.keys("f");
        assert!(title_at(&h, FRAME_DT), "{:?}", h.music_clock());
        h.wait(0.5);
        assert!(title_at(&h, 0.5 + FRAME_DT), "{:?}", h.music_clock());
    }

    /// During a fade the clock is still the old track's; the new track's
    /// starts when the fade ends (0.5 s, `audio.ron`).
    #[test]
    fn the_clock_follows_a_switch_of_track_once_the_fade_ends() {
        let mut h = Harness::with_layout(RIGHT_HANDED);
        h.wait(0.0).wait(1.0);
        // Quick Battle plays a track from the skirmish pool, from its
        // Preparations screen on.
        h.keys("Down f");
        assert_eq!(h.top_screen(), "preparations");
        assert!(title_at(&h, 1.0 + 4.0 * FRAME_DT), "{:?}", h.music_clock());
        h.wait(1.0);
        let (cue, position) = clock(&h).unwrap();
        let pool = &h.game().ctx().game.content.audio.pools["skirmish"];
        assert!(pool.iter().any(|c| c == cue), "{cue}");
        // The fade began with the `f` press, two frames before the wait.
        let expected = 1.0 + 2.0 * FRAME_DT - 0.5;
        assert!((position - expected).abs() < 0.05, "{position}");
    }
}
