//! Battle file tests, against the embedded content (the test map, the
//! placeholder characters and scenes).

use trpg_core::{AiBehavior, Element, Phase, TriggerWhen};

use super::*;
use crate::Content;

fn content() -> Content {
    crate::load_embedded().unwrap_or_else(|e| panic!("{e}"))
}

fn refs(c: &Content) -> BattleRefs<'_> {
    BattleRefs {
        maps: &c.maps,
        terrain: &c.terrain.rules,
        terrain_looks: &c.terrain.display,
        classes: &c.classes,
        items: &c.items,
        characters: &c.characters,
        dialogue: &c.dialogue,
        audio: &c.audio,
    }
}

/// A valid battle on `test_small`: the lead at (3, 5) and the knight at
/// (3, 6), a level-3 boss brigand called Garth with a steel axe on (8, 3),
/// the rogue (Guard AI) arriving on turn 2.
const OK: &str = r#"(
    id: "t",
    map: "test_small",
    player_slots: [
        (character: "lead", pos: (3, 5)),
        (character: "test_knight", pos: (3, 6)),
    ],
    enemies: [
        (template: "test_brigand", level: Some(3), pos: (8, 3), boss: true, name: Some("Garth"),
         loadout: Some((weapons: ["steel_axe"]))),
    ],
    reinforcements: [
        (turn: 2, unit: (character: "test_rogue", pos: (12, 3), ai: Guard)),
    ],
    pack_cap: 3,
    default_pack: ["potion", "elixir"],
    clear_gold: 700,
    clear_items: ["steel_axe"],
    objective: DefeatUnit(unit: "test_rogue", turn_limit: Some(9)),
    triggers: [(when: TurnStart(turn: 1, phase: Player), scene: "test", once: true)],
    difficulty: Hard,
    music: Cue("battle_bright"),
    seed: 42,
)"#;

fn load(c: &Content, source: &str) -> Result<BattleDef, Vec<ContentError>> {
    from_source("b.ron", "t", source, &refs(c))
}

/// The messages of `source` with `from` replaced by `to` (which must be
/// in it).
fn errors(c: &Content, from: &str, to: &str) -> Vec<String> {
    assert!(OK.contains(from), "{from}");
    load(c, &OK.replacen(from, to, 1))
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| {
            assert_eq!(e.file, "b.ron");
            e.message
        })
        .collect()
}

#[test]
fn a_valid_battle_loads() {
    let c = content();
    let def = load(&c, OK).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.id, "t");
    assert_eq!(def.map, c.maps["test_small"].map);
    let slots: Vec<_> = def
        .player_slots
        .iter()
        .map(|s| (s.character.0.as_str(), s.pos))
        .collect();
    assert_eq!(
        slots,
        [("lead", Pos::new(3, 5)), ("test_knight", Pos::new(3, 6))]
    );
    // Enemies are numbered after the two slots, then the reinforcements.
    let garth = &def.enemies[0];
    assert_eq!(garth.id, UnitId(3));
    assert_eq!(garth.name, "Garth");
    assert_eq!(garth.map_label, "Ga");
    assert_eq!(garth.level, 3);
    assert_eq!(garth.role, Role::Boss);
    assert_eq!(garth.faction, Faction::Enemy);
    assert_eq!(
        garth.loadout.weapon(0).map(|w| w.def.0.as_str()),
        Some("steel_axe")
    );
    assert_eq!(garth.loadout.weapon(1), None);
    let rogue = &def.reinforcements[0];
    assert_eq!(rogue.turn, 2);
    assert_eq!(rogue.unit.id, UnitId(4));
    assert_eq!(rogue.unit.ai, AiBehavior::Guard);
    assert_eq!(rogue.unit.role, Role::Regular);
    assert_eq!(rogue.unit.name, "Test Rogue");
    assert!(!def.preparations);
    assert!(def.solo_stock.is_empty() && def.solo_bench.is_empty());
    assert_eq!(def.pack_cap, 3);
    assert_eq!(
        def.default_pack,
        [ItemId::new("potion"), ItemId::new("elixir")]
    );
    assert_eq!(def.clear_gold, 700);
    assert_eq!(def.clear_items, [ItemId::new("steel_axe")]);
    assert_eq!(
        def.objective,
        Objective::DefeatUnit {
            unit: UnitId(4),
            turn_limit: Some(9),
            leftovers: trpg_core::Leftovers::Stay
        }
    );
    assert_eq!(
        def.triggers[0].when,
        TriggerWhen::TurnStart {
            turn: 1,
            phase: Phase::Player
        }
    );
    assert_eq!(def.difficulty, Difficulty::Hard);
    assert_eq!(def.music, BattleMusic::Cue("battle_bright".into()));
    assert_eq!(def.seed, 42);
}

#[test]
fn defaults_fill_what_a_battle_leaves_out() {
    let c = content();
    let source = r#"(
        id: "t",
        map: "test_small",
        player_slots: [(character: "lead", pos: (3, 5))],
        objective: Seize(pos: (5, 5)),
        difficulty: Easy,
        music: Pool("skirmish"),
        seed: 0,
    )"#;
    let def = load(&c, source).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(def.enemies.is_empty() && def.reinforcements.is_empty());
    assert_eq!(def.pack_cap, c.items.rules.default_pack_cap);
    assert_eq!(def.default_pack, [] as [trpg_core::ItemId; 0]);
    assert_eq!(def.clear_gold, 0);
    assert_eq!(def.clear_items, [] as [trpg_core::ItemId; 0]);
    assert_eq!(def.triggers, [] as [trpg_core::Trigger; 0]);
    assert_eq!(def.battle_notes, [] as [trpg_core::BattleNote; 0]);
    assert_eq!(
        def.objective,
        Objective::Seize {
            pos: Pos::new(5, 5),
            by_lord: false,
            turn_limit: None
        }
    );
    let rout = source.replace("Seize(pos: (5, 5))", "Rout()");
    let def = load(&c, &rout).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.objective, Objective::Rout { turn_limit: None });
    let survive = source.replace("Seize(pos: (5, 5))", "Survive(turns: 8)");
    let def = load(&c, &survive).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.objective, Objective::Survive { turns: 8 });
}

/// A battle's map has none of the terrain only places have (ticket 0733),
/// each named once.
#[test]
fn a_battle_map_with_decoration_is_an_error() {
    let mut c = content();
    let id = |name: &str| {
        c.terrain
            .display
            .id_of(name)
            .unwrap_or_else(|| panic!("{name}"))
    };
    let (roof, desk) = (id("roof"), id("desk"));
    let mut map = c.maps["test_small"].clone();
    for (at, terrain) in [((0, 0), roof), ((1, 0), roof), ((2, 0), desk)] {
        if let Some(tile) = map.map.tiles.get_mut(Pos::new(at.0, at.1)) {
            *tile = terrain;
        }
    }
    c.maps.insert("test_small".into(), map);
    let only = "a terrain only for the places behind conversations";
    assert_eq!(
        errors(&c, "seed: 42", "seed: 42"),
        [
            format!("map \"test_small\" has \"desk\", {only}"),
            format!("map \"test_small\" has \"roof\", {only}"),
        ]
    );
}

#[test]
fn file_level_errors() {
    let c = content();
    assert_eq!(
        errors(&c, "id: \"t\"", "id: \"x\""),
        ["id \"x\" must match the file name \"t\""]
    );
    assert_eq!(
        errors(&c, "\"test_small\"", "\"nowhere\""),
        ["no map \"nowhere\""]
    );
    // With Preparations the player packs their own items.
    assert_eq!(
        errors(&c, "pack_cap: 3,", "pack_cap: 3, preparations: true,"),
        [PACK_WITH_PREPARATIONS]
    );
    assert_eq!(
        PACK_WITH_PREPARATIONS,
        "default_pack: a battle with Preparations has none; the player packs their own items"
    );
    let prepared = OK.replacen(
        "default_pack: [\"potion\", \"elixir\"],",
        "preparations: true, solo_stock: [\"potion\", \"iron_sword\"], solo_gold: 750,",
        1,
    );
    let def = load(&c, &prepared).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(def.preparations && def.default_pack.is_empty());
    assert_eq!(def.solo_gold, 750);
    assert_eq!(
        def.solo_stock,
        [ItemId::new("potion"), ItemId::new("iron_sword")]
    );
    assert_eq!(
        errors(&c, "pack_cap: 3,", "pack_cap: 3, solo_stock: [\"nope\"],"),
        ["solo_stock: no item \"nope\""]
    );
    // The solo bench: characters of the army who sit the battle out.
    let benched = OK.replacen(
        "pack_cap: 3,",
        "pack_cap: 3, solo_bench: [\"test_archer\"],",
        1,
    );
    let def = load(&c, &benched).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.solo_bench, [CharacterId("test_archer".into())]);
    for (bench, error) in [
        ("\"nobody\"", "solo_bench: no character \"nobody\""),
        (
            "\"test_knight\"",
            "solo_bench: \"test_knight\" is already in the battle or listed twice",
        ),
        (
            "\"test_rogue\"",
            "solo_bench: \"test_rogue\" is already in the battle or listed twice",
        ),
        (
            "\"test_archer\", \"test_archer\"",
            "solo_bench: \"test_archer\" is already in the battle or listed twice",
        ),
    ] {
        let to = format!("pack_cap: 3, solo_bench: [{bench}],");
        assert_eq!(errors(&c, "pack_cap: 3,", &to), [error]);
    }
    // A RON error is positioned.
    let e = load(&c, "(id: 1)").err().unwrap_or_default();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].line, Some(1));
}

/// The battle's music is required, and names a music cue or a pool of the
/// audio manifest (a sound cue is neither).
#[test]
fn music_errors() {
    let c = content();
    let cue = "music: Cue(\"battle_bright\")";
    let pool = OK.replacen(cue, "music: Pool(\"skirmish\")", 1);
    let def = load(&c, &pool).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.music, BattleMusic::Pool("skirmish".into()));
    assert_eq!(
        errors(&c, cue, "music: Cue(\"nope\")"),
        ["music: no music cue \"nope\""]
    );
    assert_eq!(
        errors(&c, cue, "music: Pool(\"nope\")"),
        ["music: no music pool \"nope\""]
    );
    // A pool isn't a cue, nor a cue a pool, nor a sound music.
    assert_eq!(
        errors(&c, cue, "music: Cue(\"skirmish\")"),
        ["music: no music cue \"skirmish\""]
    );
    assert_eq!(
        errors(&c, cue, "music: Pool(\"battle_bright\")"),
        ["music: no music pool \"battle_bright\""]
    );
    assert_eq!(
        errors(&c, cue, "music: Cue(\"menu_move\")"),
        ["music: no music cue \"menu_move\""]
    );
    let missing = errors(
        &c,
        "    music: Cue(\"battle_bright\"),
",
        "",
    );
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert!(
        missing[0].contains("missing field named `music`"),
        "{missing:?}"
    );
}

#[test]
fn slot_errors() {
    let c = content();
    assert_eq!(
        errors(&c, "\"lead\", pos: (3, 5)", "\"nobody\", pos: (3, 5)"),
        ["player slot 1 (\"nobody\"): no character \"nobody\""]
    );
    assert_eq!(
        errors(&c, "\"lead\", pos: (3, 5)", "\"lead\", pos: (30, 5)"),
        ["player slot 1 (\"lead\"): (30, 5) is outside the 14×8 map"]
    );
    // (0, 0) is sea.
    assert_eq!(
        errors(&c, "\"lead\", pos: (3, 5)", "\"lead\", pos: (0, 0)"),
        ["player slot 1 (\"lead\"): a Exile can't stand on (0, 0)"]
    );
    assert_eq!(
        errors(&c, "pos: (3, 6)", "pos: (3, 5)"),
        ["player slot 2 (\"test_knight\"): (3, 5) is already taken by player slot 1 (\"lead\")"]
    );
    assert_eq!(
        errors(&c, "\"test_knight\"", "\"lead\""),
        [
            "player slot 2 (\"lead\"): character \"lead\" is placed twice",
            "Ellery and Ellery are both labelled \"El\" on the map; give one a map_label"
        ]
    );
}

#[test]
fn enemy_errors() {
    let c = content();
    assert_eq!(
        errors(&c, "(template: \"test_brigand\",", "(template: \"nope\","),
        ["enemy 1: no generic template \"nope\""]
    );
    assert_eq!(
        errors(
            &c,
            "(template: \"test_brigand\",",
            "(template: \"test_brigand\", character: \"test_rogue\","
        ),
        ["enemy 1: give a template or a character, not both"]
    );
    assert_eq!(
        errors(&c, "(template: \"test_brigand\",", "("),
        ["enemy 1: give a template or a character, not both"]
    );
    assert_eq!(
        errors(&c, "character: \"test_rogue\"", "character: \"nope\""),
        [
            "reinforcement 1: no character \"nope\"",
            "objective: no enemy of character \"test_rogue\" to defeat"
        ]
    );
    let cap = c.classes.level_cap;
    assert_eq!(
        errors(&c, "level: Some(3)", "level: Some(0)"),
        [format!("enemy 1: level 0 is outside 1..={cap}")]
    );
    let over = cap + 1;
    assert_eq!(
        errors(&c, "level: Some(3)", &format!("level: Some({over})")),
        [format!("enemy 1: level {over} is outside 1..={cap}")]
    );
    for ok in [1, cap] {
        let level = format!("level: Some({ok})");
        assert_eq!(errors(&c, "level: Some(3)", &level), Vec::<String>::new());
    }
    assert_eq!(
        errors(&c, "pos: (12, 3),", "pos: (12, 3), level: Some(2),"),
        ["reinforcement 1: a character's level comes from characters.ron"]
    );
    assert_eq!(
        errors(&c, "[\"steel_axe\"]", "[\"nope\"]"),
        [format!("enemy 1: {}", loadout_error(&c))]
    );
    assert_eq!(
        errors(&c, "(turn: 2,", "(turn: 0,"),
        ["reinforcement 1: turn 0; turns start at 1"]
    );
    // An enemy on a player's tile; a reinforcement may wait on one.
    assert_eq!(
        errors(&c, "pos: (8, 3)", "pos: (3, 6)"),
        ["enemy 1: (3, 6) is already taken by player slot 2 (\"test_knight\")"]
    );
    assert_eq!(
        errors(&c, "pos: (12, 3)", "pos: (3, 6)"),
        Vec::<String>::new()
    );
    // The rogue both an enemy and a reinforcement.
    assert_eq!(
        errors(
            &c,
            "(template: \"test_brigand\", level: Some(3),",
            "(character: \"test_rogue\","
        ),
        ["reinforcement 1: character \"test_rogue\" is placed twice"]
    );
}

#[test]
fn green_units_carry_their_own_consumables() {
    let c = content();
    let green = OK.replacen(
        "boss: true,",
        "faction: Ally, items: [\"potion\", \"elixir\"],",
        1,
    );
    let def = load(&c, &green).unwrap_or_else(|e| panic!("{e:?}"));
    let garth = &def.enemies[0];
    assert_eq!(garth.faction, Faction::Ally);
    assert_eq!(
        garth.carried,
        [ItemId::new("potion"), ItemId::new("elixir")]
    );
    // Everyone else carries nothing.
    let others = def.reinforcements.iter().map(|r| &r.unit);
    assert!(
        others
            .chain(&def.enemies[1..])
            .all(|u| u.carried.is_empty())
    );
}

#[test]
fn noncombatant_sets_the_role_on_enemies_and_reinforcements() {
    let c = content();
    let source = OK
        .replacen("boss: true,", "faction: Ally, noncombatant: true,", 1)
        .replacen("ai: Guard)", "ai: Guard, noncombatant: true)", 1);
    let def = load(&c, &source).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.enemies[0].role, Role::Noncombatant);
    assert_eq!(def.reinforcements[0].unit.role, Role::Noncombatant);
}

#[test]
fn a_boss_cant_be_noncombatant() {
    let c = content();
    assert_eq!(
        errors(&c, "boss: true,", "boss: true, noncombatant: true,"),
        ["enemy 1: a boss can't be non-combat"]
    );
}

#[test]
fn green_unit_errors() {
    let c = content();
    // Items on a player and an enemy, and a weapon and an unknown item on
    // a green unit: all in one report.
    let source = OK
        .replacen(
            "(character: \"lead\", pos: (3, 5))",
            "(character: \"lead\", pos: (3, 5), items: [\"potion\"])",
            1,
        )
        .replacen("boss: true,", "boss: true, items: [\"potion\"],", 1)
        .replacen(
            "ai: Guard)",
            "ai: Guard, faction: Ally, items: [\"steel_axe\", \"nope\"])",
            1,
        );
    let messages: Vec<String> = load(&c, &source)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(
        messages,
        [
            "player slot 1 (\"lead\"): only green units carry items",
            "enemy 1: only green units carry items",
            "reinforcement 1: item \"steel_axe\" isn't a consumable",
            "reinforcement 1: no item \"nope\"",
            // A green unit isn't an enemy to defeat.
            "objective: no enemy of character \"test_rogue\" to defeat",
        ]
    );
    assert_eq!(
        errors(&c, "boss: true,", "boss: true, faction: Ally,"),
        ["enemy 1: a green unit can't be a boss"]
    );
    assert_eq!(
        errors(&c, "boss: true,", "faction: Ally, defeat: Retreats,"),
        ["enemy 1: only enemies have a `defeat`"]
    );
    for faction in ["Player", "Neutral"] {
        assert_eq!(
            errors(&c, "boss: true,", &format!("faction: {faction},")),
            [format!(
                "enemy 1: faction {faction}; use Enemy, Ally or Beast"
            )]
        );
    }
}

#[test]
fn a_beast_is_its_own_army() {
    let c = content();
    // The rogue, a reinforcement, as a beast: still a unit to defeat.
    let source = OK.replacen("ai: Guard)", "ai: Guard, faction: Beast)", 1);
    let def = load(&c, &source).unwrap_or_else(|e| panic!("{e:?}"));
    let rogue = &def.reinforcements[0].unit;
    assert_eq!(rogue.faction, Faction::Beast);
    assert!(matches!(def.objective, Objective::DefeatUnit { unit, .. } if unit == rogue.id));
    // A boss beast is fine; a beast that retreats or carries items isn't.
    assert_eq!(
        errors(&c, "boss: true,", "boss: true, faction: Beast,"),
        Vec::<String>::new()
    );
    assert_eq!(
        errors(&c, "boss: true,", "faction: Beast, defeat: Retreats,"),
        ["enemy 1: a beast falls at 0 HP; no `defeat`"]
    );
    assert_eq!(
        errors(&c, "boss: true,", "faction: Beast, items: [\"potion\"],"),
        ["enemy 1: only green units carry items"]
    );
}

/// The loadout error of a brigand given an unknown weapon.
fn loadout_error(c: &Content) -> String {
    let mut template = c.characters.generics["test_brigand"].clone();
    template.loadout.weapons = vec![ItemId::new("nope")];
    template
        .unit(
            UnitId(3),
            &c.classes,
            &c.items,
            Faction::Enemy,
            Pos::new(8, 3),
        )
        .err()
        .map_or_default(|e| e.to_string())
}

#[test]
fn objective_errors() {
    let c = content();
    assert_eq!(
        errors(&c, "unit: \"test_rogue\"", "unit: \"lead\""),
        ["objective: no enemy of character \"lead\" to defeat"]
    );
    assert_eq!(
        errors(
            &c,
            "DefeatUnit(unit: \"test_rogue\", turn_limit: Some(9))",
            "Seize(pos: (20, 1))"
        ),
        ["objective: the seize tile (20, 1) is outside the map"]
    );
    assert_eq!(
        errors(
            &c,
            "DefeatUnit(unit: \"test_rogue\", turn_limit: Some(9))",
            "Survive(turns: 0)"
        ),
        ["objective: survive 0 turns"]
    );
    assert_eq!(
        errors(&c, "turn_limit: Some(9)", "turn_limit: Some(0)"),
        ["objective: turn limit 0"]
    );
}

#[test]
fn reinforcements_are_numbered_in_order() {
    let c = content();
    let two = OK.replace(
        "    reinforcements: [\n",
        "    reinforcements: [\n        (turn: 3, unit: (template: \"test_raider\", pos: (13, 3))),\n",
    );
    let def = load(&c, &two).unwrap_or_else(|e| panic!("{e:?}"));
    let ids: Vec<u32> = def.reinforcements.iter().map(|r| r.unit.id.0).collect();
    assert_eq!(ids, [4, 5]);
    // The objective's rogue is the second one now.
    assert_eq!(
        def.objective,
        Objective::DefeatUnit {
            unit: UnitId(5),
            turn_limit: Some(9),
            leftovers: trpg_core::Leftovers::Stay
        }
    );
}

#[test]
fn a_slot_marked_after_enemies_is_numbered_after_them() {
    let c = content();
    let late = OK.replace(
        "(character: \"test_knight\", pos: (3, 6))",
        "(character: \"test_knight\", pos: (3, 6), after_enemies: true),
                 (character: \"test_lord\", pos: (2, 6), after_enemies: true)",
    );
    let def = load(&c, &late).unwrap_or_else(|e| panic!("{e:?}"));
    let slots: Vec<_> = def
        .player_slots
        .iter()
        .map(|s| (s.character.0.as_str(), s.id.0))
        .collect();
    // The lead first, the enemy, then the two marked slots in order, then
    // the reinforcement.
    assert_eq!(slots, [("lead", 1), ("test_knight", 3), ("test_lord", 4)]);
    assert_eq!(def.enemies[0].id, UnitId(2));
    assert_eq!(def.reinforcements[0].unit.id, UnitId(5));
    // A marked slot before an unmarked one: the unmarked one still counts
    // from 1.
    let mixed = OK.replace(
        "(character: \"lead\", pos: (3, 5))",
        "(character: \"lead\", pos: (3, 5), after_enemies: true)",
    );
    let def = load(&c, &mixed).unwrap_or_else(|e| panic!("{e:?}"));
    let ids: Vec<u32> = def.player_slots.iter().map(|s| s.id.0).collect();
    assert_eq!(ids, [3, 1]);
    assert_eq!(def.enemies[0].id, UnitId(2));
    assert_eq!(def.reinforcements[0].unit.id, UnitId(4));
    // Unmarked slots are numbered in order.
    let plain = load(&c, OK).unwrap_or_else(|e| panic!("{e:?}"));
    let ids: Vec<u32> = plain.player_slots.iter().map(|s| s.id.0).collect();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn pack_errors() {
    let c = content();
    // A full pack is fine.
    assert_eq!(
        errors(&c, "\"elixir\"]", "\"elixir\", \"potion\"]"),
        Vec::<String>::new()
    );
    assert_eq!(
        errors(&c, "pack_cap: 3", "pack_cap: 1"),
        ["default_pack: 2 items, more than the pack cap 1"]
    );
    assert_eq!(
        errors(&c, "\"elixir\"]", "\"iron_sword\"]"),
        ["default_pack: \"iron_sword\" isn't a consumable"]
    );
    assert_eq!(
        errors(&c, "\"elixir\"]", "\"nope\"]"),
        ["default_pack: no item \"nope\""]
    );
}

#[test]
fn label_and_trigger_errors() {
    let c = content();
    // Two named enemies labelled "Ro".
    let clash = errors(
        &c,
        "(template: \"test_brigand\", level: Some(3), pos: (8, 3), boss: true, name: Some(\"Garth\"),",
        "(character: \"test_archer\", pos: (8, 3), name: Some(\"Robin\"),",
    );
    assert_eq!(clash.len(), 1, "{clash:?}");
    assert!(clash[0].contains("\"Ro\""), "{clash:?}");
    assert_eq!(
        errors(&c, "scene: \"test\"", "scene: \"nope\""),
        ["trigger 0: no dialogue scene \"nope\""]
    );
}

/// `OK` with `notes` as its battle notes and the boss given the id
/// `"garth"`.
fn with_notes(notes: &str) -> String {
    OK.replacen("boss: true,", "boss: true, id: \"garth\",", 1)
        .replacen(
            "triggers:",
            &format!(
                "battle_notes: {notes},
    triggers:"
            ),
            1,
        )
}

fn note_errors(c: &Content, notes: &str) -> Vec<String> {
    let errors = load(c, &with_notes(notes)).err().unwrap_or_default();
    errors.into_iter().map(|e| e.message).collect()
}

#[test]
fn battle_notes_name_units_by_id_or_character() {
    let c = content();
    let def = load(
        &c,
        &with_notes(
            r#"[
                (text: "  Garth: his axe hits hard. ", units: ["garth"]),
                (text: "Hold the fort.", units: ["test_rogue", "lead", "garth"]),
                (text: "No units."),
            ]"#,
        ),
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    let note = |text: &str, units: &[u32]| BattleNote {
        text: text.into(),
        units: units.iter().map(|&u| UnitId(u)).collect(),
    };
    // Slots 1 and 2, the boss 3, the reinforcement 4; in the order written.
    assert_eq!(
        def.battle_notes,
        [
            note("Garth: his axe hits hard.", &[3]),
            note("Hold the fort.", &[4, 1, 3]),
            note("No units.", &[]),
        ]
    );
    // A reinforcement's id works too.
    let source = with_notes(r#"[(text: "Late.", units: ["late"])]"#).replacen(
        "ai: Guard",
        "ai: Guard, id: \"late\"",
        1,
    );
    let def = load(&c, &source).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.battle_notes, [note("Late.", &[4])]);
}

#[test]
fn battle_note_errors() {
    let c = content();
    assert_eq!(
        note_errors(
            &c,
            r#"[(text: "Elemental: weak to Fire.", units: ["frost_1"])]"#
        ),
        ["battle note 1: no unit \"frost_1\" in the battle"]
    );
    // A template isn't a unit, and a character must be in this battle.
    assert_eq!(
        note_errors(
            &c,
            r#"[(text: "A."), (text: "B.", units: ["test_brigand", "test_archer"])]"#
        ),
        [
            "battle note 2: no unit \"test_brigand\" in the battle",
            "battle note 2: no unit \"test_archer\" in the battle",
        ]
    );
    assert_eq!(
        note_errors(&c, r#"[(text: "A.", units: ["garth", "lead", "garth"])]"#),
        ["battle note 1: \"garth\" is listed twice"]
    );
    assert_eq!(
        note_errors(
            &c,
            r#"[(text: " "), (text: "two
lines")]"#
        ),
        [
            "battle note 1: no text",
            "battle note 2: the text must be one line",
        ]
    );
    let fits = "x".repeat(MAX_NOTE_CHARS);
    assert_eq!(
        note_errors(&c, &format!("[(text: \"{fits}\")]")),
        Vec::<String>::new()
    );
    assert_eq!(
        note_errors(&c, &format!("[(text: \"{fits}x\")]")),
        ["battle note 1: 121 cells, more than 120"]
    );
    let notes = |n: usize| format!("[{}]", "(text: \"A.\"),".repeat(n));
    assert_eq!(note_errors(&c, &notes(MAX_NOTES)), Vec::<String>::new());
    assert_eq!(
        note_errors(&c, &notes(MAX_NOTES + 1)),
        ["battle_notes: 6 notes, more than 5"]
    );
}

#[test]
fn unit_id_errors() {
    let c = content();
    // The reinforcement takes the boss's id.
    let twice = with_notes("[]").replacen("ai: Guard", "ai: Guard, id: \"garth\"", 1);
    let errors = |source: &str| -> Vec<String> {
        let errors = load(&c, source).err().unwrap_or_default();
        errors.into_iter().map(|e| e.message).collect()
    };
    assert_eq!(
        errors(&twice),
        ["reinforcement 1: id \"garth\" is already used"]
    );
    // An id that is also a character here would be ambiguous in a note.
    let clash = with_notes("[]").replacen("id: \"garth\"", "id: \"test_rogue\"", 1);
    assert_eq!(
        errors(&clash),
        ["id \"test_rogue\" is also a character in the battle"]
    );
}

#[test]
fn embedded_battles_load() {
    let c = content();
    assert!(c.battles.contains_key("test"));
    assert!(c.battles.contains_key("quick"));
    let quick = &c.battles["quick"];
    assert_eq!(quick.reinforcements.len(), 1);
    assert_eq!(quick.difficulty.rewind_charges(), 3);
    // Every battle: data only, loaded and checked like any other.
    for (id, def) in &c.battles {
        assert_eq!(&def.id, id);
    }
    // The placeholders are test skirmishes.
    let skirmish = BattleMusic::Pool("skirmish".into());
    assert_eq!(quick.music, skirmish);
    assert_eq!(c.battles["test"].music, skirmish);
}

/// Chapter 1 is won by defeating its `red_captain`; the rest run (Nick,
/// 0845). A test of the content (ADR-0118).
#[test]
fn chapter_1_is_won_by_defeating_its_captain_and_the_rest_flee() {
    if crate::bundle::skip_without_the_game() {
        return;
    }
    let c = content();
    let ch01 = &c.battles["ch01"];
    let captain = ch01
        .enemies
        .iter()
        .find(|u| u.character == Some(CharacterId("red_captain".into())))
        .map(|u| u.id);
    assert_eq!(
        Some(ch01.objective),
        captain.map(|unit| Objective::DefeatUnit {
            unit,
            turn_limit: None,
            leftovers: trpg_core::Leftovers::Flee,
        })
    );
}

#[test]
fn leftovers_default_to_staying() {
    let raw: RawObjective =
        crate::ron_loader::parse_ron("test", r#"DefeatUnit(unit: "x")"#).unwrap();
    let RawObjective::DefeatUnit { leftovers, .. } = raw else {
        panic!("not DefeatUnit");
    };
    assert_eq!(leftovers, trpg_core::Leftovers::Stay);
}

/// A battle may name the light it is fought in (ticket 0438); the name is
/// look data, so the battle itself is the same with or without it.
#[test]
fn a_battle_may_name_its_light() {
    let c = content();
    let seed = "    seed: 42,";
    assert_eq!(light_of("b.ron", OK, &c.lighting), Ok(None));
    let dusk = OK.replacen(seed, "    seed: 42,\n    light: \"dusk\",", 1);
    assert_eq!(
        light_of("b.ron", &dusk, &c.lighting),
        Ok(Some("dusk".to_owned()))
    );
    assert_eq!(load(&c, &dusk), load(&c, OK));
    // A name that is no light: reported where it is written.
    let odd = OK.replacen(seed, "    seed: 42,\n    light: \"midnight\",", 1);
    let line = u32::try_from(odd.lines().count() - 1).unwrap_or(0);
    assert_eq!(
        light_of("b.ron", &odd, &c.lighting),
        Err(ContentError::new(
            "b.ron",
            "light: \"midnight\" is not a light; the lights are \"dark\", \"dark_edge\", \"dawn\", \"dusk\", \"night\", \"noon\""
        )
        .at(line, Some(12)))
    );
    // A file that doesn't parse names none: the battle loader reports it.
    assert_eq!(light_of("b.ron", "(", &c.lighting), Ok(None));
    // The bundle's battle files: the test battle names noon, no other
    // names a light.
    assert_eq!(
        load_lights(&c.lighting),
        Ok(BTreeMap::from([("test".to_owned(), "noon".to_owned())]))
    );
    // A light the lights' file lacks is an error of that battle's file.
    let none = Lighting::default();
    let errors = load_lights(&none).err().unwrap_or_default();
    assert_eq!(errors.len(), 1);
    assert!(errors[0].file.ends_with("battles/test.ron"), "{errors:?}");
}

/// Act 1's battle rules in a battle file (0319): an escape objective with
/// its exit area, and enemies that retreat or can't be killed.
#[test]
fn an_escape_objective_and_defeat_settings_load() {
    let c = content();
    let src = OK
        .replacen(
            "DefeatUnit(unit: \"test_rogue\", turn_limit: Some(9))",
            "Escape(area: (x: 13, y: 2, w: 1, h: 6))",
            1,
        )
        .replacen("boss: true,", "boss: true, defeat: GoesDown,", 1)
        .replacen("ai: Guard)", "ai: Guard, defeat: Retreats)", 1);
    let def = load(&c, &src).unwrap_or_else(|e| panic!("{e:?}"));
    let area = trpg_core::TileRect {
        x: 13,
        y: 2,
        w: 1,
        h: 6,
    };
    assert_eq!(def.objective, Objective::Escape { area });
    assert_eq!(def.enemies[0].defeat, trpg_core::Defeat::GoesDown);
    assert_eq!(
        def.reinforcements[0].unit.defeat,
        trpg_core::Defeat::Retreats
    );
    // Enemies fall by default.
    let def = load(&c, OK).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.enemies[0].defeat, trpg_core::Defeat::Falls);
}

#[test]
fn an_escape_area_must_be_on_the_map() {
    let c = content();
    let objective = "DefeatUnit(unit: \"test_rogue\", turn_limit: Some(9))";
    assert_eq!(
        errors(&c, objective, "Escape(area: (x: 13, y: 2, w: 2, h: 6))"),
        ["objective: the exit area (13, 2) 2×6 isn't on the 14×8 map"]
    );
    assert_eq!(
        errors(&c, objective, "Escape(area: (x: 1, y: 1, w: 0, h: 1))"),
        ["objective: the exit area (1, 1) 0×1 isn't on the 14×8 map"]
    );
}

/// An escape map names its exit (0324), a seize map its Seize point
/// (0331): one line, and only on those maps.
#[test]
fn a_place_name_is_one_line_on_an_escape_or_seize_map() {
    let c = content();
    let objective = "DefeatUnit(unit: \"test_rogue\", turn_limit: Some(9))";
    let escape =
        |name: &str| format!("Escape(area: (x: 13, y: 2, w: 1, h: 6)), place_name: {name}");
    let src = OK.replacen(objective, &escape("\" the east road \""), 1);
    let def = load(&c, &src).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.place_name.as_deref(), Some("the east road"));
    assert_eq!(load(&c, OK).map(|d| d.place_name), Ok(None));
    assert_eq!(
        errors(&c, objective, &escape("\" \"")),
        ["place_name: no text"]
    );
    assert_eq!(
        errors(&c, objective, &escape("\"the\nroad\"")),
        ["place_name: the name must be one line"]
    );
    assert_eq!(
        errors(
            &c,
            objective,
            &format!("{objective}, place_name: \"the road\"")
        ),
        ["place_name: only an escape or seize map names its place"]
    );
    let seize = "Seize(pos: (1, 1), by_lord: false), place_name: \"the scriptorium\"";
    let def = load(&c, &OK.replacen(objective, seize, 1)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.place_name.as_deref(), Some("the scriptorium"));
}

/// 1441: a battle names its elements (the lead's choices); `None` and an
/// element twice are refused; left out, none (all six are offered).
#[test]
fn a_battle_names_its_elements() {
    let c = content();
    let seed = "seed: 42,";
    let with = |list: &str| OK.replacen(seed, &format!("elements: [{list}], {seed}"), 1);
    let def = load(&c, &with("Water, Fire")).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(def.elements, [Element::Water, Element::Fire]);
    assert_eq!(load(&c, OK).map(|d| d.elements), Ok(vec![]));
    let refused = |list: &str| match load(&c, &with(list)) {
        Err(e) => e
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
        Ok(_) => String::new(),
    };
    assert!(refused("Fire, None").contains("None is no element"));
    assert!(refused("Oil, Fire, Oil").contains("Oil is listed twice"));
}

#[test]
fn a_unit_that_cant_be_killed_is_never_recruited() {
    let c = content();
    let src = OK
        .replacen("ai: Guard)", "ai: Guard, defeat: GoesDown)", 1)
        .replacen(
            "triggers: [",
            "triggers: [(when: UnitFell(unit: \"test_rogue\", recruit: true), scene: \"test\", once: true), ",
            1,
        );
    let errors: Vec<String> = load(&c, &src)
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(
        errors,
        ["trigger 0: \"test_rogue\" is recruited but can't be killed: it goes down instead"]
    );
}

/// A battle on `test_village` (five houses) with this `village` entry and
/// these enemy settings.
fn village_battle(village: &str, enemy: &str) -> String {
    format!(
        r#"(
    id: "t",
    map: "test_village",
    player_slots: [(character: "lead", pos: (2, 4))],
    enemies: [(template: "test_raider", pos: (13, 0){enemy})],
    objective: Rout(),
    {village}
    difficulty: Normal,
    music: Cue("battle_bright"),
    seed: 1,
)"#
    )
}

fn village_errors(c: &Content, village: &str, enemy: &str) -> Vec<String> {
    load(c, &village_battle(village, enemy))
        .err()
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.message)
        .collect()
}

/// A village goal (0313): its houses are the map's `house` tiles, in
/// `(y, x)` order; raiders are marked.
#[test]
fn a_village_and_its_raiders_load() {
    let c = content();
    let src = village_battle(
        "village: (minimum: 3, rewards: [Gold(300), Item(\"elixir\")]),",
        ", raider: true",
    );
    let def = load(&c, &src).unwrap_or_else(|e| panic!("{e:?}"));
    let village = def.village.unwrap();
    let p = Pos::new;
    assert_eq!(
        village.houses,
        [p(4, 0), p(1, 2), p(6, 2), p(2, 6), p(6, 6)]
    );
    assert_eq!(village.minimum, 3);
    assert_eq!(Some(village.burnt), c.terrain.display.id_of("burnt"));
    assert_eq!(
        village.rewards,
        [Loot::Gold(300), Loot::Item(ItemId::new("elixir"))]
    );
    assert!(def.enemies[0].raider);
    // Neither is there by default.
    let def = load(&c, OK).unwrap();
    assert_eq!(def.village, None);
    assert!(!def.enemies[0].raider);
    // The test battle loads with both.
    let battle = &c.battles["test_village"];
    assert_eq!(battle.village.as_ref().map(|v| v.houses.len()), Some(5));
    assert!(battle.enemies.iter().any(|u| u.raider));
}

#[test]
fn village_errors_are_reported() {
    let c = content();
    let rewards = "rewards: [Gold(300), Item(\"elixir\")]";
    assert_eq!(
        village_errors(&c, "village: (minimum: 0, rewards: []),", ""),
        ["village: minimum 0; save at least 1 house"]
    );
    // Every house may be the minimum.
    assert_eq!(
        village_errors(&c, "village: (minimum: 5),", ""),
        [] as [String; 0]
    );
    assert_eq!(
        village_errors(&c, "village: (minimum: 6),", ""),
        ["village: minimum 6 but the map has 5 houses"]
    );
    assert_eq!(
        village_errors(&c, "village: (minimum: 4, rewards: []),", ""),
        ["village: 0 rewards; give one per house past the minimum (1)"]
    );
    assert_eq!(
        village_errors(&c, &format!("village: (minimum: 2, {rewards}),"), ""),
        ["village: 2 rewards; give one per house past the minimum (3)"]
    );
    assert_eq!(
        village_errors(
            &c,
            "village: (minimum: 3, rewards: [Gold(0), Item(\"nothing\")]),",
            ""
        ),
        [
            "village: reward 1 is 0 gold",
            "village: reward 2: no item \"nothing\""
        ]
    );
    assert_eq!(
        village_errors(&c, "", ", raider: true"),
        ["raider: only a battle with a `village` has raiders"]
    );
    assert_eq!(
        village_errors(
            &c,
            &format!("village: (minimum: 3, {rewards}),"),
            ", raider: true, faction: Ally"
        ),
        ["enemy 1: only enemies are raiders"]
    );
}

#[test]
fn random_pool_rejects_each_narrative_or_unique_loot_feature() {
    let c = content();
    let b = &c.battles["test_random_meadow"];
    let source = bundle::file("battles/test_random_meadow.ron").expect("file");
    let raw = || parse_ron::<RawBattle>("pool", &source).expect("parse");
    assert!(pool_fits(&raw(), b, 6));
    let reject = |change: fn(&mut RawBattle)| {
        let mut r = raw();
        change(&mut r);
        assert!(!pool_fits(&r, b, 4));
    };
    reject(|r| r.enemies[0].template = None);
    reject(|r| r.enemies[0].character = Some("lead".into()));
    reject(|r| r.enemies[0].loadout = Some(LoadoutDef::default()));
    reject(|r| r.enemies[0].faction = Faction::Ally);
    reject(|r| r.enemies[0].boss = true);
    reject(|r| r.enemies[0].noncombatant = true);
    reject(|r| r.enemies[0].id = Some("named".into()));
    reject(|r| r.enemies[0].name = Some("Named".into()));
    reject(|r| r.enemies[0].items.push("potion".into()));
    reject(|r| r.enemies[0].raider = true);
    reject(|r| r.enemies[0].defeat = Defeat::Retreats);
    reject(|r| {
        let unit = r.enemies.remove(0);
        r.reinforcements.push(RawReinforcement { turn: 2, unit });
    });
    reject(|r| {
        r.battle_notes.push(RawNote {
            text: "Story".into(),
            units: vec![],
        });
    });
    reject(|r| {
        r.village = Some(RawVillage {
            minimum: 1,
            rewards: vec![],
        });
    });
    reject(|r| r.clear_gold = 1);
    reject(|r| r.clear_items.push("potion".into()));
    reject(|r| r.default_pack.push("potion".into()));
    reject(|r| r.player_slots[0].after_enemies = true);
    reject(|r| {
        r.objective = RawObjective::Seize {
            pos: (5, 5),
            by_lord: true,
            turn_limit: None,
        }
    });
    let mut r = raw();
    r.triggers = c
        .battles
        .values()
        .find(|b| !b.triggers.is_empty())
        .expect("scripted battle")
        .triggers
        .clone();
    assert!(!pool_fits(&r, b, 6));
    let mut changed = b.clone();
    changed.difficulty = Difficulty::Normal;
    assert!(!pool_fits(&raw(), &changed, 6));
    changed = b.clone();
    changed.music = BattleMusic::Cue("battle_easy".into());
    assert!(!pool_fits(&raw(), &changed, 6));
    changed = b.clone();
    changed.map.features = c.battles["test"].map.features.clone();
    assert!(!pool_fits(&raw(), &changed, 6));
    assert!(!pool_fits(&raw(), b, 7));
    changed = b.clone();
    changed.id = "missing".into();
    assert!(!random_pool(&changed, 6));
}

#[test]
fn bots_army_loads_and_its_level_is_checked() {
    let content = crate::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let refs = content.battle_refs();
    let source = |level: u32| {
        format!(
            r#"(id: "b", map: "test_skirmish_meadow",
               player_slots: [(character: "lead", pos: (3, 5))],
               enemies: [(template: "test_brigand", pos: (1, 1))],
               objective: Rout(), difficulty: Easy, music: Pool("skirmish"), seed: 1,
               bots_army: (chapter: "ch02", level: {level}))"#
        )
    };
    let def = from_source("b", "b", &source(35), &refs).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        def.bots_army.map(|a| (a.chapter, a.level)),
        Some(("ch02".to_owned(), 35))
    );
    assert!(from_source("b", "b", &source(0), &refs).is_err());
    assert!(from_source("b", "b", &source(100), &refs).is_err());
}

/// Starting element states (ticket 1091): on the map's tiles, for good.
#[test]
fn a_battles_starting_states_are_on_its_map() {
    let c = content();
    let src = OK.replace(
        "    difficulty: Hard,",
        "    states: [((5, 4), \"oily\"), ((6, 3), \"wet\")],\n    difficulty: Hard,",
    );
    let def = load(&c, &src).unwrap_or_else(|e| panic!("{e:?}"));
    let states = &def.map.states.states;
    assert_eq!(states.len(), 2);
    let oily = &states[&Pos::new(5, 4)];
    assert_eq!((oily.state.0.as_str(), oily.rounds_left), ("oily", None));
    assert_eq!(
        load(&c, OK).unwrap().map.states,
        trpg_core::TileStates::default()
    );
    // The test battle starts with some.
    assert!(!c.battles["test_elements"].map.states.states.is_empty());
}

/// Powder kegs (ticket 1443): on the map, unlit, numbered in order.
#[test]
fn a_battles_kegs_are_on_its_map() {
    let c = content();
    let src = OK.replace(
        "    difficulty: Hard,",
        "    kegs: [(5, 4), (7, 4)],
    difficulty: Hard,",
    );
    let def = load(&c, &src).unwrap_or_else(|e| panic!("{e:?}"));
    let kegs: Vec<_> = def.map.kegs.iter().map(|k| (k.id, k.pos, k.fuse)).collect();
    assert_eq!(kegs, [(0, Pos::new(5, 4), None), (1, Pos::new(7, 4), None)]);
    assert_eq!(load(&c, OK).unwrap().map.kegs, []);
    assert_eq!(c.battles["test_kegs"].map.kegs.len(), 2);
}

#[test]
fn bad_kegs_are_reported_and_a_fifth_is_refused() {
    let c = content();
    let with = |kegs: &str| {
        let src = OK.replace(
            "    difficulty: Hard,",
            &format!(
                "    kegs: [{kegs}],
    difficulty: Hard,"
            ),
        );
        load(&c, &src)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|e| e.message)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        with("(5, 4), (6, 4), (7, 4), (8, 4), (5, 5)"),
        ["kegs: 5 kegs; a map has at most 4"]
    );
    assert_eq!(with("(5, 4), (6, 4), (7, 4), (8, 4)"), [] as [String; 0]);
    assert_eq!(with("(50, 4)"), ["keg at (50, 4): outside the map"]);
    // (1, 3) is water, (9, 4) a wall.
    assert_eq!(
        with("(1, 3), (9, 4)"),
        [
            "keg at (1, 3): a keg can't stand there",
            "keg at (9, 4): a keg can't stand there"
        ]
    );
    assert_eq!(with("(5, 4), (5, 4)"), ["keg at (5, 4): listed twice"]);
    assert_eq!(with("(8, 3)"), ["keg at (8, 3): enemy 1 starts there"]);
}

#[test]
fn bad_starting_states_are_reported() {
    let c = content();
    let with = |states: &str| {
        let src = OK.replace(
            "    difficulty: Hard,",
            &format!("    states: [{states}],\n    difficulty: Hard,"),
        );
        load(&c, &src)
            .err()
            .unwrap_or_default()
            .into_iter()
            .map(|e| e.message)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        with(r#"((5, 4), "mud")"#),
        [r#"state "mud" at (5, 4): unknown state"#]
    );
    assert_eq!(
        with(r#"((5, 4), "burning")"#),
        [r#"state "burning" at (5, 4): a fire can't be a starting state"#]
    );
    assert_eq!(
        with(r#"((50, 4), "wet")"#),
        [r#"state "wet" at (50, 4): outside the map"#]
    );
    // (2, 2) is water: wet already.
    assert_eq!(
        with(r#"((2, 2), "oily")"#),
        [r#"state "oily" at (2, 2): its terrain holds a state of its own"#]
    );
    assert_eq!(
        with(r#"((5, 4), "wet"), ((5, 4), "oily")"#),
        [r#"state "oily" at (5, 4): the tile has one already"#]
    );
}
