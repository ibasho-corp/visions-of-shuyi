//! What Shuyi's tools (`shuyi-cli`, ticket 1117) need from this game:
//! [`Trpg`], the game's `GameTools`. xtask is the game's tool program
//! (`shuyi.ron`'s `game`): every `cargo shuyi` command that runs the game
//! (`frame-png`, `lang-status`, `run`, `scene`, the MCP server's session)
//! runs as `cargo xtask shuyi <command>`, the engine's commands with these.
//!
//! `check`, `bots` and `replay` (ticket 1193) are [`plays`]'s;
//! `autobalance` (ticket 0509) is [`balance`]'s.
//!
//! The session (ticket 1181) is the game started as `frame-png` starts it,
//! its scene [`scene`]'s (a battle's map, or the world map, a town's shop
//! or Camp, 1202) and its picture `frame-png`'s. A session
//! record (`run --session`, ticket 1210) plays from the game's real start
//! instead, the one its debug build recorded from.
//!
//! `frame-png` starts the game in the test Harness with the game's own
//! options: the layout picked before, the Playdate's screen (ADR-0074),
//! the map alone, the prompt start, the tips and a light for every battle.

use std::path::Path;

use shuyi_assets::Formats;
use shuyi_assets::pack::Bake;
use shuyi_assets::target::GraphicsTier;
use shuyi_cli::frame_png::one_bit_picture;
use shuyi_cli::prelude::{
    AutobalanceInput, AutobalancePlan, GameArg, GameBake, GameLang, GameOption, GameTools,
    Headless, Image, Importers, OneBitSkin, Painter, PlaytestInput, PlaytestPlan, Record,
    ReplayRun, Script, Session, Shot,
};
use shuyi_platform::prelude::ContentError;
use shuyi_platform::prelude::test::{SessionRecord, Stamps, Tries};
use shuyi_platform::prelude::text::FontAtlasDef;
use shuyi_platform::{Frame, Show};
use trpg_content::bundle::{Bundle, Layer};
use trpg_content::font::ATLAS_1BIT_PATH;
use trpg_content::palette::PaletteDef;
use trpg_core::LeadGender;
use trpg_ui::harness::{self, Core, Harness};
use trpg_ui::input::fit::{Controls, GameControls};
use trpg_ui::input::{Device, LEFT_HANDED, Layout, PadKind, RIGHT_HANDED};
use trpg_ui::onebit::{self, FRAME_BYTES};
use trpg_ui::platform::playdate_facts;
use trpg_ui::screen::{Ctx, Shuyi, ShuyiCtx};
use trpg_ui::start::Startup;
use trpg_ui::{Cell, ConsoleSizes, ConsoleSpec, FileDrops, GlyphBuffer, Palette, Rect, UiColor};

/// The target the game's Playdate build is for, its one target in one bit
/// (`shuyi.ron`'s `targets`).
const PLAYDATE: &str = "playdate";

/// The loading card's title, as the binary's window has it (`shuyi.ron`'s
/// `app`).
const TITLE: &str = "Visions of Shuyi";

/// The game's `frame-png` options.
const OPTIONS: [GameOption; 10] = [
    GameOption::new("--layout", "the key layout picked before (default right)")
        .with_value(Some("right|left")),
    GameOption::new(
        "--playdate",
        "the Playdate's screen: a 50×15 console in the Playdate's\n\
               palette, drawn black and white by the one-bit renderer,\n\
               with the one-bit pictures the Playdate's build makes (1040);\n\
               no keyboard and the Playdate's buttons, as on the device\n\
               (steer it with --pad)",
    ),
    GameOption::new(
        "--map",
        "the battle's map alone over the whole screen, painted by\n\
               the game's map skin (with --playdate the Playdate's), with\n\
               no windows over it",
    ),
    GameOption::new(
        "--prompt",
        "start as the game does (the title waits for a key or button)",
    ),
    GameOption::new(
        "--tips",
        "show the guide's tips and lessons, as the game does",
    ),
    GameOption::new(
        "--light",
        "fight every battle in this light of assets/data/lighting.ron,\n\
               whatever its map and its battle file say",
    )
    .with_value(Some("NAME")),
    GameOption::new(
        "--battle",
        "open straight on this battle of assets/battles/ at its start,\n\
               fought by its own characters, with no chapter around it\n\
               (`cargo shuyi bench`'s scenarios, 1244)",
    )
    .with_value(Some("ID")),
    GameOption::new(
        "--scene",
        "open straight on this dialogue scene, as the game's own\n\
               --scene does (the default lead, male)",
    )
    .with_value(Some("ID")),
    GameOption::new(
        "--story-preview",
        "open the writer's script preview (story-preview, 0764) on the\n\
               .dlg files of this folder",
    )
    .with_value(Some("FOLDER")),
    GameOption::new(
        "--graphics",
        "show this graphics tier in place of the target's (ADR-0131):\n\
               a lesser target's stills on the PC's screen",
    )
    .with_value(Some("full|reduced|minimal")),
];

/// What `frame-png --help` adds about the game's pictures.
const NOTES: &str = "\
The picture is 1280×720 times the scale (2 by default), or 400×240 times
it with --playdate (1 by default).

With the private-assets feature the picture shows the bought art: commit
it only as a screenshot of the game (CLAUDE.md, Bought art).";

/// What the summary warns about a picture built with the bought art.
const BOUGHT_ART: &str = "built with private-assets: the picture shows bought art; commit it \
                          only as a screenshot of the game (CLAUDE.md, Bought art)";

/// What a picture shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shows {
    /// The game's screen.
    Screen,
    /// The battle's map alone, over the whole screen (`--map`).
    MapAlone,
}

/// The game's options as given.
#[derive(Debug, Clone, PartialEq)]
struct Start {
    /// The layout picked before.
    layout: Layout,
    /// The Playdate's console, palette and one-bit renderer.
    playdate: bool,
    /// What the picture shows.
    shows: Shows,
    /// Start as the game does: the title waits for a key or button.
    prompt: bool,
    /// The light every battle is fought in, instead of its own.
    light: Option<String>,
    /// Show the guide's one-time tips and checklist lessons, as `app`
    /// does.
    tips: bool,
    /// Where the game opens: the title, a battle or a scene.
    opens: Opens,
    /// The graphics tier shown in place of the target's (`--graphics`).
    graphics: Option<GraphicsTier>,
}

/// Where the game opens.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Opens {
    /// At the title, as players start it.
    Title,
    /// On a battle at its start (`--battle`).
    Battle(String),
    /// On a dialogue scene (`--scene`).
    Scene(String),
    /// The writer's script preview on a folder's scripts (`--story-preview`).
    Preview(String),
}

impl Start {
    /// The start `options` ask for.
    fn of(options: &[GameArg]) -> Result<Self, String> {
        let mut start = Self {
            layout: RIGHT_HANDED,
            playdate: false,
            shows: Shows::Screen,
            prompt: false,
            light: None,
            tips: false,
            opens: Opens::Title,
            graphics: None,
        };
        for option in options {
            let value = option.value.clone().unwrap_or_default();
            match option.flag.as_str() {
                "--layout" => {
                    start.layout = match value.as_str() {
                        "right" => RIGHT_HANDED,
                        "left" => LEFT_HANDED,
                        other => return Err(format!("--layout: right or left, not {other}")),
                    };
                }
                "--playdate" => start.playdate = true,
                "--map" => start.shows = Shows::MapAlone,
                "--prompt" => start.prompt = true,
                "--tips" => start.tips = true,
                "--light" => start.light = Some(value),
                "--graphics" => {
                    let tier = GraphicsTier::from_name(&value).ok_or_else(|| {
                        format!("--graphics: full, reduced or minimal, not {value}")
                    })?;
                    start.graphics = Some(tier);
                }
                "--battle" | "--scene" | "--story-preview" if start.opens != Opens::Title => {
                    return Err("--battle, --scene and --story-preview: one of them, once".into());
                }
                "--battle" => start.opens = Opens::Battle(value),
                "--scene" => start.opens = Opens::Scene(value),
                "--story-preview" => start.opens = Opens::Preview(value),
                other => return Err(format!("unknown option: {other}")),
            }
        }
        if start.prompt && start.opens != Opens::Title {
            return Err(
                "--prompt: only at the title, not with --battle, --scene or --story-preview".into(),
            );
        }
        Ok(start)
    }
}

/// This game's tools.
#[derive(Debug, Clone, Copy, Default)]
pub struct Trpg;

impl GameTools for Trpg {
    fn frame_options(&self) -> &[GameOption] {
        &OPTIONS
    }

    fn frame_notes(&self) -> &'static str {
        NOTES
    }

    fn frame(
        &self,
        options: &[GameArg],
        script: &Script,
        scale: Option<u32>,
    ) -> Result<Shot, String> {
        frame(&Start::of(options)?, script, scale)
    }

    fn session(&self, options: &[GameArg]) -> Result<Box<dyn Session>, String> {
        let start = Start::of(options)?;
        Ok(Box::new(session(harness(&start)?.into_core(), start)))
    }

    /// `compare` (ticket 1447): [`session`](Self::session) with `file`'s
    /// text changed by `edit`, laid over the game's files as a layer of
    /// its own ([`edited_bundle`]). The game's bundle is the process's and
    /// `compare` starts two sessions, so each reads its own bundle
    /// ([`trpg_content::bundle::reading`]): the start, which loads every
    /// file, and each picture, which reads the font and the images.
    fn session_edited(
        &self,
        options: &[GameArg],
        file: &str,
        edit: &dyn Fn(&str) -> Result<String, String>,
    ) -> Result<Box<dyn Session>, String> {
        let start = Start::of(options)?;
        let bundle = edited_bundle(file, edit)?;
        let h = trpg_content::bundle::reading(bundle, || harness(&start))?.into_core();
        Ok(Box::new(session_reading(h, start, Some(bundle))))
    }

    /// `bench` on the Playdate: [`session`](Self::session) on its console
    /// and buttons (`--playdate`), each frame presented drawn in one bit
    /// as the Playdate's build draws it, with its pictures (ticket 1244).
    fn session_on(&self, target: &str, options: &[GameArg]) -> Result<Box<dyn Session>, String> {
        if target != PLAYDATE {
            return Err(format!("{target}: the game's one-bit target is {PLAYDATE}"));
        }
        let mut start = Start::of(options)?;
        start.playdate = true;
        let mut h = harness(&start)?.into_core();
        // Built once for the session, as the device's are: a session runs
        // once in a tool program.
        let atlas = Box::leak(Box::new(h.game().ctx().game.content.font.clone()));
        let bits = trpg_content::bundle::lent_bytes(ATLAS_1BIT_PATH).unwrap_or_default();
        let font = onebit::Font::new(atlas, bits)?;
        let pictures = crate::playdate_images::Pictures::of_the_bundle()?;
        let shades = onebit::playdate_map()?;
        let mut frame = Box::new([0; FRAME_BYTES]);
        h.set_present_hook(Some(Box::new(move |presented: &Frame<'_>| {
            if let Show::Game { buffer, .. } = presented.show {
                onebit::render(buffer, &font, &pictures, &shades, &mut frame);
            }
        })));
        Ok(Box::new(session(h, start)))
    }

    /// `record` played from the game's real start, the one its debug build
    /// recorded from (ticket 1210), with the session's scene and picture.
    fn session_from(
        &self,
        record: &SessionRecord,
        stamps: Stamps,
    ) -> Result<Box<dyn Session>, String> {
        let real = trpg_ui::start::start(TITLE, Ok(Startup::Title));
        let h = Core::from_session(real, record, stamps).map_err(|e| e.to_string())?;
        Ok(Box::new(session(h, Start::of(&[])?)))
    }

    fn lang(&self) -> Result<GameLang, String> {
        let content = trpg_content::load_embedded().map_err(|e| e.to_string())?;
        Ok(GameLang::new(
            (**content.lang).clone(),
            trpg_content::lang::VARIANTS
                .iter()
                .map(|&variant| variant.to_owned())
                .collect(),
        ))
    }

    fn check(&self) -> Result<Vec<ContentError>, String> {
        Ok(plays::check())
    }

    fn replay(&self, record: &Record) -> Result<ReplayRun, String> {
        plays::replay(record)
    }

    /// The battles, by id: what `autobalance --stage` takes.
    fn playtest_stages(&self) -> Vec<String> {
        balance::stages()
    }

    /// The bot run ([`plays::plan`]) on `stage`, else the story's first
    /// battle; no checks, since a battle's are the game's own `cargo xtask
    /// playtest`. The options are about the look, which the bots never see
    /// (ADR-0038 §5): checked, and the same battle played whatever they say.
    fn playtest_plan(
        &self,
        stage: Option<&str>,
        input: &PlaytestInput,
    ) -> Result<PlaytestPlan, String> {
        Start::of(&input.start)?;
        plays::plan(stage)
    }

    /// 0506's playtest: 100 tries from seed 1, each stopped at turn 60.
    fn playtest_defaults(&self) -> Tries {
        Tries::new(100).with_seed(1).with_turns(60)
    }

    fn autobalance_plan(
        &self,
        stage: Option<&str>,
        input: &AutobalanceInput,
    ) -> Result<AutobalancePlan, String> {
        balance::plan(&crate::repo_root(), stage, input)
    }

    /// The engine's kinds and the game's content files' ([`importers`],
    /// ticket 1497): what `import` reads a file as and `patch` checks it
    /// with.
    fn importers(&self) -> Importers {
        importers::importers()
    }

    /// The keymap file's buttons and every screen's actions.
    fn controls(&self) -> Option<Result<Box<dyn Controls>, String>> {
        let content = trpg_content::load_embedded().map_err(|e| e.to_string());
        Some(content.map(|content| {
            let keymap = content.keymap;
            let game = trpg_ui::screens::actions::every_screen()
                .into_iter()
                .fold(GameControls::new(keymap), GameControls::with);
            Box::new(game) as Box<dyn Controls>
        }))
    }

    /// The atlas the game loads, which `check` checks its text against.
    fn font_atlas(&self) -> Option<Result<FontAtlasDef, String>> {
        Some(trpg_content::font::load().map_err(|errors| shown(&errors)))
    }

    /// The Playdate is the one one-bit target (`shuyi.ron`).
    fn one_bit(&self, _target: &str) -> Option<Result<OneBitSkin, String>> {
        Some(playdate_palette_def().and_then(one_bit::skin))
    }

    /// The pack a release export of the desktops and the web ships beside
    /// the program (ADR-0120): every file of `assets/` with the content
    /// laid over it (the demo's table in the demo edition), each as its own
    /// bytes, stamped with the game's version. The Playdate bakes its own
    /// files (`cargo xtask playdate`, ADR-0070).
    fn bake(&self, target: Option<&str>) -> Result<GameBake, String> {
        if target == Some(PLAYDATE) {
            return Err(format!(
                "{PLAYDATE}: its files are baked by `cargo xtask playdate` (ADR-0070)"
            ));
        }
        Ok(pack_bake())
    }
}

/// What [`Trpg::bake`] bakes for the desktops and the web. It lays no
/// folder first (`Bake::first`, engine ADR-0128 §3): the start's load
/// reads and checks every folder before the title, and on the web the
/// page has the whole pack about 2.5 s before the `.wasm` it fetches beside
/// it (ticket 1298), so a folder laid first would start nothing sooner.
pub fn pack_bake() -> GameBake {
    GameBake::new(
        Bake::new(trpg_content::bundle::PACK_STAMP),
        trpg_content::bundle::Bundle::new(trpg_content::bundle::pack_layers()),
        Formats::new(),
    )
}

/// Plays `script` in a Harness started as `start` says and paints the
/// frame.
fn frame(start: &Start, script: &Script, scale: Option<u32>) -> Result<Shot, String> {
    let mut h = harness(start)?;
    script.play(&mut h);
    let mut shot = Shot::new(picture(start, &h, scale)?, h.top_screen());
    shot.warning = cfg!(feature = "private-assets").then(|| BOUGHT_ART.to_owned());
    Ok(shot)
}

/// The session (`cargo shuyi run`, `scene`, the MCP server's; ticket
/// 1181) of `h`: its scene [`scene::scene`]'s (a battle's map, the world
/// map, a town's shop or Camp) and its picture `frame`'s, as `start`
/// paints it.
fn session(h: Core, start: Start) -> Headless<Shuyi> {
    session_reading(h, start, None)
}

/// [`session`], its pictures painted from `bundle`'s files when given.
fn session_reading(h: Core, start: Start, bundle: Option<&'static Bundle>) -> Headless<Shuyi> {
    Headless::new(h)
        .with_scene(scene::scene)
        .with_picture(move |h, scale| match bundle {
            Some(bundle) => trpg_content::bundle::reading(bundle, || picture(&start, h, scale)),
            None => picture(&start, h, scale),
        })
}

/// The game's files with the one at `file` (its path in them,
/// `data/classes.ron`) changed by `edit`: the text the game reads there
/// (the content's over `assets/`'s), edited, in a layer of its own,
/// `compare`, over the layer it came from's group (the story's, or the
/// test files'). Leaked: `compare` makes two in a tool program.
///
/// # Errors
///
/// Naming `file`: it isn't there, it isn't text, or `edit`'s error.
fn edited_bundle(
    file: &str,
    edit: &dyn Fn(&str) -> Result<String, String>,
) -> Result<&'static Bundle, String> {
    let game = trpg_content::bundle::install();
    let bytes = game
        .bytes(file)
        .ok_or_else(|| format!("{file}: no such file in the game's files"))?;
    let text = std::str::from_utf8(&bytes).map_err(|_| format!("{file}: not a text file"))?;
    let edited = edit(text).map_err(|e| format!("{file}: {e}"))?;
    let files = std::collections::BTreeMap::from([(file.to_owned(), edited.into_bytes())]);
    let mut layer = Layer::owned("compare".to_owned(), files).map_err(|e| e.to_string())?;
    // A test file stays one, so the data tables that add the test files'
    // entries still find the story's part apart from theirs.
    if game.layer_of(file).is_some_and(|from| from.test) {
        layer = layer.test();
    }
    let mut layers = game.layers().to_vec();
    // First of its group: `Bundle::new` keeps each group's order.
    layers.insert(0, layer);
    Ok(Box::leak(Box::new(Bundle::new(layers))))
}

/// The `.dlg` files of `folder`, as the preview reads them: a layer named
/// as the program names its folder.
fn dlg_folder(folder: &Path) -> Result<shuyi_assets::bundle::Layer, String> {
    let read = |e: std::io::Error| format!("--story-preview: can't read {}: {e}", folder.display());
    let mut files = std::collections::BTreeMap::new();
    for entry in std::fs::read_dir(folder).map_err(read)? {
        let path = entry.map_err(read)?.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.ends_with(trpg_content::dialogue::DIALOGUE_EXTENSION) {
            files.insert(name.to_owned(), std::fs::read(&path).map_err(read)?);
        }
    }
    shuyi_assets::bundle::Layer::owned("dialogue".to_owned(), files).map_err(|e| format!("{e:?}"))
}

/// A Harness started as `start` says.
fn harness(start: &Start) -> Result<Harness, String> {
    let playdate = start
        .playdate
        .then(|| Ok::<_, String>((playdate_palette()?, playdate_facts()?)))
        .transpose()?;
    // An unknown `--light`, found by `setup`.
    let mut unknown_light = None;
    let setup = |ctx: &mut Ctx| {
        // The light goes in before any start: a battle takes its look as
        // it opens (`--battle`, ticket 0260).
        if let Some(light) = &start.light {
            unknown_light = light_every_battle(&mut ctx.game.content, light).err();
        }
        if let Some((palette, facts)) = playdate {
            // As `crates/playdate/src/start.rs` starts the game.
            ctx.console = ConsoleSpec::PLAYDATE;
            ctx.palette = palette;
            ctx.platform = facts;
            ctx.device = Device::Pad(PadKind::Playdate);
            ctx.use_playdate_buttons();
            ctx.use_playdate_skins();
        }
    };
    let h = match &start.opens {
        Opens::Title if start.prompt => Harness::at_prompt_with_layout_and(start.layout, setup),
        Opens::Title => Harness::with_layout_and(start.layout, setup),
        Opens::Battle(id) => Harness::with_layout_starting(start.layout, setup, |ctx| {
            trpg_ui::game::start_on_battle(ctx, id)
        })?,
        Opens::Scene(id) => Harness::with_layout_starting(start.layout, setup, |ctx| {
            trpg_ui::game::start_on_scene(ctx, id, LeadGender::Male)
        })?,
        Opens::Preview(folder) => {
            let folder = dlg_folder(Path::new(folder))?;
            // As the program on the desktop and the web: a `.dlg` file
            // dropped (`--drop`) joins the folder (ticket 0767).
            let setup = |ctx: &mut Ctx| {
                ctx.platform = ctx.platform.clone().with_file_drops(FileDrops::Heard);
                setup(ctx);
            };
            Harness::with_layout_starting(start.layout, setup, |ctx| {
                trpg_ui::story_preview::game(ctx, folder)
            })?
            .hearing(trpg_ui::story_preview::hear)
        }
    };
    // The game as players get it: New Game starts the story.
    let mut h = h.with_shipped_story();
    if start.playdate {
        // `--pad` presses the Playdate's buttons, and text names them.
        h.use_pad(PadKind::Playdate);
    }
    // And as `app` shows it: with the idle motion on, and the keys in
    // hints as key caps.
    h.ctx_mut().idle_motion = trpg_ui::screen::IdleMotion::On;
    // A lesser target's stills, previewed (`--graphics`, ADR-0131).
    if let Some(tier) = start.graphics {
        let ctx = h.ctx_mut();
        ctx.platform = ctx.platform.clone().with_graphics(tier);
    }
    h.with_key_caps();
    if start.tips {
        h.with_tips().with_lessons();
    }
    match unknown_light {
        Some(e) => Err(e),
        None => Ok(h),
    }
}

/// Has every battle of `content` fought in the light `light` (`--light`).
///
/// # Errors
///
/// When `light` is none of the lights.
fn light_every_battle(content: &mut trpg_content::Content, light: &str) -> Result<(), String> {
    if content.lighting.get(light).is_none() {
        let known = content.lighting.names();
        return Err(format!(
            "--light: no light \"{light}\"; the lights are {known}"
        ));
    }
    let battles: Vec<String> = content.battles.keys().cloned().collect();
    content
        .battle_lights
        .extend(battles.into_iter().map(|id| (id, light.to_owned())));
    Ok(())
}

/// `h`'s frame painted as `start` says.
fn picture(start: &Start, h: &Core, scale: Option<u32>) -> Result<Image, String> {
    let ctx = h.game().ctx();
    let map;
    let buffer = if start.shows == Shows::MapAlone {
        map = map_alone(h)?;
        &map
    } else {
        h.game().buffer()
    };
    if start.playdate {
        let bits = trpg_content::bundle::bytes(ATLAS_1BIT_PATH).unwrap_or_default();
        let font = onebit::Font::new(&ctx.game.content.font, &bits)?;
        let mut frame = Box::new([0; FRAME_BYTES]);
        // The pictures the Playdate's build makes (ticket 1040).
        let pictures = crate::playdate_images::Pictures::of_the_bundle()?;
        let shades = onebit::playdate_map()?;
        onebit::render(buffer, &font, &pictures, &shades, &mut frame);
        Ok(one_bit_picture(&frame, scale.unwrap_or(1)))
    } else {
        painted(ctx, buffer, scale.unwrap_or(2))
    }
}

/// `buffer` painted with the game's font and images, each console pixel
/// `scale` × `scale`.
fn painted(ctx: &Ctx, buffer: &GlyphBuffer, scale: u32) -> Result<Image, String> {
    let painter = Painter::new(
        ctx.game.content.font.clone(),
        &trpg_content::bundle::bytes(trpg_content::font::ATLAS_PNG_PATH).unwrap_or_default(),
        &ctx.game.content.images,
        trpg_content::bundle::bytes,
        ctx.palette.get(UiColor::Black),
    )?;
    Ok(painter.render(buffer, scale))
}

/// The battle on `h`'s screen, its map alone over the whole console as the
/// game's map skin paints it, the view centred on the cursor (`--map`).
fn map_alone(h: &Core) -> Result<GlyphBuffer, String> {
    let ctx = h.game().ctx();
    let console = ctx.console;
    let screen = Rect::new(0, 0, i32::from(console.cols), i32::from(console.rows));
    let scene = harness::map_scene_in(h, screen)
        .ok_or_else(|| format!("--map: no battle on screen ({})", h.top_screen()))?;
    let blank = Cell::new(
        ' ',
        ctx.palette.get(UiColor::Text),
        ctx.palette.get(UiColor::Black),
    );
    let mut buf = GlyphBuffer::with_spec(console, blank);
    ctx.game.map_skin.paint(ctx, &scene, screen, &mut buf);
    Ok(buf)
}

/// The Playdate's palette (ADR-0074), over the default theme's names.
fn playdate_palette() -> Result<Palette, String> {
    let def = playdate_palette_def()?;
    Palette::new::<UiColor>(&def)
        .map_err(|missing| format!("the Playdate palette lacks {missing:?}"))
}

/// The Playdate's palette file, as loaded.
fn playdate_palette_def() -> Result<PaletteDef, String> {
    let base = trpg_content::palette::load().map_err(|errors| shown(&errors))?;
    trpg_content::playdate_palette::load_playdate(&base).map_err(|errors| shown(&errors))
}

/// `errors` on one line.
fn shown(errors: &[trpg_content::ContentError]) -> String {
    let errors: Vec<String> = errors.iter().map(ToString::to_string).collect();
    errors.join("; ")
}

pub mod balance;
mod importers;
mod one_bit;
mod plays;
mod scene;

#[cfg(test)]
mod tests;
