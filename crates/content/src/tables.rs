//! The table list (ticket 1236): one row per table of [`Content`], in the
//! group of when it loads. The rows write [`Content`]'s fields, the
//! loader results [`load`](crate::load) keeps before the dialogue
//! ([`Early`]) and after it ([`Late`]), all of them together ([`Loaded`]),
//! and [`assemble`], which takes each into the content. A new table is a
//! row here and its loader.

use super::{
    AiWeights, AmbienceTable, Arc, ArtTable, AudioManifest, BTreeMap, BasicStock, BattleDef,
    BattlerTable, CampEvent, ChapterDef, CharacterTable, CinematicDef, ClassTable, Credits,
    DialogueTable, Effects, FontAtlasDef, ImageTable, ItemTable, KeymapDef, Lang, LessonTable,
    Lighting, MapDef, Names, NewGameDef, OpeningDef, PaletteDef, Portrait, SkillTable, SpellLooks,
    SpellTable, String, SupportTable, TerrainDef, Theme, Tileset, TipTable, TitleArt, Vec,
    WorldMapDef, dialogue, frames, guide_picture,
};

/// Writes the content's structs and [`assemble`] from the rows: `early`
/// tables load before the dialogue, `late` ones after it, and `after`
/// ones are filled in once the rest is assembled (they start at their
/// default). Each `early` and `late` row is a [`Loading`] result until
/// [`assemble`] takes it, in the rows' order.
macro_rules! tables {
    (
        early { $( $(#[$em:meta])* $e:ident: $et:ty, )* }
        late { $( $(#[$lm:meta])* $l:ident: $lt:ty, )* }
        after { $( $(#[$am:meta])* $a:ident: $at:ty, )* }
    ) => {
        /// All validated game content.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct Content {
            $( $(#[$em])* pub $e: $et, )*
            $( $(#[$lm])* pub $l: $lt, )*
            $( $(#[$am])* pub $a: $at, )*
        }

        /// The loader results before the dialogue: what the scripts are
        /// checked against, and what loads without them.
        pub(crate) struct Early {
            $( pub(crate) $e: $crate::Loading<$et>, )*
        }

        /// The loader results after the dialogue.
        pub(crate) struct Late {
            $( pub(crate) $l: $crate::Loading<$lt>, )*
        }

        /// Every loader's result.
        pub(crate) struct Loaded {
            $( pub(crate) $e: $crate::Loading<$et>, )*
            $( pub(crate) $l: $crate::Loading<$lt>, )*
        }

        impl Loaded {
            /// The results before the dialogue and after it, together.
            pub(crate) fn new(early: Early, late: Late) -> Self {
                Self {
                    $( $e: early.$e, )*
                    $( $l: late.$l, )*
                }
            }
        }

        /// Combines each loader's result into [`Content`], collecting the
        /// errors of every loader that failed.
        pub(crate) fn assemble(units: Loaded) -> Result<Content, $crate::ContentErrors> {
            let mut errors = $crate::prelude::Vec::new();
            let content = Content {
                $( $e: $crate::take(units.$e, &mut errors), )*
                $( $l: $crate::take(units.$l, &mut errors), )*
                $( $a: <$at as Default>::default(), )*
            };
            $crate::ok_unless(content, errors).map_err($crate::ContentErrors)
        }
    };
}

tables! {
    early {
        /// Named colours of the default theme (ADR-0012).
        palette: PaletteDef,
        /// Terrain rules and looks.
        terrain: TerrainDef,
        /// Battle maps by id (file stem).
        maps: BTreeMap<String, MapDef>,
        /// The class tree and progression tables.
        classes: ClassTable,
        /// Items and item rules.
        items: ItemTable,
        /// What the Preparations shop sells, and from when (ticket 0443).
        basic_shop: BasicStock,
        /// The lights a map can be in (ADR-0058).
        lighting: Lighting,
        /// Display names by name id (ticket 0709).
        names: Names,
        /// The light a battle is fought in instead of its map's, by battle
        /// id, for the battles that name one. Look data: it isn't in the
        /// [`BattleDef`].
        battle_lights: BTreeMap<String, String>,
        /// Named characters and generic unit templates.
        characters: CharacterTable,
        /// Spells.
        spells: SpellTable,
        /// How each spell looks and sounds in a fight. Look data: it isn't in
        /// the [`SpellTable`].
        spell_looks: SpellLooks,
        /// Class skills.
        skills: SkillTable,
        /// Combat Arts.
        arts: ArtTable,
        /// Every other image in the bundle, by path, with its size (ADR-0038).
        images: ImageTable,
        /// Sound and music cues, pools and credits (ADR-0026).
        audio: AudioManifest,
        /// Character portraits by character id (file stem).
        portraits: BTreeMap<String, Portrait>,
        /// Combat pictures and the backdrops behind them (ADR-0056).
        battlers: BattlerTable,
        /// The title screen's logo and backdrops (ADR-0059).
        title: TitleArt,
    }
    late {
        /// Key bindings for every layout, and repeat timings (ADR-0015).
        keymap: KeymapDef,
        /// Font atlas layout; the image is `bundle::bytes(font::ATLAS_PNG_PATH)`.
        font: FontAtlasDef,
        /// What sprite map skins paint battle maps with, by id (ADR-0038).
        tilesets: BTreeMap<String, Tileset>,
        /// Dialogue scenes by id.
        dialogue: DialogueTable,
        /// The dialogue lines written with a stand-in for the player's name,
        /// as written, by line id: what the voice says (ticket 0754,
        /// [`dialogue::written`]).
        stand_ins: dialogue::StandIns,
        /// The AI's numbers.
        ai: AiWeights,
        /// One-time contextual tips.
        tips: TipTable,
        /// Checklist lessons (ticket 0456).
        lessons: LessonTable,
        /// Every third-party work, for the credits screen (ticket 0808).
        credits: Credits,
        /// The windows' picture frames whose pictures this build has (ticket
        /// 1380): none without the bought art.
        frames: frames::UiFrames,
        /// The effects that drift over the battle map, and each battle's
        /// (ticket 1316).
        effects: Effects,
        /// Battles by id (file stem).
        battles: BTreeMap<String, BattleDef>,
        /// Chapters by id (file stem).
        chapters: BTreeMap<String, ChapterDef>,
        /// How a new game starts.
        new_game: NewGameDef,
        /// Support rules and pairs (ticket 1002).
        supports: SupportTable,
        /// Camp events, in the order camp lists them (ticket 1003).
        camp: Vec<CampEvent>,
        /// Cinematics by id (file stem), ADR-0060.
        cinematics: BTreeMap<String, CinematicDef>,
        /// The openings a conversation's script may ask for, by id (file
        /// stem): ticket 0734, ADR-0076.
        openings: BTreeMap<String, OpeningDef>,
        /// World maps by id (file stem), one an act (ticket 1007, ADR-0099).
        worldmaps: BTreeMap<String, WorldMapDef>,
        /// The places' sound beds and what plays which (ticket 1332).
        ambience: AmbienceTable,
        /// English screen text and the language packs (ADR-0045).
        lang: Arc<Lang>,
    }
    after {
        /// The palette of every colour theme (ticket 0806), the default's too.
        themes: BTreeMap<Theme, PaletteDef>,
        /// The pictures of Guides' topics (ticket 0469).
        guide_pictures: guide_picture::GuidePictures,
    }
}

#[cfg(test)]
mod tests {
    /// A table list of fixture tables, to show a table is one row.
    mod fixture {
        use crate::prelude::*;

        tables! {
            early {
                /// A table loaded before the dialogue.
                count: u32,
            }
            late {
                /// A table loaded after it.
                word: String,
            }
            after {
                /// A table filled in once the rest is assembled.
                extra: u8,
            }
        }
    }

    use super::super::{ContentError, ContentErrors};
    use crate::prelude::*;
    use fixture::{Content, Early, Late, Loaded, assemble};

    fn units(
        count: Result<u32, Vec<ContentError>>,
        word: Result<String, Vec<ContentError>>,
    ) -> Loaded {
        Loaded::new(Early { count }, Late { word })
    }

    #[test]
    fn a_table_is_one_row_and_its_loader() {
        let content = assemble(units(Ok(3), Ok("hi".to_owned())));
        let expected = Content {
            count: 3,
            word: "hi".to_owned(),
            extra: 0,
        };
        assert_eq!(content, Ok(expected));
    }

    #[test]
    fn assemble_reports_every_rows_errors_in_the_rows_order() {
        let e = |f: &str| vec![ContentError::new(f, "bad")];
        let both = assemble(units(Err(e("count")), Err(e("word"))));
        let mut all = e("count");
        all.extend(e("word"));
        assert_eq!(both, Err(ContentErrors(all)));
        let one = assemble(units(Ok(3), Err(e("word"))));
        assert_eq!(one, Err(ContentErrors(e("word"))));
    }
}
