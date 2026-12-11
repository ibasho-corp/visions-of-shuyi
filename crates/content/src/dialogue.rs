//! Dialogue scripts (`assets/dialogue/*.dlg`): scenes of portraits, speech
//! and narration. The format is documented in `assets/dialogue/README.md`
//! (ADR-0005) and is the engine's (`shuyi_assets::dialogue`, ticket 1105);
//! this module adds the game's five directives ([`Stage`]: `@place`,
//! `@ambience`, `@opening`, `@dies` and `@joins`) and its rules ([`check_scene`]: the cast, portraits, the
//! lead and the music cues). Every line that shows text has a [`LineId`]
//! (ADR-0045). Lines in an `@if` block play only while a character is there
//! ([`Present`], ADR-0055); [`check_presence`] keeps those who may be gone
//! inside one.
use crate::prelude::*;

mod deaths;
mod named;
mod openings;
mod presence;
mod rules;
mod setting;
mod stand_in;

use shuyi_assets::dialogue::{self as engine, Directive, Parsed};
use trpg_core::{CharacterId, Pos};

pub use deaths::{deaths, joined, joins};
pub(crate) use named::missing as scene_missing;
#[cfg(feature = "std")]
pub(crate) use named::with_some_scenes;
pub use presence::{Cast, check_presence};
pub use rules::{FormatRules, LeadTokens};
pub use setting::{PlaceRefs, check_places};
pub(crate) use shuyi_assets::dialogue::is_id;
pub use shuyi_assets::dialogue::{
    DialogueLimits, Line, LineId, Lines, MusicLine, NARRATION_SPEAKER, PartLines, Present,
    REPLY_SPEAKER, Side, caption_key, check_duplicates, print_scene,
};
pub use stand_in::{StandIns, as_shown, missing as missing_stand_ins, stand_in, written};

use crate::audio::AudioManifest;
use crate::bundle;
use crate::character::CharacterTable;
use crate::error::ContentError;
use crate::formats;
use crate::names::Names;
use crate::portrait::PortraitTable;

/// Directory of dialogue files inside the asset bundle.
pub const DIALOGUE_DIR: &str = "dialogue";
/// File extension of dialogue files.
pub const DIALOGUE_EXTENSION: &str = ".dlg";
/// Longest text of one speech or narration line, in characters (two text
/// boxes of about 3 × 70; ADR-0011).
pub const MAX_TEXT_LEN: usize = 200;
/// Characters per line of the dialogue screen's text box.
pub const BOX_WIDTH: usize = 92;
/// Lines of text the text box shows at once: one page.
pub const BOX_LINES: usize = 3;
/// Longest text of a reply choice, in characters: it must fit the menu.
pub const MAX_OPTION_LEN: usize = 60;
/// Most text steps (speech or narration) in one reply's reaction, so the
/// scene rejoins quickly.
pub const MAX_REACTION_TEXTS: usize = 4;
/// Longest line the lead may speak outside reply choices
/// (`assets-private/story/design/setting-and-tone.md`, "Rules for writing the lead").
pub const MAX_LEAD_LINE_LEN: usize = 40;

/// The game's dialogue box and reply menu: what scripts and the language
/// packs' lines are checked against.
pub const LIMITS: DialogueLimits = DialogueLimits::new(BOX_WIDTH, BOX_LINES)
    .with_max_text(MAX_TEXT_LEN)
    .with_max_option(MAX_OPTION_LEN)
    .with_min_options(2)
    .with_max_options(3)
    .with_max_reaction_texts(MAX_REACTION_TEXTS);

/// One step of a scene, in script order: the engine's, with the game's
/// [`Stage`] directives.
pub type Step = engine::Step<Stage>;
/// One reply the lead can pick: `* <tone>: <text>`, then its reaction.
pub type ChoiceOption = engine::ChoiceOption<Stage>;
/// One scene: `@scene <id>` … `@end`.
pub type Scene = engine::Scene<Stage>;
/// Every scene of every dialogue file, by id.
pub type DialogueTable = engine::DialogueTable<Stage>;
/// A scene as written in a file, with the source lines the checks point at.
pub type ParsedScene = engine::ParsedScene<Stage>;
/// Every scene of every dialogue file, with where each was written: what
/// the checks that need the battles and the roster ([`check_presence`])
/// run on once those are loaded. Its lines show `{lead}` where a script
/// wrote a stand-in, `{lead|the exile}`; [`stand_ins`](Self::stand_ins)
/// keeps those lines as written (ticket 0754).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scripts {
    /// The scenes, by id.
    pub table: DialogueTable,
    /// The scenes as written, in file order.
    pub parsed: Vec<ParsedScene>,
    /// The lines written with a stand-in, by id, as written.
    pub stand_ins: StandIns,
}

impl Scripts {
    /// The engine's `scripts`, with `stand_ins` taken out of their lines.
    fn with(scripts: engine::Scripts<Stage>, stand_ins: StandIns) -> Self {
        Self {
            table: scripts.table,
            parsed: scripts.parsed,
            stand_ins,
        }
    }
}

/// The game's directives: what is staged around the talk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stage {
    /// `@place <map> <x>,<y>`, `@place battle <x>,<y>` (either followed by
    /// `bright <n>%`, or not) or `@place none`: the place drawn behind the
    /// talk from this line on, until the next one
    /// (`docs/design/look-and-feel.md`, *Places behind conversations*).
    Setting(PlaceLine),
    /// `@ambience <id>` or `@ambience none`: the ambience played under the
    /// talk from this line on, an id of `data/ambience.ron`'s
    /// `ambiences` ([`AmbienceLine::None`]: no bed, the music goes on), until the next
    /// `@ambience` or `@place` line (ticket 1383, `docs/design/audio.md`,
    /// *Chapter 1's beds*). Before one, a scene plays its place's bed.
    Ambience(AmbienceLine),
    /// `@opening <id>`: before the next text box, the opening of
    /// `assets/openings/<id>.ron` plays on the place (its characters move
    /// at full brightness, then the place darkens): ticket 0734.
    Opening(String),
    /// `@dies <character>`: the character leaves the army for good when
    /// the scene plays, in every mode (ticket 0319): see
    /// [`deaths`].
    Dies(CharacterId),
    /// `@joins <character>`: the character joins the army when the scene
    /// plays (a recruit on a story beat, ticket 0848;
    /// `battle-scenes-and-recruitment.md`): see [`joins`].
    Joins(CharacterId),
}

/// What a `@place` line asks for: the place behind the talk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceLine {
    /// `@place <map> <x>,<y>`: the map of `assets/maps/<map>.map`, centred
    /// on tile `at`.
    Map {
        /// The map's id (its file stem).
        map: String,
        /// The tile in the middle.
        at: Pos,
        /// How bright it is behind the talk, if the line says.
        bright: Option<Bright>,
    },
    /// `@place battle <x>,<y>`: the map of the battle the scene belongs to
    /// (its chapter's, for a chapter's intro or victory scene; the one
    /// being played, for a battle's scene), centred on tile `at`.
    Battle {
        /// The tile in the middle.
        at: Pos,
        /// How bright it is behind the talk, if the line says.
        bright: Option<Bright>,
    },
    /// `@place none`: no place, black again.
    None,
}

/// How bright a place is behind the talk when its `@place` line says so
/// (`bright 60%`; ticket 0738, the study at night, lighter than the rest):
/// a percentage from 1 to 100. A place without one is darkened as every
/// place is (`docs/design/look-and-feel.md`, *Places behind
/// conversations*).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bright(u8);

impl Bright {
    /// The word before the percentage.
    pub const WORD: &'static str = "bright";

    /// `percent`, if it is from 1 to 100.
    pub fn new(percent: u8) -> Option<Self> {
        (1..=100).contains(&percent).then_some(Self(percent))
    }

    /// The percentage.
    pub fn percent(self) -> u8 {
        self.0
    }

    /// The share of full brightness, from `0.01` to `1.0`.
    pub fn share(self) -> f32 {
        f32::from(self.0) / 100.0
    }
}

impl PlaceLine {
    /// What follows `@place` for [`PlaceLine::Battle`].
    pub const BATTLE: &'static str = "battle";
    /// What follows `@place` for [`PlaceLine::None`].
    pub const NONE: &'static str = "none";

    /// What follows `@place` in a script: `<map> <x>,<y>` or
    /// `battle <x>,<y>` (either with ` bright <n>%` if it says), or `none`.
    pub fn args(&self) -> String {
        let (place, at) = match self {
            PlaceLine::Map { map, at, .. } => (map.as_str(), at),
            PlaceLine::Battle { at, .. } => (Self::BATTLE, at),
            PlaceLine::None => return Self::NONE.to_owned(),
        };
        let bright = self.bright().map_or_else(String::new, |b| {
            format!(" {} {}%", Bright::WORD, b.percent())
        });
        format!("{place} {},{}{bright}", at.x, at.y)
    }

    /// How bright the line asks the place to be, if it says.
    pub fn bright(&self) -> Option<Bright> {
        match self {
            PlaceLine::Map { bright, .. } | PlaceLine::Battle { bright, .. } => *bright,
            PlaceLine::None => None,
        }
    }
}

/// The brightness `<n>%` (a whole number from 1 to 100, then `%`), if `s`
/// is one.
fn percent(s: &str) -> Option<Bright> {
    let n = s.strip_suffix('%')?;
    let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
    Bright::new(digits.then(|| n.parse::<u8>().ok()).flatten()?)
}

/// The tile `<x>,<y>` (two whole numbers from 0, no spaces), if `s` is one.
fn tile(s: &str) -> Option<Pos> {
    let (x, y) = s.split_once(',')?;
    let number = |n: &str| {
        let digits = !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| n.parse::<i32>().ok()).flatten()
    };
    Some(Pos::new(number(x)?, number(y)?))
}

/// `@place` with `args`: a map id and a tile (`<x>,<y>`), or `battle` and
/// a tile, either followed by `bright <n>%` or not; or `none`.
fn parse_place(args: &str) -> Parsed<Stage> {
    let args: Vec<&str> = args.split_whitespace().collect();
    let (args, bright) = match args[..] {
        [ref place @ .., Bright::WORD, n] => {
            let Some(bright) = percent(n) else {
                return Parsed::error(format!(
                    "\"{n}\" is not a brightness; write it as a percentage from 1% to 100%, \
                     e.g. \"bright 60%\""
                ));
            };
            (place, Some(bright))
        }
        ref place => (place, None),
    };
    let place = match args[..] {
        [PlaceLine::NONE] if bright.is_none() => PlaceLine::None,
        [map, at] if map != PlaceLine::NONE => {
            let Some(at) = tile(at) else {
                return Parsed::error(format!(
                    "\"{at}\" is not a tile; write it as <x>,<y>, e.g. 3,12"
                ));
            };
            if map == PlaceLine::BATTLE {
                PlaceLine::Battle { at, bright }
            } else {
                let mut parsed = Parsed::step(Stage::Setting(PlaceLine::Map {
                    map: map.into(),
                    at,
                    bright,
                }));
                if !is_id(map) {
                    parsed.errors.push(engine::bad_id(map));
                }
                return parsed;
            }
        }
        _ => {
            return Parsed::error(
                "@place needs a map id and a tile (\"@place ch01 3,12\"), or \"battle\" and \
                 a tile, either with a brightness after it or not (\"@place ch01 3,12 bright \
                 60%\"); or \"none\"",
            );
        }
    };
    Parsed::step(Stage::Setting(place))
}

/// What an `@ambience` line asks for: the bed under the talk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AmbienceLine {
    /// `@ambience <id>`: that ambience of `data/ambience.ron`.
    Bed(String),
    /// `@ambience none`: no bed.
    None,
}

impl AmbienceLine {
    /// What follows `@ambience` for [`AmbienceLine::None`].
    pub const NONE: &'static str = "none";

    /// The ambience's id; `None` for no bed.
    pub fn id(&self) -> Option<&str> {
        match self {
            AmbienceLine::Bed(id) => Some(id),
            AmbienceLine::None => None,
        }
    }
}

/// `@ambience` with `args`: one ambience id, or `none`.
fn parse_ambience(args: &str) -> Parsed<Stage> {
    let args: Vec<&str> = args.split_whitespace().collect();
    let [id] = args[..] else {
        return Parsed::error(format!(
            "@ambience needs one ambience id (one of data/ambience.ron's ambiences), or \
             \"{}\" for none",
            AmbienceLine::NONE
        ));
    };
    if id == AmbienceLine::NONE {
        return Parsed::step(Stage::Ambience(AmbienceLine::None));
    }
    let mut parsed = Parsed::step(Stage::Ambience(AmbienceLine::Bed(id.into())));
    if !is_id(id) {
        parsed.errors.push(engine::bad_id(id));
    }
    parsed
}

/// `@dies` or `@joins` (`name`) with `args`: one character id, made a
/// stage by `stage`.
fn parse_roster(name: &str, args: &str, stage: fn(CharacterId) -> Stage) -> Parsed<Stage> {
    let args: Vec<&str> = args.split_whitespace().collect();
    let [id] = args[..] else {
        return Parsed::error(format!(
            "@{name} needs one character id, e.g. \"@{name} hollis\""
        ));
    };
    let mut parsed = Parsed::step(stage(CharacterId(id.into())));
    if !is_id(id) {
        parsed.errors.push(engine::bad_id(id));
    }
    parsed
}

/// `@opening` with `args`: one opening id.
fn parse_opening(args: &str) -> Parsed<Stage> {
    let args: Vec<&str> = args.split_whitespace().collect();
    let [id] = args[..] else {
        return Parsed::error(
            "@opening needs one opening id (a file of assets/openings/, without .ron)",
        );
    };
    let mut parsed = Parsed::step(Stage::Opening(id.into()));
    if !is_id(id) {
        parsed.errors.push(engine::bad_id(id));
    }
    parsed
}

impl Directive for Stage {
    fn parse(name: &str, args: &str) -> Option<Parsed<Self>> {
        match name {
            "place" => Some(parse_place(args)),
            "ambience" => Some(parse_ambience(args)),
            "opening" => Some(parse_opening(args)),
            "dies" => Some(parse_roster(name, args, Stage::Dies)),
            "joins" => Some(parse_roster(name, args, Stage::Joins)),
            _ => None,
        }
    }

    fn print(&self) -> String {
        match self {
            Stage::Setting(place) => format!("place {}", place.args()),
            Stage::Ambience(line) => {
                format!("ambience {}", line.id().unwrap_or(AmbienceLine::NONE))
            }
            Stage::Opening(id) => format!("opening {id}"),
            Stage::Dies(character) => format!("dies {}", character.0),
            Stage::Joins(character) => format!("joins {}", character.0),
        }
    }

    fn kind(&self) -> Option<&'static str> {
        match self {
            Stage::Setting(_) => Some("place"),
            Stage::Ambience(_) => Some("ambience"),
            Stage::Opening(_) | Stage::Dies(_) | Stage::Joins(_) => None,
        }
    }
}

// engine-friction: engine#2289, moves (game 1408 deletes it)
/// Parses dialogue `source` (errors attributed to `file`) into its scenes,
/// in file order, and every syntax error found. A scene with errors in it
/// is still returned (without the broken lines), so later checks can run.
///
/// The text is plain ASCII (ADR-0045: the English source keeps to the
/// font's safe set). The engine's parser takes any character but a control
/// character, so this checks every line but a comment.
///
/// The game keeps no story variables and its `@if` takes one character id
/// (ADR-0055), so the engine's `@var`, `@set` and `@if <test>` lines are
/// refused, as they were before the engine read them (engine 2140).
pub fn parse_dlg(file: &str, source: &str) -> (Vec<ParsedScene>, Vec<ContentError>) {
    let (parsed, mut errors) = engine::parse_dlg_file(file, source);
    errors.retain(|e| !e.message.starts_with("control character U+"));
    errors.extend(not_ascii(file, source));
    let refused = |line: u32, what: &str| {
        ContentError::new(
            file,
            format!(
                "{what} isn't read by this game: it keeps no story variables, and                  @if takes one character id (ADR-0055)"
            ),
        )
        .at(line, None)
    };
    errors.extend(parsed.var_lines.values().map(|&n| refused(n, "@var")));
    for scene in &parsed.scenes {
        story_steps(&scene.scene.steps, &scene.lines, &mut |n, what| {
            errors.push(refused(n, what));
        });
    }
    errors.sort_by_key(|e| e.line);
    (parsed.scenes, errors)
}

// engine-friction: engine#2289, moves (game 1408 deletes it)
/// Calls `found` with the line of each `@set` and `@if <test>` of `steps`,
/// written at `lines`, and of the blocks among them.
fn story_steps(steps: &[Step], lines: &Lines, found: &mut impl FnMut(u32, &str)) {
    let mut blocks = lines.blocks.iter();
    for (step, &line) in steps.iter().zip(&lines.steps) {
        let parts: Vec<&[Step]> = match step {
            Step::Set { .. } => {
                found(line, "@set");
                continue;
            }
            Step::IfTest {
                then, otherwise, ..
            } => {
                found(line, "@if <test>");
                vec![then, otherwise]
            }
            Step::If {
                then, otherwise, ..
            } => vec![then, otherwise],
            Step::Choice { options } => options.iter().map(|o| &o.steps[..]).collect(),
            _ => continue,
        };
        if let Some(block) = blocks.next() {
            for (part, at) in parts.into_iter().zip(block) {
                story_steps(part, &at.lines, found);
            }
        }
    }
}

// engine-friction: engine#2289, moves (game 1408 deletes it)
/// One error per character outside printable ASCII on each line of
/// `source` but a comment, with its column; common typographic
/// punctuation gets its ASCII spelling suggested.
fn not_ascii(file: &str, source: &str) -> Vec<ContentError> {
    let mut errors = Vec::new();
    for (n, line) in (1u32..).zip(source.lines()) {
        let line = line.trim_end();
        if line.trim_start_matches(' ').starts_with('#') {
            continue;
        }
        for (column, c) in (1u32..).zip(line.chars()) {
            if (' '..='~').contains(&c) {
                continue;
            }
            let ascii = match c {
                '\u{2018}' | '\u{2019}' => Some("'"),
                '\u{201C}' | '\u{201D}' => Some("\""),
                '\u{2026}' => Some("..."),
                '\u{2014}' => Some("--"),
                '\u{2013}' => Some("-"),
                _ => None,
            };
            let message = match ascii {
                Some(ascii) => format!("non-ASCII punctuation {c:?}; use {ascii} instead"),
                None => format!("unsupported character {c:?}; dialogue text is plain ASCII"),
            };
            errors.push(ContentError::new(file, message).at(n, Some(column)));
        }
    }
    errors
}

/// Checks one scene, replaying it to know who is on screen at each line.
/// Character ids are checked against `characters`, expressions against
/// `portraits`, name tokens and names written out against `names`, and
/// `@music` cues against `audio`, when given; and where an `@opening` may
/// go.
pub fn check_scene(
    parsed: &ParsedScene,
    characters: Option<&CharacterTable>,
    portraits: Option<&PortraitTable>,
    names: Option<&Names>,
    audio: Option<&AudioManifest>,
) -> Vec<ContentError> {
    let rules = rules::Rules {
        characters,
        portraits,
        names,
        audio,
    };
    let mut errors = engine::check_scene(parsed, &rules);
    errors.extend(engine::SceneRules::scene_problems(&rules, parsed));
    errors
}

/// Loads and validates every `*.dlg` file in the bundle, keeping where
/// each scene was written. Character ids are checked against
/// `characters`, expressions against the characters' `portraits`, name
/// tokens and names written out against `names`, and `@music` cues
/// against `audio`, when given (each is skipped if its files failed to
/// load). Reports every error of every file.
pub fn load_scripts(
    characters: Option<&CharacterTable>,
    portraits: Option<&PortraitTable>,
    names: Option<&Names>,
    audio: Option<&AudioManifest>,
) -> Result<Scripts, Vec<ContentError>> {
    ScriptsLoad::start().finish(characters, portraits, names, audio)
}

/// [`load_scripts`] a scene at a time, for a front end that must hand
/// control back to its platform between them (the Playdate, ticket 1086):
/// [`ScriptsLoad::start`] reads and parses the files,
/// [`ScriptsLoad::check_next`] checks a scene ([`ScriptsLoad::unchecked`]
/// are left), and [`ScriptsLoad::finish`] gives the scripts. They and their errors are [`load_scripts`]'.
pub struct ScriptsLoad {
    /// The scenes' checks, a scene at a time.
    check: engine::ScriptsCheck<Stage>,
    /// The problems found reading the files.
    errors: Vec<ContentError>,
    /// The lines written with a stand-in, taken out of the scenes.
    stand_ins: StandIns,
}

impl ScriptsLoad {
    // engine-friction: engine#2233, moves (game 1186 deletes it)
    /// Reads and parses every `*.dlg` file in the bundle.
    pub fn start() -> Self {
        let mut files = Vec::new();
        let mut errors = Vec::new();
        for result in formats::install()
            .load_each::<engine::DialogueFile<Stage>>(bundle::install(), DIALOGUE_DIR)
            .into_values()
        {
            match result {
                Ok(file) => files.push(file),
                Err(e) => errors.extend(e),
            }
        }
        Self::of(files, errors)
    }

    /// The check of `files`, each line's stand-ins taken out first, with
    /// `errors` (those found reading them).
    fn of(mut files: Vec<engine::DialogueFile<Stage>>, errors: Vec<ContentError>) -> Self {
        let mut stand_ins = StandIns::new();
        for scene in files.iter_mut().flat_map(|file| &mut file.scenes) {
            stand_ins.extend(stand_in::take(scene));
        }
        Self {
            check: engine::ScriptsCheck::new(files),
            errors,
            stand_ins,
        }
    }

    /// How many scenes are left to check.
    pub fn unchecked(&self) -> usize {
        self.check.unchecked()
    }

    /// Checks the next scene against the tables, as [`load_scripts`] does,
    /// if one is left.
    pub fn check_next(
        &mut self,
        characters: Option<&CharacterTable>,
        portraits: Option<&PortraitTable>,
        names: Option<&Names>,
        audio: Option<&AudioManifest>,
    ) {
        let rules = rules::Rules {
            characters,
            portraits,
            names,
            audio,
        };
        self.check.check_next(&rules);
    }

    /// The [`Scripts`], the scenes not checked yet checked first, or every
    /// problem with them, ordered by file and line.
    ///
    /// # Errors
    ///
    /// Every problem found, reading the files and checking the scenes.
    pub fn finish(
        self,
        characters: Option<&CharacterTable>,
        portraits: Option<&PortraitTable>,
        names: Option<&Names>,
        audio: Option<&AudioManifest>,
    ) -> Result<Scripts, Vec<ContentError>> {
        let rules = rules::Rules {
            characters,
            portraits,
            names,
            audio,
        };
        let mut errors = self.errors;
        match self.check.finish(&rules) {
            Ok(scripts) if errors.is_empty() => Ok(Scripts::with(scripts, self.stand_ins)),
            result => {
                errors.extend(result.err().unwrap_or_default());
                errors.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
                Err(errors)
            }
        }
    }
}

/// Parses and validates dialogue files given as `(file name, source)`
/// pairs. Reports every problem, ordered by file and line. Who may be gone
/// when a scene plays isn't checked here: [`check_presence`] needs the
/// battles and the roster.
pub fn from_sources<F: AsRef<str>, S: AsRef<str>>(
    files: &[(F, S)],
    characters: Option<&CharacterTable>,
    portraits: Option<&PortraitTable>,
    names: Option<&Names>,
    audio: Option<&AudioManifest>,
) -> Result<DialogueTable, Vec<ContentError>> {
    scripts_from_sources(files, characters, portraits, names, audio).map(|s| s.table)
}

// engine-friction: engine#2289, moves (game 1408 deletes it)
/// [`from_sources`], keeping where each scene was written.
pub fn scripts_from_sources<F: AsRef<str>, S: AsRef<str>>(
    files: &[(F, S)],
    characters: Option<&CharacterTable>,
    portraits: Option<&PortraitTable>,
    names: Option<&Names>,
    audio: Option<&AudioManifest>,
) -> Result<Scripts, Vec<ContentError>> {
    let mut errors = Vec::new();
    let files = files
        .iter()
        .map(|(file, source)| {
            let (scenes, e) = parse_dlg(file.as_ref(), source.as_ref());
            errors.extend(e);
            engine::DialogueFile::new(scenes)
        })
        .collect();
    ScriptsLoad::of(files, errors).finish(characters, portraits, names, audio)
}

#[cfg(test)]
mod tests;
