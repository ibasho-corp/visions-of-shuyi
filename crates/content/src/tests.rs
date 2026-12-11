//! The content loader's unit tests (moved out of `lib.rs` by ticket 1236).

use super::*;
use alloc::borrow::Cow;

fn ok_terrain() -> Result<TerrainDef, Vec<ContentError>> {
    TerrainDef::load(crate::palette::load().ok().as_ref())
}

#[test]
fn a_maps_look_is_its_files_until_its_terrain_changes() {
    let mut content = load_embedded().unwrap();
    let map = content.maps["test_small"].map.clone();
    // The test map names no look.
    assert_eq!(content.map_look(&map), MapLook::default());
    let mut indoor = MapLook::default();
    indoor.tiles = "indoor".to_owned();
    if let Some(def) = content.maps.get_mut("test_small") {
        def.look = indoor.clone();
    }
    assert_eq!(content.map_look(&map), indoor);
    // A map that is no file's (here: another name) has the look of a
    // map that names none.
    let mut other = map;
    other.name = "Elsewhere".to_owned();
    assert_eq!(content.map_look(&other), MapLook::default());
}

#[test]
fn a_battles_look_is_its_maps_in_its_own_light_if_it_names_one() {
    let mut content = load_embedded().unwrap();
    let battle = content.battles["test"].clone();
    let dusk = MapLook::new("indoor", "dusk");
    for def in content.maps.values_mut().filter(|d| d.map == battle.map) {
        def.look = dusk.clone();
    }
    // The test battle's file names noon: fought at noon on a dusk map.
    let noon = Some("noon".to_owned());
    assert_eq!(content.battle_lights.get("test"), noon.as_ref());
    let look = content.battle_look(&battle);
    assert_eq!(
        (look.tiles.as_str(), look.light.as_str()),
        ("indoor", "noon")
    );
    // No light of its own: its map's.
    assert_eq!(content.battle_lights.remove("test"), noon);
    assert_eq!(content.battle_look(&battle), dusk);
    // Its own light, on its map's tiles; another battle's is not its.
    content
        .battle_lights
        .insert("other".to_owned(), "noon".to_owned());
    assert_eq!(content.battle_look(&battle), dusk);
    content
        .battle_lights
        .insert("test".to_owned(), "night".to_owned());
    let look = content.battle_look(&battle);
    assert_eq!(
        (look.tiles.as_str(), look.light.as_str()),
        ("indoor", "night")
    );
}

#[test]
fn battle_lights_are_read_when_the_lights_loaded() {
    let lights = lighting::load().ok();
    let read = load_battle_lights(lights.as_ref()).unwrap();
    assert_eq!(read.get("test").map(String::as_str), Some("noon"));
    assert_eq!(load_battle_lights(None), Ok(BTreeMap::new()));
}

#[test]
fn the_shipped_maps_and_battles_name_lights_that_exist() {
    let content = load_embedded().unwrap();
    for def in content.maps.values() {
        assert!(content.lighting.get(&def.look.light).is_some());
    }
    for light in content.battle_lights.values() {
        assert!(content.lighting.get(light).is_some());
    }
    // The test map is at noon.
    assert_eq!(content.maps["test_small"].look.light, lighting::NOON);
}

#[test]
fn a_maps_unknown_light_is_one_of_the_map_errors() {
    let lights = lighting::load().ok();
    let mut odd = ok_maps().unwrap_or_default();
    if let Some(def) = odd.get_mut("test_small") {
        def.look.light = "midnight".to_owned();
    }
    assert_eq!(
        checked(ok_maps(), lights.as_ref(), map::check_lights),
        ok_maps()
    );
    let errors = checked(Ok(odd), lights.as_ref(), map::check_lights)
        .err()
        .unwrap_or_default();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].file, "assets-test/maps/test_small.map");
    assert!(errors[0].message.contains("\"midnight\""), "{errors:?}");
}

/// What a check finds when the result and what it is checked against
/// loaded.
fn found(
    result: Result<u32, Vec<ContentError>>,
    dep: Option<u32>,
) -> Result<u32, Vec<ContentError>> {
    checked(result, dep, |v, d| {
        (v != &d)
            .then(|| ContentError::new("t", "differs"))
            .into_iter()
            .collect()
    })
}

#[test]
fn a_check_runs_when_the_result_and_its_dependency_loaded() {
    assert_eq!(found(Ok(1), Some(1)), Ok(1));
    assert_eq!(
        found(Ok(1), Some(2)),
        Err(vec![ContentError::new("t", "differs")])
    );
}

#[test]
fn a_check_is_skipped_when_its_dependency_failed() {
    assert_eq!(found(Ok(1), None), Ok(1));
}

#[test]
fn a_check_is_skipped_when_the_result_failed() {
    let failed = Err(vec![ContentError::new("r", "bad")]);
    assert_eq!(found(failed.clone(), Some(2)), failed);
}

#[test]
fn ok_unless_is_the_value_without_errors() {
    assert_eq!(ok_unless(1, Vec::new()), Ok(1));
    let errors = vec![ContentError::new("e", "bad")];
    assert_eq!(ok_unless(1, errors.clone()), Err(errors));
}

fn ok_maps() -> Result<BTreeMap<String, MapDef>, Vec<ContentError>> {
    map::load_all()
}

fn ok_classes() -> Result<ClassTable, Vec<ContentError>> {
    class::load(Some(&ok_terrain().unwrap_or_default().rules.movement_types))
}

fn ok_characters() -> Result<CharacterTable, Vec<ContentError>> {
    character::load(
        ok_classes().ok().as_ref(),
        item::load().ok().as_ref(),
        names::load().ok().as_ref(),
    )
}

fn ok_spells() -> Result<SpellTable, Vec<ContentError>> {
    spell::load(Some(&ok_terrain().unwrap_or_default().display))
}

fn ok_skills() -> Result<SkillTable, Vec<ContentError>> {
    skill::load()
}

fn ok_battlers() -> Result<BattlerTable, Vec<ContentError>> {
    battler::load_all(&crate::image::load().unwrap_or_default(), None, None)
}

fn ok_title() -> Result<TitleArt, Vec<ContentError>> {
    title::load(&crate::image::load().unwrap_or_default())
}

fn ok_openings() -> Result<BTreeMap<String, OpeningDef>, Vec<ContentError>> {
    let (maps, cast) = (load_maps(ok_terrain().as_ref().ok()), ok_characters());
    let (classes, terrain) = (ok_classes(), ok_terrain());
    load_openings(maps.as_ref().ok(), cast.as_ref().ok(), (&classes, &terrain))
}

fn ok_cinematics() -> Result<BTreeMap<String, CinematicDef>, Vec<ContentError>> {
    let faces = ok_portraits().ok();
    let (classes, terrain) = (ok_classes(), ok_terrain());
    load_cinematics(
        ok_story().0.ok().as_ref(),
        audio::load().ok().as_ref(),
        ok_dialogue().ok().as_ref(),
        (
            ok_characters().ok().as_ref(),
            faces.as_ref(),
            names::load().ok().as_ref(),
        ),
        (&classes, &terrain),
    )
}

fn ok_tips() -> Result<TipTable, Vec<ContentError>> {
    tip::load(ok_portraits().ok().as_ref())
}

fn ok_lessons() -> Result<LessonTable, Vec<ContentError>> {
    let (battles, faces) = (ok_story().0.ok(), ok_portraits().ok());
    lesson::load(lesson::Refs {
        battles: battles.as_ref(),
        faces: faces.as_ref(),
    })
}

fn ok_portraits() -> Result<BTreeMap<String, Portrait>, Vec<ContentError>> {
    portrait::load_all(&crate::image::load().unwrap_or_default())
}

fn ok_dialogue() -> Result<DialogueTable, Vec<ContentError>> {
    dialogue::load_scripts(
        ok_characters().ok().as_ref(),
        ok_portraits().ok().as_ref(),
        names::load().ok().as_ref(),
        audio::load().ok().as_ref(),
    )
    .map(|s| s.table)
}

fn ok_story() -> Story {
    let terrain = ok_terrain().ok();
    load_story(
        ok_maps().ok().as_ref(),
        terrain.as_ref(),
        ok_classes().ok().as_ref(),
        item::load().ok().as_ref(),
        ok_characters().ok().as_ref(),
        ok_dialogue().ok().as_ref(),
        audio::load().ok().as_ref(),
    )
}

fn ok_credits() -> Result<Credits, Vec<ContentError>> {
    credits::load(audio::load().ok().as_ref())
}

fn ok_supports() -> Result<SupportTable, Vec<ContentError>> {
    support::load(ok_characters().ok().as_ref(), ok_dialogue().ok().as_ref())
}

fn ok_camp() -> Result<Vec<CampEvent>, Vec<ContentError>> {
    let (battles, ..) = ok_story();
    camp::load(camp::CampRefs {
        characters: ok_characters().ok().as_ref(),
        dialogue: ok_dialogue().ok().as_ref(),
        battles: battles.ok().as_ref(),
    })
}

fn ok_tilesets() -> Result<BTreeMap<String, Tileset>, Vec<ContentError>> {
    load_tilesets(
        crate::image::load().ok().as_ref(),
        ok_terrain().ok().as_ref(),
        ok_classes().ok().as_ref(),
        ok_characters().ok().as_ref(),
    )
}

fn ok_units() -> Loaded {
    units_failing(|_| false)
}

/// Every loader's result, in the table list's order: the error of file
/// `name` where `bad(name)`, else what it loads.
fn units_failing(bad: impl Fn(&str) -> bool) -> Loaded {
    let (battles, chapters, new_game) = ok_story();
    let early = Early {
        palette: pick(bad("p"), "p", crate::palette::load()),
        terrain: pick(bad("t"), "t", ok_terrain()),
        maps: pick(bad("m"), "m", ok_maps()),
        classes: pick(bad("c"), "c", ok_classes()),
        items: pick(bad("i"), "i", item::load()),
        basic_shop: pick(bad("S"), "S", basic_shop::load(None)),
        lighting: pick(bad("L"), "L", lighting::load()),
        names: pick(bad("n"), "n", names::load()),
        battle_lights: pick(bad("B"), "B", Ok(BTreeMap::new())),
        characters: pick(bad("u"), "u", ok_characters()),
        spells: pick(bad("s"), "s", ok_spells()),
        skills: pick(bad("x"), "x", ok_skills()),
        arts: pick(bad("a"), "a", art::load()),
        images: pick(bad("j"), "j", crate::image::load()),
        audio: pick(bad("v"), "v", audio::load()),
        portraits: pick(bad("o"), "o", ok_portraits()),
        battlers: pick(bad("A"), "A", ok_battlers()),
        title: pick(bad("T"), "T", ok_title()),
    };
    let late = Late {
        keymap: pick(bad("k"), "k", keymap::load_keymap()),
        font: pick(bad("f"), "f", crate::font::load()),
        tilesets: pick(bad("z"), "z", ok_tilesets()),
        dialogue: pick(bad("d"), "d", ok_dialogue()),
        stand_ins: Ok(dialogue::StandIns::new()),
        ai: pick(bad("w"), "w", ai::load()),
        tips: pick(bad("y"), "y", ok_tips()),
        lessons: pick(bad("E"), "E", ok_lessons()),
        credits: pick(bad("r"), "r", ok_credits()),
        frames: Ok(frames::UiFrames::default()),
        effects: pick(bad("D"), "D", Ok(Effects::default())),
        battles: pick(bad("b"), "b", battles),
        chapters: pick(bad("h"), "h", chapters),
        new_game: pick(bad("g"), "g", new_game),
        supports: pick(bad("q"), "q", ok_supports()),
        camp: pick(bad("Q"), "Q", ok_camp()),
        cinematics: pick(bad("C"), "C", ok_cinematics()),
        openings: pick(bad("O"), "O", ok_openings()),
        worldmaps: pick(bad("W"), "W", Ok(BTreeMap::new())),
        ambience: pick(bad("M"), "M", Ok(AmbienceTable::default())),
        lang: pick(bad("l"), "l", lang::load(None).map(Arc::new)),
    };
    Loaded::new(early, late)
}

#[test]
fn assemble_ok_keeps_content() {
    let content = assemble(ok_units()).ok();
    assert_eq!(
        content.as_ref().map(|c| &c.palette),
        crate::palette::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.keymap),
        keymap::load_keymap().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.font),
        crate::font::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.terrain),
        ok_terrain().ok().as_ref()
    );
    assert_eq!(content.as_ref().map(|c| &c.maps), ok_maps().ok().as_ref());
    assert_eq!(
        content.as_ref().map(|c| &c.classes),
        ok_classes().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.items),
        item::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.spells),
        ok_spells().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.skills),
        ok_skills().ok().as_ref()
    );
    assert_eq!(content.as_ref().map(|c| &c.arts), art::load().ok().as_ref());
    assert_eq!(
        content.as_ref().map(|c| &c.names),
        names::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.characters),
        ok_characters().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.portraits),
        ok_portraits().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.dialogue),
        ok_dialogue().ok().as_ref()
    );
    assert_eq!(content.as_ref().map(|c| &c.ai), ai::load().ok().as_ref());
    assert_eq!(
        content.as_ref().map(|c| &c.audio),
        audio::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.credits),
        ok_credits().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.images),
        crate::image::load().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.tilesets),
        ok_tilesets().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.supports),
        ok_supports().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &*c.lang),
        lang::load(None).ok().as_ref()
    );
    assert!(
        content
            .as_ref()
            .is_some_and(|c| c.maps.contains_key("test_small") && c.dialogue.get("test").is_some())
    );
    assert!(
        content
            .is_some_and(|c| !c.classes.classes.is_empty() && !c.characters.characters.is_empty())
    );
}

/// The files of the loaders whose errors [`units_failing`] can give, in
/// the table list's order.
const NAMES: [&str; 37] = [
    "p", "t", "m", "c", "i", "S", "L", "n", "B", "u", "s", "x", "a", "j", "v", "o", "A", "T", "k",
    "f", "z", "d", "w", "y", "E", "r", "D", "b", "h", "g", "q", "Q", "C", "O", "W", "M", "l",
];

/// `ok`, or the error of file `name` if `bad`.
fn pick<T>(
    bad: bool,
    name: &str,
    ok: Result<T, Vec<ContentError>>,
) -> Result<T, Vec<ContentError>> {
    if bad {
        Err(vec![ContentError::new(name, "bad")])
    } else {
        ok
    }
}

#[test]
fn assemble_reports_loader_errors() {
    let e = |f: &str| vec![ContentError::new(f, "bad")];
    assert_eq!(
        assemble(units_failing(|_| true)),
        Err(ContentErrors(NAMES.iter().flat_map(|f| e(f)).collect()))
    );
}

#[test]
fn assemble_reports_each_loaders_errors_alone() {
    for f in NAMES {
        let errors = assemble(units_failing(|name| name == f));
        assert_eq!(
            errors,
            Err(ContentErrors(vec![ContentError::new(f, "bad")]))
        );
    }
}

#[test]
fn the_cinematics_are_skipped_without_what_they_name() {
    let (battles, audio) = (ok_story().0.ok(), audio::load().ok());
    let (scenes, cast) = (ok_dialogue().ok(), ok_characters().ok());
    let (faces, names) = (ok_portraits().ok(), names::load().ok());
    let (classes, terrain, failed) = (ok_classes(), ok_terrain(), Err(Vec::new()));
    let (b, a, s) = (battles.as_ref(), audio.as_ref(), scenes.as_ref());
    let people = (cast.as_ref(), faces.as_ref(), names.as_ref());
    let rules = (&classes, &terrain);
    let none = BTreeMap::new();
    let skipped = [
        load_cinematics(None, a, s, people, rules),
        load_cinematics(Some(&none), a, s, people, rules),
        load_cinematics(b, None, s, people, rules),
        load_cinematics(b, a, None, people, rules),
        load_cinematics(b, a, s, (None, people.1, people.2), rules),
        load_cinematics(b, a, s, (people.0, None, people.2), rules),
        load_cinematics(b, a, s, (people.0, people.1, None), rules),
        load_cinematics(b, a, s, people, (&Err(Vec::new()), rules.1)),
        load_cinematics(b, a, s, people, (rules.0, &failed)),
    ];
    for loaded in skipped {
        assert_eq!(loaded, Ok(BTreeMap::new()));
    }
    let loaded = load_cinematics(b, a, s, people, rules);
    assert!(loaded.is_ok_and(|c| c.contains_key("test")));
}

#[test]
fn the_title_art_is_skipped_when_the_images_failed() {
    assert_eq!(load_title(None), Ok(TitleArt::default()));
    let images = crate::image::load().ok();
    assert!(load_title(images.as_ref()).is_ok_and(|t| t.logo.is_some()));
}

#[test]
fn battlers_are_skipped_when_the_images_failed() {
    assert_eq!(load_battlers(None, None, None), Ok(BattlerTable::default()));
    let images = crate::image::load().ok();
    let lights = lighting::load().ok();
    let loaded = load_battlers(images.as_ref(), ok_terrain().ok().as_ref(), lights.as_ref());
    assert!(loaded.is_ok_and(|t| !t.battlers.is_empty()));
}

#[test]
fn tilesets_are_skipped_when_what_they_need_failed() {
    let (images, terrain) = (crate::image::load().ok(), ok_terrain().ok());
    let (classes, characters) = (ok_classes().ok(), ok_characters().ok());
    let all = [
        images.is_some(),
        terrain.is_some(),
        classes.is_some(),
        characters.is_some(),
    ];
    assert_eq!(all, [true; 4]);
    for missing in 0..4 {
        let loaded = load_tilesets(
            images.as_ref().filter(|_| missing != 0),
            terrain.as_ref().filter(|_| missing != 1),
            classes.as_ref().filter(|_| missing != 2),
            characters.as_ref().filter(|_| missing != 3),
        );
        assert_eq!(loaded, Ok(BTreeMap::new()), "{missing}");
    }
    let loaded = load_tilesets(
        images.as_ref(),
        terrain.as_ref(),
        classes.as_ref(),
        characters.as_ref(),
    );
    assert!(loaded.is_ok_and(|t| t.contains_key("test")));
}

/// A pack's data and dialogue text is checked only when every file
/// its English comes from loaded, the ones the story files need too.
#[test]
fn the_english_of_the_data_needs_every_file_it_comes_from() {
    fn failed<T>() -> Result<T, Vec<ContentError>> {
        Err(vec![ContentError::new("f", "broken")])
    }
    let text = |units: &Loaded| data_text(units);
    let all = text(&ok_units()).expect("everything loaded");
    assert_eq!(
        all.data.get("names.lead").map(String::as_str),
        Some("Ellery")
    );
    assert!(all.lines.contains_key("test_5da5d147"));
    let mut units = ok_units();
    units.characters = failed();
    assert_eq!(text(&units), None);
    let mut units = ok_units();
    units.audio = failed();
    assert_eq!(text(&units), None);
    let mut units = ok_units();
    units.tips = failed();
    assert_eq!(text(&units), None);
    let mut units = ok_units();
    units.lessons = failed();
    assert_eq!(text(&units), None);
    let mut units = ok_units();
    units.maps = failed();
    assert_eq!(text(&units), None);
    let mut units = ok_units();
    units.terrain = failed();
    assert_eq!(text(&units), None);
}

#[test]
fn story_files_are_skipped_when_what_they_need_failed() {
    let (battles, chapters, new_game) = load_story(None, None, None, None, None, None, None);
    assert_eq!(battles, Ok(BTreeMap::new()));
    assert_eq!(chapters, Ok(BTreeMap::new()));
    assert_eq!(new_game, Ok(NewGameDef::default()));
    // Battles name their music: no audio manifest, no battles.
    let terrain = ok_terrain().ok();
    let (battles, chapters, new_game) = load_story(
        ok_maps().ok().as_ref(),
        terrain.as_ref(),
        ok_classes().ok().as_ref(),
        item::load().ok().as_ref(),
        ok_characters().ok().as_ref(),
        ok_dialogue().ok().as_ref(),
        None,
    );
    assert_eq!(battles, Ok(BTreeMap::new()));
    assert_eq!(chapters, Ok(BTreeMap::new()));
    assert_eq!(new_game, Ok(NewGameDef::default()));
    let (battles, chapters, new_game) = ok_story();
    assert!(battles.is_ok_and(|b| b.contains_key("test")));
    let chapters = chapters.unwrap_or_default();
    assert!(chapters.contains_key("test"));
    assert!(new_game.is_ok_and(|n| chapters.contains_key(&n.first_chapter)));
}

#[test]
fn map_feature_checks_join_the_map_errors() {
    let terrain = ok_terrain().ok();
    let items = item::load().ok();
    let deps = items.as_ref().zip(terrain.as_ref());
    let check = |maps| checked(maps, deps, |m, (i, t)| map::check_features(m, i, &t.rules));
    let mut maps = ok_maps().unwrap_or_default();
    assert_eq!(check(Ok(maps.clone())), Ok(maps.clone()));
    if let Some(def) = maps.get_mut("test_small") {
        def.map.features.insert(
            trpg_core::Pos::new(0, 0),
            trpg_core::TileFeature::Chest(trpg_core::Loot::Item(trpg_core::ItemId::new("x"))),
        );
    }
    assert_eq!(check(Ok(maps)).map_err(|e| e.len()), Err(1));
}

#[test]
fn spell_reference_checks_join_the_spell_errors() {
    let classes = ok_classes().ok();
    let characters = ok_characters().ok();
    let deps = classes.as_ref().zip(characters.as_ref());
    let check = |spells| checked(spells, deps, |s, (c, ch)| spell::check_references(s, c, ch));
    assert_eq!(check(ok_spells()), ok_spells());
    let errors = check(Ok(SpellTable::default()));
    assert!(errors.is_err_and(|e| !e.is_empty()));
}

#[test]
fn skill_reference_checks_join_the_skill_errors() {
    let classes = ok_classes().ok();
    let check = |skills| checked(skills, classes.as_ref(), skill::check_references);
    assert_eq!(check(ok_skills()), ok_skills());
    let errors = check(Ok(SkillTable::default()));
    assert!(errors.is_err_and(|e| !e.is_empty()));
}

/// Given the bundle's own dialogue files, [`load_with_scripts`] loads
/// what [`load_embedded`] does; given others, their scenes and their
/// problems are the game's.
#[test]
fn scripts_given_replace_the_bundles() {
    let paths = bundle::files_in(dialogue::DIALOGUE_DIR);
    let files: Vec<(String, Cow<'static, str>)> = paths
        .into_iter()
        .filter(|p| p.ends_with(dialogue::DIALOGUE_EXTENSION))
        .map(|p| (bundle::display_path(p), bundle::file(p).unwrap_or_default()))
        .collect();
    assert!(files.len() > 1);
    let embedded = load_embedded().unwrap();
    let same = load_with_scripts(&files).unwrap();
    assert_eq!(same.dialogue, embedded.dialogue);
    assert_eq!(same.battles, embedded.battles);
    // A scene more.
    let mut more = files.clone();
    more.push((
        "draft.dlg".to_owned(),
        "@scene draft\n> Hello.\n@end\n".into(),
    ));
    let with_draft = load_with_scripts(&more).unwrap();
    assert!(with_draft.dialogue.get("draft").is_some());
    assert_eq!(
        with_draft.dialogue.scenes.len(),
        embedded.dialogue.scenes.len() + 1
    );
    // Checked against the game's characters: a speaker who isn't one
    // is an error.
    let mut stranger = files.clone();
    stranger.push((
        "who.dlg".to_owned(),
        "@scene who\nnobody: Hello.\n@end\n".into(),
    ));
    let errors = load_with_scripts(&stranger).unwrap_err();
    assert_eq!(
        errors.0,
        [ContentError::new("who.dlg", "unknown character \"nobody\"").at(2, None)]
    );
    // A broken script is reported under the name given.
    more.push(("bad.dlg".to_owned(), "@scene bad\n@end\n".into()));
    let errors = load_with_scripts(&more).unwrap_err();
    assert_eq!(
        errors.0,
        [ContentError::new("bad.dlg", "scene \"bad\" has no speech or narration").at(1, None)]
    );
    // Without the game's scripts, what plays their scenes fails.
    let errors = load_with_scripts(&more[files.len()..=files.len()]).unwrap_err();
    assert!(errors.0.iter().any(|e| e.file.starts_with("assets")));
}

/// The bundle's dialogue files, each named as a problem names it.
fn bundle_scripts() -> Vec<(String, Cow<'static, str>)> {
    let paths = bundle::files_in(dialogue::DIALOGUE_DIR);
    paths
        .into_iter()
        .filter(|p| p.ends_with(dialogue::DIALOGUE_EXTENSION))
        .map(|p| (bundle::display_path(p), bundle::file(p).unwrap_or_default()))
        .collect()
}

/// With some of the scripts (ticket 0764), a scene a file names that
/// isn't there is noted, never a problem: no script at all loads, and
/// every other problem is still found.
#[test]
fn a_load_of_some_scripts_notes_the_scenes_not_there() {
    let none = load_with_some_scripts::<&str, &str>(&[]);
    let content = none.content.unwrap();
    assert!(content.dialogue.scenes.is_empty());
    let embedded = load_embedded().unwrap();
    assert_eq!(content.battles, embedded.battles);
    assert_eq!(content.chapters, embedded.chapters);
    let every: alloc::collections::BTreeSet<String> =
        embedded.dialogue.scenes.keys().cloned().collect();
    assert!(!none.not_here.is_empty());
    assert!(none.not_here.is_subset(&every), "{:?}", none.not_here);
    // Every scene the strict load of no script misses is noted.
    let strict = load_with_scripts::<&str, &str>(&[]).unwrap_err();
    let noted = |e: &&ContentError| none.not_here.iter().any(|id| e.message.contains(id));
    assert!(strict.0.iter().all(|e| noted(&e)), "{strict}");
    // Every script there: nothing is noted, and the content is the game's.
    let all = load_with_some_scripts(&bundle_scripts());
    assert!(all.not_here.is_empty(), "{:?}", all.not_here);
    assert_eq!(all.content.unwrap().dialogue, embedded.dialogue);
    // A problem of the scripts given is still one.
    let stranger = [("who.dlg", "@scene who\nnobody: Hello.\n@end\n")];
    let errors = load_with_some_scripts(&stranger).content.unwrap_err();
    assert_eq!(
        errors.0,
        [ContentError::new("who.dlg", "unknown character \"nobody\"").at(2, None)]
    );
    // The load after is strict again.
    assert!(load_with_scripts::<&str, &str>(&[]).is_err());
}

/// The embedded scripts pass the presence check (ADR-0055); with the
/// test lord in the starting roster too, his lines outside `@if`
/// blocks are errors.
#[test]
fn presence_checks_join_the_dialogue_errors() {
    let scripts = || {
        dialogue::load_scripts(
            ok_characters().ok().as_ref(),
            ok_portraits().ok().as_ref(),
            names::load().ok().as_ref(),
            audio::load().ok().as_ref(),
        )
    };
    let (battles, chapters, new_game) = ok_story();
    let (battles, chapters, supports) = (battles.ok(), chapters.ok(), ok_supports().ok());
    let camp = ok_camp().ok();
    let check = |new_game: Option<&NewGameDef>| {
        check_presence(
            scripts(),
            battles.as_ref(),
            chapters.as_ref(),
            new_game,
            (supports.as_ref(), camp.as_ref()),
        )
    };
    let mut new_game = new_game.unwrap_or_default();
    assert_eq!(check(Some(&new_game)), scripts().map(|s| s.table));
    assert!(scripts().is_ok());
    new_game
        .roster
        .push(trpg_core::CharacterId("test_lord".into()));
    let errors = check(Some(&new_game)).err().unwrap_or_default();
    let first = errors.first().map(ToString::to_string);
    assert_eq!(
        first.as_deref(),
        Some(
            "assets-test/dialogue/test.dlg:10: \"test_lord\" may have fallen or left the army by \
             now; put their lines inside \"@if test_lord\" ... \"@endif\" \
             (assets/dialogue/README.md, \"Who is still there\")"
        )
    );
    // His support conversations and the scenes of his own triggers
    // can't play without him.
    let files: std::collections::BTreeSet<&str> = errors.iter().map(|e| e.file.as_str()).collect();
    assert_eq!(
        files.into_iter().collect::<Vec<_>>(),
        [
            "assets-test/dialogue/test.dlg",
            "assets-test/dialogue/test_triggers.dlg"
        ]
    );
    // Skipped when another file failed, or the dialogue did.
    assert_eq!(check(None), scripts().map(|s| s.table));
    let failed = Err(vec![ContentError::new("d", "bad")]);
    let checked = check_presence(
        failed,
        battles.as_ref(),
        chapters.as_ref(),
        Some(&new_game),
        (supports.as_ref(), camp.as_ref()),
    );
    assert_eq!(checked, Err(vec![ContentError::new("d", "bad")]));
}

/// A chapter's intro and victory scenes are its battle's, a trigger's
/// scene its battle's; a support conversation is played away from
/// any. A wrong place in a script is one of the dialogue's errors.
#[test]
fn place_checks_know_each_scenes_battle_and_join_the_dialogue_errors() {
    let maps = ok_maps().ok();
    let (battles, chapters, _) = ok_story();
    let (battles, chapters, supports) = (battles.ok(), chapters.ok(), ok_supports().ok());
    let refs = dialogue::PlaceRefs::new(
        maps.as_ref(),
        battles.as_ref(),
        chapters.as_ref(),
        supports.as_ref(),
    );
    assert!(refs.maps.contains_key("test_small"));
    let of = |scene: &str| -> Vec<&str> {
        let known = refs.battles.as_ref().and_then(|b| b.get(scene));
        known.into_iter().flatten().map(|(id, _)| *id).collect()
    };
    assert_eq!(of("test_intro"), ["test"]);
    assert_eq!(of("test_victory"), ["test"]);
    assert_eq!(of("test_fort"), ["quick"]);
    assert_eq!(of("test_support_lord_knight_c"), [] as [&str; 0]);
    assert!(refs.elsewhere.contains("test_support_lord_knight_c"));
    assert!(!refs.elsewhere.contains("test_intro"));
    // Without the chapters (or with none loaded), no battle is known.
    let none = BTreeMap::new();
    let without = dialogue::PlaceRefs::new(maps.as_ref(), battles.as_ref(), Some(&none), None);
    assert!(without.battles.is_none());
    // A script's wrong place fails the load.
    let bad = "@scene bad\n@place test_small 30,2\n> x\n@end\n";
    let mut files = bundle::files_in(dialogue::DIALOGUE_DIR)
        .into_iter()
        .filter(|p| p.ends_with(dialogue::DIALOGUE_EXTENSION))
        .map(|p| (bundle::display_path(p), bundle::file(p).unwrap_or_default()))
        .collect::<Vec<_>>();
    files.push(("bad.dlg".to_owned(), bad.into()));
    let errors = load_with_scripts(&files).unwrap_err();
    assert_eq!(
        errors.0,
        [ContentError::new(
            "bad.dlg",
            "tile 30,2 is off map \"test_small\" (14 by 8 tiles, from 0,0 to 13,7)"
        )
        .at(2, None)]
    );
}

/// A chapter's intro and victory scenes are its battle's, a trigger's
/// scene its battle's; a support conversation and an unknown scene are
/// no battle's.
#[test]
fn a_scenes_battle_is_its_chapters_or_its_triggers() {
    let content = load_embedded().unwrap();
    let of = |scene: &str| content.battle_of_scene(scene).map(|b| b.id.as_str());
    assert_eq!(of("test_intro"), Some("test"));
    assert_eq!(of("test_victory"), Some("test"));
    assert_eq!(of("test_fort"), Some("quick"));
    assert_eq!(of("test_rogue_falls"), Some("quick"));
    assert_eq!(of("test_support_lord_knight_c"), None);
    assert_eq!(of("no_such_scene"), None);
}

#[test]
fn seal_checks_join_the_item_errors() {
    let classes = ok_classes().ok();
    let items = item::load();
    let check = |items| checked(items, classes.as_ref(), item::check_seals);
    assert_eq!(check(items.clone()), items);
    // Without its seals, the class tree's promotions can't happen.
    let mut bare = items.clone().unwrap_or_default();
    bare.items
        .retain(|_, d| !matches!(d, trpg_core::ItemDef::Seal(_)));
    let errors: Vec<String> = check(Ok(bare))
        .err()
        .unwrap_or_default()
        .iter()
        .map(ToString::to_string)
        .collect();
    let items = bundle::display_path("data/items.ron");
    assert_eq!(
        errors,
        [
            format!("{items}: no seal of kind Tier(2), but classes promote into tier 2"),
            format!("{items}: no seal of kind Tier(3), but classes promote into tier 3"),
            format!("{items}: no seal of kind Reclass"),
        ]
    );
}

#[test]
fn art_reference_checks_join_the_art_errors() {
    let items = item::load().ok();
    let arts = art::load();
    let check = |items: Option<&ItemTable>| checked(arts.clone(), items, art::check_references);
    assert_eq!(check(items.as_ref()), arts);
    // A weapon naming an art that isn't there.
    let mut broken = items.clone().unwrap_or_default();
    if let Some(trpg_core::ItemDef::Weapon(w)) =
        broken.items.get_mut(&trpg_core::ItemId::new("iron_sword"))
    {
        w.arts.push(trpg_core::ArtId::new("nope"));
    }
    assert!(check(Some(&broken)).is_err_and(|e| e.len() == 1));
}

#[test]
fn embedded_content_loads() {
    let content = load_embedded();
    assert!(content.is_ok(), "{content:?}");
    let content = content.ok();
    assert_eq!(
        content.as_ref().map(|c| &c.terrain),
        ok_terrain().ok().as_ref()
    );
    assert_eq!(content.as_ref().map(|c| &c.maps), ok_maps().ok().as_ref());
    assert_eq!(
        content.as_ref().map(|c| &c.classes),
        ok_classes().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.characters),
        ok_characters().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.skills),
        ok_skills().ok().as_ref()
    );
    assert_eq!(content.as_ref().map(|c| &c.arts), art::load().ok().as_ref());
    assert_eq!(
        content.as_ref().map(|c| &c.portraits),
        ok_portraits().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.dialogue),
        ok_dialogue().ok().as_ref()
    );
    assert_eq!(
        content.as_ref().map(|c| &c.supports),
        ok_supports().ok().as_ref()
    );
    // The battles' tables hold the supports.
    assert_eq!(
        content.as_ref().map(|c| c.tables().supports),
        ok_supports().ok().map(Arc::new)
    );
}
