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
