//! Named characters, generic unit templates and dialogue speakers
//! (`assets/data/characters.ron`).
use crate::prelude::*;

use alloc::collections::btree_map::Entry;
use alloc::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use trpg_core::{
    CharacterDef, CharacterId, ClassDef, ClassId, ClassTable, Element, Faction, ItemTable, Level,
    LoadoutDef, Pos, SpellId, StatKind, StatValue, Stats, Unit, UnitError, UnitId, WeaponKind,
    WeaponRank, is_valid_map_label,
};

use crate::bundle;
use crate::dialogue::is_id;
use crate::error::ContentError;
use crate::names::{NAMES_PATH, Names};
use crate::ron_loader::parse_ron;
use crate::terrain::line_of;

/// Path of the character file inside the asset bundle.
pub const CHARACTERS_PATH: &str = "data/characters.ron";

/// Most personal spells a character may have.
pub const MAX_PERSONAL_SPELLS: usize = 2;

/// A generic unit template: a class at a character level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenericTemplate {
    /// String id, e.g. `"test_brigand"`.
    pub id: String,
    /// The unit's class.
    pub class: ClassId,
    /// The unit's character level.
    pub level: Level,
    /// Overrides the default map label (the class name's first two letters).
    pub map_label: Option<String>,
    /// Starting loadout.
    pub loadout: LoadoutDef,
}

impl GenericTemplate {
    /// A unit made from this template (see [`Unit::generic`]), with the
    /// template's map label override and loadout applied.
    pub fn unit(
        &self,
        id: UnitId,
        classes: &ClassTable,
        items: &ItemTable,
        faction: Faction,
        pos: Pos,
    ) -> Result<Unit, UnitError> {
        let mut unit = Unit::generic(id, &self.class, classes, self.level, faction, pos)?;
        if let Some(label) = &self.map_label {
            unit.map_label.clone_from(label);
        }
        Ok(unit.with_loadout(&self.loadout, classes, items)?)
    }
}

/// The unit of named character `def` (see [`Unit::from_character`]) with its
/// starting loadout.
pub fn character_unit(
    def: &CharacterDef,
    id: UnitId,
    classes: &ClassTable,
    items: &ItemTable,
    faction: Faction,
    pos: Pos,
) -> Result<Unit, UnitError> {
    let unit = Unit::from_character(id, def, classes, faction, pos)?;
    Ok(unit.with_loadout(&def.loadout, classes, items)?)
}

/// Checks the map labels of the units placed on one map (`map`, a file
/// name for the error): two named characters of the same faction must not
/// share a label (ADR-0018). Generic units may: a map with three Brigands
/// shows three `Br`s. Returns one error per clash.
pub fn check_map_labels(map: &str, units: &[Unit]) -> Vec<ContentError> {
    let mut seen: BTreeMap<(Faction, &str), &str> = BTreeMap::new();
    let mut errors = Vec::new();
    for u in units.iter().filter(|u| u.character.is_some()) {
        match seen.get(&(u.faction, u.map_label.as_str())) {
            Some(first) => errors.push(ContentError::new(
                map,
                format!(
                    "{first} and {} are both labelled \"{}\" on the map; give one a map_label",
                    u.name, u.map_label
                ),
            )),
            None => {
                seen.insert((u.faction, u.map_label.as_str()), u.name.as_str());
            }
        }
    }
    errors
}

/// Every named character and generic template, by id, and the speakers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CharacterTable {
    /// Named characters.
    pub characters: BTreeMap<CharacterId, CharacterDef>,
    /// Generic unit templates.
    pub generics: BTreeMap<String, GenericTemplate>,
    /// Ids that may speak in dialogue but aren't units.
    pub speakers: BTreeSet<CharacterId>,
}

impl CharacterTable {
    /// Whether `id` may appear in dialogue: a named character or a speaker.
    pub fn can_speak(&self, id: &CharacterId) -> bool {
        self.characters.contains_key(id) || self.speakers.contains(id)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFile {
    characters: Vec<RawCharacter>,
    generics: Vec<RawGeneric>,
    #[serde(default)]
    speakers: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCharacter {
    id: String,
    class: String,
    level: Level,
    #[serde(default)]
    is_lord: bool,
    talent: StatKind,
    base: [StatValue; 7],
    weapon_ranks: Vec<(WeaponKind, WeaponRank)>,
    #[serde(default)]
    personal_spells: Vec<(Level, String)>,
    #[serde(default)]
    map_label: Option<String>,
    /// The innate element (`magic.md`, *Who carries which element*).
    #[serde(default)]
    element: Option<Element>,
    #[serde(default)]
    loadout: LoadoutDef,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGeneric {
    id: String,
    class: String,
    level: Level,
    #[serde(default)]
    map_label: Option<String>,
    #[serde(default)]
    loadout: LoadoutDef,
}

/// Loads and validates the embedded character file. Class references are
/// checked against `classes` when given (skipped if the class file failed to
/// load); loadouts against `classes` and `items` when both are given. A
/// named character's display name is `names`' entry for its id (its id if
/// the names table failed to load); a speaker needs an entry too.
pub fn load(
    classes: Option<&ClassTable>,
    items: Option<&ItemTable>,
    names: Option<&Names>,
) -> Result<CharacterTable, Vec<ContentError>> {
    let display = bundle::display_path(CHARACTERS_PATH);
    let source = bundle::file(CHARACTERS_PATH).ok_or_else(|| {
        vec![ContentError::new(
            &display,
            "file not found in asset bundle",
        )]
    })?;
    let table = from_source(&display, &source, classes, items, names)?;
    match bundle::test_part(CHARACTERS_PATH) {
        Some((file, source)) => {
            let part = from_source(&file, &source, classes, items, names)?;
            with_part(table, part, &display, &file, &source)
        }
        None => Ok(table),
    }
}

/// `table` (of file `story`) with the entries of `part` added: the test
/// files' characters, templates and speakers (ADR-0057), read from `file`
/// (`source`, for the errors' lines). An id that `table` has too is an
/// error, whichever of the three it is there.
pub fn with_part(
    mut table: CharacterTable,
    part: CharacterTable,
    story: &str,
    file: &str,
    source: &str,
) -> Result<CharacterTable, Vec<ContentError>> {
    let mut errors = Vec::new();
    let mut clash = |what: &str, id: &str| {
        let e = ContentError::new(file, format!("{what} \"{id}\" is already in {story}"));
        let line = line_of(source, &format!("id: \"{id}\""))
            .or_else(|| line_of(source, &format!("\"{id}\"")));
        errors.push(match line {
            Some(l) => e.at(l, None),
            None => e,
        });
    };
    for (id, def) in part.characters {
        if table.can_speak(&id) {
            clash("character", &id.0);
        } else {
            table.characters.insert(id, def);
        }
    }
    for (id, template) in part.generics {
        match table.generics.entry(id) {
            Entry::Occupied(taken) => clash("generic", taken.key()),
            Entry::Vacant(free) => {
                free.insert(template);
            }
        }
    }
    for id in part.speakers {
        if table.can_speak(&id) {
            clash("speaker", &id.0);
        } else {
            table.speakers.insert(id);
        }
    }
    if errors.is_empty() {
        Ok(table)
    } else {
        Err(errors)
    }
}

/// Parses and validates character `source`, attributing errors to `file`.
/// Reports every problem found.
pub fn from_source(
    file: &str,
    source: &str,
    classes: Option<&ClassTable>,
    items: Option<&ItemTable>,
    names: Option<&Names>,
) -> Result<CharacterTable, Vec<ContentError>> {
    let raw: RawFile = parse_ron(file, source).map_err(|e| vec![e])?;
    let mut v = Validator {
        file,
        source,
        classes,
        items,
        names,
        errors: Vec::new(),
    };
    let mut table = CharacterTable::default();
    for c in &raw.characters {
        let def = v.character(c);
        if table.characters.insert(def.id.clone(), def).is_some() {
            v.err(&c.id, format!("duplicate character id \"{}\"", c.id));
        }
    }
    let mut seen = BTreeSet::new();
    for g in &raw.generics {
        if !seen.insert(g.id.as_str()) {
            v.err(&g.id, format!("duplicate generic id \"{}\"", g.id));
        }
        let what = format!("generic \"{}\"", g.id);
        if let Some(class) = v.class(&g.id, &what, &g.class)
            && class.lord_only
        {
            v.err(&g.id, format!("{what}: class \"{}\" is lord-only", g.class));
        }
        v.level(&g.id, &what, g.level);
        v.map_label(&g.id, &what, g.map_label.as_deref());
        let template = GenericTemplate {
            id: g.id.clone(),
            class: ClassId(g.class.clone()),
            level: g.level,
            map_label: g.map_label.clone(),
            loadout: g.loadout.clone(),
        };
        if let (Some(classes), Some(items)) = (v.classes, v.items)
            && let Err(UnitError::Loadout(e)) =
                template.unit(UnitId(0), classes, items, Faction::Enemy, Pos::new(0, 0))
        {
            v.err(&g.id, format!("{what}: loadout: {e}"));
        }
        table.generics.insert(g.id.clone(), template);
    }
    for id in &raw.speakers {
        if !is_id(id) {
            v.err(
                id,
                format!("speaker \"{id}\": ids are lowercase letters, digits and _"),
            );
            continue;
        }
        let speaker = CharacterId(id.clone());
        if table.characters.contains_key(&speaker) {
            v.err(
                id,
                format!(
                    "\"{id}\" is both a character and a speaker; a character can already \
                     speak, so remove it from speakers"
                ),
            );
        } else if table.speakers.insert(speaker) {
            v.name(id, &format!("speaker \"{id}\""));
        } else {
            v.err(id, format!("duplicate speaker id \"{id}\""));
        }
    }
    if v.errors.is_empty() {
        Ok(table)
    } else {
        Err(v.errors)
    }
}

/// Collects validation errors for one character file.
struct Validator<'a> {
    file: &'a str,
    source: &'a str,
    classes: Option<&'a ClassTable>,
    items: Option<&'a ItemTable>,
    names: Option<&'a Names>,
    errors: Vec<ContentError>,
}

impl<'a> Validator<'a> {
    /// Records an error about entry `id` (positioned at its `id:` line, or
    /// for a speaker, which has none, at the first line with `"<id>"`).
    fn err(&mut self, id: &str, message: String) {
        let e = ContentError::new(self.file, message);
        let line = line_of(self.source, &format!("id: \"{id}\""))
            .or_else(|| line_of(self.source, &format!("\"{id}\"")));
        self.errors.push(match line {
            Some(l) => e.at(l, None),
            None => e,
        });
    }

    /// The class `class`, or `None` (with an error if it is unknown, and
    /// silently if the class table isn't available).
    fn class(&mut self, id: &str, what: &str, class: &str) -> Option<&'a ClassDef> {
        let classes = self.classes?;
        let def = classes.get(&ClassId(class.to_owned()));
        if def.is_none() {
            self.err(id, format!("{what}: unknown class \"{class}\""));
        }
        def
    }

    /// Checks `level` is in `1..=level_cap`.
    fn level(&mut self, id: &str, what: &str, level: Level) {
        let Some(cap) = self.classes.map(|c| c.level_cap) else {
            return;
        };
        if level < 1 || level > cap {
            self.err(id, format!("{what}: level {level} is outside 1..={cap}"));
        }
    }

    /// The display name of character `id`: its entry in the names table
    /// (an error if it has none), or `id` without a names table.
    fn name(&mut self, id: &str, what: &str) -> String {
        let Some(names) = self.names else {
            return id.to_owned();
        };
        if let Some(name) = names.get(id) {
            return name.to_owned();
        }
        self.err(
            id,
            format!(
                "{what} has no name: add \"{id}\": \"<name>\" to {}",
                bundle::display_path(NAMES_PATH)
            ),
        );
        id.to_owned()
    }

    /// Checks a map label override is exactly two letters.
    fn map_label(&mut self, id: &str, what: &str, label: Option<&str>) {
        if let Some(label) = label.filter(|l| !is_valid_map_label(l)) {
            self.err(
                id,
                format!("{what}: map_label \"{label}\" must be exactly two letters"),
            );
        }
    }

    fn character(&mut self, c: &RawCharacter) -> CharacterDef {
        let what = format!("character \"{}\"", c.id);
        let talent = c.talent;
        if talent == StatKind::Mov {
            self.err(&c.id, format!("{what}: talent can't be Mov"));
        }
        if c.personal_spells.len() > MAX_PERSONAL_SPELLS {
            self.err(
                &c.id,
                format!(
                    "{what}: {} personal spells, at most {MAX_PERSONAL_SPELLS}",
                    c.personal_spells.len()
                ),
            );
        }
        if c.is_lord && !c.personal_spells.is_empty() {
            self.err(&c.id, format!("{what}: the lord has no personal spells"));
        }
        self.level(&c.id, &what, c.level);
        self.map_label(&c.id, &what, c.map_label.as_deref());
        if c.element == Some(Element::None) {
            self.err(
                &c.id,
                format!("{what}: element None; leave the element out instead"),
            );
        }
        let class = self.class(&c.id, &what, &c.class);
        let mov = class.map_or(0, |k| k.move_points);
        let base = Stats::from_growable(c.base, mov);
        let weapon_ranks = c.weapon_ranks.iter().copied().collect();
        let def = CharacterDef {
            id: CharacterId(c.id.clone()),
            name: self.name(&c.id, &what),
            class: ClassId(c.class.clone()),
            level: c.level,
            is_lord: c.is_lord,
            talent,
            base,
            weapon_ranks,
            personal_spells: c
                .personal_spells
                .iter()
                .map(|(level, s)| (*level, SpellId(s.clone())))
                .collect(),
            map_label: c.map_label.clone(),
            element: c.element,
            loadout: c.loadout.clone(),
        };
        if let (Some(class), Some(classes)) = (class, self.classes) {
            self.against_class(&def, &what, class, &classes.hard_ceilings);
        }
        if let (Some(classes), Some(items)) = (self.classes, self.items)
            && let Err(UnitError::Loadout(e)) = character_unit(
                &def,
                UnitId(0),
                classes,
                items,
                Faction::Player,
                Pos::new(0, 0),
            )
        {
            self.err(&c.id, format!("{what}: loadout: {e}"));
        }
        def
    }

    /// Checks the character fits its starting class.
    fn against_class(
        &mut self,
        def: &CharacterDef,
        what: &str,
        class: &ClassDef,
        ceilings: &Stats,
    ) {
        let id = &def.id.0;
        if class.lord_only && !def.is_lord {
            self.err(
                id,
                format!(
                    "{what}: class \"{}\" is lord-only but is_lord is false",
                    class.id.0
                ),
            );
        }
        for kind in StatKind::GROWABLE {
            let (b, cap) = (def.base.get(kind), ceilings.get(kind));
            if b < 0 {
                self.err(id, format!("{what}: base {kind:?} {b} is negative"));
            }
            if b > cap {
                self.err(
                    id,
                    format!("{what}: base {kind:?} {b} is over the hard ceiling {cap}"),
                );
            }
        }
        for (&kind, &rank) in &def.weapon_ranks {
            if let Some(w) = class.weapon(kind).filter(|w| rank > w.max) {
                self.err(
                    id,
                    format!(
                        "{what}: {kind:?} rank {rank:?} is above the \"{}\" max rank {:?}",
                        class.id.0, w.max
                    ),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use trpg_core::{Faction, ItemId, Pos, Unit, UnitId, WeaponKind, WeaponRank};

    use super::*;

    fn classes() -> ClassTable {
        let types: Vec<String> = ["foot", "mounted", "armored", "flying"]
            .iter()
            .map(|&t| t.to_owned())
            .collect();
        crate::class::load(Some(&types)).unwrap_or_default()
    }

    fn character(id: &str, class: &str, extra: &str) -> String {
        format!(
            "        (\n            id: \"{id}\", class: \"{class}\", level: 1, talent: Spd,\n            base: (18, 5, 0, 7, 8, 3, 1), weapon_ranks: [(Sword, D)], {extra}\n        ),\n"
        )
    }

    fn file(characters: &[String], generics: &str) -> String {
        format!(
            "(\n    characters: [\n{}    ],\n    generics: [{generics}],\n)",
            characters.concat()
        )
    }

    fn items() -> ItemTable {
        crate::item::load().unwrap_or_default()
    }

    fn load_src(src: &str) -> Result<CharacterTable, Vec<ContentError>> {
        from_source("ch.ron", src, Some(&classes()), Some(&items()), None)
    }

    fn errors(src: &str) -> Vec<String> {
        load_src(src)
            .err()
            .unwrap_or_default()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn valid_file_loads() {
        let src = file(
            &[character(
                "hero",
                "swordsman",
                "personal_spells: [(1, \"fire\"), (10, \"force\")]",
            )],
            "(id: \"thug\", class: \"brigand\", level: 99)",
        );
        let t = load_src(&src);
        assert!(t.is_ok(), "{t:?}");
        let t = t.unwrap_or_default();
        let expected = CharacterDef {
            id: CharacterId("hero".into()),
            name: "hero".into(),
            class: ClassId("swordsman".into()),
            level: 1,
            is_lord: false,
            talent: StatKind::Spd,
            base: Stats::from_growable([18, 5, 0, 7, 8, 3, 1], 5),
            weapon_ranks: BTreeMap::from([(WeaponKind::Sword, WeaponRank::D)]),
            personal_spells: vec![(1, SpellId("fire".into())), (10, SpellId("force".into()))],
            map_label: None,
            element: None,
            loadout: LoadoutDef::default(),
        };
        assert_eq!(t.characters.get(&expected.id), Some(&expected));
        assert_eq!(
            t.generics.get("thug"),
            Some(&GenericTemplate {
                id: "thug".into(),
                class: ClassId("brigand".into()),
                level: 99,
                map_label: None,
                loadout: LoadoutDef::default(),
            })
        );
    }

    /// 1441: a character's innate element loads; an unknown one, or
    /// `None`, is refused.
    #[test]
    fn a_characters_element_loads_and_an_unknown_one_is_refused() {
        let src = file(&[character("hero", "swordsman", "element: Some(Oil)")], "");
        let t = load_src(&src).unwrap_or_default();
        let hero = t.characters.get(&CharacterId("hero".into()));
        assert_eq!(hero.and_then(|c| c.element), Some(Element::Oil));

        let unknown = file(&[character("hero", "swordsman", "element: Some(Mud)")], "");
        let refused = errors(&unknown);
        assert!(refused.iter().any(|e| e.contains("Mud")), "{refused:?}");

        let none = file(&[character("hero", "swordsman", "element: Some(None)")], "");
        let refused = errors(&none);
        assert!(
            refused.iter().any(|e| e.contains("element None")),
            "{refused:?}"
        );
    }

    fn names(entries: &[(&str, &str)]) -> Names {
        Names::new(
            entries
                .iter()
                .map(|&(id, name)| (id.to_owned(), name.to_owned()))
                .collect(),
        )
    }

    #[test]
    fn names_come_from_the_names_table() {
        let src = file(&[character("hero", "swordsman", "")], "");
        let table = names(&[("hero", "Corin Ashby")]);
        let t = from_source(
            "ch.ron",
            &src,
            Some(&classes()),
            Some(&items()),
            Some(&table),
        )
        .unwrap_or_default();
        let def = t.characters.get(&CharacterId("hero".into()));
        assert_eq!(def.map(|d| d.name.as_str()), Some("Corin Ashby"));
        // The character's unit carries the table's name.
        let unit = def.and_then(|d| {
            character_unit(
                d,
                UnitId(0),
                &classes(),
                &items(),
                Faction::Player,
                Pos::new(0, 0),
            )
            .ok()
        });
        assert_eq!(unit.map(|u| u.name), Some("Corin Ashby".to_owned()));
    }

    #[test]
    fn a_character_without_a_name_is_an_error() {
        let src = file(&[character("hero", "swordsman", "")], "");
        let table = names(&[("other", "Brannoc")]);
        let errors: Vec<String> = from_source(
            "ch.ron",
            &src,
            Some(&classes()),
            Some(&items()),
            Some(&table),
        )
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect();
        let names = crate::bundle::display_path(crate::names::NAMES_PATH);
        assert_eq!(
            errors,
            [format!(
                "ch.ron:4: character \"hero\" has no name: add \"hero\": \"<name>\" to {names}"
            )]
        );
    }

    /// One character, `hero` (line 4), and `speakers` on line 9.
    fn with_speakers(speakers: &str) -> String {
        file(&[character("hero", "swordsman", "")], "").replace(
            "generics: [],",
            &format!("generics: [],\n    speakers: [{speakers}],"),
        )
    }

    #[test]
    fn speakers_load_and_can_speak() {
        let table = names(&[
            ("hero", "Hero"),
            ("rowan", "Rowan Ashby"),
            ("heron_2", "Heron"),
        ]);
        let t = from_source(
            "ch.ron",
            &with_speakers("\"rowan\", \"heron_2\""),
            Some(&classes()),
            Some(&items()),
            Some(&table),
        );
        assert!(t.is_ok(), "{t:?}");
        let t = t.unwrap_or_default();
        let id = |s: &str| CharacterId(s.into());
        assert_eq!(t.speakers, BTreeSet::from([id("heron_2"), id("rowan")]));
        // Speakers aren't units.
        assert_eq!(t.characters.len(), 1);
        assert!(t.can_speak(&id("hero")));
        assert!(t.can_speak(&id("rowan")));
        assert!(t.can_speak(&id("heron_2")));
        assert!(!t.can_speak(&id("nobody")));
    }

    #[test]
    fn a_file_without_speakers_loads() {
        let t = load_src(&file(&[character("hero", "swordsman", "")], ""));
        assert!(t.is_ok(), "{t:?}");
        let t = t.unwrap_or_default();
        assert!(t.speakers.is_empty());
        assert!(t.can_speak(&CharacterId("hero".into())));
    }

    #[test]
    fn speaker_ids_are_checked() {
        assert_eq!(
            errors(&with_speakers("\"Rowan\", \"the.rival\", \"\"")),
            [
                "ch.ron:9: speaker \"Rowan\": ids are lowercase letters, digits and _",
                "ch.ron:9: speaker \"the.rival\": ids are lowercase letters, digits and _",
                "ch.ron:9: speaker \"\": ids are lowercase letters, digits and _",
            ]
        );
    }

    #[test]
    fn duplicate_speakers() {
        assert_eq!(
            errors(&with_speakers("\"rowan\", \"heron\", \"rowan\"")),
            ["ch.ron:9: duplicate speaker id \"rowan\""]
        );
    }

    #[test]
    fn a_speaker_who_is_a_character_is_an_error() {
        assert_eq!(
            errors(&with_speakers("\"rowan\", \"hero\"")),
            [
                "ch.ron:4: \"hero\" is both a character and a speaker; a character can \
                 already speak, so remove it from speakers"
            ]
        );
    }

    #[test]
    fn a_speaker_without_a_name_is_an_error() {
        let table = names(&[("hero", "Hero"), ("rowan", "Rowan Ashby")]);
        let errors: Vec<String> = from_source(
            "ch.ron",
            &with_speakers("\"rowan\", \"heron\""),
            Some(&classes()),
            Some(&items()),
            Some(&table),
        )
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect();
        let names = crate::bundle::display_path(crate::names::NAMES_PATH);
        assert_eq!(
            errors,
            [format!(
                "ch.ron:9: speaker \"heron\" has no name: add \"heron\": \"<name>\" to {names}"
            )]
        );
    }

    #[test]
    fn a_literal_name_field_is_rejected() {
        let src = file(&[character("hero", "swordsman", "")], "").replace(
            "class: \"swordsman\"",
            "name: \"Hero\", class: \"swordsman\"",
        );
        let errs = load_src(&src).err().unwrap_or_default();
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message.contains("name"), "{errs:?}");
    }

    #[test]
    fn embedded_characters_are_named_by_the_table() {
        let table = crate::names::load().unwrap_or_default();
        let t = load(Some(&classes()), Some(&items()), Some(&table)).unwrap_or_default();
        assert!(!t.characters.is_empty());
        for (id, def) in &t.characters {
            assert_eq!(Some(def.name.as_str()), table.get(&id.0));
        }
    }

    #[test]
    fn without_classes_references_are_not_checked() {
        let src = file(
            &[character("hero", "nope", "level: 0")].map(|c| c.replace("level: 1, ", "")),
            "(id: \"g\", class: \"nope\", level: 0)",
        );
        let t = from_source("ch.ron", &src, None, Some(&items()), None);
        assert!(t.is_ok(), "{t:?}");
        assert_eq!(
            t.ok()
                .and_then(|t| t.characters.values().next().map(|c| c.base.mov)),
            Some(0)
        );
    }

    #[test]
    fn syntax_and_unknown_names_are_positioned() {
        let src = file(&[character("hero", "swordsman", "")], "").replace("Spd", "Luck");
        let errs = load_src(&src).err().unwrap_or_default();
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].line, Some(4));
        assert!(errs[0].message.contains("Luck"));
    }

    #[test]
    fn unknown_classes() {
        let src = file(
            &[character("hero", "myrmidon", "")],
            "(id: \"g\", class: \"pirate\", level: 1)",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: character \"hero\": unknown class \"myrmidon\"",
                "ch.ron:8: generic \"g\": unknown class \"pirate\"",
            ]
        );
    }

    #[test]
    fn duplicate_ids() {
        let src = file(
            &[
                character("hero", "swordsman", ""),
                character("hero", "swordsman", ""),
            ],
            "(id: \"g\", class: \"brigand\", level: 1), (id: \"g\", class: \"brigand\", level: 1)",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: duplicate character id \"hero\"",
                "ch.ron:12: duplicate generic id \"g\"",
            ]
        );
    }

    /// A story file: `hero`, generic `g` and speaker `voice`.
    fn story_file() -> String {
        file(
            &[character("hero", "swordsman", "")],
            "(id: \"g\", class: \"brigand\", level: 1)",
        )
        .replace("],\n)", "],\n    speakers: [\"voice\"],\n)")
    }

    /// The story file (`ch.ron`) with the entries of `part` (`t.ron`).
    fn with_test_part(part: &str) -> Result<CharacterTable, Vec<String>> {
        let table = load_src(&story_file()).unwrap_or_default();
        from_source("t.ron", part, Some(&classes()), Some(&items()), None)
            .and_then(|loaded| with_part(table, loaded, "ch.ron", "t.ron", part))
            .map_err(|errors| errors.iter().map(ToString::to_string).collect())
    }

    /// The test files' entries are added to the story's, by id (ADR-0057).
    #[test]
    fn a_part_adds_its_characters_generics_and_speakers_by_id() {
        let part = file(
            &[character("test_hero", "swordsman", "")],
            "(id: \"test_g\", class: \"brigand\", level: 2)",
        )
        .replace("],\n)", "],\n    speakers: [\"test_voice\"],\n)");
        let table = with_test_part(&part).unwrap_or_default();
        let story = load_src(&story_file()).unwrap_or_default();
        let ids = |t: &CharacterTable| -> Vec<String> {
            let characters = t.characters.keys().map(|c| c.0.clone());
            let generics = t.generics.keys().cloned();
            let speakers = t.speakers.iter().map(|c| c.0.clone());
            characters.chain(generics).chain(speakers).collect()
        };
        assert_eq!(ids(&story), ["hero", "g", "voice"]);
        assert_eq!(
            ids(&table),
            ["hero", "test_hero", "g", "test_g", "test_voice", "voice"]
        );
        assert_eq!(table.generics["test_g"].level, 2);
        let hero = CharacterId("hero".into());
        assert_eq!(table.characters.get(&hero), story.characters.get(&hero));
        assert_eq!(table.generics["g"], story.generics["g"]);
    }

    #[test]
    fn a_part_with_an_id_of_the_story_is_an_error() {
        // A character with the id of a story character, and of a speaker;
        // a generic with a story generic's id.
        let part = file(
            &[
                character("hero", "swordsman", ""),
                character("voice", "swordsman", ""),
                character("test_hero", "swordsman", ""),
            ],
            "(id: \"g\", class: \"brigand\", level: 1)",
        );
        assert_eq!(
            with_test_part(&part),
            Err(vec![
                "t.ron:4: character \"hero\" is already in ch.ron".to_owned(),
                "t.ron:8: character \"voice\" is already in ch.ron".to_owned(),
                "t.ron:16: generic \"g\" is already in ch.ron".to_owned(),
            ])
        );
        // A speaker with the id of a story character, and of a speaker.
        let part = file(&[], "").replace(
            "],\n)",
            "],\n    speakers: [\n\"voice\",\n\"test_voice\",\n\"hero\"],\n)",
        );
        assert_eq!(
            with_test_part(&part),
            Err(vec![
                "t.ron:8: speaker \"hero\" is already in ch.ron".to_owned(),
                "t.ron:6: speaker \"voice\" is already in ch.ron".to_owned(),
            ])
        );
        // A generic may share an id with a character, as in one file.
        let part = file(&[], "(id: \"hero\", class: \"brigand\", level: 1)");
        assert!(with_test_part(&part).is_ok());
    }

    /// A part is checked like a character file before it is added.
    #[test]
    fn a_part_is_checked_like_a_character_file() {
        let part = file(&[character("test_hero", "nope", "")], "");
        assert_eq!(
            with_test_part(&part),
            Err(vec![
                "t.ron:4: character \"test_hero\": unknown class \"nope\"".to_owned()
            ])
        );
    }

    /// The embedded table has the test characters and templates only with
    /// the test files (ADR-0057).
    #[test]
    fn the_embedded_table_has_the_test_entries_only_with_the_test_files() {
        let load = || load(Some(&classes()), Some(&items()), None).unwrap_or_default();
        let (table, shipped) = (load(), bundle::story_only(load));
        let test_lord = CharacterId("test_lord".into());
        assert!(table.characters.contains_key(&test_lord));
        assert!(table.generics.contains_key("test_brigand"));
        assert!(!shipped.characters.contains_key(&test_lord));
        assert!(!shipped.generics.contains_key("test_brigand"));
        assert_eq!(shipped.characters.len() + 6, table.characters.len());
        assert_eq!(shipped.generics.len() + 3, table.generics.len());
        let test_voice = CharacterId("test_voice".into());
        assert!(table.speakers.contains(&test_voice) && !shipped.speakers.contains(&test_voice));
        assert_eq!(shipped.speakers.len() + 1, table.speakers.len());
    }

    #[test]
    fn level_range() {
        let src = file(
            &[character("a", "swordsman", "").replace("level: 1", "level: 0")],
            "(id: \"g\", class: \"brigand\", level: 100), (id: \"h\", class: \"brigand\", level: 99)",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: character \"a\": level 0 is outside 1..=99",
                "ch.ron:8: generic \"g\": level 100 is outside 1..=99",
            ]
        );
    }

    #[test]
    fn talent_is_not_mov() {
        let src = file(&[character("a", "swordsman", "")], "").replace("Spd", "Mov");
        assert_eq!(
            errors(&src),
            ["ch.ron:4: character \"a\": talent can't be Mov"]
        );
    }

    #[test]
    fn personal_spell_limits() {
        let src = file(
            &[
                character(
                    "a",
                    "swordsman",
                    "personal_spells: [(1, \"x\"), (2, \"y\"), (3, \"z\")]",
                ),
                character(
                    "lord",
                    "exile",
                    "is_lord: true, personal_spells: [(1, \"x\")]",
                ),
            ],
            "",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: character \"a\": 3 personal spells, at most 2",
                "ch.ron:8: character \"lord\": the lord has no personal spells",
            ]
        );
    }

    #[test]
    fn lord_only_classes() {
        let src = file(
            &[
                character("a", "exile", ""),
                character("lord", "exile", "is_lord: true"),
                // The lord may start in an ordinary class too.
                character("lord2", "swordsman", "is_lord: true"),
            ],
            "(id: \"g\", class: \"exile\", level: 1)",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: character \"a\": class \"exile\" is lord-only but is_lord is false",
                "ch.ron:16: generic \"g\": class \"exile\" is lord-only",
            ]
        );
    }

    #[test]
    fn base_within_hard_ceilings() {
        let src = file(
            &[character("a", "swordsman", "").replace("base: (18, 5, 0,", "base: (201, 101, -1,")],
            "",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:4: character \"a\": base Hp 201 is over the hard ceiling 200",
                "ch.ron:4: character \"a\": base Str 101 is over the hard ceiling 100",
                "ch.ron:4: character \"a\": base Mag -1 is negative",
            ]
        );
    }

    #[test]
    fn weapon_ranks_within_class_max() {
        let src = file(
            &[character("a", "swordsman", "").replace("[(Sword, D)]", "[(Sword, B), (Axe, S)]")],
            "",
        );
        // Axe isn't a swordsman kind, so its rank is kept for later.
        assert_eq!(
            errors(&src),
            ["ch.ron:4: character \"a\": Sword rank B is above the \"swordsman\" max rank C"]
        );
        let src = file(
            &[character("a", "swordsman", "").replace("[(Sword, D)]", "[(Sword, C)]")],
            "",
        );
        assert!(load_src(&src).is_ok());
    }

    #[test]
    fn map_label_overrides() {
        let src = file(
            &[
                character("a", "swordsman", "map_label: Some(\"Xy\")"),
                character("b", "swordsman", "map_label: Some(\"X\")"),
                character("c", "swordsman", "map_label: Some(\"X1\")"),
            ],
            "(id: \"g\", class: \"brigand\", level: 1, map_label: Some(\"Bg\")), \
             (id: \"h\", class: \"brigand\", level: 1, map_label: Some(\"Bgg\"))",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:8: character \"b\": map_label \"X\" must be exactly two letters",
                "ch.ron:12: character \"c\": map_label \"X1\" must be exactly two letters",
                "ch.ron:16: generic \"h\": map_label \"Bgg\" must be exactly two letters",
            ]
        );
        let src = file(
            &[character("a", "swordsman", "map_label: Some(\"Xy\")")],
            "(id: \"g\", class: \"brigand\", level: 1, map_label: Some(\"Bg\"))",
        );
        let t = load_src(&src).unwrap_or_default();
        let def = t.characters.get(&CharacterId("a".into()));
        assert_eq!(def.and_then(|d| d.map_label.as_deref()), Some("Xy"));
        let g = t.generics.get("g");
        assert_eq!(g.and_then(|g| g.map_label.as_deref()), Some("Bg"));
    }

    #[test]
    fn generic_template_units_use_the_label_override() {
        let classes = classes();
        let items = items();
        let mut t = GenericTemplate {
            id: "g".into(),
            class: ClassId("brigand".into()),
            level: 3,
            map_label: None,
            loadout: LoadoutDef::default(),
        };
        let make = |t: &GenericTemplate| {
            t.unit(UnitId(4), &classes, &items, Faction::Enemy, Pos::new(1, 2))
        };
        let expected = Unit::generic(
            UnitId(4),
            &t.class,
            &classes,
            3,
            Faction::Enemy,
            Pos::new(1, 2),
        );
        assert_eq!(make(&t), expected);
        assert_eq!(make(&t).map(|u| u.map_label), Ok("Br".to_owned()));
        t.map_label = Some("Zz".into());
        assert_eq!(make(&t).map(|u| u.map_label), Ok("Zz".to_owned()));
        t.class = ClassId("nope".into());
        assert_eq!(
            make(&t),
            Err(UnitError::UnknownClass(ClassId("nope".into())))
        );
    }

    #[test]
    fn map_label_clashes_between_named_units() {
        let classes = classes();
        let items = items();
        let t = load(Some(&classes), Some(&items), None).unwrap_or_default();
        let named = |label: &str, n: u32, faction| {
            let def = &t.characters[&CharacterId("test_knight".into())];
            Unit::from_character(UnitId(n), def, &classes, faction, Pos::new(0, 0))
                .ok()
                .map(|mut u| {
                    u.map_label = label.into();
                    u.name = format!("K{n}");
                    u
                })
        };
        let generic = |n: u32| {
            t.generics["test_brigand"]
                .unit(UnitId(n), &classes, &items, Faction::Enemy, Pos::new(0, 0))
                .ok()
        };
        let ok: Vec<Unit> = [
            named("Ab", 0, Faction::Player),
            named("Ab", 1, Faction::Enemy),
            named("Cd", 2, Faction::Player),
            generic(3),
            generic(4),
        ]
        .into_iter()
        .flatten()
        .collect();
        assert_eq!(ok.len(), 5);
        assert_eq!(
            check_map_labels("m.map", &ok),
            [] as [shuyi_assets::ContentError; 0]
        );
        let mut clash = ok;
        clash.extend(named("Ab", 5, Faction::Player));
        clash.extend(named("Ab", 6, Faction::Player));
        let msgs: Vec<String> = check_map_labels("m.map", &clash)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(
            msgs,
            [
                "m.map: K0 and K5 are both labelled \"Ab\" on the map; give one a map_label",
                "m.map: K0 and K6 are both labelled \"Ab\" on the map; give one a map_label",
            ]
        );
    }

    #[test]
    fn empty_source_is_a_syntax_error() {
        assert_eq!(load_src("").err().map(|e| e.len()), Some(1));
    }

    /// A loadout is read as the core's `LoadoutDef` (ticket 1392): what
    /// doesn't parse still names the file and the line.
    #[test]
    fn a_loadout_that_does_not_parse_names_its_line() {
        for extra in [
            "loadout: (weapons: [3])",
            "loadout: (armour: Some(4))",
            "loadout: (shield: Some(\"iron_shield\"))",
        ] {
            let errors = errors(&file(&[character("a", "swordsman", extra)], ""));
            assert_eq!(errors.len(), 1, "{extra}: {errors:?}");
            assert!(errors[0].starts_with("ch.ron:5:"), "{extra}: {errors:?}");
        }
    }

    #[test]
    fn loadouts_are_checked_against_classes_and_items() {
        let src = file(
            &[
                character("a", "swordsman", "loadout: (weapons: [\"iron_sword\"])"),
                character("b", "swordsman", "loadout: (weapons: [\"nope\"])"),
                character("c", "swordsman", "loadout: (armour: Some(\"iron_plate\"))"),
                character("d", "swordsman", "loadout: (accessory: Some(\"potion\"))"),
            ],
            "(id: \"g\", class: \"brigand\", level: 1, loadout: (weapons: [\"iron_axe\", \"iron_axe\", \"iron_axe\", \"iron_axe\"]))",
        );
        assert_eq!(
            errors(&src),
            [
                "ch.ron:8: character \"b\": loadout: unknown item \"nope\"",
                "ch.ron:12: character \"c\": loadout: the class can't wear \"iron_plate\"",
                "ch.ron:16: character \"d\": loadout: \"potion\" doesn't go in that slot",
                "ch.ron:20: generic \"g\": loadout: 4 weapons, but the class has 3 weapon slots",
            ]
        );
        // Without the item table, loadouts aren't checked.
        assert!(from_source("ch.ron", &src, Some(&classes()), None, None).is_ok());
        let t = load_src(&file(
            &[character(
                "a",
                "swordsman",
                "loadout: (weapons: [\"iron_sword\"], armour: Some(\"leather_vest\"), accessory: Some(\"speed_ring\"))",
            )],
            "",
        ))
        .unwrap_or_default();
        let def = &t.characters[&CharacterId("a".into())];
        assert_eq!(
            def.loadout,
            LoadoutDef {
                weapons: vec![ItemId::new("iron_sword")],
                armour: Some(ItemId::new("leather_vest")),
                accessory: Some(ItemId::new("speed_ring")),
            }
        );
        let unit = character_unit(
            def,
            UnitId(1),
            &classes(),
            &items(),
            Faction::Player,
            Pos::new(0, 0),
        );
        assert_eq!(
            unit.map(|u| u.loadout.equipped),
            Ok(Some(trpg_core::Equipped::Weapon(0)))
        );
    }

    /// The placeholder file loads, and every entry makes a valid unit with
    /// its loadout.
    /// Whether `unit` has something to fight with: a weapon equipped, or a
    /// learned spell (a spell-only caster equips one when a battle starts).
    fn armed(unit: &Unit) -> bool {
        unit.loadout.equipped.is_some() || !unit.learned.is_empty()
    }

    /// The characters of the files loaded, with names (the test files'
    /// here).
    fn embedded() -> CharacterTable {
        let t = load(
            Some(&classes()),
            Some(&items()),
            Some(&crate::names::load().unwrap_or_default()),
        );
        assert!(t.is_ok(), "{t:?}");
        t.unwrap_or_default()
    }

    /// The game's characters and templates (a test of the content,
    /// ADR-0118).
    #[test]
    fn the_games_cast_is_its_characters_and_speakers() {
        if bundle::skip_without_the_game() {
            return;
        }
        let t = embedded();
        let ids: Vec<&str> = t.characters.keys().map(|c| c.0.as_str()).collect();
        assert_eq!(
            ids,
            [
                "defector",
                "greywater_prior",
                "heretic",
                "hound_lieutenant",
                "hound_officer",
                "hound_sergeant",
                "keeper",
                "lead",
                "patrol_leader",
                "paymaster",
                "poacher",
                "privateer",
                "prizefighter",
                "red_captain",
                "red_veteran",
                "retainer",
                "rival",
                "sergeant",
                "shieldbearer",
                "test_archer",
                "test_knight",
                "test_lord",
                "test_mage",
                "test_rogue",
                "test_scout"
            ]
        );
        assert_eq!(t.generics.len(), 53);
        // The Chapter 1 cast (its chapter's "Cast on screen") can speak,
        // as characters or as speakers.
        for id in [
            "lead",
            "retainer",
            "sergeant",
            "poacher",
            "keeper",
            "heretic",
            "red_captain",
            "rival",
            "vowmaster",
        ] {
            assert!(t.can_speak(&CharacterId(id.into())), "{id}");
        }
    }

    #[test]
    fn embedded_characters_load_and_make_units() {
        let (classes, items) = (classes(), items());
        let t = embedded();
        let lords: Vec<&str> = t
            .characters
            .values()
            .filter(|c| c.is_lord)
            .map(|c| c.id.0.as_str())
            .collect();
        assert_eq!(lords, ["lead", "test_lord"]);
        for def in t.characters.values() {
            let unit = character_unit(
                def,
                UnitId(0),
                &classes,
                &items,
                Faction::Player,
                Pos::new(0, 0),
            );
            assert!(unit.is_ok_and(|u| armed(&u)), "{}", def.id.0);
        }
        for g in t.generics.values() {
            let unit = g.unit(UnitId(0), &classes, &items, Faction::Enemy, Pos::new(0, 0));
            assert!(unit.is_ok_and(|u| armed(&u)), "{}", g.id);
        }
        assert!(t.can_speak(&CharacterId("test_voice".into())));
        assert!(!t.can_speak(&CharacterId("test_brigand".into())));
        // The Quick Battle's caster: Fire from its class, Frost and Heal
        // of its own.
        let mage = &t.characters[&CharacterId("test_mage".into())];
        let mage = character_unit(
            mage,
            UnitId(0),
            &classes,
            &items,
            Faction::Player,
            Pos::new(0, 0),
        );
        let spells: Vec<String> =
            mage.map_or_default(|u| u.learned.iter().map(|s| s.0.clone()).collect());
        assert_eq!(spells, ["fire", "frost", "heal"]);
    }
}
