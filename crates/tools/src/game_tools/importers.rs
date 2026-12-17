//! The game's content kinds as `import` and `patch` read them (ticket
//! 1497): a battle, a world map, a world map's skirmish pool, the class
//! table and the item table, each through `trpg-content`'s loader of one
//! file, its errors with their lines. A patch that leaves one of them
//! unreadable is refused and writes nothing.
//!
//! A battle, a world map and a pool are checked against the game's other
//! files as the game loads them (a battle's map, its characters), so a
//! kind reads only a file of its own folder (`battles/`), named by its id.
//! The rules across files that a patch of one file breaks in another stay
//! `cargo shuyi check`'s.
//!
//! A map (`.map`) is edited through the value the game's map format reads,
//! and written back keeping the file's comments (ticket 1526). A script
//! (`.dlg`) is read as the game's dialogue and never written: dialogue
//! writing is paused (AGENTS.md rule 3), and the engine's own dialogue
//! kind, which `patch` would write through the engine's checks only, reads
//! none of the game's.

use std::fmt::Debug;
use std::marker::PhantomData;
use std::path::Path;
use std::sync::OnceLock;

use shuyi_assets::dialogue::{DialogueFile, NoDirective};
use shuyi_assets::error::line_of;
use shuyi_assets::format::{AssetKind, AssetPath, DecodeCx, Format, TEXT_MAX_BYTES, text};
use shuyi_cli::prelude::Importers;
use trpg_content::dialogue::Stage;
use trpg_content::formats::Table;
use trpg_content::map::GameMap;
use trpg_content::worldmap::{WorldMapDef, WorldRefs};
use trpg_content::{Content, ContentError, battle, class, skirmish, worldmap};
use trpg_core::{BattleDef, ClassTable, ItemTable, SkirmishRules};

/// The engine's kinds and the game's: its configured standard formats,
/// those of its own kinds, and the kinds of its content files.
pub fn importers() -> Importers {
    let mut importers = Importers::standard();
    // The game's formats register on the standard ones once: a test of
    // `trpg-content` checks none is refused.
    let _ = trpg_content::formats::register(&mut importers.formats);
    for registered in [
        importers.formats.register(ContentRon::<Battle>::default()),
        importers
            .formats
            .register(ContentRon::<WorldMap>::default()),
        importers.formats.register(ContentRon::<Pool>::default()),
        importers.formats.register(ContentRon::<Classes>::default()),
        importers.formats.replace(NoScriptEdits).map(drop),
    ] {
        debug_assert!(registered.is_ok(), "{registered:?}");
    }
    let terrain = trpg_content::terrain::TerrainDef::load(None).unwrap_or_default();
    let maps = trpg_content::map::text_format(terrain.display);
    importers
        .kind::<Battle>(|b| {
            let b = &b.0;
            format!(
                "{} on {}, {} player slots, {} enemies, {} reinforcements",
                b.id,
                b.map.name,
                b.player_slots.len(),
                b.enemies.len(),
                b.reinforcements.len()
            )
        })
        .kind::<WorldMap>(|w| {
            let map = &w.0.map;
            format!("{} places, {} roads", map.nodes.len(), map.roads.len())
        })
        .kind::<Pool>(|p| {
            let p = &p.0;
            format!("{} battles, {} rewards", p.pool.len(), p.rewards.len())
        })
        .kind::<Classes>(|c| format!("{} classes", c.0.classes.len()))
        .kind::<Table<ItemTable>>(|t| format!("{} items", t.0.items.len()))
        .kind_written_back::<GameMap>(
            |m| {
                let (w, h) = (m.tiles.width(), m.tiles.height());
                format!("{w}×{h}, {} features", m.features.len())
            },
            move |_, source, map| maps.write_back(source, map).map_err(|e| e.to_string()),
        )
        .kind::<DialogueFile<Stage>>(|d| format!("{} scenes", d.scenes.len()))
}

/// The engine's dialogue format, in the game's tools: it reads no file, so
/// `patch` can't write a game script through the engine's checks alone
/// (ADR-0045's ASCII rule is the game's). The game's own dialogue kind
/// reads them, and has no way to write one.
pub(super) struct NoScriptEdits;

impl Format for NoScriptEdits {
    type Asset = DialogueFile<NoDirective>;

    fn id(&self) -> &'static str {
        "dlg"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["dlg"]
    }

    fn max_bytes(&self) -> usize {
        TEXT_MAX_BYTES
    }

    fn decode(
        &self,
        file: &AssetPath,
        _bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<Self::Asset, Vec<ContentError>> {
        Err(vec![ContentError::new(
            file.shown(),
            "the game's scripts are read as its dialogue, never edited by a tool: \
             dialogue writing is paused (AGENTS.md rule 3)",
        )])
    }
}

/// A content file of one folder, read by its loader against the game's
/// other files.
trait ContentKind: AssetKind + Debug + Sized {
    /// The folder its files are in (`battles`), or the one file it is
    /// (`classes.ron`).
    const WHERE: Where;

    /// The file `file`'s `source`, its id `id`, as the game loads it.
    fn read(
        file: &str,
        id: &str,
        source: &str,
        content: &Content,
    ) -> Result<Self, Vec<ContentError>>;
}

/// Where a kind's files are.
#[derive(Debug, Clone, Copy)]
enum Where {
    /// Every file of this folder.
    Folder(&'static str),
    /// This file, in this folder.
    File(&'static str, &'static str),
}

/// A battle file (`battles/<id>.ron`).
#[derive(Debug)]
pub struct Battle(pub BattleDef);

/// A world map file (`worldmaps/<id>.ron`).
#[derive(Debug)]
pub struct WorldMap(pub WorldMapDef);

/// A world map's random pool (`skirmishes/<world-map-id>.ron`).
#[derive(Debug)]
pub struct Pool(pub SkirmishRules);

/// The class table (`data/classes.ron`).
#[derive(Debug)]
pub struct Classes(pub ClassTable);

impl AssetKind for Battle {
    const NAME: &str = "battle";
}

impl AssetKind for WorldMap {
    const NAME: &str = "world map";
}

impl AssetKind for Pool {
    const NAME: &str = "skirmish pool";
}

impl AssetKind for Classes {
    const NAME: &str = "class table";
}

impl ContentKind for Battle {
    const WHERE: Where = Where::Folder(battle::BATTLES_DIR);

    fn read(
        file: &str,
        id: &str,
        source: &str,
        content: &Content,
    ) -> Result<Self, Vec<ContentError>> {
        battle::from_source(file, id, source, &content.battle_refs()).map(Self)
    }
}

impl ContentKind for WorldMap {
    const WHERE: Where = Where::Folder(worldmap::WORLDMAPS_DIR);

    fn read(
        file: &str,
        id: &str,
        source: &str,
        content: &Content,
    ) -> Result<Self, Vec<ContentError>> {
        worldmap::from_source(file, id, source, world_refs(content)).map(Self)
    }
}

impl ContentKind for Pool {
    const WHERE: Where = Where::Folder("skirmishes");

    fn read(
        file: &str,
        _id: &str,
        source: &str,
        content: &Content,
    ) -> Result<Self, Vec<ContentError>> {
        skirmish::from_source(file, source, world_refs(content)).map(Self)
    }
}

impl ContentKind for Classes {
    const WHERE: Where = Where::File("data", "classes.ron");

    fn read(
        file: &str,
        _id: &str,
        source: &str,
        content: &Content,
    ) -> Result<Self, Vec<ContentError>> {
        let movement = &content.terrain.rules.movement_types;
        class::from_source(file, source, Some(movement)).map(Self)
    }
}

/// What a world map and its pool are checked against.
fn world_refs(content: &Content) -> WorldRefs<'_> {
    WorldRefs {
        battles: &content.battles,
        chapters: &content.chapters,
        dialogue: &content.dialogue,
        characters: &content.characters,
        items: &content.items,
        audio: &content.audio,
    }
}

/// The game's files as it loads them, once: what a content file is checked
/// against.
fn content() -> Result<&'static Content, String> {
    static CONTENT: OnceLock<Result<Content, String>> = OnceLock::new();
    CONTENT
        .get_or_init(|| trpg_content::load_embedded().map_err(|e| e.to_string()))
        .as_ref()
        .map_err(|e| format!("the game's files don't load, so it can't be checked: {e}"))
}

/// A content kind's RON file.
struct ContentRon<K>(PhantomData<fn() -> K>);

impl<K> Default for ContentRon<K> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<K: ContentKind> Format for ContentRon<K> {
    type Asset = K;

    fn id(&self) -> &'static str {
        "ron"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["ron"]
    }

    fn max_bytes(&self) -> usize {
        TEXT_MAX_BYTES
    }

    fn decode(
        &self,
        file: &AssetPath,
        bytes: &[u8],
        _cx: &DecodeCx<'_>,
    ) -> Result<K, Vec<ContentError>> {
        let shown = file.shown();
        let path = Path::new(shown);
        let folder = path
            .parent()
            .and_then(Path::file_name)
            .and_then(|f| f.to_str());
        let here = match K::WHERE {
            Where::Folder(dir) => folder == Some(dir),
            Where::File(dir, name) => folder == Some(dir) && file.name() == name,
        };
        if !here {
            let at = match K::WHERE {
                Where::Folder(dir) => format!("a file of a {dir}/ folder"),
                Where::File(dir, name) => format!("{dir}/{name}"),
            };
            return Err(vec![ContentError::new(
                shown,
                format!("not a {}: that is {at}", K::NAME),
            )]);
        }
        let source = text(file, bytes)?;
        let content = content().map_err(|e| vec![ContentError::new(shown, e)])?;
        K::read(shown, file.stem(), source, content)
            .map_err(|errors| errors.into_iter().map(|e| placed(e, source)).collect())
    }
}

/// `error` with a line: its own, else the first line of `source` holding
/// a piece its message quotes (`"brigand"`, `(99, 99)`). The loaders check
/// a value after it is read, where its line is gone; `patch` and `import`
/// answer each problem at its line.
pub(super) fn placed(error: ContentError, source: &str) -> ContentError {
    if error.line.is_some() {
        return error;
    }
    let line = quoted(&error.message)
        .into_iter()
        .find_map(|piece| line_of(source, piece));
    match line {
        Some(line) => error.at(line, None),
        None => error,
    }
}

/// The pieces of `message` it quotes from a file: each `"…"` and each
/// `(…)`, in order.
pub(super) fn quoted(message: &str) -> Vec<&str> {
    let mut pieces = Vec::new();
    let mut rest = message;
    while let Some(start) = rest.find(['"', '(']) {
        let close = if rest[start..].starts_with('"') {
            '"'
        } else {
            ')'
        };
        let Some(len) = rest[start + 1..].find(close) else {
            break;
        };
        let end = start + 1 + len + 1;
        pieces.push(&rest[start..end]);
        rest = &rest[end..];
    }
    pieces
}
