//! The player's settings (ticket 0805): Shuyi Engine's
//! (`shuyi_ui::settings`, ticket 1109: text speed, fullscreen, the color
//! theme, the volumes and the layout picked) and this game's own
//! ([`ShuyiSettings`]: animation and enemy-phase speeds, combat
//! animations, auto-end, the cursor style, the map's look and zoom, and
//! whether the dialogue log's cursor plays voices). The language picked
//! is the engine's too (`Settings::language`, ticket 0825).
//! Saved as one RON record under [`SETTINGS_KEY`], whose form this game
//! keeps (ADR-0050); [`Ctx`] loads them with its storage and saves them on
//! every change ([`Ctx::change_settings`]). Key bindings are saved apart
//! (ADR-0031). Each player profile has its own (ADR-0069).
//!
//! [`Ctx`]: crate::screen::Ctx
//! [`Ctx::change_settings`]: shuyi_ui::Ctx::change_settings

use crate::prelude::*;
use serde::{Deserialize, Serialize};

use crate::audio::groups::{MUSIC, SFX, VOICE};
use crate::input::Layout;
use trpg_content::Theme;

use crate::console::ScaleMode;
use crate::map_view::CursorStyle;

pub use shuyi_ui::settings::{
    Background, GameSettings, MAX_VOLUME, SETTINGS_KEY, TextSpeed, Volumes,
};
use shuyi_ui::settings::{language_from_text, language_to_text, old_volume};

/// This game's settings: the engine's, with this game's
/// ([`Settings::game`](shuyi_ui::settings::Settings::game)).
pub type Settings = shuyi_ui::settings::Settings<ShuyiSettings>;

/// The saved format's version: 2 since the voices (ticket 0826), 3 since
/// the volumes are each sound group's (engine #318). A version 1 save
/// loads with the voices' defaults, and the volumes of a version 1 or 2
/// save keep their numbers: a volume is that percent of full (ticket 0882,
/// `volume_curve: Linear` in the audio manifest), as it was when they were
/// written. 4 since the language picked (ticket 0825): a save from before
/// it has none, so it shows English until the player picks one. 5 since
/// the map's zooms are 2× and 4× (ticket 1522): an older save's zoom is
/// the step the player picked, 1 (zoomed out) or 2 (in), read as 2× or 4×
/// ([`MapZoom::from_step`]).
pub const SETTINGS_VERSION: u32 = 5;

/// The versions [`Settings::from_ron`] reads: each one's missing fields take
/// their defaults.
pub(crate) const READ_VERSIONS: [u32; 5] = [1, 2, 3, 4, SETTINGS_VERSION];

/// The volume every group had by default in a version 1 or 2 save: such a
/// save always wrote its volumes, so one at this is the default the player
/// never changed, and is read as the group's default today.
const OLD_DEFAULT_VOLUME: u8 = 80;

/// How much faster animations play at [`AnimSpeed::Fast`]. *Tunable.*
pub const FAST_ANIM: f32 = 2.0;

/// How fast a battle's animations play while Confirm is held
/// (`docs/design/controls.md`): instead of the settings' speed, not on top
/// of it.
pub const HELD_SPEED: f32 = 4.0;

/// How much faster the Enemy and Other phases play at
/// [`EnemyPhaseSpeed::Fast`], on top of the animation speed. *Tunable.*
pub const FAST_ENEMY_PHASE: f32 = 2.0;

/// How fast battle animations play: a fight's playback and the EXP bar,
/// and under a sprite skin a unit's walk (`docs/design/options.md`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnimSpeed {
    /// The speed the game always had.
    #[default]
    Normal,
    /// [`FAST_ANIM`] times as fast.
    Fast,
}

impl AnimSpeed {
    /// Every speed, slowest first.
    pub const ALL: [Self; 2] = [Self::Normal, Self::Fast];

    /// The multiplier on animation time.
    pub const fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Fast => FAST_ANIM,
        }
    }

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Normal => "options.value.normal",
            Self::Fast => "options.value.fast",
        }
    }
}

/// How fast the Enemy and Other phases play.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnemyPhaseSpeed {
    /// The speed the game always had.
    #[default]
    Normal,
    /// [`FAST_ENEMY_PHASE`] times as fast.
    Fast,
}

impl EnemyPhaseSpeed {
    /// Every speed, slowest first.
    pub const ALL: [Self; 2] = [Self::Normal, Self::Fast];

    /// The multiplier on animation time in the AI's phases.
    pub const fn factor(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Fast => FAST_ENEMY_PHASE,
        }
    }

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Normal => "options.value.normal",
            Self::Fast => "options.value.fast",
        }
    }
}

/// How the battle map looks (ticket 0824, ADR-0038): the bought pictures,
/// or the glyphs the public repository shows. Terrain and units switch
/// together.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapLook {
    /// The bought tiles and unit sprites (a build without them has only
    /// glyphs).
    #[default]
    Pictures,
    /// Letters for units, symbols for terrain.
    Glyphs,
}

impl MapLook {
    /// Every look, the default first.
    pub const ALL: [Self; 2] = [Self::Pictures, Self::Glyphs];

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pictures => "options.map_look.pictures",
            Self::Glyphs => "options.map_look.glyphs",
        }
    }
}

/// How the windows look (ticket 1380, `docs/design/look-and-feel.md`,
/// *Windows (the picture look)*): framed with the bought UI kit's
/// pictures, or the box-drawn lines. A build without the pictures draws
/// the lines whatever it says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowLook {
    /// The UI kit's frames.
    #[default]
    Pictures,
    /// Box-drawing lines.
    Glyphs,
}

impl WindowLook {
    /// Every look, the default first.
    pub const ALL: [Self; 2] = [Self::Pictures, Self::Glyphs];

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pictures => "options.window_look.pictures",
            Self::Glyphs => "options.window_look.glyphs",
        }
    }

    /// The look a player starts on who never set it: pictures when the
    /// map look is pictures, glyphs when the map's is glyphs (1379's
    /// starting rule).
    pub const fn starting(map: MapLook) -> Self {
        match map {
            MapLook::Pictures => Self::Pictures,
            MapLook::Glyphs => Self::Glyphs,
        }
    }
}

/// How big the battle map's pictures are drawn (tickets 0439 and 1522,
/// `docs/design/look-and-feel.md`, *Zoom*). The Zoom map key in battle
/// flips it. Only a skin that paints the whole map from pictures zooms.
/// Both are even, so on the 1280 × 720 console (ticket 0267) a pixel of
/// the art is a whole number of screen pixels at 720p, 1080p and 4K.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapZoom {
    /// Twice the art's size: a 32-pixel tile, to see more of the map.
    X2,
    /// Four times: a 64-pixel tile, about 16 × 10 tiles in the map view.
    /// What a new player starts at (Nick, 2026-12-15, ticket 0267).
    #[default]
    X4,
}

impl MapZoom {
    /// Every zoom, smallest first.
    pub const ALL: [Self; 2] = [Self::X2, Self::X4];

    /// Console pixels per pixel of the art.
    pub const fn factor(self) -> i32 {
        match self {
            Self::X2 => 2,
            Self::X4 => 4,
        }
    }

    /// The zoom drawing `factor` console pixels per pixel of the art, if
    /// there is one.
    pub fn from_factor(factor: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|zoom| zoom.factor() == factor)
    }

    /// The zoom of a settings file from before version 5, which saved the
    /// step the player picked as the old zoom's factor: 1 (zoomed out) is
    /// 2×, 2 (zoomed in) is 4×, anything else none.
    pub fn from_step(step: i32) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|zoom| zoom.factor() == step.saturating_mul(2))
    }

    /// The other zoom.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::X2 => Self::X4,
            Self::X4 => Self::X2,
        }
    }

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::X2 => "options.map_zoom.x2",
            Self::X4 => "options.map_zoom.x4",
        }
    }
}

/// How a selected unit's move and attack ranges show (ticket 0923,
/// `docs/design/look-and-feel.md`, *Range tiles*): Nick's pick, the
/// slab, by default, the three others he wanted as options, and today's
/// still tints.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RangeStyle {
    /// Spreading out from the unit, one outline, a glint band, the whole
    /// range a raised slab (the default).
    #[default]
    Slab,
    /// Spreading, one outline, a slow shimmer.
    Shimmer,
    /// Spreading, one outline, a glint band.
    Glint,
    /// Spreading, one outline, a glint band, each tile raised.
    RaisedTiles,
    /// Still tints, as before ticket 0923.
    Still,
}

/// How a dark dungeon floor hints at the enemies the party can't see
/// (ticket 1278, `docs/design/options.md`, *Unseen enemies*): eyes by
/// default, or a red glow; never both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnseenEnemies {
    /// Pairs of eyes blinking in the dark roughly where they are.
    #[default]
    Eyes,
    /// The edge of the party's light glowing red on their side.
    RedGlow,
}

impl UnseenEnemies {
    /// Both, the default first.
    pub const ALL: [Self; 2] = [Self::Eyes, Self::RedGlow];

    /// The key of the name the Options screen shows.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Eyes => "options.unseen_enemies.eyes",
            Self::RedGlow => "options.unseen_enemies.red_glow",
        }
    }
}

/// Whose own element shows on the battle map (ticket 1537,
/// `docs/design/look-and-feel.md`, *A character's own element*): its mark
/// in the unit's tile's bottom-left corner. A new game starts on enemies
/// only; the Characters' elements key cycles it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwnElements {
    /// No unit's.
    Off,
    /// The units hostile to the player's army.
    #[default]
    Enemies,
    /// Every unit's.
    All,
}

impl OwnElements {
    /// Every value, in the order the key cycles them.
    pub const ALL: [Self; 3] = [Self::Off, Self::Enemies, Self::All];

    /// The value after this one: off, enemies only, all units, off.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Enemies,
            Self::Enemies => Self::All,
            Self::All => Self::Off,
        }
    }

    /// Whether a unit of `faction` has its own element shown: an enemy
    /// is any side hostile to the player's army (*the agent's starting
    /// rule*: a beast's too).
    pub fn shows(self, faction: trpg_core::Faction) -> bool {
        match self {
            Self::Off => false,
            Self::Enemies => faction.is_hostile_to(trpg_core::Faction::Player),
            Self::All => true,
        }
    }

    /// The key of the name the Options screen shows.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Off => "options.own_elements.off",
            Self::Enemies => "options.own_elements.enemies",
            Self::All => "options.own_elements.all",
        }
    }
}

impl RangeStyle {
    /// Every look, the default first.
    pub const ALL: [Self; 5] = [
        Self::Slab,
        Self::Shimmer,
        Self::Glint,
        Self::RaisedTiles,
        Self::Still,
    ];

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Slab => "options.range_style.slab",
            Self::Shimmer => "options.range_style.shimmer",
            Self::Glint => "options.range_style.glint",
            Self::RaisedTiles => "options.range_style.raised_tiles",
            Self::Still => "options.range_style.still",
        }
    }

    /// How the map skins show the ranges.
    pub const fn show(self) -> shuyi_ui::grid::ranges::RangeShow {
        use shuyi_ui::grid::ranges::{RangeShow, Relief, Wave};
        let moving = RangeShow::TINT.spreading().outlined();
        match self {
            Self::Slab => moving.with_wave(Wave::Glint).with_relief(Relief::Slab),
            Self::Shimmer => moving.with_wave(Wave::Shimmer),
            Self::Glint => moving.with_wave(Wave::Glint),
            Self::RaisedTiles => moving.with_wave(Wave::Glint).with_relief(Relief::Tiles),
            Self::Still => RangeShow::TINT,
        }
    }
}

/// How the threat arrows are drawn (ticket 0908, `docs/design/look-and-feel.md`,
/// *Threat arrows*): Nick's pick, arcs, by default, and the two others
/// he wanted as options.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThreatArrows {
    /// Arcs bowing up over what lies between (the default).
    #[default]
    Arcs,
    /// Arcs, and a frame on the threatened tile.
    ArcsAndTile,
    /// Straight arrows, as before ticket 0908.
    Straight,
}

impl ThreatArrows {
    /// Every look, the default first.
    pub const ALL: [Self; 3] = [Self::Arcs, Self::ArcsAndTile, Self::Straight];

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Arcs => "options.threat_arrows.arcs",
            Self::ArcsAndTile => "options.threat_arrows.arcs_and_tile",
            Self::Straight => "options.threat_arrows.straight",
        }
    }

    /// How the map skins draw them.
    pub const fn shape(self) -> shuyi_ui::grid::threat::Shape {
        use shuyi_ui::grid::threat::Shape;
        match self {
            Self::Arcs => Shape::Arc,
            Self::ArcsAndTile => Shape::ArcAndFrame,
            Self::Straight => Shape::Straight,
        }
    }
}

/// How the Playdate draws the portraits (ticket 1042,
/// `docs/design/playdate.md`, *One-bit pictures*): one of the four styles
/// each portrait is converted in, in the converter's order
/// (`trpg_content::playdate_images::KINDS`). The PC ignores it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortraitStyle {
    /// Style A: dots only (Nick's pick, 0062).
    #[default]
    Dots,
    /// A+ lines: lighter dots, the art's dark lines kept.
    DotsAndLines,
    /// F+ lines: even patterns of five greys, with lines.
    Flat,
    /// G: four greys, with lines, bolder.
    Bold,
}

impl PortraitStyle {
    /// Every style, in the order of the portraits' converted styles.
    pub const ALL: [Self; 4] = [Self::Dots, Self::DotsAndLines, Self::Flat, Self::Bold];

    /// Which of a portrait's one-bit styles it draws (0 is the first).
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&s| s == self).unwrap_or(0)
    }

    /// The key of the name the Options screen shows
    /// ([`Ctx::text`](shuyi_ui::Ctx::text)).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Dots => "options.portrait_style.dots",
            Self::DotsAndLines => "options.portrait_style.dots_and_lines",
            Self::Flat => "options.portrait_style.flat",
            Self::Bold => "options.portrait_style.bold",
        }
    }
}

/// What the Options screen sets that is this game's: the battle's speeds
/// and look. The defaults are how the game behaved before it had options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShuyiSettings {
    /// How fast battle animations play.
    pub anim_speed: AnimSpeed,
    /// Whether a fight's playback is shown; off, every fight is skipped as
    /// the Cancel key skips one.
    pub combat_animations: bool,
    /// How fast the Enemy and Other phases play.
    pub enemy_phase_speed: EnemyPhaseSpeed,
    /// Auto-end: the player phase ends when its last unit has acted
    /// (`docs/design/turn-structure.md`; off by default). The Auto-end key
    /// in battle flips it too.
    pub auto_end_turn: bool,
    /// How the battle cursor is drawn (`docs/design/look-and-feel.md`).
    pub cursor_style: CursorStyle,
    /// How the battle map looks (shown only when pictures exist).
    pub map_look: MapLook,
    /// How the windows look (shown only when their pictures exist).
    pub window_look: WindowLook,
    /// How big the battle map's pictures are drawn. The Zoom map key in
    /// battle flips it too.
    pub map_zoom: MapZoom,
    /// How the threat arrows are drawn (ticket 0908).
    pub threat_arrows: ThreatArrows,
    /// How a selected unit's ranges show (ticket 0923).
    pub range_style: RangeStyle,
    /// How a dark floor hints at the enemies it hides (ticket 1278).
    pub unseen_enemies: UnseenEnemies,
    /// Whose own element the battle map shows (ticket 1537). The
    /// Characters' elements key cycles it too.
    pub own_elements: OwnElements,
    /// Where the cloud shadows over the battle map fall (ticket 1550,
    /// `docs/design/options.md`). No key flips it.
    pub cloud_shade: CloudShade,
    /// Whether the title plays its intro cinematic when left alone (ticket
    /// 0844); off, it stays on the logo and menu.
    pub intro: bool,
    /// When a town on the world map opens its shops (Nick, ticket 1007).
    pub towns: TownsOpen,
    /// Whether moving the dialogue log's cursor onto a line plays its
    /// voice (ticket 0729, `docs/design/options.md`, *Voices in the
    /// dialogue log*).
    pub log_voice: LogVoice,
    /// Whether a scene's text box moves on by itself once its voice clip
    /// (or, silent, its reading time) is over (ticket 0859,
    /// `docs/design/voices-languages-and-script.md`, *Voices*; off by
    /// default).
    pub auto_advance: AutoAdvance,
    /// How the Playdate draws the portraits (only its Options show it).
    pub portrait_style: PortraitStyle,
}

/// Whether the dialogue log's cursor plays the voice of the line it moves
/// onto (ticket 0826).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogVoice {
    /// It does (the default).
    #[default]
    OnHover,
    /// It doesn't: a line's voice plays only when its box is shown again.
    Off,
}

/// Whether a scene's text box waits for a key or moves on by itself
/// (ticket 0859).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AutoAdvance {
    /// It waits for a key (the default).
    #[default]
    Off,
    /// It moves on once its voice clip, or its reading time, is over.
    On,
}

/// Where the cloud shadows over the battle map fall (ticket 1550).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CloudShade {
    /// On the ground and the units alike (the default).
    #[default]
    OnUnits,
    /// On the ground only, under the units.
    GroundOnly,
}

/// When a town on the world map opens its shops (Nick, ticket 1007).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TownsOpen {
    /// When the army arrives there (the default).
    #[default]
    OnArrival,
    /// Only on Confirm on the town where the army is.
    OnConfirm,
}

impl Default for ShuyiSettings {
    fn default() -> Self {
        Self {
            anim_speed: AnimSpeed::default(),
            combat_animations: true,
            enemy_phase_speed: EnemyPhaseSpeed::default(),
            auto_end_turn: false,
            cursor_style: CursorStyle::default(),
            map_look: MapLook::default(),
            window_look: WindowLook::starting(MapLook::default()),
            map_zoom: MapZoom::default(),
            threat_arrows: ThreatArrows::default(),
            range_style: RangeStyle::default(),
            unseen_enemies: UnseenEnemies::default(),
            own_elements: OwnElements::default(),
            cloud_shade: CloudShade::OnUnits,
            intro: true,
            towns: TownsOpen::OnArrival,
            log_voice: LogVoice::OnHover,
            auto_advance: AutoAdvance::Off,
            portrait_style: PortraitStyle::Dots,
        }
    }
}

impl ShuyiSettings {
    /// The multiplier on a battle's animation time: the animation speed,
    /// and in the AI's phases (`ai_phase`) the enemy phase speed too.
    pub fn battle_speed(&self, ai_phase: bool) -> f32 {
        let phase = if ai_phase {
            self.enemy_phase_speed.factor()
        } else {
            1.0
        };
        self.anim_speed.factor() * phase
    }

    /// [`battle_speed`](Self::battle_speed) while Confirm is held
    /// (`held`): [`HELD_SPEED`] instead, never slower than the settings
    /// already play.
    pub fn battle_speed_held(&self, ai_phase: bool, held: bool) -> f32 {
        let speed = self.battle_speed(ai_phase);
        if held { speed.max(HELD_SPEED) } else { speed }
    }
}

/// The saved form (ADR-0050): the engine's settings and this game's in
/// one record, as it always was. A field missing from the text takes its
/// default, so an older save loads.
#[derive(Serialize, Deserialize)]
#[serde(default, rename = "Settings")]
struct SettingsFile {
    version: u32,
    text_speed: TextSpeed,
    anim_speed: AnimSpeed,
    combat_animations: bool,
    enemy_phase_speed: EnemyPhaseSpeed,
    auto_end_turn: bool,
    fullscreen: bool,
    /// [`Layout::name`].
    layout: Option<String>,
    cursor_style: CursorStyle,
    map_look: MapLook,
    /// The window look when it isn't [`WindowLook::starting`] for the map
    /// look, otherwise left out, so a save from before it (ticket 1380)
    /// starts on that rule.
    #[serde(skip_serializing_if = "Option::is_none")]
    window_look: Option<WindowLook>,
    /// [`MapZoom::factor`].
    map_zoom: i32,
    /// `Some(false)` when the intro is off, otherwise left out, so a save
    /// of the default is as it always was.
    #[serde(skip_serializing_if = "Option::is_none")]
    intro: Option<bool>,
    /// `Some(false)` when towns open only on Confirm, otherwise left out,
    /// as `intro` (ticket 1007).
    #[serde(skip_serializing_if = "Option::is_none")]
    towns_on_arrival: Option<bool>,
    theme: Theme,
    /// The volume of each sound group the player set (engine #318).
    volumes: Volumes,
    /// `Some(false)` when voices are off, otherwise left out, as `intro`
    /// (ticket 0826).
    #[serde(skip_serializing_if = "Option::is_none")]
    voices: Option<bool>,
    /// The linear volumes a version 1 or 2 save wrote: read, never written.
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    music_volume: Option<u8>,
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    sound_volume: Option<u8>,
    #[serde(skip_serializing, deserialize_with = "old_volume")]
    voice_volume: Option<u8>,
    /// `Some(false)` when the log's cursor plays no voice, otherwise left
    /// out, as `intro`.
    #[serde(skip_serializing_if = "Option::is_none")]
    log_voice: Option<bool>,
    /// `Some(true)` when text boxes move on by themselves, otherwise left
    /// out, as `intro` (ticket 0859): a save from before it loads as off.
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_advance: Option<bool>,
    /// The Playdate's portrait style when not the default, otherwise left
    /// out, as `intro` (ticket 1042).
    #[serde(skip_serializing_if = "Option::is_none")]
    portrait_style: Option<PortraitStyle>,
    /// The threat arrows' look when not the default, otherwise left out,
    /// as `intro` (ticket 0908).
    #[serde(skip_serializing_if = "Option::is_none")]
    threat_arrows: Option<ThreatArrows>,
    /// The ranges' look when not the default, otherwise left out, as
    /// `intro` (ticket 0923).
    #[serde(skip_serializing_if = "Option::is_none")]
    range_style: Option<RangeStyle>,
    /// The unseen enemies' hint when not the default, otherwise left out,
    /// as `intro` (ticket 1278): a save from before it loads as Eyes.
    #[serde(skip_serializing_if = "Option::is_none")]
    unseen_enemies: Option<UnseenEnemies>,
    /// Whose own element the map shows when not the default, otherwise
    /// left out, as `intro` (ticket 1537): a save from before it loads as
    /// enemies only.
    #[serde(skip_serializing_if = "Option::is_none")]
    own_elements: Option<OwnElements>,
    /// `Some(false)` when the cloud shadows stay off the units, otherwise
    /// left out, as `intro` (ticket 1550).
    #[serde(skip_serializing_if = "Option::is_none")]
    cloud_shade_on_units: Option<bool>,
    /// The language the player picked, as its tag
    /// ([`language_to_text`]); left out until they pick one (ticket 0825).
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
}

impl Default for SettingsFile {
    fn default() -> Self {
        file(&Settings::default())
    }
}

/// The saved form of `s`.
fn file(s: &Settings) -> SettingsFile {
    let game = &s.game;
    SettingsFile {
        version: SETTINGS_VERSION,
        text_speed: s.text_speed,
        anim_speed: game.anim_speed,
        combat_animations: game.combat_animations,
        enemy_phase_speed: game.enemy_phase_speed,
        auto_end_turn: game.auto_end_turn,
        fullscreen: s.fullscreen,
        layout: s.layout().map(|l| l.name().to_owned()),
        cursor_style: game.cursor_style,
        map_look: game.map_look,
        window_look: (game.window_look != WindowLook::starting(game.map_look))
            .then_some(game.window_look),
        map_zoom: game.map_zoom.factor(),
        intro: (!game.intro).then_some(false),
        towns_on_arrival: (game.towns == TownsOpen::OnConfirm).then_some(false),
        theme: s.theme,
        volumes: s.volumes.clone(),
        voices: (!s.voices).then_some(false),
        music_volume: None,
        sound_volume: None,
        voice_volume: None,
        log_voice: (game.log_voice == LogVoice::Off).then_some(false),
        auto_advance: (game.auto_advance == AutoAdvance::On).then_some(true),
        portrait_style: (game.portrait_style != PortraitStyle::default())
            .then_some(game.portrait_style),
        threat_arrows: (game.threat_arrows != ThreatArrows::default())
            .then_some(game.threat_arrows),
        range_style: (game.range_style != RangeStyle::default()).then_some(game.range_style),
        unseen_enemies: (game.unseen_enemies != UnseenEnemies::default())
            .then_some(game.unseen_enemies),
        own_elements: (game.own_elements != OwnElements::default()).then_some(game.own_elements),
        cloud_shade_on_units: (game.cloud_shade == CloudShade::GroundOnly).then_some(false),
        language: language_to_text(s.language.as_ref()),
    }
}

impl GameSettings for ShuyiSettings {
    type Theme = Theme;

    /// Paused and silent while the window has no focus (ticket 1246,
    /// `docs/design/options.md`, *Another window in front*).
    const BACKGROUND: Background = Background::KEEP_RUNNING.paused().muted();

    /// The frame fills the window by a fraction, drawn sharp, unless the
    /// whole scale already fills 90 % of it (ticket 1320, ADR-0138; the
    /// engine's ADR-0140). Kept equal by hand to `scale: fit` on
    /// `shuyi.ron`'s `desktop` and `web` targets until engine#3242 checks
    /// it. The Playdate shows its display 1:1 and ignores it.
    const DEFAULT_SCALE: ScaleMode = ScaleMode::Fit;

    /// The saved form (RON).
    fn to_ron(settings: &Settings) -> String {
        let config = ron::ser::PrettyConfig::new().struct_names(true);
        // Numbers, booleans, names and options always serialise.
        ron::ser::to_string_pretty(&file(settings), config).unwrap_or_default()
    }

    /// Reads the saved form. Text that can't be read, or of a version
    /// other than 1 to 5, gives `Err` with why (the caller then uses the
    /// defaults); a missing field takes its default, an unknown layout
    /// counts as none picked, a volume over [`MAX_VOLUME`] is brought
    /// down to it and an old volume keeps its number.
    // check-text: not player text (warnings for the log)
    fn from_ron(text: &str) -> Result<Settings, String> {
        let file: SettingsFile = ron::from_str(text).map_err(|e| format!("unreadable: {e}"))?;
        if !READ_VERSIONS.contains(&file.version) {
            let version = file.version;
            return Err(format!("version {version} isn't {SETTINGS_VERSION}"));
        }
        let mut s = Settings::default();
        s.text_speed = file.text_speed;
        s.fullscreen = file.fullscreen;
        s.theme = file.theme;
        for (group, volume) in file.volumes.iter() {
            s.volumes.set(group, volume);
        }
        let old = [
            (MUSIC, file.music_volume),
            (SFX, file.sound_volume),
            (VOICE, file.voice_volume),
        ];
        for (group, volume) in old {
            if let Some(volume) = volume.filter(|&v| v != OLD_DEFAULT_VOLUME) {
                s.volumes.set(group, volume);
            }
        }
        s.voices = file.voices.unwrap_or(true);
        s.language = language_from_text(file.language.as_deref());
        s.game = ShuyiSettings {
            anim_speed: file.anim_speed,
            combat_animations: file.combat_animations,
            enemy_phase_speed: file.enemy_phase_speed,
            auto_end_turn: file.auto_end_turn,
            cursor_style: file.cursor_style,
            map_look: file.map_look,
            window_look: file
                .window_look
                .unwrap_or(WindowLook::starting(file.map_look)),
            map_zoom: if file.version < 5 {
                MapZoom::from_step(file.map_zoom)
            } else {
                MapZoom::from_factor(file.map_zoom)
            }
            .unwrap_or_default(),
            intro: file.intro.unwrap_or(true),
            towns: if file.towns_on_arrival == Some(false) {
                TownsOpen::OnConfirm
            } else {
                TownsOpen::OnArrival
            },
            log_voice: if file.log_voice == Some(false) {
                LogVoice::Off
            } else {
                LogVoice::OnHover
            },
            auto_advance: if file.auto_advance == Some(true) {
                AutoAdvance::On
            } else {
                AutoAdvance::Off
            },
            portrait_style: file.portrait_style.unwrap_or_default(),
            threat_arrows: file.threat_arrows.unwrap_or_default(),
            range_style: file.range_style.unwrap_or_default(),
            unseen_enemies: file.unseen_enemies.unwrap_or_default(),
            own_elements: file.own_elements.unwrap_or_default(),
            cloud_shade: if file.cloud_shade_on_units == Some(false) {
                CloudShade::GroundOnly
            } else {
                CloudShade::OnUnits
            },
        };
        Ok(match file.layout.as_deref().and_then(Layout::from_name) {
            Some(layout) => s.with_layout(layout),
            None => s,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::LEFT_HANDED;

    /// Every setting changed from its default.
    fn changed() -> Settings {
        let mut s = Settings::default().with_layout(LEFT_HANDED);
        s.text_speed = TextSpeed::Fast;
        s.fullscreen = true;
        s.theme = Theme::Moonlit;
        // The saved form's 35 and 64, their numbers kept (ticket 0882).
        s.volumes.set(MUSIC, 35);
        s.volumes.set(SFX, 64);
        s.game = ShuyiSettings {
            anim_speed: AnimSpeed::Fast,
            combat_animations: false,
            enemy_phase_speed: EnemyPhaseSpeed::Fast,
            auto_end_turn: true,
            cursor_style: CursorStyle::TileGlow,
            map_look: MapLook::Glyphs,
            // The starting rule for glyphs, as a save from before 1380.
            window_look: WindowLook::Glyphs,
            // Saved as 1 before version 5: the step zoomed out.
            map_zoom: MapZoom::X2,
            // On, so the saved form below is the one before ticket 0844.
            intro: true,
            // On arrival too, as before ticket 1007.
            towns: TownsOpen::OnArrival,
            // On, as before ticket 0826 (as are the voices).
            log_voice: LogVoice::OnHover,
            // Off, as before ticket 0859.
            auto_advance: AutoAdvance::Off,
            // The default, as before ticket 1042.
            portrait_style: PortraitStyle::Dots,
            // The default: a save from before ticket 0908 has none.
            threat_arrows: ThreatArrows::Arcs,
            // The default: a save from before ticket 0923 has none.
            range_style: RangeStyle::Slab,
            // The default: a save from before ticket 1278 has none.
            unseen_enemies: UnseenEnemies::Eyes,
            // The default: a save from before ticket 1537 has none.
            own_elements: OwnElements::Enemies,
            // On, as before ticket 1550.
            cloud_shade: CloudShade::OnUnits,
        };
        s
    }

    /// Ticket 0826: voices are on at their default volume and the log's
    /// cursor plays them, all three are saved, and a version 1 save (from
    /// before them) loads with those defaults and the rest as it was.
    #[test]
    fn the_voice_settings_default_on_round_trip_and_migrate() {
        let s = Settings::default();
        let defaults = (s.voices, s.volumes.get(VOICE), s.game.log_voice);
        assert_eq!(defaults, (true, None, LogVoice::OnHover));
        let text = s.to_ron();
        assert!(
            !text.contains("voices") && !text.contains("log_voice"),
            "{text}"
        );
        let mut off = Settings::default();
        off.voices = false;
        off.volumes.set(VOICE, 0);
        off.game.log_voice = LogVoice::Off;
        let text = off.to_ron();
        assert!(text.contains("version: 5,"), "{text}");
        assert!(text.contains("voices: Some(false),"), "{text}");
        assert!(text.contains("log_voice: Some(false),"), "{text}");
        assert_eq!(Settings::from_ron(&text), Ok(off));
        let old = Settings::from_ron("Settings(version: 1, sound_volume: 3)").unwrap();
        let mut expected = Settings::default();
        expected.volumes.set(SFX, 3);
        assert_eq!(old, expected);
        let loud = Settings::from_ron("Settings(version: 2, voice_volume: 250)").unwrap();
        assert_eq!(loud.volumes.get(VOICE), Some(MAX_VOLUME));
    }

    /// Ticket 0882: a volume is that percent of full, as a version 1 or 2
    /// save's linear volumes were, so each keeps its number; its 80 (the
    /// old default) is the group's default, and none is written back; a
    /// volume over the loudest is brought down to it.
    #[test]
    fn old_linear_volumes_keep_their_numbers() {
        let old = "Settings(version: 2, music_volume: 35, sound_volume: 80, voice_volume: 100)";
        let s = Settings::from_ron(old).unwrap();
        let read = [MUSIC, SFX, VOICE].map(|group| s.volumes.get(group));
        assert_eq!(read, [Some(35), None, Some(100)]);
        let one = "Settings(version: 1, music_volume: 1, sound_volume: 20)";
        let s = Settings::from_ron(one).unwrap();
        let read = [MUSIC, SFX].map(|group| s.volumes.get(group));
        assert_eq!(read, [Some(1), Some(20)]);
        let text = s.to_ron();
        assert!(!text.contains("_volume"), "{text}");
        assert!(text.contains("version: 5,"), "{text}");
        assert_eq!(Settings::from_ron(&text), Ok(s));
        let loud = r#"Settings(version: 3, volumes: {"music": 250})"#;
        let loud = Settings::from_ron(loud).unwrap();
        assert_eq!(loud.volumes.get(MUSIC), Some(MAX_VOLUME));
    }

    /// Ticket 0859: auto-advance starts off and is saved only when on, so
    /// a save from before it (of either version) loads with it off.
    #[test]
    fn auto_advance_defaults_off_round_trips_and_migrates() {
        let s = Settings::default();
        assert_eq!(s.game.auto_advance, AutoAdvance::Off);
        assert!(!s.to_ron().contains("auto_advance"));
        let mut on = Settings::default();
        on.game.auto_advance = AutoAdvance::On;
        let text = on.to_ron();
        assert!(text.contains("auto_advance: Some(true),"), "{text}");
        assert_eq!(Settings::from_ron(&text), Ok(on));
        for old in [
            "Settings(version: 1)",
            "Settings(version: 2, voices: Some(false))",
        ] {
            let s = Settings::from_ron(old).unwrap();
            assert_eq!(s.game.auto_advance, AutoAdvance::Off, "{old}");
        }
    }

    /// Ticket 1042: the Playdate's portraits are in style A (dots) by
    /// default, the style is saved only when another, and each style
    /// draws its own converted picture, in the converter's order.
    #[test]
    fn the_portrait_style_defaults_to_dots_and_round_trips() {
        let s = Settings::default();
        assert_eq!(s.game.portrait_style, PortraitStyle::Dots);
        assert!(!s.to_ron().contains("portrait_style"));
        for style in PortraitStyle::ALL {
            let mut changed = Settings::default();
            changed.game.portrait_style = style;
            assert_eq!(Settings::from_ron(&changed.to_ron()), Ok(changed));
        }
        let mut bold = Settings::default();
        bold.game.portrait_style = PortraitStyle::Bold;
        assert!(bold.to_ron().contains("portrait_style: Some(Bold),"));
        let indices = PortraitStyle::ALL.map(PortraitStyle::index);
        assert_eq!(indices, [0, 1, 2, 3]);
    }

    /// Ticket 1550: the cloud shadows fall on the units by default, the
    /// setting is saved only when off, and an older save without it loads
    /// with it on.
    #[test]
    fn the_cloud_shade_falls_on_units_by_default_and_round_trips() {
        let s = Settings::default();
        assert_eq!(s.game.cloud_shade, CloudShade::OnUnits);
        assert!(!s.to_ron().contains("cloud_shade"));
        let mut off = Settings::default();
        off.game.cloud_shade = CloudShade::GroundOnly;
        assert!(off.to_ron().contains("cloud_shade_on_units: Some(false),"));
        assert_eq!(Settings::from_ron(&off.to_ron()), Ok(off));
        let old = Settings::from_ron("Settings(version: 1)").unwrap();
        assert_eq!(old.game.cloud_shade, CloudShade::OnUnits);
        let on = Settings::from_ron("Settings(version: 1, cloud_shade_on_units: Some(true))");
        assert_eq!(on.unwrap().game.cloud_shade, CloudShade::OnUnits);
    }

    /// Ticket 0844: the intro is on by default, saved only when off, and an
    /// older save without it loads with it on.
    #[test]
    fn the_intro_setting_defaults_on_and_round_trips() {
        let s = Settings::default();
        assert!(s.game.intro);
        assert!(!s.to_ron().contains("intro"));
        let mut off = Settings::default();
        off.game.intro = false;
        assert!(off.to_ron().contains("intro: Some(false),"));
        assert_eq!(Settings::from_ron(&off.to_ron()), Ok(off));
        assert!(
            Settings::from_ron("Settings(version: 1)")
                .unwrap()
                .game
                .intro
        );
    }

    /// Ticket 1007: towns open on arrival by default, saved only when off,
    /// and an older save without it loads with it on.
    #[test]
    fn the_towns_setting_defaults_on_and_round_trips() {
        let s = Settings::default();
        assert_eq!(s.game.towns, TownsOpen::OnArrival);
        assert!(!s.to_ron().contains("towns_on_arrival"));
        let mut off = Settings::default();
        off.game.towns = TownsOpen::OnConfirm;
        assert!(off.to_ron().contains("towns_on_arrival: Some(false),"));
        assert_eq!(Settings::from_ron(&off.to_ron()), Ok(off));
        let old = Settings::from_ron("Settings(version: 1)").unwrap();
        assert_eq!(old.game.towns, TownsOpen::OnArrival);
    }

    /// `text` (kept in the repository with LF) in this platform's line
    /// endings, as `ron` writes them (CRLF on Windows).
    fn as_written(text: &str) -> String {
        let lf = text.replace("\r\n", "\n");
        if cfg!(windows) {
            lf.replace('\n', "\r\n")
        } else {
            lf
        }
    }

    /// Ticket 1109: settings saved before the engine had the settings
    /// (written by `main` at `6677932e`, every setting changed, and the
    /// defaults) load as they were. They were written byte for byte the
    /// same until version 2 added the voices (0826), and version 3 each
    /// group's volume (engine #318): now that form, with the volumes the
    /// player set, their numbers kept (0882), in place of the three old
    /// ones (voices and the log's, on, are left out).
    /// Ticket 0908: the threat arrows are arcs by default, left out of a
    /// save then, and saved by name otherwise.
    #[test]
    fn the_threat_arrows_default_to_arcs_and_round_trip() {
        use shuyi_ui::grid::threat::Shape::{Arc, ArcAndFrame, Straight};
        let s = Settings::default();
        assert_eq!(s.game.threat_arrows, ThreatArrows::Arcs);
        assert!(!s.to_ron().contains("threat_arrows"));
        for arrows in ThreatArrows::ALL {
            let mut set = Settings::default();
            set.game.threat_arrows = arrows;
            let back = Settings::from_ron(&set.to_ron()).unwrap();
            assert_eq!(back.game.threat_arrows, arrows);
        }
        let mut straight = Settings::default();
        straight.game.threat_arrows = ThreatArrows::Straight;
        assert!(straight.to_ron().contains("threat_arrows: Some(Straight)"));
        let keys = ThreatArrows::ALL.map(ThreatArrows::key);
        assert_eq!(keys[0], "options.threat_arrows.arcs");
        let shapes = ThreatArrows::ALL.map(ThreatArrows::shape);
        assert_eq!(shapes, [Arc, ArcAndFrame, Straight]);
    }

    /// Ticket 1278: the unseen enemies are hinted with eyes by default,
    /// left out of a save then (a save from before loads as Eyes), and
    /// saved by name otherwise.
    #[test]
    fn unseen_enemies_default_to_eyes_and_round_trip() {
        let s = Settings::default();
        assert_eq!(s.game.unseen_enemies, UnseenEnemies::Eyes);
        assert!(!s.to_ron().contains("unseen_enemies"));
        for hint in UnseenEnemies::ALL {
            let mut set = Settings::default();
            set.game.unseen_enemies = hint;
            let back = Settings::from_ron(&set.to_ron()).unwrap();
            assert_eq!(back.game.unseen_enemies, hint);
        }
        let mut glow = Settings::default();
        glow.game.unseen_enemies = UnseenEnemies::RedGlow;
        assert!(glow.to_ron().contains("unseen_enemies: Some(RedGlow)"));
    }

    /// Ticket 1537: a new game shows the enemies' own elements, left out
    /// of a save then (a save from before loads so), saved by name
    /// otherwise; the key's cycle goes off, enemies only, all units, off.
    #[test]
    fn own_elements_start_on_enemies_only_round_trip_and_cycle() {
        use trpg_core::Faction;
        let s = Settings::default();
        assert_eq!(s.game.own_elements, OwnElements::Enemies);
        assert!(!s.to_ron().contains("own_elements"));
        for shown in OwnElements::ALL {
            let mut set = Settings::default();
            set.game.own_elements = shown;
            let back = Settings::from_ron(&set.to_ron()).unwrap();
            assert_eq!(back.game.own_elements, shown);
        }
        let mut all = Settings::default();
        all.game.own_elements = OwnElements::All;
        assert!(all.to_ron().contains("own_elements: Some(All)"));
        let cycle = OwnElements::ALL.map(OwnElements::next);
        let expected = [OwnElements::Enemies, OwnElements::All, OwnElements::Off];
        assert_eq!(cycle, expected);
        let sides = [Faction::Player, Faction::Ally, Faction::Neutral];
        let hostile = [Faction::Enemy, Faction::Beast];
        for f in sides {
            assert!(!OwnElements::Enemies.shows(f), "{f:?}");
        }
        for f in hostile {
            assert!(OwnElements::Enemies.shows(f), "{f:?}");
        }
        for f in sides.into_iter().chain(hostile) {
            assert!(OwnElements::All.shows(f) && !OwnElements::Off.shows(f));
        }
    }

    /// Ticket 0923: the ranges are the slab by default, left out of a save
    /// then, and saved by name otherwise; Still is today's tint.
    #[test]
    fn the_range_style_defaults_to_the_slab_and_round_trips() {
        use shuyi_ui::grid::ranges::{RangeShow, Relief, Wave};
        let s = Settings::default();
        assert_eq!(s.game.range_style, RangeStyle::Slab);
        assert!(!s.to_ron().contains("range_style"));
        for style in RangeStyle::ALL {
            let mut set = Settings::default();
            set.game.range_style = style;
            let back = Settings::from_ron(&set.to_ron()).unwrap();
            assert_eq!(back.game.range_style, style);
        }
        let mut still = Settings::default();
        still.game.range_style = RangeStyle::Still;
        assert!(still.to_ron().contains("range_style: Some(Still)"));
        assert_eq!(
            RangeStyle::ALL.map(RangeStyle::key)[0],
            "options.range_style.slab"
        );
        let show = RangeStyle::ALL.map(RangeStyle::show);
        assert_eq!(show[4], RangeShow::TINT);
        assert!(show[..4].iter().all(|s| s.spread && s.outline));
        let waves = show.map(|s| s.wave);
        assert_eq!(
            waves,
            [
                Wave::Glint,
                Wave::Shimmer,
                Wave::Glint,
                Wave::Glint,
                Wave::None
            ]
        );
        let reliefs = show.map(|s| s.relief);
        let flat = Relief::Flat;
        assert_eq!(reliefs, [Relief::Slab, flat, flat, Relief::Tiles, flat]);
    }

    #[test]
    fn settings_saved_before_the_split_load_unchanged() {
        // The form written now: version 5, its zoom the same step at 2× and
        // 4× (1522), with `volumes` last.
        let as_now = |text: &str, volumes: &str| {
            let text = text.replace("version: 1,", "version: 5,");
            let text = text.replace("map_zoom: 2,", "map_zoom: 4,");
            let text = text.replace("map_zoom: 1,", "map_zoom: 2,");
            let kept: Vec<&str> = (text.lines())
                .filter(|line| !line.contains("_volume:"))
                .collect();
            let kept = kept.join("\n");
            let body = kept.trim_end().strip_suffix(")").unwrap_or_default();
            as_written(&format!("{body}    volumes: {volumes},\n)"))
        };
        let before = include_str!("settings/saved_before_1109.ron");
        let saved = as_written(before);
        assert_eq!(Settings::from_ron(&saved), Ok(changed()));
        let set = "{\n        \"music\": 35,\n        \"sfx\": 64,\n    }";
        assert_eq!(changed().to_ron(), as_now(before, set));
        let before = include_str!("settings/defaults_before_1109.ron");
        let defaults = as_written(before);
        assert_eq!(Settings::from_ron(&defaults), Ok(Settings::default()));
        assert_eq!(Settings::default().to_ron(), as_now(before, "{}"));
    }

    #[test]
    fn defaults_are_how_the_game_behaved_before() {
        let s = Settings::default();
        assert_eq!(s.text_speed.chars_per_s(), Some(60.0));
        assert!((s.game.battle_speed(false) - 1.0).abs() < f32::EPSILON);
        assert!((s.game.battle_speed(true) - 1.0).abs() < f32::EPSILON);
        let game = &s.game;
        assert!(game.combat_animations && !game.auto_end_turn && !s.fullscreen);
        assert_eq!(game.cursor_style, CursorStyle::Corners);
        assert_eq!(game.map_look, MapLook::Pictures);
        assert_eq!(game.window_look, WindowLook::Pictures);
        // But the map zoom: a new player starts at 4× (Nick, tickets 0267
        // and 1522).
        assert_eq!(game.map_zoom, MapZoom::X4);
        assert_eq!(s.theme, Theme::Earthy);
        // Every sound group at its default: the old 80 (engine #318).
        assert!(s.volumes.is_empty());
        assert_eq!(s.layout(), None);
    }

    #[test]
    fn settings_round_trip_through_ron() {
        for s in [Settings::default(), changed()] {
            assert_eq!(Settings::from_ron(&s.to_ron()), Ok(s));
        }
        let text = changed().to_ron();
        assert!(text.starts_with("Settings("), "{text}");
        assert!(text.contains("layout: Some(\"LeftHanded\")"), "{text}");
        // The zoom is saved as its number, either one.
        assert!(text.contains("map_zoom: 2,"), "{text}");
        let mut big = Settings::default();
        big.game.map_zoom = MapZoom::X4;
        assert!(big.to_ron().contains("map_zoom: 4,"));
        assert_eq!(Settings::from_ron(&big.to_ron()), Ok(big));
    }

    #[test]
    fn the_two_zooms_are_two_and_four_pixels_a_pixel() {
        assert_eq!(MapZoom::ALL, [MapZoom::X2, MapZoom::X4]);
        assert_eq!(MapZoom::ALL.map(MapZoom::factor), [2, 4]);
        assert_eq!(
            MapZoom::ALL.map(MapZoom::toggled),
            [MapZoom::X4, MapZoom::X2]
        );
        let keys = ["options.map_zoom.x2", "options.map_zoom.x4"];
        assert_eq!(MapZoom::ALL.map(MapZoom::key), keys);
        for zoom in MapZoom::ALL {
            assert_eq!(MapZoom::from_factor(zoom.factor()), Some(zoom));
        }
        for other in [0, 1, 3, 8, -1, i32::MAX] {
            assert_eq!(MapZoom::from_factor(other), None, "{other}");
        }
        // The old saves' steps: 1 and 2 were zoomed out and in.
        assert_eq!(MapZoom::from_step(1), Some(MapZoom::X2));
        assert_eq!(MapZoom::from_step(2), Some(MapZoom::X4));
        for other in [0, 3, 4, -1, i32::MAX, i32::MIN] {
            assert_eq!(MapZoom::from_step(other), None, "{other}");
        }
    }

    /// Ticket 1522: a save from before version 5 kept the step the player
    /// picked, 1× or 2×; it loads as the same step, 2× or 4×, and saves
    /// as that. A version 5 save keeps its zoom.
    #[test]
    fn an_old_saves_zoom_loads_as_the_step_it_was() {
        for version in 1..5 {
            for (saved, zoom) in [(1, MapZoom::X2), (2, MapZoom::X4)] {
                let text = format!("Settings(version: {version}, map_zoom: {saved})");
                let s = Settings::from_ron(&text).unwrap();
                assert_eq!(s.game.map_zoom, zoom, "version {version}, {saved}");
                let again = s.to_ron();
                assert!(again.contains("version: 5,"), "{again}");
                assert_eq!(Settings::from_ron(&again), Ok(s));
            }
        }
        for (saved, zoom) in [(2, MapZoom::X2), (4, MapZoom::X4)] {
            let text = format!("Settings(version: 5, map_zoom: {saved})");
            let s = Settings::from_ron(&text).unwrap();
            assert_eq!(s.game.map_zoom, zoom, "{saved}");
        }
    }

    /// A saved zoom the game doesn't have falls back to the default, and
    /// the rest of the settings are kept.
    #[test]
    fn a_zoom_out_of_range_falls_back_to_the_default() {
        for saved in ["0", "3", "-2", "200"] {
            let text = format!("Settings(version: 1, map_zoom: {saved}, sound_volume: 3)");
            let mut expected = Settings::default();
            expected.volumes.set(SFX, 3);
            assert_eq!(Settings::from_ron(&text), Ok(expected), "{saved}");
        }
        for saved in ["0", "1", "3", "8", "-2"] {
            let text = format!("Settings(version: 5, map_zoom: {saved}, fullscreen: true)");
            let mut expected = Settings::default();
            expected.fullscreen = true;
            assert_eq!(Settings::from_ron(&text), Ok(expected), "{saved}");
        }
        let kept = Settings::from_ron("Settings(version: 1, map_zoom: 1)").unwrap();
        assert_eq!(kept.game.map_zoom, MapZoom::X2);
        // Without one (a save from before the zoom): the default.
        let old = Settings::from_ron("Settings(version: 1)").unwrap();
        assert_eq!(old.game.map_zoom, MapZoom::X4);
        // Not a number at all: unreadable, so every default (the rule for
        // any unreadable settings), never a crash.
        assert!(Settings::from_ron("Settings(version: 1, map_zoom: \"big\")").is_err());
    }

    /// Ticket 0882: a version 4 profile's volumes keep their numbers (the
    /// numbers are percents of full now, where they were steps of 0.6 dB
    /// when it was saved), and so do a version 3 profile's.
    #[test]
    fn a_saved_volume_keeps_its_number() {
        for version in [3, 4] {
            let text = format!(r#"Settings(version: {version}, volumes: {{"music": 20}})"#);
            let s = Settings::from_ron(&text).unwrap();
            assert_eq!(s.volumes.get(MUSIC), Some(20), "version {version}");
        }
    }

    #[test]
    fn missing_fields_take_their_defaults() {
        let s = Settings::from_ron("Settings(version: 1, sound_volume: 3)").unwrap();
        let mut expected = Settings::default();
        expected.volumes.set(SFX, 3);
        assert_eq!(s, expected);
    }

    #[test]
    fn bad_text_and_other_versions_are_refused() {
        let unreadable = Settings::from_ron("nonsense").unwrap_err();
        assert!(unreadable.starts_with("unreadable: "), "{unreadable}");
        for version in [0, 6] {
            assert_eq!(
                Settings::from_ron(&format!("Settings(version: {version})")),
                Err(format!("version {version} isn't 5"))
            );
        }
    }

    #[test]
    fn odd_values_are_repaired() {
        let text = "Settings(version: 1, music_volume: 200, sound_volume: 101, layout: \
                    Some(\"Two words\"))";
        let s = Settings::from_ron(text).unwrap();
        let read = (s.volumes.get(MUSIC), s.volumes.get(SFX));
        assert_eq!(read, (Some(100), Some(100)));
        assert_eq!(s.layout(), None);
        // A layout's name is read whatever the keymap lists: the keymap's
        // owner (`Ctx::saved_layout`) drops one it doesn't have.
        let vim = Settings::from_ron("Settings(version: 1, layout: Some(\"Vim\"))").unwrap();
        assert_eq!(vim.layout().map(|l| l.to_string()), Some("Vim".to_owned()));
    }

    #[test]
    fn speeds_multiply_in_the_ai_phases_only() {
        let mut s = ShuyiSettings {
            anim_speed: AnimSpeed::Fast,
            ..ShuyiSettings::default()
        };
        assert!((s.battle_speed(false) - 2.0).abs() < f32::EPSILON);
        assert!((s.battle_speed(true) - 2.0).abs() < f32::EPSILON);
        s.enemy_phase_speed = EnemyPhaseSpeed::Fast;
        assert!((s.battle_speed(false) - 2.0).abs() < f32::EPSILON);
        assert!((s.battle_speed(true) - 4.0).abs() < f32::EPSILON);
        s.anim_speed = AnimSpeed::Normal;
        assert!((s.battle_speed(true) - 2.0).abs() < f32::EPSILON);
    }

    /// Nick: holding Confirm turns the ×2 into ×4, not ×8.
    #[test]
    fn holding_confirm_is_four_times_whatever_the_speeds() {
        let close = |a: f32, b: f32| (a - b).abs() < f32::EPSILON;
        let mut s = ShuyiSettings::default();
        assert!(close(s.battle_speed_held(false, false), 1.0));
        assert!(close(s.battle_speed_held(false, true), 4.0));
        s.anim_speed = AnimSpeed::Fast;
        assert!(close(s.battle_speed_held(false, false), 2.0));
        assert!(close(s.battle_speed_held(false, true), 4.0));
        s.enemy_phase_speed = EnemyPhaseSpeed::Fast;
        assert!(close(s.battle_speed_held(true, false), 4.0));
        assert!(close(s.battle_speed_held(true, true), 4.0));
        assert!(close(s.battle_speed_held(false, true), 4.0));
    }

    #[test]
    fn speed_names_are_the_options_values() {
        let value = |name: &str| format!("options.value.{name}");
        assert_eq!(
            AnimSpeed::ALL.map(AnimSpeed::key),
            ["normal", "fast"].map(value)
        );
        assert_eq!(
            EnemyPhaseSpeed::ALL.map(EnemyPhaseSpeed::key),
            ["normal", "fast"].map(value)
        );
    }

    /// Ticket 0825: the language picked is saved by its tag and read back;
    /// none picked writes nothing, and a save from before it (version 3)
    /// or with a tag that isn't one reads as none picked, so it shows
    /// English (the engine's pick at start, with no system language).
    #[test]
    fn the_language_round_trips_and_an_old_save_has_none() {
        use shuyi_platform::prelude::text::LangCode;
        assert!(!Settings::default().to_ron().contains("language"));
        let mut picked = Settings::default();
        picked.language = Some(LangCode::parse("zh-Hans").unwrap());
        let text = picked.to_ron();
        assert!(text.contains(r#"language: Some("zh-Hans"),"#), "{text}");
        assert!(text.contains("version: 5,"), "{text}");
        assert_eq!(Settings::from_ron(&text), Ok(picked));
        let old = Settings::from_ron("Settings(version: 3, fullscreen: true)").unwrap();
        assert_eq!(old.language, None);
        assert!(old.fullscreen);
        let bad = Settings::from_ron(r#"Settings(version: 5, language: Some("!"))"#);
        assert_eq!(bad.map(|s| s.language), Ok(None));
    }

    /// Restore defaults keeps the language picked (the engine's rule).
    #[test]
    fn restoring_keeps_the_language() {
        let mut s = changed();
        s.language = Some(shuyi_assets::lang::LangCode::parse("ja").unwrap());
        assert_eq!(s.restored().language, s.language);
    }

    #[test]
    fn restoring_keeps_the_layout() {
        let restored = changed().restored();
        assert_eq!(restored, Settings::default().with_layout(LEFT_HANDED));
    }

    /// *Window look* is saved only where it differs from its starting
    /// rule, and a save without it starts on that rule (ticket 1380).
    #[test]
    fn the_window_look_starts_from_the_map_look_and_saves_apart() {
        let read = |text: &str| Settings::from_ron(text).unwrap().game.window_look;
        let mut s = Settings::default();
        assert!(!s.to_ron().contains("window_look"));
        s.game.map_look = MapLook::Glyphs;
        assert!(s.to_ron().contains("window_look: Some(Pictures)"));
        assert_eq!(read(&s.to_ron()), WindowLook::Pictures);
        s.game.window_look = WindowLook::Glyphs;
        assert!(!s.to_ron().contains("window_look"));
        assert_eq!(read(&s.to_ron()), WindowLook::Glyphs);
        s.game.map_look = MapLook::Pictures;
        assert_eq!(read(&s.to_ron()), WindowLook::Glyphs);
    }
}
