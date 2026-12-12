use super::*;

fn terrain() -> TerrainDef {
    TerrainDef::load(None).unwrap()
}

/// A small valid file, with `extra` reactions added.
fn file(extra: &str) -> String {
    format!(
        r#"(
    ground: "foot",
    states: [
        (id: "wet", rounds: Some(2)),
        (id: "frozen", rounds: Some(2), then: Some("wet")),
    ],
    terrains: [(terrain: "water", state: "wet"), (terrain: "ice", state: "frozen", over: ["water"])],
    reactions: [
        (Ice, State("wet"), [Set("frozen"), Root]),
        {extra}
    ],
)"#
    )
}

fn errors(source: &str) -> Vec<String> {
    from_source("e.ron", source, &terrain())
        .err()
        .unwrap_or_default()
        .iter()
        .map(|e| e.message.clone())
        .collect()
}

#[test]
fn the_game_file_loads_into_the_terrain_rules() {
    let t = terrain();
    let rules = &t.rules.elements;
    let id = |s: &str| t.display.id_of(s).unwrap();
    assert_eq!(rules.states.len(), 6);
    assert_eq!(rules.own_state(id("sea")), Some(&StateId::new("wet")));
    assert_eq!(rules.terrains[&id("ice")].over, [id("water"), id("sea")]);
    assert_eq!(
        rules.burning.as_ref().map(|b| b.terrain),
        Some(id("burning"))
    );
    assert_eq!(rules.reactions.len(), 22);
    assert_eq!(
        rules.keg,
        trpg_core::KegRules {
            slick: Some(StateId::new("frozen")),
            ..trpg_core::KegRules::default()
        }
    );
    assert_eq!(
        rules.reactions[&(Element::Fire, On::Terrain(id("forest")))],
        [ReactionEffect::Ignite]
    );
    for element in [
        Element::Fire,
        Element::Ice,
        Element::Water,
        Element::Lightning,
        Element::Wind,
        Element::Oil,
    ] {
        assert!(rules.reacts(element), "{element:?}");
    }
}

#[test]
fn a_small_file_loads() {
    let rules = from_source("e.ron", &file(""), &terrain()).unwrap();
    assert_eq!(rules.reactions.len(), 1);
    assert_eq!(
        rules.states[&StateId::new("frozen")].then,
        Some(StateId::new("wet"))
    );
}

#[test]
fn a_reaction_on_an_unknown_state_is_refused() {
    assert_eq!(
        errors(&file(r#"(Fire, State("mud"), [Set("wet")]),"#)),
        [r#"unknown state "mud""#]
    );
    assert_eq!(
        errors(&file(r#"(Fire, State("wet"), [Set("steam")]),"#)),
        [r#"unknown state "steam""#]
    );
}

#[test]
fn unknown_terrains_doubles_and_empty_rows_are_refused() {
    assert_eq!(
        errors(&file(r#"(Fire, Terrain("lava"), [Ignite]),"#)),
        [r#"unknown terrain "lava""#]
    );
    assert_eq!(
        errors(&file(r#"(Ice, State("wet"), [Clear]),"#)),
        [r#"Ice on State("wet") is listed twice"#]
    );
    assert_eq!(
        errors(&file("(Wind, Ground, []),")),
        ["Wind on Ground does nothing"]
    );
    assert_eq!(
        errors(&file("(None, Ground, [Clear]),")),
        ["an element of None never reacts"]
    );
    assert_eq!(
        errors(&file("(Wind, Ground, [Push(-1)]),")),
        ["-1 can't be negative"]
    );
    let bad_ground = file("").replace(r#"ground: "foot""#, r#"ground: "boat""#);
    assert_eq!(errors(&bad_ground), [r#"unknown movement type "boat""#]);
}

/// [`file`] with a `marks` table of `pairs`.
fn with_marks(pairs: &str) -> String {
    file("").replace(
        "\n)",
        &format!("\n    marks: Some((phases: 1, tiles: [(\"wet\", Water)], pairs: [{pairs}])),\n)"),
    )
}

#[test]
fn the_game_files_pairs_load() {
    let t = terrain();
    let marks = &t.rules.elements.marks;
    assert_eq!(marks.phases, 1);
    assert_eq!(marks.tiles[&StateId::new("wet")], Element::Water);
    assert_eq!(marks.slows[&Element::Oil], 1);
    // The 8 pairs of `magic.md` and Wind with each of the other 5.
    assert_eq!(marks.pairs.len(), 13);
    let melt = marks.pair(Element::Ice, Element::Fire).unwrap();
    assert_eq!(melt.id, ReactionId::new("melt"));
    assert_eq!(melt.effects, [MarkEffect::Multiply(150)]);
    assert_eq!(
        marks
            .pair(Element::Ice, Element::Lightning)
            .unwrap()
            .effects,
        [MarkEffect::Stat(StatKind::Def, -3)]
    );
    assert_eq!(
        marks.pair(Element::Water, Element::Oil).unwrap().effects,
        []
    );
    assert_eq!(marks.pair(Element::Lightning, Element::Oil), None);
}

#[test]
fn a_small_marks_table_loads() {
    let source = with_marks(r#"(pair: (Ice, Fire), id: "melt", effects: [Multiply(150)])"#);
    let rules = from_source("e.ron", &source, &terrain()).unwrap();
    assert_eq!(rules.marks.pairs.len(), 1);
    assert!(rules.marks.pair(Element::Fire, Element::Ice).is_some());
    // Left out: no pairs, so marks never react.
    let rules = from_source("e.ron", &file(""), &terrain()).unwrap();
    assert_eq!(rules.marks, MarkRules::default());
}

#[test]
fn the_content_check_refuses_an_unknown_element_or_effect_in_a_pair() {
    let unknown = |pair: &str| !errors(&with_marks(pair)).is_empty();
    assert!(unknown(r#"(pair: (Fire, Mud), id: "x", effects: [])"#));
    assert!(unknown(
        r#"(pair: (Fire, Ice), id: "x", effects: [Explode])"#
    ));
    assert_eq!(
        errors(&with_marks(r#"(pair: (None, Ice), id: "x", effects: [])"#)),
        ["an element of None never marks"]
    );
    assert_eq!(
        errors(&with_marks(r#"(pair: (Ice, Ice), id: "x", effects: [])"#)),
        ["Ice with itself only renews its mark"]
    );
    assert_eq!(
        errors(&with_marks(
            r#"(pair: (Ice, Fire), id: "a", effects: []), (pair: (Fire, Ice), id: "b", effects: [])"#
        )),
        ["Fire with Ice is listed twice"]
    );
    assert_eq!(
        errors(&with_marks(
            r#"(pair: (Ice, Fire), id: "x", effects: [Plus(-1)])"#
        )),
        ["-1 can't be negative"]
    );
    let twice = with_marks("").replace(
        r#"tiles: [("wet", Water)]"#,
        r#"tiles: [("wet", Water), ("wet", Ice)], slows: [(Oil, 1), (Oil, 2), (Fire, -1)]"#,
    );
    assert_eq!(
        errors(&twice),
        [
            r#"state "wet" is listed twice"#,
            "Oil slows twice",
            "-1 can't be negative"
        ]
    );
    let none = with_marks("").replace(r#"("wet", Water)"#, r#"("wet", None)"#);
    assert_eq!(errors(&none), ["an element of None never marks"]);
    let no_phase = with_marks("").replace("phases: 1", "phases: 0");
    assert_eq!(errors(&no_phase), ["a mark must last at least 1 phase"]);
}
