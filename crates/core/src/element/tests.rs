use super::*;

use crate::geom::Grid;
use crate::terrain::TerrainRules;

/// The battle tests' terrains: plain, forest, wall, burning, burnt, water,
/// sea, ice (ids 0 to 7), one movement type (foot).
pub(crate) const FOREST: TerrainId = TerrainId(1);
pub(crate) const BURNING: TerrainId = TerrainId(3);
pub(crate) const BURNT: TerrainId = TerrainId(4);
pub(crate) const WATER: TerrainId = TerrainId(5);
pub(crate) const SEA: TerrainId = TerrainId(6);
pub(crate) const ICE: TerrainId = TerrainId(7);

pub(crate) fn sid(id: &str) -> StateId {
    StateId::new(id)
}

/// `assets/data/elements.ron`'s states and reactions, on the battle tests'
/// terrains.
pub(crate) fn test_rules() -> ElementRules {
    use Element::{Fire, Ice, Lightning, Oil, Water, Wind};
    use ReactionEffect::*;
    let state = |rounds, then: Option<&str>| StateDef {
        rounds: Some(rounds),
        then: then.map(sid),
        ..StateDef::default()
    };
    let states = [
        ("wet", state(2, None)),
        ("burning", state(1, None)),
        ("frozen", state(2, Some("wet"))),
        (
            "steam",
            StateDef {
                blocks_range: Some(2),
                ..state(1, None)
            },
        ),
        (
            "charged",
            StateDef {
                shock: 3,
                ..state(1, Some("wet"))
            },
        ),
        (
            "oily",
            StateDef {
                move_cost: 1,
                ..state(3, None)
            },
        ),
    ];
    let on = |s: &str| On::State(sid(s));
    let rows = [
        ((Fire, on("wet")), vec![Set(sid("steam"))]),
        ((Fire, on("frozen")), vec![Set(sid("wet")), Bump(5)]),
        (
            (Fire, on("oily")),
            vec![Blaze {
                through: sid("oily"),
                damage: 5,
            }],
        ),
        ((Fire, On::Terrain(FOREST)), vec![Ignite]),
        ((Ice, on("wet")), vec![Set(sid("frozen")), Root]),
        ((Ice, on("burning")), vec![PutOut]),
        ((Ice, on("steam")), vec![Clear]),
        ((Ice, on("charged")), vec![Set(sid("frozen"))]),
        ((Water, on("burning")), vec![PutOut, Set(sid("wet"))]),
        ((Water, on("oily")), vec![Set(sid("wet"))]),
        ((Water, On::Ground), vec![Set(sid("wet"))]),
        (
            (Lightning, on("wet")),
            vec![
                Set(sid("charged")),
                Shock {
                    through: sid("wet"),
                    reach: 3,
                },
            ],
        ),
        ((Lightning, on("frozen")), vec![Set(sid("wet")), Bump(5)]),
        ((Lightning, on("steam")), vec![Hurt(3)]),
        ((Wind, on("wet")), vec![Swirl(sid("wet"))]),
        ((Wind, on("burning")), vec![Onward]),
        ((Wind, on("oily")), vec![Swirl(sid("oily"))]),
        ((Wind, on("steam")), vec![Clear]),
        ((Wind, on("charged")), vec![HurtAround(3)]),
        ((Wind, On::Ground), vec![Push(5)]),
        ((Oil, on("burning")), vec![Longer(1)]),
        ((Oil, On::Ground), vec![Set(sid("oily"))]),
    ];
    ElementRules {
        states: states.into_iter().map(|(id, d)| (sid(id), d)).collect(),
        terrains: test_terrains(),
        burning: Some(BurningRule {
            terrain: BURNING,
            damage: 5,
            leaves: [(FOREST, BURNT)].into_iter().collect(),
        }),
        ground: Some(MovementTypeId(0)),
        reactions: rows.into_iter().collect(),
        keg: KegRules {
            slick: Some(sid("frozen")),
            ..KegRules::default()
        },
        marks: test_marks(),
        lead_switch: crate::element::LeadSwitch::BeforeBattle,
    }
}

/// A terrain that always holds `state`, which `over` become with it.
fn held(state: &str, over: Vec<TerrainId>) -> TerrainState {
    TerrainState {
        state: sid(state),
        over,
    }
}

/// `elements.ron`'s terrains that hold a state: water and sea wet, ice
/// frozen (over water and sea), burning.
fn test_terrains() -> BTreeMap<TerrainId, TerrainState> {
    [
        (WATER, held("wet", vec![])),
        (SEA, held("wet", vec![])),
        (ICE, held("frozen", vec![WATER, SEA])),
        (BURNING, held("burning", vec![])),
    ]
    .into_iter()
    .collect()
}

/// `elements.ron`'s marks: lasting to the end of the unit's next phase,
/// wet counting as Water, Oil's Mov −1 and every pair.
pub(crate) fn test_marks() -> MarkRules {
    use Element::{Fire, Ice, Lightning, Oil, Water, Wind};
    use MarkEffect::*;
    let pair = |a, b, id: &str, effects| {
        (
            MarkRules::key(a, b),
            PairReaction {
                id: ReactionId::new(id),
                effects,
            },
        )
    };
    let pairs = [
        pair(Fire, Ice, "melt", vec![Multiply(150)]),
        pair(Fire, Water, "vaporize", vec![Multiply(150)]),
        pair(Fire, Lightning, "overload", vec![HurtAround(5), PushAround]),
        pair(Fire, Oil, "ignite", vec![Plus(5), Burn]),
        pair(Water, Ice, "frozen", vec![Root]),
        pair(
            Water,
            Lightning,
            "charged",
            vec![Jump {
                mark: Water,
                reach: 2,
            }],
        ),
        pair(Ice, Lightning, "brittle", vec![Stat(StatKind::Def, -3)]),
        pair(Water, Oil, "washed_off", vec![]),
        pair(Wind, Fire, "swirl", vec![Spread(Fire)]),
        pair(Wind, Ice, "swirl", vec![Spread(Ice)]),
        pair(Wind, Water, "swirl", vec![Spread(Water)]),
        pair(Wind, Lightning, "swirl", vec![Spread(Lightning)]),
        pair(Wind, Oil, "swirl", vec![Spread(Oil)]),
    ];
    MarkRules {
        phases: 1,
        tiles: [(sid("wet"), Water)].into_iter().collect(),
        slows: [(Oil, 1)].into_iter().collect(),
        pairs: pairs.into_iter().collect(),
    }
}

fn table() -> TerrainTable {
    let rules = |name: &str, cost: Option<u8>| TerrainRules {
        name: name.into(),
        move_cost: vec![cost],
        defense: 0,
        avoid: 0,
        heal_percent: 0,
    };
    TerrainTable {
        movement_types: vec!["foot".into()],
        terrains: vec![
            rules("Plain", Some(1)),
            rules("Forest", Some(2)),
            rules("Wall", None),
            rules("Burning", None),
            rules("Burnt", Some(1)),
            rules("Water", Some(5)),
            rules("Sea", None),
            rules("Ice", Some(1)),
        ],
        elements: test_rules(),
    }
}

/// A row of plain, forest, wall, water, sea, ice.
fn row() -> BattleMap {
    let cells = [0, 1, 2, 5, 6, 7].map(TerrainId).to_vec();
    BattleMap::new("Row", Grid::from_cells(6, 1, cells).unwrap())
}

fn stored(map: &mut BattleMap, x: i32, state: &str) {
    map.states.states.insert(
        Pos::new(x, 0),
        TileState {
            state: sid(state),
            side: Phase::Player,
            rounds_left: Some(2),
        },
    );
}

#[test]
fn a_tile_holds_its_stored_state_else_its_terrains_own() {
    let t = table();
    let mut map = row();
    let at = |map: &BattleMap, x| map.tile_state(&t, Pos::new(x, 0)).cloned();
    assert_eq!(at(&map, 0), None);
    assert_eq!(at(&map, 3), Some(sid("wet")));
    assert_eq!(at(&map, 4), Some(sid("wet")));
    assert_eq!(at(&map, 5), Some(sid("frozen")));
    stored(&mut map, 0, "oily");
    stored(&mut map, 3, "steam");
    assert_eq!(at(&map, 0), Some(sid("oily")));
    assert_eq!(at(&map, 3), Some(sid("steam")));
    assert_eq!(at(&map, 9), None);
}

#[test]
fn the_stored_state_decides_then_the_terrain_then_its_own_state_then_ground() {
    let t = table();
    let mut map = row();
    let effects = |map: &BattleMap, element, x| {
        t.elements
            .reaction(element, map, &t, Pos::new(x, 0))
            .map(|(met, e)| (met.cloned(), e.to_vec()))
    };
    // Fire on a forest burns it; on plain it does nothing.
    assert_eq!(
        effects(&map, Element::Fire, 1),
        Some((None, vec![ReactionEffect::Ignite]))
    );
    assert_eq!(effects(&map, Element::Fire, 0), None);
    // Water wets open ground (a forest too), not a wall or the sea.
    let wet = Some((None, vec![ReactionEffect::Set(sid("wet"))]));
    assert_eq!(effects(&map, Element::Water, 0), wet);
    assert_eq!(effects(&map, Element::Water, 1), wet);
    assert_eq!(effects(&map, Element::Water, 2), None);
    assert_eq!(effects(&map, Element::Water, 4), None);
    // The sea's own state: Fire makes steam of it.
    let steam = Some((Some(sid("wet")), vec![ReactionEffect::Set(sid("steam"))]));
    assert_eq!(effects(&map, Element::Fire, 4), steam);
    // A stored state hides the terrain: oil on a forest blazes, and a
    // state with no row for the element stops it there.
    stored(&mut map, 1, "oily");
    assert!(matches!(
        effects(&map, Element::Fire, 1).unwrap().1[0],
        ReactionEffect::Blaze { .. }
    ));
    assert_eq!(effects(&map, Element::Ice, 1), None);
    assert!(t.elements.reacts(Element::Oil));
    assert!(!t.elements.reacts(Element::None));
}

#[test]
fn oily_ground_costs_more_and_steam_blocks_attacks_from_afar() {
    let t = table();
    let mut map = BattleMap::new("Plain", Grid::filled(5, 1, TerrainId(0)));
    let foot = MovementTypeId(0);
    assert_eq!(map.move_cost(&t, Pos::new(1, 0), foot), Some(1));
    stored(&mut map, 1, "oily");
    assert_eq!(map.move_cost(&t, Pos::new(1, 0), foot), Some(2));
    assert_eq!(map.move_cost(&t, Pos::new(7, 0), foot), None);
    stored(&mut map, 2, "steam");
    let blocks = |a, b| map.blocks_attack(&t, Pos::new(a, 0), Pos::new(b, 0));
    assert!(!blocks(1, 2));
    assert!(blocks(0, 2));
    assert!(blocks(2, 4));
    assert!(!blocks(0, 1));
    assert!(!blocks(0, 3));
}

#[test]
fn an_empty_store_is_left_out_of_a_save() {
    let map = row();
    let saved = ron::to_string(&map).unwrap();
    assert!(!saved.contains("states"), "{saved}");
    let mut wet = row();
    stored(&mut wet, 0, "wet");
    let back: BattleMap = ron::from_str(&ron::to_string(&wet).unwrap()).unwrap();
    assert_eq!(back, wet);
}

#[test]
fn a_pair_is_found_in_either_order() {
    let marks = test_marks();
    let melt = marks.pair(Element::Ice, Element::Fire).unwrap();
    assert_eq!(melt.id, ReactionId::new("melt"));
    assert_eq!(marks.pair(Element::Fire, Element::Ice), Some(melt));
    assert_eq!(marks.pair(Element::Ice, Element::Oil), None, "no reaction");
    assert_eq!(marks.pair(Element::Fire, Element::Fire), None);
    // The key puts them in `Element` order.
    let key = (Element::Fire, Element::Ice);
    assert_eq!(MarkRules::key(Element::Ice, Element::Fire), key);
    assert_eq!(MarkRules::key(Element::Fire, Element::Ice), key);
}

#[test]
fn a_multiplier_is_rounded_down_and_a_plus_comes_after_it() {
    let melt = HitBoost {
        percent: 150,
        plus: 0,
    };
    assert_eq!([0, 1, 5, 6, 7].map(|d| melt.apply(d)), [0, 1, 7, 9, 10]);
    let ignite = HitBoost {
        percent: 100,
        plus: 5,
    };
    assert_eq!(ignite.apply(3), 8);
    let marks = test_marks();
    let boost = |a, b| marks.pair(a, b).and_then(PairReaction::boost);
    assert_eq!(boost(Element::Fire, Element::Water), Some(melt));
    assert_eq!(boost(Element::Oil, Element::Fire), Some(ignite));
    assert_eq!(boost(Element::Water, Element::Ice), None, "frozen roots");
}

#[test]
fn a_mark_saves_and_reads_back() {
    let mark = Mark {
        element: Element::Oil,
        phases_left: 1,
        slow: 1,
    };
    let text = ron::to_string(&mark).unwrap();
    assert_eq!(ron::from_str::<Mark>(&text).unwrap(), mark);
}
