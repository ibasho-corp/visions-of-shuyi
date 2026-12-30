//! Data schemas, parsers and validation for game content. See ADR-0004 and
//! ADR-0005. All content comes from the embedded asset bundle ([`bundle`]);
//! [`load_embedded`] loads and validates everything, reporting every error.
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// What `std`'s prelude gives for free, for the `no_std` build.
mod prelude {
    pub use alloc::borrow::ToOwned;
    pub use alloc::boxed::Box;
    pub use alloc::string::{String, ToString};
    pub use alloc::vec::Vec;
    pub use alloc::{format, vec};
}
use prelude::*;

pub mod ai;
pub mod ambience;
pub mod art;
pub mod audio;
pub mod basic_shop;
pub mod battle;
pub mod battler;
pub mod bundle;
pub mod camp;
pub mod chapter;
pub mod character;
pub mod cinematic;
pub mod class;
pub mod credits;
pub mod delve;
#[cfg(feature = "std")]
pub mod demo_bundle;
pub mod dialogue;
pub mod edition;
pub mod effect;
pub mod error;
pub mod flipbook;
pub mod font;
pub mod formats;
pub mod frames;
pub mod guide_picture;
pub mod image;
pub mod item;
pub mod keymap;
pub mod lang;
pub mod lesson;
pub mod lettering;
pub mod lighting;
pub mod map;
pub mod motion;
pub mod names;
pub mod palette;
#[cfg(feature = "std")]
pub mod playdate_images;
pub mod playdate_palette;
pub mod portrait;
pub mod ron_loader;
pub mod skill;
pub mod skirmish;
pub mod spell;
pub mod support;
mod tables;
pub mod terrain;
pub mod tileset;
pub mod tip;
pub mod title;
pub mod trigger;
pub mod voice;
pub mod worldmap;

use alloc::collections::BTreeMap;

use alloc::sync::Arc;

use trpg_core::{
    AiWeights, ArtTable, BasicStock, BattleDef, BattleMap, CampEvent, ClassTable, GameTables,
    ItemTable, SkillTable, SpellTable, SupportTable,
};

pub use ambience::AmbienceTable;
pub use audio::{AudioManifest, Credit, CreditRef, MusicCue, SoundCue};
pub use battle::BattleRefs;
pub use battler::{Battler, BattlerTable};
pub use bundle::layers;
pub use chapter::{ChapterDef, NewGameDef, battle_campaign, new_campaign, roster_units};
pub use character::{CharacterTable, GenericTemplate, character_unit, check_map_labels};
pub use cinematic::{
    Act, ActionDef, CastMember, CinematicDef, CombatShot, Fight, Heading, OpeningDef, Shot,
    ShotAction, ShotDef, TilePoint,
};
pub use credits::{CreditEntry, CreditGroup, Credits};
pub use dialogue::{
    AmbienceLine, Bright, ChoiceOption, DialogueTable, LineId, MusicLine, PlaceLine, Present,
    Scene, Side, Stage, Step, deaths, joins,
};
pub use effect::Effects;
pub use error::{ContentError, ContentErrors};
pub use font::FontAtlasDef;
pub use image::{ImageId, ImageInfo, ImageTable};
pub use keymap::{
    Action, ActionSet, Bindings, Button, ButtonChord, Chord, ChordDef, Key, KeyGroup, KeymapDef,
    LEFT_HANDED, Layout, LayoutKeys, PadKeys, RIGHT_HANDED, RepeatDef, SLOTS, StickDef, UiAction,
    load_keymap,
};
pub use lang::{
    Lang, LangCode, LangInfo, LangPack, LangStatus, LineEntry, LineText, MadeBy, Orphan,
};
pub use lesson::{DoneWhen, EndBox, Lesson, LessonItem, LessonLevel, LessonTable};
pub use lighting::{Light, Lighting};
pub use map::{MapDef, MapLegend, MapLook};
pub use names::Names;
pub use palette::{PaletteDef, Theme};
pub use portrait::Portrait;
/// One-bit pictures, the Playdate's in place of its PNGs (ticket 1040,
/// ADR-0085): the format is Shuyi Engine's (`shuyi_assets::bitmap`).
pub use shuyi_assets::bitmap;
pub use spell::{SpellLook, SpellLooks};
pub use tables::Content;
use tables::{Early, Late, Loaded, assemble};
pub use terrain::{TerrainDef, TerrainDisplay, TerrainDisplayTable};
pub use tileset::{CornerLayer, ImageRect, Layer, Look, Picture, TerrainTiles, TileLayer, Tileset};
pub use tip::{Tip, TipTable, TipTrigger};
pub use title::TitleArt;
pub use trigger::check_triggers;
pub use voice::{Playable, Variant, VoiceManifest};
pub use worldmap::WorldMapDef;

impl Content {
    /// How `map` looks: the look of the map file it is, compared whole (a
    /// battle's map as its file has it, before anything changed its
    /// terrain); the look of a map that names none if it is no file's.
    pub fn map_look(&self, map: &BattleMap) -> MapLook {
        let file = self.maps.values().find(|def| def.map == *map);
        file.map_or_default(|def| def.look.clone())
    }

    /// How `battle`'s map looks: [its map's look](Self::map_look), in the
    /// battle's own light if its file names one.
    pub fn battle_look(&self, battle: &BattleDef) -> MapLook {
        let light = self.battle_lights.get(&battle.id);
        self.map_look(&battle.map).lit(light.map(String::as_str))
    }

    /// The battle scene `scene` is played for: its chapter's battle, for a
    /// chapter's intro or victory scene, else the battle with a trigger
    /// that plays it. `None` for a scene of no battle.
    pub fn battle_of_scene(&self, scene: &str) -> Option<&BattleDef> {
        let chapter = self
            .chapters
            .values()
            .find(|c| c.scenes().any(|s| s == scene));
        if let Some(battle) = chapter.and_then(|c| self.battles.get(&c.battle)) {
            return Some(battle);
        }
        let mut battles = self.battles.values();
        battles.find(|b| b.triggers.iter().any(|t| t.scene == scene))
    }

    /// What a battle file refers to, as [`battle::from_source`] checks it.
    pub fn battle_refs(&self) -> BattleRefs<'_> {
        BattleRefs {
            maps: &self.maps,
            terrain: &self.terrain.rules,
            terrain_looks: &self.terrain.display,
            classes: &self.classes,
            items: &self.items,
            characters: &self.characters,
            dialogue: &self.dialogue,
            audio: &self.audio,
        }
    }

    /// The tables battles read, shared.
    pub fn tables(&self) -> GameTables {
        GameTables {
            terrain: Arc::new(self.terrain.rules.clone()),
            classes: Arc::new(self.classes.clone()),
            items: Arc::new(self.items.clone()),
            spells: Arc::new(self.spells.clone()),
            skills: Arc::new(self.skills.clone()),
            arts: Arc::new(self.arts.clone()),
            supports: Arc::new(self.supports.clone()),
        }
    }
}

/// Loads and validates every content type from the embedded bundle. Runs all
/// loaders and returns every error found, not just the first. Checks that
/// depend on another file (terrain colours, map legends) are skipped when that
/// file failed, so one broken file doesn't flood the report. Installs the
/// game's bundle first ([`bundle::install`]).
pub fn load_embedded() -> Result<Content, ContentErrors> {
    bundle::install();
    load::<&str, &str>(None)
}

/// [`load_embedded`] with `scripts`, `(file name, source)` pairs, as the
/// dialogue files instead of the bundle's: every check a script goes
/// through, on scripts as they are on disk (`cargo xtask check-script`).
pub fn load_with_scripts<F: AsRef<str>, S: AsRef<str>>(
    scripts: &[(F, S)],
) -> Result<Content, ContentErrors> {
    bundle::install();
    load(Some(scripts))
}

/// What [`load_with_some_scripts`] found.
#[cfg(feature = "std")]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SomeScripts {
    /// The content, or every problem but a scene named that isn't there.
    pub content: Result<Content, ContentErrors>,
    /// The scenes the game's files name that the scripts don't have.
    pub not_here: alloc::collections::BTreeSet<String>,
}

/// [`load_with_scripts`] with some of the game's scripts, not all (the
/// writer's preview on a trial packet of two scenes, ticket 0764): every
/// check, but a chapter, battle trigger, cinematic, camp event, support or
/// world-map place may name a scene the scripts don't have. Those scenes
/// are listed in [`SomeScripts::not_here`] instead.
#[cfg(feature = "std")]
pub fn load_with_some_scripts<F: AsRef<str>, S: AsRef<str>>(scripts: &[(F, S)]) -> SomeScripts {
    let (content, not_here) = dialogue::with_some_scenes(|| load_with_scripts(scripts));
    SomeScripts { content, not_here }
}

/// Loads and validates everything; the dialogue files are `scripts`, or
/// the bundle's when `None`.
fn load<F: AsRef<str>, S: AsRef<str>>(
    scripts: Option<&[(F, S)]>,
) -> Result<Content, ContentErrors> {
    let early = Early::load();
    let scripts = early.scripts(scripts);
    early.finish(scripts)
}

/// A loader's value, or its errors.
type Loading<T> = Result<T, Vec<ContentError>>;

/// `result`, with `check`'s errors when it and `dep` loaded; skipped (the
/// result unchanged) when either failed, so one broken file doesn't flood
/// the report.
fn checked<T, D>(
    result: Loading<T>,
    dep: Option<D>,
    check: impl FnOnce(&T, D) -> Vec<ContentError>,
) -> Loading<T> {
    match (result, dep) {
        (Ok(value), Some(dep)) => {
            let errors = check(&value, dep);
            ok_unless(value, errors)
        }
        (result, _) => result,
    }
}

/// `value`, or `errors` when there are any.
fn ok_unless<T>(value: T, errors: Vec<ContentError>) -> Loading<T> {
    if errors.is_empty() {
        Ok(value)
    } else {
        Err(errors)
    }
}

/// [`load_embedded`] in parts, for a front end that must hand control
/// back to its platform between them (the Playdate's update callback,
/// ticket 1086): [`StagedLoad::start`], [`StagedLoad::read_dialogue`],
/// [`StagedLoad::check_scene`] as many times as
/// [`StagedLoad::scenes_to_check`] says, then [`StagedLoad::finish`]. The
/// content and its errors are the same.
pub struct StagedLoad {
    early: Early,
    /// The dialogue, once read: its scenes being checked.
    dialogue: Option<dialogue::ScriptsLoad>,
}

impl StagedLoad {
    /// Installs the game's bundle ([`bundle::install`]) and loads what the
    /// dialogue is checked against.
    pub fn start() -> Self {
        bundle::install();
        Self {
            early: Early::load(),
            dialogue: None,
        }
    }

    /// Reads and parses the bundle's dialogue files.
    pub fn read_dialogue(&mut self) {
        self.dialogue = Some(dialogue::ScriptsLoad::start());
    }

    /// How many of the dialogue's scenes are left to check (none before
    /// [`StagedLoad::read_dialogue`]).
    pub fn scenes_to_check(&self) -> usize {
        self.dialogue
            .as_ref()
            .map_or(0, dialogue::ScriptsLoad::unchecked)
    }

    /// Checks the dialogue's next scene, if one is left.
    pub fn check_scene(&mut self) {
        let (cast, faces, known, cues) = self.early.script_refs();
        if let Some(load) = &mut self.dialogue {
            load.check_next(cast, faces, known, cues);
        }
    }

    /// Loads the rest (the dialogue first, what is left of it) and puts
    /// the content together.
    ///
    /// # Errors
    ///
    /// Every error of every file, as [`load_embedded`].
    pub fn finish(self) -> Result<Content, ContentErrors> {
        let (cast, faces, known, cues) = self.early.script_refs();
        let scripts = match self.dialogue {
            None => self.early.scripts::<&str, &str>(None),
            Some(load) => load.finish(cast, faces, known, cues),
        };
        self.early.finish(scripts)
    }
}

/// What the dialogue is checked against: the characters, their portraits,
/// the names and the audio, each if it loaded.
type ScriptRefs<'a> = (
    Option<&'a CharacterTable>,
    Option<&'a BTreeMap<String, Portrait>>,
    Option<&'a Names>,
    Option<&'a AudioManifest>,
);

impl Early {
    fn load() -> Self {
        let palette = crate::palette::load();
        let terrain = TerrainDef::load(palette.as_ref().ok());
        let maps = load_maps(terrain.as_ref().ok());
        let movement = terrain.as_ref().ok().map(|t| &t.rules.movement_types[..]);
        let classes = class::load(movement);
        let (items, basic_shop) = load_items(classes.as_ref().ok());
        // The map features: skipped when the items or terrain failed to load.
        let items_terrain = items.as_ref().ok().zip(terrain.as_ref().ok());
        let maps = checked(maps, items_terrain, |m, (i, t)| {
            map::check_features(m, i, &t.rules)
        });
        let (lighting, names) = (lighting::load(), names::load());
        let lit = lighting.as_ref().ok();
        // Every map's light is one of the lights' file: skipped when the
        // lights failed to load.
        let (maps, battle_lights) = (
            checked(maps, lit, map::check_lights),
            load_battle_lights(lit),
        );
        let characters = character::load(
            classes.as_ref().ok(),
            items.as_ref().ok(),
            names.as_ref().ok(),
        );
        // Every class and personal spell exists: skipped when the classes
        // or characters failed to load.
        let spells = checked(
            spell::load(),
            classes.as_ref().ok().zip(characters.as_ref().ok()),
            |s, (c, ch)| spell::check_references(s, c, ch),
        );
        let spell_looks = Ok(spell::load_looks());
        // Every class active and passive exists, of the right kind: skipped
        // when the classes failed to load.
        let skills = checked(
            skill::load(),
            classes.as_ref().ok(),
            skill::check_references,
        );
        // Every weapon's arts exist, are weapon arts and match its kind:
        // skipped when the items failed to load.
        let arts = checked(art::load(), items.as_ref().ok(), art::check_references);
        let (images, audio) = (crate::image::load(), audio::load());
        let portraits = load_portraits(images.as_ref().ok());
        let battlers = load_battlers(images.as_ref().ok(), terrain.as_ref().ok(), lit);
        let title = load_title(images.as_ref().ok());
        Self {
            palette,
            terrain,
            maps,
            classes,
            items,
            basic_shop,
            lighting,
            names,
            battle_lights,
            characters,
            spells,
            spell_looks,
            skills,
            arts,
            images,
            audio,
            portraits,
            battlers,
            title,
        }
    }

    /// What the dialogue is checked against.
    fn script_refs(&self) -> ScriptRefs<'_> {
        (
            self.characters.as_ref().ok(),
            self.portraits.as_ref().ok(),
            self.names.as_ref().ok(),
            self.audio.as_ref().ok(),
        )
    }

    /// The dialogue: `scripts`, or the bundle's files when `None`.
    fn scripts<F: AsRef<str>, S: AsRef<str>>(
        &self,
        scripts: Option<&[(F, S)]>,
    ) -> Loading<dialogue::Scripts> {
        let (cast, faces, known, cues) = self.script_refs();
        match scripts {
            Some(files) => dialogue::scripts_from_sources(files, cast, faces, known, cues),
            None => dialogue::load_scripts(cast, faces, known, cues),
        }
    }

    /// The rest, checked against these and the dialogue `scripts`, and
    /// the content put together.
    fn finish(self, scripts: Loading<dialogue::Scripts>) -> Result<Content, ContentErrors> {
        let (cast, faces, known, cues) = self.script_refs();
        let (maps, terrain) = (self.maps.as_ref().ok(), self.terrain.as_ref().ok());
        let (classes, items) = (self.classes.as_ref().ok(), self.items.as_ref().ok());
        let images = self.images.as_ref().ok();
        let scenes = scripts.as_ref().ok().map(|s| &s.table);
        let (battles, chapters, new_game) =
            load_story(maps, terrain, classes, items, cast, scenes, cues);
        let (fields, rules) = (battles.as_ref().ok(), (&self.classes, &self.terrain));
        let cinematics = load_cinematics(fields, cues, scenes, (cast, faces, known), rules);
        let openings = load_openings(maps, cast, rules);
        let (supports, camp) = load_camp_talks(cast, scenes, fields);
        let story = (fields, chapters.as_ref().ok(), new_game.as_ref().ok());
        let places = (maps, openings.as_ref().ok());
        let away = (supports.as_ref().ok(), camp.as_ref().ok());
        let (dialogue, stand_ins) = check_dialogue(scripts, places, story, away);
        let tilesets = load_tilesets(images, terrain, classes, cast);
        // Every name a map places is a prop of its look in each tileset
        // that has the look: skipped when the maps failed to load.
        let tilesets = checked(tilesets, maps, |t, m| map::check_props(m, t));
        let late = Late {
            keymap: keymap::load_keymap(),
            font: crate::font::load(),
            tilesets,
            dialogue,
            stand_ins: Ok(stand_ins),
            ai: ai::load(),
            tips: tip::load(faces),
            lessons: load_lessons(fields, faces),
            credits: credits::load(cues),
            // The windows' frames, checked against the images; none if the
            // images failed to load.
            frames: images.map_or_else(|| Ok(frames::UiFrames::default()), frames::load),
            effects: load_effects(images),
            battles,
            chapters,
            new_game,
            supports,
            camp,
            cinematics,
            openings,
            worldmaps: Ok(BTreeMap::new()),
            ambience: Ok(AmbienceTable::default()),
            lang: Ok(Arc::default()),
        };
        let mut units = Loaded::new(self, late);
        load_worldmaps_and_lang(&mut units);
        let themes = palette::load_themes(units.palette.as_ref().ok());
        let content = assemble(units);
        // The combat shots' fights need everything else (ADR-0062).
        // The Guides' pictures name lessons, tips and battles (0469).
        let content = content
            .and_then(cinematic::check_fights)
            .and_then(guide_picture::attach);
        with_themes(content, themes)
    }
}

/// Loads the world maps into `units` (checked against its battles,
/// chapters, scenes, characters, items and music cues), then the
/// languages, whose data text names the maps' places.
fn load_worldmaps_and_lang(units: &mut Loaded) {
    units.worldmaps = load_worldmaps(units).and_then(|mut maps| {
        let errors = load_delves(units, &mut maps);
        ok_unless(maps, errors)
    });
    units.ambience = load_ambience(units);
    units.lang = lang::load(data_text(units)).map(Arc::new);
}

/// The world maps, checked against what `units` loaded; none when one of
/// the files they need failed (its errors are reported already).
fn load_worldmaps(units: &Loaded) -> Result<BTreeMap<String, WorldMapDef>, Vec<ContentError>> {
    let (Ok(battles), Ok(chapters), Ok(dialogue)) =
        (&units.battles, &units.chapters, &units.dialogue)
    else {
        return Ok(BTreeMap::new());
    };
    let (Ok(characters), Ok(items), Ok(audio)) = (&units.characters, &units.items, &units.audio)
    else {
        return Ok(BTreeMap::new());
    };
    worldmap::load_all(worldmap::WorldRefs {
        battles,
        chapters,
        dialogue,
        characters,
        items,
        audio,
    })
}

/// Loads the delves into the `worldmaps` that place them (ticket 1277),
/// checked against what `units` loaded; nothing when one of the files they
/// need failed (its errors are reported already). Returns the errors.
fn load_delves(units: &Loaded, worldmaps: &mut BTreeMap<String, WorldMapDef>) -> Vec<ContentError> {
    let mut errors = Vec::new();
    let (Ok(battles), Ok(characters), Ok(items), Ok(audio), Ok(terrain)) = (
        &units.battles,
        &units.characters,
        &units.items,
        &units.audio,
        &units.terrain,
    ) else {
        return errors;
    };
    let refs = delve::DelveRefs {
        battles,
        characters,
        items,
        audio,
        terrain: &terrain.display,
    };
    delve::load(worldmaps, refs, &mut errors);
    errors
}

/// The places' sound beds, checked against what `units` loaded; none
/// when one of the files they need failed (its errors are reported
/// already).
fn load_ambience(units: &Loaded) -> Result<AmbienceTable, Vec<ContentError>> {
    let (Ok(audio), Ok(lighting), Ok(worldmaps), Ok(maps)) =
        (&units.audio, &units.lighting, &units.worldmaps, &units.maps)
    else {
        return Ok(AmbienceTable::default());
    };
    let battles = battle::ambiences();
    ambience::load(ambience::AmbienceRefs {
        audio,
        lighting,
        maps,
        worldmaps,
        battles: &battles,
    })
}

/// The effects over the battle map, checked against the `images` and
/// naming each battle's; none when the images failed (their errors are
/// reported already).
fn load_effects(images: Option<&ImageTable>) -> Result<Effects, Vec<ContentError>> {
    let Some(images) = images else {
        return Ok(Effects::default());
    };
    effect::load(images, &battle::effects(), &battle::critters())
}

/// The supports and the camp events, each loaded or its errors.
type CampTalks = (
    Result<SupportTable, Vec<ContentError>>,
    Result<Vec<CampEvent>, Vec<ContentError>>,
);

/// What camp plays: the supports and the camp events, checked against
/// the `characters`, the dialogue `scenes` and the `battles` that loaded.
fn load_camp_talks(
    characters: Option<&CharacterTable>,
    scenes: Option<&DialogueTable>,
    battles: Option<&BTreeMap<String, BattleDef>>,
) -> CampTalks {
    let supports = support::load(characters, scenes);
    let camp = camp::load(camp::CampRefs {
        characters,
        dialogue: scenes,
        battles,
    });
    (supports, camp)
}

/// The portraits in `images`; none if the images failed to load.
fn load_portraits(
    images: Option<&ImageTable>,
) -> Result<BTreeMap<String, Portrait>, Vec<ContentError>> {
    images.map_or_else(|| Ok(BTreeMap::new()), portrait::load_all)
}

/// The lessons, checked against `battles` and the guide's portrait in
/// `faces`. No battle is checked when there are none: the battles load
/// empty, without an error, when a file they need failed.
fn load_lessons(
    battles: Option<&BTreeMap<String, BattleDef>>,
    faces: Option<&BTreeMap<String, Portrait>>,
) -> Result<LessonTable, Vec<ContentError>> {
    let battles = battles.filter(|b| !b.is_empty());
    lesson::load(lesson::Refs { battles, faces })
}

/// `content` with the colour themes added, or the errors of both.
fn with_themes(
    content: Result<Content, ContentErrors>,
    themes: Result<BTreeMap<Theme, PaletteDef>, Vec<ContentError>>,
) -> Result<Content, ContentErrors> {
    match (content, themes) {
        (Ok(mut content), Ok(themes)) => {
            content.themes = themes;
            Ok(content)
        }
        (Ok(_), Err(errors)) => Err(ContentErrors(errors)),
        (Err(mut content), Err(errors)) => {
            content.0.extend(errors);
            Err(content)
        }
        (Err(content), Ok(_)) => Err(content),
    }
}

/// The English a language pack's data and dialogue text is checked
/// against ([`lang::DataText`]); `None` if a file it is read from failed
/// to load. The story files load empty, without an error, when a file
/// they depend on failed (the maps, the characters, the audio): their
/// text is then no base to check a pack on either.
fn data_text(units: &Loaded) -> Option<lang::DataText> {
    units.maps.as_ref().ok()?;
    units.characters.as_ref().ok()?;
    units.audio.as_ref().ok()?;
    Some(lang::from_tables(&lang::Tables {
        classes: units.classes.as_ref().ok()?,
        items: units.items.as_ref().ok()?,
        spells: units.spells.as_ref().ok()?,
        skills: units.skills.as_ref().ok()?,
        arts: units.arts.as_ref().ok()?,
        terrain: units.terrain.as_ref().ok()?,
        names: units.names.as_ref().ok()?,
        tips: units.tips.as_ref().ok()?,
        lessons: units.lessons.as_ref().ok()?,
        chapters: units.chapters.as_ref().ok()?,
        battles: units.battles.as_ref().ok()?,
        dialogue: units.dialogue.as_ref().ok()?,
        camp: units.camp.as_ref().ok()?,
        worldmaps: units.worldmaps.as_ref().ok()?,
    }))
}

/// The battles, chapters and New Game file, each if it loaded.
type StoryRefs<'a> = (
    Option<&'a BTreeMap<String, BattleDef>>,
    Option<&'a BTreeMap<String, ChapterDef>>,
    Option<&'a NewGameDef>,
);

/// The maps and the openings, each if it loaded.
type PlaceFiles<'a> = (
    Option<&'a BTreeMap<String, MapDef>>,
    Option<&'a BTreeMap<String, OpeningDef>>,
);

/// Adds the checks that need the maps, the openings and the story to the
/// dialogue's result: the places and openings ([`check_places`]), then who
/// is there ([`check_presence`]); and the lines written with a stand-in
/// for the player's name (none if the dialogue failed to load).
fn check_dialogue(
    scripts: Result<dialogue::Scripts, Vec<ContentError>>,
    (maps, openings): PlaceFiles,
    (battles, chapters, new_game): StoryRefs,
    (supports, camp): AwayRefs,
) -> (Result<DialogueTable, Vec<ContentError>>, dialogue::StandIns) {
    let stand_ins = scripts
        .as_ref()
        .map_or_else(|_| dialogue::StandIns::new(), |s| s.stand_ins.clone());
    let places = dialogue::PlaceRefs::new(maps, battles, chapters, supports);
    let places = places.with_openings(openings).with_camp(camp);
    let places = places.with_ambiences(ambience::ids());
    let scripts = check_stand_ins(check_places(scripts, &places));
    let table = check_presence(scripts, battles, chapters, new_game, (supports, camp));
    (table, stand_ins)
}

/// The supports and the camp events, each if it loaded: the scenes played
/// at camp, away from any battle.
type AwayRefs<'a> = (Option<&'a SupportTable>, Option<&'a Vec<CampEvent>>);

/// Adds the place checks ([`dialogue::check_places`]: every `@place` line's
/// map and tile are there, `@place battle` only in a battle's scenes) to
/// the dialogue's result.
fn check_places(
    scripts: Result<dialogue::Scripts, Vec<ContentError>>,
    places: &dialogue::PlaceRefs,
) -> Result<dialogue::Scripts, Vec<ContentError>> {
    let scripts = scripts?;
    let errors: Vec<ContentError> = scripts
        .parsed
        .iter()
        .flat_map(|scene| dialogue::check_places(scene, places))
        .collect();
    ok_unless(scripts, errors)
}

/// Adds the stand-in check ([`dialogue::missing_stand_ins`]: every speech
/// and narration line that says the player's name says what the voice
/// says instead, ticket 0754) to the dialogue's result.
fn check_stand_ins(
    scripts: Result<dialogue::Scripts, Vec<ContentError>>,
) -> Result<dialogue::Scripts, Vec<ContentError>> {
    let scripts = scripts?;
    let errors: Vec<ContentError> = scripts
        .parsed
        .iter()
        .flat_map(|scene| dialogue::missing_stand_ins(scene, &scripts.stand_ins))
        .collect();
    ok_unless(scripts, errors)
}

/// Adds the presence checks ([`dialogue::check_presence`]: nobody who may
/// be gone is shown outside an `@if` block for them, ADR-0055) to the
/// dialogue's result. Skipped when the dialogue, the battles, the
/// chapters, the New Game file, the supports or the camp events failed to
/// load.
fn check_presence(
    scripts: Result<dialogue::Scripts, Vec<ContentError>>,
    battles: Option<&BTreeMap<String, BattleDef>>,
    chapters: Option<&BTreeMap<String, ChapterDef>>,
    new_game: Option<&NewGameDef>,
    (supports, camp): AwayRefs,
) -> Result<DialogueTable, Vec<ContentError>> {
    let scripts = scripts?;
    let (Some(battles), Some(chapters), Some(new_game), Some(supports), Some(camp)) =
        (battles, chapters, new_game, supports, camp)
    else {
        return Ok(scripts.table);
    };
    let joins = scripts
        .parsed
        .iter()
        .map(|scene| (scene.scene.id.clone(), dialogue::joined(scene)))
        .collect();
    let cast = dialogue::Cast::new(new_game, battles, chapters, supports)
        .with_camp(camp)
        .with_joins(&joins, battles, chapters)
        .with_places(&worldmap::place_scenes(), battles);
    let errors: Vec<ContentError> = scripts
        .parsed
        .iter()
        .flat_map(|scene| dialogue::check_presence(scene, &cast))
        .collect();
    ok_unless(scripts.table, errors)
}

/// The items, their seals checked against `classes`, and the basic shop,
/// checked against the items.
fn load_items(
    classes: Option<&ClassTable>,
) -> (
    Result<ItemTable, Vec<ContentError>>,
    Result<BasicStock, Vec<ContentError>>,
) {
    // A seal for every tier a class promotes into, and a Reclass Seal:
    // skipped when the classes failed to load.
    let items = checked(item::load(), classes, item::check_seals);
    let basic_shop = basic_shop::load(items.as_ref().ok());
    (items, basic_shop)
}

/// Loads the tilesets, checked against the images, terrain, classes and
/// characters. Skipped (none, no errors) when one of those failed.
fn load_tilesets(
    images: Option<&ImageTable>,
    terrain: Option<&TerrainDef>,
    classes: Option<&ClassTable>,
    characters: Option<&CharacterTable>,
) -> Result<BTreeMap<String, Tileset>, Vec<ContentError>> {
    let (Some(images), Some(terrain), Some(classes), Some(characters)) =
        (images, terrain, classes, characters)
    else {
        return Ok(BTreeMap::new());
    };
    tileset::load_all(&tileset::TilesetRefs {
        images,
        terrain: &terrain.display,
        classes,
        characters,
    })
}

/// Loader results for the battles, chapters and New Game file.
type Story = (
    Result<BTreeMap<String, BattleDef>, Vec<ContentError>>,
    Result<BTreeMap<String, ChapterDef>, Vec<ContentError>>,
    Result<NewGameDef, Vec<ContentError>>,
);

/// Loads the battles, then the chapters, then the New Game file, each
/// checked against what it refers to. Each is skipped (empty, no errors)
/// when a file it depends on failed, so one broken file doesn't flood the
/// report.
fn load_story(
    maps: Option<&BTreeMap<String, MapDef>>,
    terrain: Option<&TerrainDef>,
    classes: Option<&ClassTable>,
    items: Option<&ItemTable>,
    characters: Option<&CharacterTable>,
    dialogue: Option<&DialogueTable>,
    audio: Option<&AudioManifest>,
) -> Story {
    let (
        Some(maps),
        Some(terrain),
        Some(classes),
        Some(items),
        Some(characters),
        Some(dialogue),
        Some(audio),
    ) = (maps, terrain, classes, items, characters, dialogue, audio)
    else {
        return (
            Ok(BTreeMap::new()),
            Ok(BTreeMap::new()),
            Ok(NewGameDef::default()),
        );
    };
    let refs = BattleRefs {
        maps,
        terrain: &terrain.rules,
        terrain_looks: &terrain.display,
        classes,
        items,
        characters,
        dialogue,
        audio,
    };
    let battles = battle::load_all(&refs);
    let Ok(loaded) = &battles else {
        return (battles, Ok(BTreeMap::new()), Ok(NewGameDef::default()));
    };
    let chapters = chapter::load_all(loaded, dialogue);
    let new_game = match &chapters {
        Ok(chapters) => chapter::load_new_game(chapters, characters, items),
        Err(_) => Ok(NewGameDef::default()),
    };
    (battles, chapters, new_game)
}

/// The maps ([`map::load_all`]): none if the terrain failed to load.
fn load_maps(terrain: Option<&TerrainDef>) -> Result<BTreeMap<String, MapDef>, Vec<ContentError>> {
    terrain.map_or_else(|| Ok(BTreeMap::new()), |_| map::load_all())
}

/// The light each battle names instead of its map's
/// ([`battle::load_lights`]): none if the lights failed to load.
fn load_battle_lights(
    lighting: Option<&Lighting>,
) -> Result<BTreeMap<String, String>, Vec<ContentError>> {
    lighting.map_or_else(|| Ok(BTreeMap::new()), battle::load_lights)
}

/// The combat pictures and backdrops (ADR-0056): none if the images failed
/// to load (their errors are reported once, by the image table). The
/// backdrops' terrain and lights are checked against `terrain` and
/// `lighting`, each if it loaded.
fn load_battlers(
    images: Option<&ImageTable>,
    terrain: Option<&TerrainDef>,
    lighting: Option<&Lighting>,
) -> Result<BattlerTable, Vec<ContentError>> {
    match images {
        Some(images) => battler::load_all(images, terrain.map(|t| &t.display), lighting),
        None => Ok(BattlerTable::default()),
    }
}

/// The title screen's art (ADR-0059): none if the images failed to load
/// (their errors are reported once, by the image table).
fn load_title(images: Option<&ImageTable>) -> Result<TitleArt, Vec<ContentError>> {
    match images {
        Some(images) => title::load(images),
        None => Ok(TitleArt::default()),
    }
}

/// The cinematics, checked against the battles, the music, the scenes and
/// the characters (`people`: the characters, their portraits, the names)
/// they name, and their actions against the tiles a unit can walk on
/// (`rules`: the classes and the terrain). Skipped (none, no errors) when
/// one of those failed, or when there are no battles: they failed, or
/// were skipped because what they need failed.
fn load_cinematics(
    battles: Option<&BTreeMap<String, BattleDef>>,
    audio: Option<&AudioManifest>,
    scenes: Option<&DialogueTable>,
    people: People<'_>,
    rules: Rules<'_>,
) -> Result<BTreeMap<String, CinematicDef>, Vec<ContentError>> {
    let battles = battles.filter(|b| !b.is_empty());
    let (Some(battles), Some(audio), Some(scenes)) = (battles, audio, scenes) else {
        return Ok(BTreeMap::new());
    };
    let (Some(characters), Some(portraits), Some(names)) = people else {
        return Ok(BTreeMap::new());
    };
    let (Ok(classes), Ok(terrain)) = rules else {
        return Ok(BTreeMap::new());
    };
    cinematic::load_all(cinematic::Refs {
        battles,
        audio,
        scenes,
        characters,
        portraits,
        names,
        classes,
        terrain: &terrain.rules,
    })
}

/// The openings ([`cinematic::load_openings`]): none when the maps, the
/// characters, the classes or the terrain failed to load.
fn load_openings(
    maps: Option<&BTreeMap<String, MapDef>>,
    characters: Option<&CharacterTable>,
    (classes, terrain): Rules<'_>,
) -> Result<BTreeMap<String, OpeningDef>, Vec<ContentError>> {
    let (Some(maps), Some(characters), Ok(classes), Ok(terrain)) =
        (maps, characters, classes, terrain)
    else {
        return Ok(BTreeMap::new());
    };
    cinematic::load_openings(cinematic::OpeningRefs {
        maps,
        characters,
        classes,
        terrain: &terrain.rules,
    })
}

/// The classes and the terrain as their loaders left them.
type Rules<'a> = (
    &'a Result<ClassTable, Vec<ContentError>>,
    &'a Result<TerrainDef, Vec<ContentError>>,
);

/// The characters, their portraits and the names table, each if it loaded.
type People<'a> = (
    Option<&'a CharacterTable>,
    Option<&'a BTreeMap<String, Portrait>>,
    Option<&'a Names>,
);

/// Takes a loader's value, or moves its errors into `errors` and returns a
/// default.
fn take<T: Default>(result: Result<T, Vec<ContentError>>, errors: &mut Vec<ContentError>) -> T {
    result.unwrap_or_else(|e| {
        errors.extend(e);
        T::default()
    })
}

#[cfg(test)]
mod tests;
