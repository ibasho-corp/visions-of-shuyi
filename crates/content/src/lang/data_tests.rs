//! Tests of a pack's data and dialogue text (ticket 0235) by this game's
//! rules: what English offers to translate, what a pack's files may hold
//! (tips, lessons, terrain and battle notes, `m`/`f` lines), the game's
//! lookups and the test pack. The pack mechanics (status, orphans,
//! lookups, loading) are the engine's tests (`shuyi_assets::lang`,
//! ticket 1231).

use trpg_core::lead::LeadGender;
use trpg_core::{BattleNote, ClassId, ItemId};

use super::*;
use crate::dialogue::{self, Scene, Step};
use crate::names::Names;

/// A scene with every kind of text: a caption, narration, speech with a
/// name token, replies with reactions, an `@if` block and a lead token.
const DLG: &str = "\
@scene gate
@caption The gate, dusk
> The gate is shut.
@left hero neutral
hero: Open it, {n:king}.
@if hero
hero: Still here.
@else
> Gone.
@endif
@choice
* earnest: I will wait here.
  > Nobody answers.
* wry: Then I climb.
  > The wall is high.
@endchoice
> {lead} waits.
@end
";

fn scene() -> Scene {
    let table = dialogue::from_sources(&[("gate.dlg", DLG)], None, None, None, None).unwrap();
    table.scenes["gate"].clone()
}

fn names(entries: &[(&str, &str)]) -> Names {
    Names::new(
        entries
            .iter()
            .map(|&(id, name)| (id.to_owned(), name.to_owned()))
            .collect(),
    )
}

/// English: a little of each kind of data text, and the scene `gate`.
fn data() -> DataText {
    let mut data = DataText::default();
    for (key, text) in [
        ("items.potion.name", "Potion"),
        ("classes.guard.name", "Guard"),
        ("terrain.forest.name", "Forest"),
        ("names.king", "the King"),
        ("names.keep", "Heth Keep"),
        ("tips.move.title", "Your move"),
        ("tips.move.text", "Press {Confirm}.\nThen wait."),
        ("tips.wait.text", "Wait."),
        ("lessons.go.title", "Go"),
        ("lessons.go.text", "Go."),
        ("lessons.go.item_1", "Up"),
        ("lessons.go.item_2", "Down"),
        ("battles.gate.note_1", "Hold the gate."),
        ("battles.road.note_1", "Hold the road."),
        ("battles.wall.note_1", "Hold the road."),
    ] {
        data.data.insert(key.to_owned(), text.to_owned());
    }
    data.names = names(&[("king", "the King"), ("keep", "Heth Keep")]);
    let scenes = [("gate".to_owned(), scene())].into();
    data.add_dialogue(&dialogue::DialogueTable::new(scenes));
    data
}

/// The id of the line (or the key of the caption) of `data` that says
/// `text`.
fn id(text: &str) -> String {
    let data = data();
    let line = data.lines.iter().find(|(_, line)| line.text == text);
    line.map(|(id, _)| id.clone()).unwrap()
}

const INFO: &str = r#"(name: "Xx", made_by: Machine)"#;

/// The pack with `data_ron` and the dialogue files `dialogue`, checked
/// against [`data`], or its errors as text.
fn pack(data_ron: &str, dialogue: &[(&str, &str)]) -> Result<LangPack, Vec<String>> {
    let sources = PackSources::new(("xx/lang.ron", INFO), ("xx/ui.ron", "[]"))
        .with_data(("xx/data.ron", data_ron))
        .with_dialogue(dialogue.to_vec());
    pack_from_files(&sources, &BTreeMap::new(), Some(&data()))
        .map_err(|errors| errors.iter().map(ToString::to_string).collect())
}

/// The errors of a pack whose `data.ron` is `data_ron`.
fn data_errors(data_ron: &str) -> Vec<String> {
    pack(data_ron, &[]).err().unwrap_or_default()
}

/// The errors of a pack whose one dialogue file holds `entries`.
fn line_errors(entries: &str) -> Vec<String> {
    pack("[]", &[("xx/dialogue/gate.ron", entries)])
        .err()
        .unwrap_or_default()
}

fn code(code: &str) -> LangCode {
    LangCode::new(code).unwrap()
}

/// English ([`data`]) with the pack `xx` over it.
fn lang(pack: LangPack) -> Lang {
    Lang::with_data(BTreeMap::new(), data(), [(code("xx"), pack)].into())
}

/// One dialogue entry: `(key: …, source: …, text: …)`.
fn entry(text: &str, translation: &str) -> String {
    format!(
        "(key: {:?}, source: {text:?}, text: {translation:?})",
        id(text)
    )
}

/// The game's own data offers its text: skills, arts, the story's names
/// and the tips (a test of the content, ADR-0118).
#[test]
fn the_games_data_offers_its_text() {
    if crate::bundle::skip_without_the_game() {
        return;
    }
    let content = crate::load_embedded().unwrap();
    let source = content.lang.source();
    for (key, english) in [
        ("skills.keen_edge.name", "Keen Edge"),
        ("arts.guard_break.name", "Guard Break"),
        ("names.lead", "Ellery"),
        ("tips.forecast.title", "Attack forecast"),
    ] {
        assert_eq!(source.data.get(key).map(String::as_str), Some(english));
        assert_eq!(content.lang.source_text(key), Some(english), "{key}");
    }
    assert!(source.data["tips.forecast.text"].starts_with("Read this before you swing"));
    // A story name's text is the names table's.
    let first = content.names.get("retainer.first");
    assert!(first.is_some());
    assert_eq!(
        source.data.get("names.retainer.first").map(String::as_str),
        first
    );
    assert_eq!(content.lang.source_text("names.retainer.first"), first);
}

/// Every kind of data text, from what the test files use.
#[test]
fn the_embedded_content_offers_every_kind_of_data_text() {
    let content = crate::load_embedded().unwrap();
    let source = content.lang.source();
    for (key, english) in [
        ("items.iron_sword.name", "Iron Sword"),
        ("items.potion.name", "Potion"),
        ("classes.guard.name", "Guard"),
        ("spells.fire.name", "Fire"),
        ("terrain.forest.name", "Forest"),
        ("names.test_lord", "Test Lord"),
        ("chapters.test.title", "Test Chapter"),
        (
            "battles.test.note_2",
            "Seize the fort within 3 turns: send your lead straight there.",
        ),
    ] {
        assert_eq!(source.data.get(key).map(String::as_str), Some(english));
        assert_eq!(content.lang.source_text(key), Some(english), "{key}");
    }
    assert_eq!(source.names, content.names);
    let line = &source.lines["test_5da5d147"];
    assert_eq!(line.text, "The rain had not stopped for three days.");
    assert_eq!((line.scene.as_str(), line.kind), ("test", LineKind::Speech));
    assert_eq!(source.lines["test_ee965a73"].kind, LineKind::Reply);
    assert_eq!(
        source.lines["caption.test_18a7341c"].kind,
        LineKind::Caption
    );
    assert_eq!(
        content.lang.source_text("test_36a692b7"),
        Some("Let's move."),
        "a line's English is found by its id"
    );
}

#[test]
fn a_data_entry_needs_a_key_english_has_once_and_its_sources_placeholders() {
    let ron = r#"[
        (key: "items.nope.name", source: "x", text: "y"),
        (key: "items.potion.name", source: "Potion", text: "Trank"),
        (key: "items.potion.name", source: "Potion", text: "Trunk"),
        (key: "tips.move.text", source: "Press {Confirm}.", text: "Drück."),
    ]"#;
    assert_eq!(
        data_errors(ron),
        [
            "xx/data.ron: \"items.nope.name\": no such key in the data",
            "xx/data.ron: \"items.potion.name\": the key is used twice",
            "xx/data.ron: \"tips.move.text\": the text and its source must have the same \
             placeholders",
        ]
    );
    // A file that doesn't parse is one error, at its place in the file.
    let syntax = data_errors("[");
    assert_eq!(syntax.len(), 1);
    assert!(syntax[0].starts_with("xx/data.ron:1:2: "), "{syntax:?}");
}

#[test]
fn a_name_in_a_pack_is_not_empty_and_holds_no_brace() {
    let ron = r#"[
        (key: "names.king", source: "the King", text: " "),
        (key: "names.keep", source: "Heth Keep", text: "Burg}"),
    ]"#;
    assert_eq!(
        data_errors(ron),
        [
            "xx/data.ron: \"names.king\": a name must not be empty",
            "xx/data.ron: \"names.keep\": a name can't hold a brace",
        ]
    );
    // An unclosed `{` is also not a message, which the engine reports
    // first (engine 2261).
    let ron = r#"[(key: "names.keep", source: "Heth Keep", text: "{Burg")]"#;
    assert_eq!(
        data_errors(ron),
        [
            "xx/data.ron: \"names.keep\": the text isn't a message: at character 5: expected `}` or `,` after the argument's name",
            "xx/data.ron: \"names.keep\": a name can't hold a brace",
        ]
    );
    // Any other data text may be anything, even empty.
    let ron = r#"[(key: "items.potion.name", source: "Potion", text: "")]"#;
    assert_eq!(data_errors(ron), Vec::<String>::new());
}

#[test]
fn a_tip_in_a_pack_keeps_to_the_tip_limits_in_cells() {
    let title = |text: &str| {
        data_errors(&format!(
            r#"[(key: "tips.move.title", source: "Your move", text: "{text}")]"#
        ))
    };
    let too_long = ["xx/data.ron: \"tips.move.title\": the title must be 1 to 30 cells"];
    assert_eq!(title(&"é".repeat(30)), Vec::<String>::new());
    assert_eq!(title(&"é".repeat(31)), too_long);
    assert_eq!(title(""), too_long);
    let text = |text: &str| {
        data_errors(&format!(
            r#"[(key: "tips.wait.text", source: "Wait.", text: "{text}")]"#
        ))
    };
    let wide = "é".repeat(60);
    assert_eq!(
        text(&format!("{wide}\\n{wide}\\n{wide}")),
        Vec::<String>::new()
    );
    let lines = ["xx/data.ron: \"tips.wait.text\": the text must have 1 to 3 lines"];
    assert_eq!(text("1\\n2\\n3\\n4"), lines);
    assert_eq!(text(""), lines);
    assert_eq!(
        text(&format!("ok\\n{wide}é")),
        [format!(
            "xx/data.ron: \"tips.wait.text\": a text line is over 60 cells: \"{wide}é\""
        )]
    );
    // A tip's instructions (`how`, 0475) keep to their own lines limit.
    let how = |text: &str| super::data::text_problem("tips.wait.how", text);
    assert_eq!(how("1\n2\n3"), None);
    let lines = Some("the text must have 1 to 3 lines".to_owned());
    assert_eq!(how("1\n2\n3\n4"), lines);
    assert_eq!(how(""), lines);
    assert!(how(&format!("{wide}é")).is_some());
}

/// Ticket 0237: a battle note in a pack keeps to the battle files' limit,
/// in cells, and only a note's key (`battles.<id>.note_<n>`) is held to it.
#[test]
fn a_battle_note_in_a_pack_keeps_to_the_note_limit_in_cells() {
    let note = |key: &str, text: &str| super::data::text_problem(key, text);
    let key = "battles.ambush.note_2";
    assert_eq!(note(key, &"x".repeat(120)), None);
    assert_eq!(
        note(key, &"x".repeat(121)),
        Some("a battle note is 121 cells, more than 120".to_owned())
    );
    // A wide character takes two cells: 61 of them are 122.
    let wide = crate::font::wide_chars().first().copied().unwrap();
    assert_eq!(note(key, &wide.to_string().repeat(60)), None);
    assert!(note(key, &wide.to_string().repeat(61)).is_some());
    // Not a note's key: no limit here.
    let long = "x".repeat(121);
    for other in [
        "battles.ambush.place",
        "battles.ambush.note_",
        "battles.ambush.note_a",
        "items.ambush.note_1",
    ] {
        assert_eq!(note(other, &long), None, "{other}");
    }
}

/// Ticket 0456: a lesson's title, text and items keep to the lesson
/// limits, in cells.
#[test]
fn a_lesson_in_a_pack_keeps_to_the_lesson_limits_in_cells() {
    let entry = |key: &str, source: &str, text: &str| {
        data_errors(&format!(
            r#"[(key: "lessons.go.{key}", source: "{source}", text: "{text}")]"#
        ))
    };
    let wide = "é".repeat(60);
    assert_eq!(entry("title", "Go", &"é".repeat(30)), Vec::<String>::new());
    assert_eq!(
        entry("title", "Go", &"é".repeat(31)),
        ["xx/data.ron: \"lessons.go.title\": the title must be 1 to 30 cells"]
    );
    assert_eq!(
        entry("text", "Go.", &format!("{wide}\n{wide}")),
        Vec::<String>::new()
    );
    assert_eq!(
        entry("text", "Go.", "1\n2\n3"),
        ["xx/data.ron: \"lessons.go.text\": the text must have 1 to 2 lines"]
    );
    assert_eq!(entry("item_1", "Up", &"é".repeat(56)), Vec::<String>::new());
    let item = entry("item_2", "Down", &"é".repeat(57));
    assert_eq!(item.len(), 1);
    assert!(item[0].contains("an item must be one line of 1 to 56 cells"));
}

/// Ticket 0456: a lesson's title, text and each item are looked up by
/// their own keys, while the pack's source is today's English.
#[test]
fn lesson_lookups_use_the_pack_by_key() {
    let ron = r#"[
        (key: "lessons.go.title", source: "Go", text: "Los"),
        (key: "lessons.go.text", source: "Go.", text: "Los."),
        (key: "lessons.go.item_2", source: "Down", text: "Runter"),
    ]"#;
    let lang = lang(pack(ron, &[]).unwrap());
    let item = |label: &str| crate::lesson::LessonItem {
        label: label.to_owned(),
        done_when: crate::lesson::DoneWhen::Attacked,
    };
    let lesson = crate::lesson::Lesson {
        id: "go".to_owned(),
        level: crate::lesson::LessonLevel::Full,
        trigger: crate::tip::TipTrigger::FirstForecast,
        battles: Vec::new(),
        title: "Go".to_owned(),
        text: "Go.".to_owned(),
        items: vec![item("Up"), item("Down")],
        face: None,
    };
    let xx = code("xx");
    assert_eq!(lang.lesson_title(&xx, &lesson), "Los");
    assert_eq!(lang.lesson_text(&xx, &lesson), "Los.");
    assert_eq!(lang.lesson_item(&xx, &lesson, 0), "Up");
    assert_eq!(lang.lesson_item(&xx, &lesson, 1), "Runter");
    assert_eq!(lang.lesson_item(&xx, &lesson, 2), "");
    // English stays English.
    let en = LangCode::default();
    assert_eq!(lang.lesson_text(&en, &lesson), "Go.");
}

#[test]
fn without_english_data_a_packs_data_and_dialogue_are_left_out() {
    let sources = PackSources::new(("xx/lang.ron", INFO), ("xx/ui.ron", "[]"))
        .with_data(("xx/data.ron", "not even RON"))
        .with_dialogue(vec![("xx/dialogue/gate.ron", "nor this")]);
    let pack = pack_from_files(&sources, &BTreeMap::new(), None).unwrap();
    assert_eq!(pack.entry("items.potion.name"), None);
    assert_eq!(pack.line(&id("Gone.")), None);
}

const DATA_RON: &str = r#"[
    (key: "items.potion.name", source: "Potion", text: "Trank"),
    (key: "classes.guard.name", source: "Guard", text: "Wache"),
    (key: "terrain.forest.name", source: "Wood", text: "Wald"),
    (key: "names.king", source: "the King", text: "der König"),
    (key: "tips.move.title", source: "Your move", text: "Dein Zug"),
    (key: "battles.gate.note_1", source: "Hold the gate.", text: "Haltet das Tor."),
    (key: "battles.wall.note_1", source: "Hold the road.", text: "Haltet den Weg."),
]"#;

#[test]
fn terrain_and_battle_notes_are_found_by_their_english() {
    let lang = lang(pack(DATA_RON, &[]).unwrap());
    let (xx, en) = (code("xx"), LangCode::default());
    // The entry was made from "Wood": stale.
    assert_eq!(lang.terrain_name(&xx, "Forest"), "Forest");
    let fresh = DATA_RON.replace("\"Wood\"", "\"Forest\"");
    let lang_fresh = self::lang(pack(&fresh, &[]).unwrap());
    assert_eq!(lang_fresh.terrain_name(&xx, "Forest"), "Wald");
    assert_eq!(lang_fresh.terrain_name(&en, "Forest"), "Forest");
    // Not the name of a terrain of the data.
    assert_eq!(lang_fresh.terrain_name(&xx, "Swamp"), "Swamp");
    // "Potion" is English for a key, but not a terrain's.
    assert_eq!(lang_fresh.terrain_name(&xx, "Potion"), "Potion");
    let note = |text: &str| BattleNote {
        text: text.to_owned(),
        units: Vec::new(),
    };
    assert_eq!(
        lang.battle_note(&xx, &note("Hold the gate.")),
        "Haltet das Tor."
    );
    assert_eq!(
        lang.battle_note(&en, &note("Hold the gate.")),
        "Hold the gate."
    );
    // Two battles have this note; only the second one's is translated.
    assert_eq!(
        lang.battle_note(&xx, &note("Hold the road.")),
        "Haltet den Weg."
    );
    // A note no battle file has.
    assert_eq!(lang.battle_note(&xx, &note("Run.")), "Run.");
}

#[test]
fn the_names_table_of_a_language_has_the_packs_names() {
    let lang = lang(pack(DATA_RON, &[]).unwrap());
    let english = data().names;
    let theirs = lang.names(&code("xx"), &english);
    assert_eq!(theirs.get("king"), Some("der König"));
    assert_eq!(theirs.get("keep"), Some("Heth Keep"));
    assert_eq!(lang.names(&LangCode::default(), &english), english);
    assert_eq!(lang.names(&code("zz"), &english), english);
    // A name the data has renamed since keeps its new English.
    let renamed = names(&[("king", "the Queen")]);
    assert_eq!(lang.names(&code("xx"), &renamed), renamed);
}

/// A weapon's short name (0498): the pack's, or the English given.
#[test]
fn the_test_pack_translates_a_weapons_short_name() {
    let content = crate::load_embedded().unwrap();
    let (test, en) = (code(TEST), LangCode::default());
    let steel = ItemId::new("steel_sword");
    let short = |code| content.lang.short_name(code, &steel, "Stl Sword");
    assert_eq!(short(&test), "STL SWORD");
    assert_eq!(short(&en), "Stl Sword");
}

#[test]
fn the_test_pack_translates_a_little_of_every_kind() {
    let content = crate::load_embedded().unwrap();
    let lang = &content.lang;
    let (test, en) = (code(TEST), LangCode::default());
    let guard = &content.classes.classes[&ClassId("guard".to_owned())];
    assert_eq!(lang.class_name(&test, &guard.id, &guard.name), "GUARD");
    assert_eq!(lang.class_name(&en, &guard.id, &guard.name), "Guard");
    let fire = content.spells.spells.values().find(|s| s.id.0 == "fire");
    assert_eq!(fire.map(|s| lang.spell_name(&test, s)), Some("FIRE"));
    assert_eq!(fire.map(|s| lang.spell_name(&en, s)), Some("Fire"));
    let frost = content.spells.spells.values().find(|s| s.id.0 == "frost");
    assert_eq!(frost.map(|s| lang.spell_name(&test, s)), Some("Frost"));
    let skill = |id: &str| content.skills.skills.values().find(|s| s.id.0 == id);
    let keen = skill("keen_edge").map(|s| lang.skill_name(&test, s));
    assert_eq!(keen, Some("KEEN EDGE"));
    assert_eq!(
        skill("flurry").map(|s| lang.skill_name(&test, s)),
        Some("Flurry")
    );
    let art = |id: &str| content.arts.arts.values().find(|a| a.id.0 == id);
    let guard_break = art("guard_break").map(|a| lang.art_name(&test, a));
    assert_eq!(guard_break, Some("GUARD BREAK"));
    let flowing = art("flowing_cut").map(|a| lang.art_name(&test, a));
    assert_eq!(flowing, Some("Flowing Cut"));
    // The axe's entry is stale.
    assert_eq!(
        lang.item_name(&test, &ItemId::new("iron_axe"), "Iron Axe"),
        "Iron Axe"
    );
    assert_eq!(
        lang.item_name(&test, &ItemId::new("potion"), "Potion"),
        "POTION"
    );
    // A weapon's passive (0329).
    let moonblade = ItemId::new("moonblade");
    assert_eq!(lang.passive_name(&test, &moonblade, "Moonlit"), "MOONLIT");
    assert_eq!(lang.passive_name(&en, &moonblade, "Moonlit"), "Moonlit");
    assert_eq!(lang.terrain_name(&test, "Forest"), "FOREST");
    assert_eq!(lang.terrain_name(&test, "Plain"), "Plain");
    let tip = content
        .tips
        .tips
        .iter()
        .find(|t| t.id == "forecast")
        .unwrap();
    assert_eq!(lang.tip_title(&test, tip), "ATTACK FORECAST");
    assert_eq!(lang.tip_title(&en, tip), "Attack forecast");
    assert!(
        lang.tip_text(&test, tip)
            .starts_with("READ THIS BEFORE YOU SWING")
    );
    // Its instructions apart from the guide's line (0475).
    assert!(
        lang.tip_how(&test, tip)
            .starts_with("PICK THE TARGET: {Cursor}.")
    );
    assert!(
        lang.tip_how(&en, tip)
            .starts_with("Pick the target: {Cursor}.")
    );
    assert!(
        lang.tip_text(&en, tip)
            .starts_with("Read this before you swing")
    );
    let other = content.tips.tips.iter().find(|t| t.id == "low_hp").unwrap();
    assert_eq!(lang.tip_title(&test, other), "Low HP");
    assert_eq!(lang.tip_text(&test, other), other.text);
    let lesson = content.lessons.get("test_cursor").unwrap();
    assert_eq!(lang.lesson_title(&test, lesson), "MOVING THE CURSOR");
    assert_eq!(lang.lesson_title(&en, lesson), "Moving the cursor");
    assert_eq!(lang.lesson_text(&test, lesson), lesson.text);
    assert_eq!(lang.lesson_item(&test, lesson, 0), "MOVE IT UP: {CursorUp}");
    assert_eq!(lang.lesson_item(&en, lesson, 0), "Move it up: {CursorUp}");
    assert_eq!(lang.lesson_item(&test, lesson, 1), lesson.items[1].label);
    assert_eq!(lang.lesson_item(&test, lesson, 9), "");
    let chapter = &content.chapters["test"];
    assert_eq!(lang.chapter_title(&test, chapter), "TEST CHAPTER");
    assert_eq!(lang.chapter_title(&en, chapter), "Test Chapter");
    assert_eq!(
        lang.chapter_title(&test, &content.chapters["quick"]),
        "Quick Battle"
    );
    let campfire = &content.camp[0];
    assert_eq!(lang.camp_title(&test, campfire), "AROUND THE CAMPFIRE");
    let map = &content.worldmaps["test_world"];
    assert_eq!(lang.place_name(&test, map, "home"), "MILLBROOK");
    assert_eq!(lang.place_name(&en, map, "home"), "Millbrook");
    assert_eq!(lang.place_name(&test, map, "cross"), "Crossroads");
    assert_eq!(lang.camp_title(&en, campfire), "Around the campfire");
    let notes = &content.battles["test"].battle_notes;
    assert!(
        lang.battle_note(&test, &notes[0])
            .starts_with("Brigand: guards")
    );
    assert!(
        lang.battle_note(&test, &notes[1])
            .starts_with("SEIZE THE FORT")
    );
    let exit = content.battles["test_escape"].place_name.as_deref();
    let exit = exit.unwrap_or_default();
    assert_eq!(lang.battle_place(&test, exit), "THE EAST ROAD");
    assert_eq!(lang.battle_place(&en, exit), "the east road");
}

#[test]
fn a_dialogue_entry_has_text_or_both_gendered_texts() {
    let key = id("Gone.");
    let entry = |texts: &str| format!("[(key: {key:?}, source: \"Gone.\", {texts})]");
    let wrong = [format!(
        "xx/dialogue/gate.ron: {key:?}: an entry has `text`, or both `text_m` and `text_f`"
    )];
    assert_eq!(line_errors(&entry("text: \"Weg.\"")), Vec::<String>::new());
    let both = entry("text_m: \"Weg.\", text_f: \"Fort.\"");
    assert_eq!(line_errors(&both), Vec::<String>::new());
    for texts in [
        "text_m: \"Weg.\"",
        "text_f: \"Weg.\"",
        "text: \"Weg.\", text_m: \"Weg.\"",
        "text: \"Weg.\", text_f: \"Weg.\"",
        "text: \"Weg.\", text_m: \"Weg.\", text_f: \"Weg.\"",
    ] {
        assert_eq!(line_errors(&entry(texts)), wrong, "{texts}");
    }
    let none = format!("[(key: {key:?}, source: \"Gone.\")]");
    assert_eq!(line_errors(&none), wrong);
    // `text` is written bare, never as an option.
    assert_eq!(line_errors(&entry("text: Some(\"Weg.\")")).len(), 1);
}

#[test]
fn a_dialogue_key_is_a_line_id_or_a_caption_key_used_once() {
    let entry = |key: &str| format!("(key: {key:?}, source: \"x\", text: \"y\")");
    let all = |keys: &[&str]| {
        let entries: Vec<String> = keys.iter().map(|k| entry(k)).collect();
        line_errors(&format!("[{}]", entries.join(",")))
    };
    let not_an_id =
        |key: &str| format!("xx/dialogue/gate.ron: {key:?}: not a line id or a caption key");
    // Lines English doesn't have are orphans, not errors.
    assert_eq!(
        all(&[
            "gate_00000000",
            "gate_0123abcd_2",
            "caption.gate_00000000",
            "gone_ffffffff"
        ]),
        Vec::<String>::new()
    );
    assert_eq!(
        all(&[
            "gate",
            "caption.gate",
            "names.king",
            "gate_0000000",
            "gate_0000000g",
            ""
        ]),
        [
            "gate",
            "caption.gate",
            "names.king",
            "gate_0000000",
            "gate_0000000g",
            ""
        ]
        .map(not_an_id)
    );
    // Once in the pack, whichever file it is in.
    let first = format!("[{}]", entry("gate_00000000"));
    let errors = pack(
        "[]",
        &[("xx/dialogue/a.ron", &first), ("xx/dialogue/b.ron", &first)],
    )
    .unwrap_err();
    assert_eq!(
        errors,
        ["xx/dialogue/b.ron: \"gate_00000000\": the key is used twice"]
    );
    let syntax = line_errors("[");
    assert_eq!(syntax.len(), 1);
    assert!(
        syntax[0].starts_with("xx/dialogue/gate.ron:1:2: "),
        "{syntax:?}"
    );
}

#[test]
fn a_packs_dialogue_text_follows_the_token_rule_of_english() {
    let errors = |text: &str| {
        let entries = format!("[{}]", entry("Gone.", text));
        let prefix = format!("xx/dialogue/gate.ron: {:?}: ", id("Gone."));
        line_errors(&entries)
            .iter()
            .map(|e| e.strip_prefix(&prefix).unwrap_or(e).to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        errors("{lead} {They} {N:king} {n:keep}"),
        Vec::<String>::new()
    );
    assert_eq!(errors(" "), ["the text must not be empty"]);
    assert_eq!(errors("{open"), ["\"{\" has no closing \"}\""]);
    let unknown = errors("{nope}");
    assert_eq!(unknown.len(), 1);
    assert!(
        unknown[0].starts_with("unknown token \"{nope}\""),
        "{unknown:?}"
    );
    assert_eq!(
        errors("{n:nobody}"),
        [
            "unknown name id \"nobody\" in {n:nobody}; name ids are listed in \
          assets/data/names.ron"
        ]
    );
    let lead = errors("{N:lead}");
    assert!(
        lead[0].starts_with("{N:lead} is only the lead's default name"),
        "{lead:?}"
    );
    // Every problem of every text of an entry, and an orphan's too.
    assert_eq!(errors("{a} {b}").len(), 2);
    let gendered = r#"[(key: "gate_00000000", source: "x", text_m: "{a}", text_f: "{b}")]"#;
    assert_eq!(line_errors(gendered).len(), 2);
}

#[test]
fn a_packs_dialogue_text_keeps_to_its_lines_limit_in_cells() {
    let errors = |english: &str, text: &str| {
        let entries = format!("[{}]", entry(english, text));
        let prefix = format!("xx/dialogue/gate.ron: {:?}: ", id(english));
        line_errors(&entries)
            .iter()
            .map(|e| e.strip_prefix(&prefix).unwrap_or(e).to_owned())
            .collect::<Vec<_>>()
    };
    let none = Vec::<String>::new();
    // A speech or narration line: 200. Accents are one cell each.
    assert_eq!(errors("Gone.", &"é".repeat(200)), none);
    assert_eq!(
        errors("Gone.", &"é".repeat(201)),
        ["text is 201 cells; the limit is 200"]
    );
    assert_eq!(
        errors("Still here.", &"x".repeat(201)),
        ["text is 201 cells; the limit is 200"]
    );
    // A reply: 60.
    assert_eq!(errors("Then I climb.", &"x".repeat(60)), none);
    assert_eq!(
        errors("Then I climb.", &"x".repeat(61)),
        ["text is 61 cells; the limit is 60"]
    );
    // A caption has no limit, and neither has an orphan (nobody knows
    // what it was).
    assert_eq!(errors("The gate, dusk", &"x".repeat(300)), none);
    let orphan = format!(
        "[(key: \"gate_00000000\", source: \"x\", text: \"{}\")]",
        "x".repeat(300)
    );
    assert_eq!(line_errors(&orphan), none);
    // A token counts as the longest it can become: the lead's name is 12.
    assert_eq!(
        errors("Then I climb.", &format!("{{lead}}{}", "x".repeat(48))),
        none
    );
    assert_eq!(
        errors("Then I climb.", &format!("{{lead}}{}", "x".repeat(49))),
        ["text is 61 cells; the limit is 60"]
    );
    // Either text of a gendered entry.
    let key = id("Then I climb.");
    let gendered = format!(
        "[(key: {key:?}, source: \"Then I climb.\", text_m: \"ok\", text_f: \"{}\")]",
        "x".repeat(61)
    );
    assert_eq!(line_errors(&gendered).len(), 1);
}

/// A pack translating the caption, the first line, a reply, the line
/// inside the `@if` block and, by gender, the last line.
fn dialogue_pack() -> LangPack {
    let last = "{lead} waits.";
    let entries = [
        entry("The gate, dusk", "THE GATE, DUSK"),
        entry("The gate is shut.", "THE GATE IS SHUT."),
        entry("Then I climb.", "THEN I CLIMB."),
        entry("Still here.", "STILL HERE."),
        entry("The wall is high.", "THE WALL IS HIGH."),
        format!(
            "(key: {:?}, source: {last:?}, text_m: \"HE WAITS.\", text_f: \"SHE WAITS.\")",
            id(last)
        ),
    ];
    let file = format!("[{}]", entries.join(","));
    pack(DATA_RON, &[("xx/dialogue/gate.ron", &file)]).unwrap()
}

#[test]
fn a_line_is_looked_up_by_its_id_for_the_leads_gender() {
    let lang = lang(dialogue_pack());
    let (xx, en) = (code("xx"), LangCode::default());
    let line = |code: &LangCode, english: &'static str, gender| {
        lang.line(code, &id(english), english, gender).to_owned()
    };
    let (m, f) = (LeadGender::Male, LeadGender::Female);
    assert_eq!(line(&xx, "The gate is shut.", m), "THE GATE IS SHUT.");
    assert_eq!(line(&xx, "The gate is shut.", f), "THE GATE IS SHUT.");
    assert_eq!(line(&xx, "{lead} waits.", m), "HE WAITS.");
    assert_eq!(line(&xx, "{lead} waits.", f), "SHE WAITS.");
    assert_eq!(line(&xx, "The gate, dusk", m), "THE GATE, DUSK");
    // English, a code with no pack, and a line with no entry.
    assert_eq!(line(&en, "The gate is shut.", m), "The gate is shut.");
    assert_eq!(
        line(&code("zz"), "The gate is shut.", m),
        "The gate is shut."
    );
    assert_eq!(line(&xx, "Gone.", m), "Gone.");
    // An entry whose source isn't the English asked about is stale.
    let key = id("The gate is shut.");
    assert_eq!(
        lang.line(&xx, &key, "The gate is open.", m),
        "The gate is open."
    );
    let entry = lang.pack(&xx).unwrap().line(&id("{lead} waits.")).unwrap();
    assert_eq!(entry.source, "{lead} waits.");
    assert_eq!(entry.text.get(variant(f)), Some("SHE WAITS."));
}

/// Every text of `steps`, in script order: captions, lines, replies.
fn texts(steps: &[Step], out: &mut Vec<String>) {
    for step in steps {
        match step {
            Step::Caption { text } | Step::Say { text, .. } | Step::Narrate { text, .. } => {
                out.push(text.clone());
            }
            Step::Choice { options } => {
                for option in options {
                    out.push(option.text.clone());
                    texts(&option.steps, out);
                }
            }
            Step::If {
                then, otherwise, ..
            }
            | Step::IfTest {
                then, otherwise, ..
            } => {
                texts(then, out);
                texts(otherwise, out);
            }
            // Places, clears, music, directives, `@set` and the steps the
            // format grows later hold no text.
            _ => {}
        }
    }
}

#[test]
fn a_scene_in_a_language_has_the_packs_text_and_the_same_ids() {
    let lang = lang(dialogue_pack());
    let english = scene();
    let told = |gender| {
        let mut out = Vec::new();
        texts(&lang.scene(&code("xx"), &english, gender).steps, &mut out);
        out
    };
    assert_eq!(
        told(LeadGender::Female),
        [
            "THE GATE, DUSK",
            "THE GATE IS SHUT.",
            "Open it, {n:king}.",
            "STILL HERE.",
            "Gone.",
            "I will wait here.",
            "Nobody answers.",
            "THEN I CLIMB.",
            "THE WALL IS HIGH.",
            "SHE WAITS.",
        ]
    );
    assert_eq!(told(LeadGender::Male)[9], "HE WAITS.");
    // Only the words change: who stands where, and every line's id.
    let translated = lang.scene(&code("xx"), &english, LeadGender::Male);
    let ids =
        |scene: &Scene| -> Vec<String> { scene.lines().iter().map(|l| l.id.to_string()).collect() };
    assert_eq!(ids(&translated), ids(&english));
    assert_eq!(translated.id, "gate");
    assert_eq!(translated.steps.len(), english.steps.len());
    assert_eq!(translated.steps[2], english.steps[2]);
    // English, and a code with no pack, are the scene itself.
    let male = LeadGender::Male;
    assert_eq!(lang.scene(&LangCode::default(), &english, male), english);
    assert_eq!(lang.scene(&code("zz"), &english, male), english);
}

/// The engine checks what a status holds; this checks its order: screen
/// text, then data, then dialogue.
#[test]
fn status_lists_screen_text_then_data_then_dialogue() {
    let data_ron = r#"[
        (key: "items.potion.name", source: "Potion", text: "Trank"),
        (key: "classes.guard.name", source: "Warden", text: "Wache"),
    ]"#;
    let lines = format!(
        "[{}, (key: {:?}, source: \"The gate is open.\", text: \"x\")]",
        entry("Gone.", "WEG."),
        id("The gate is shut."),
    );
    let pack = pack(data_ron, &[("xx/dialogue/gate.ron", &lines)]).unwrap();
    let english = english_from_source("en/ui.ron", r#"{"a.one": "One"}"#).unwrap();
    let lang = Lang::with_data(english, data(), [(code("xx"), pack)].into());
    let status = lang.status(&code("xx")).unwrap();
    // Screen text, then data, then dialogue.
    assert_eq!(status.missing[0], "a.one");
    assert_eq!(status.missing[1], "battles.gate.note_1");
    // 1 screen text, 13 data texts of 15, 8 lines of 10, dialogue last.
    assert_eq!(status.missing.len(), 1 + 13 + 8);
    assert!(status.missing[14..].contains(&id("Nobody answers.")));
    assert_eq!(
        status.stale,
        ["classes.guard.name".to_owned(), id("The gate is shut.")]
    );
}

#[test]
fn an_orphan_is_paired_with_the_nearest_untranslated_line_of_its_scene() {
    let orphan =
        |key: &str, source: &str| format!("(key: {key:?}, source: {source:?}, text: \"ALT\")");
    let status = |entries: &[String]| {
        let file = format!("[{}]", entries.join(","));
        let pack = pack("[]", &[("xx/dialogue/gate.ron", &file)]).unwrap();
        lang(pack).status(&code("xx")).unwrap()
    };
    // The engine pairs an orphan with a line of its scene, and a caption
    // with a caption. These are the cases it doesn't check.
    let found = status(&[orphan("gate_00000001", "The gate was shut.")]);
    // An orphan isn't missing or stale: it has no key of today's.
    assert!(!found.missing.contains(&"gate_00000001".to_owned()));
    assert_eq!(found.stale, Vec::<String>::new());
    // A line the pack already has isn't a candidate.
    let found = status(&[
        orphan("gate_00000001", "The gate was shut."),
        entry("The gate is shut.", "ZU."),
    ]);
    let nearest = found.orphans[0].nearest.clone();
    assert!(nearest.is_some());
    assert_ne!(nearest, Some(id("The gate is shut.")));
    // A line is never paired with a caption.
    let found = status(&[orphan("gate_00000001", "The gate, dusk.")]);
    assert_ne!(found.orphans[0].nearest, Some(id("The gate, dusk")));
    let found = status(&[
        orphan("caption.gate_00000001", "The gate, dawn"),
        entry("The gate, dusk", "ABENDS"),
    ]);
    assert_eq!(found.orphans[0].nearest, None);
    // A repeat's id (`_2`) belongs to its scene too; orphans come in key
    // order.
    let found = status(&[
        orphan("gate_00000001_2", "Nobody answered."),
        orphan("gate_00000000", "Gone!"),
    ]);
    let pairs: Vec<_> = found
        .orphans
        .iter()
        .map(|o| (o.key.as_str(), o.nearest.clone()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("gate_00000000", Some(id("Gone."))),
            ("gate_00000001_2", Some(id("Nobody answers."))),
        ]
    );
}

#[test]
fn the_embedded_test_pack_has_an_orphan_and_stale_data() {
    let content = crate::load_embedded().unwrap();
    let status = content.lang.status(&code(TEST)).unwrap();
    assert_eq!(status.stale, ["title.continue", "items.iron_axe.name"]);
    assert_eq!(status.orphans.len(), 1);
    let orphan = &status.orphans[0];
    assert_eq!(orphan.key, "test_00000000");
    assert_eq!(orphan.nearest.as_deref(), Some("test_92dc3bd5"));
    assert!(status.missing.contains(&"title.credits".to_owned()));
    assert!(
        status
            .missing
            .contains(&"items.steel_sword.name".to_owned())
    );
    assert!(status.missing.contains(&"test_36a692b7".to_owned()));
    assert!(!status.missing.contains(&"test_5da5d147".to_owned()));
    assert!(!status.missing.contains(&"items.potion.name".to_owned()));
}

/// A line knows the `.dlg` file its scene was written in, by stem, whatever
/// the path says.
#[test]
fn lines_know_their_dlg_file() {
    for (path, stem) in [
        ("assets/dialogue/ch01.dlg", "ch01"),
        (r"C:\game\test.dlg", "test"),
        ("bare", "bare"),
    ] {
        let table =
            dialogue::from_sources(&[(path, "@scene s\n> Hi.\n@end\n")], None, None, None, None)
                .unwrap();
        let mut data = DataText::default();
        data.add_dialogue(&table);
        assert!(data.lines.values().all(|line| line.file == stem), "{path}");
        assert_eq!(data.lines.len(), 1);
    }
}
