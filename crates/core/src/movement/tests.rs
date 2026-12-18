//! Tests for `movement`. Scenarios are drawn in ASCII:
//!
//! - Terrain: `.` plain, `F` forest, `^` mountain, `A` peak, `~` river,
//!   `=` sea, `#` wall (costs as in `docs/design/terrain.md`).
//! - Units (standing on plain): `@` the mover, `p` player, `a` ally (green),
//!   `e` enemy, `n` neutral.
//! - Reach pictures: a digit is a stoppable tile's cost, `+` a tile the
//!   mover can pass through but not stop on, anything else is unreachable.
//! - Tile-set pictures: `*` is a member.

use std::collections::{BTreeMap, BTreeSet};

use proptest::prelude::*;

use super::*;
use crate::class::ClassDef;
use crate::geom::Grid;
use crate::stats::{Growths, StatValue, Stats};
use crate::terrain::{TerrainId, TerrainRules};
use crate::testing;

const TERRAIN_CHARS: [char; 7] = ['.', 'F', '^', 'A', '~', '=', '#'];
const CLASSES: [&str; 4] = ["foot", "mounted", "armored", "flying"];
const MOVER: UnitId = UnitId(0);

fn terrain() -> TerrainTable {
    let rules = |name: &str, cost: [Option<u8>; 4]| TerrainRules {
        name: name.to_owned(),
        move_cost: cost.to_vec(),
        defense: 0,
        avoid: 0,
        heal_percent: 0,
    };
    TerrainTable {
        elements: crate::element::ElementRules::default(),
        movement_types: CLASSES.iter().map(|&c| c.to_owned()).collect(),
        terrains: vec![
            rules("Plain", [Some(1); 4]),
            rules("Forest", [Some(2), Some(3), Some(2), Some(1)]),
            rules("Mountain", [Some(3), Some(5), None, Some(1)]),
            rules("Peak", [None, None, None, Some(3)]),
            rules("River", [Some(5), None, None, Some(1)]),
            rules("Sea", [None, None, None, Some(1)]),
            rules("Wall", [None; 4]),
        ],
    }
}

/// One class per movement type, named after it.
fn classes() -> ClassTable {
    let class = |i: u8, id: &str| ClassDef {
        movement_type: MovementTypeId(i),
        move_points: 5,
        base: Stats::from_growable([10; 7], 5),
        growths: Growths([0; 7]),
        ..testing::class(id)
    };
    ClassTable {
        classes: (0u8..)
            .zip(CLASSES)
            .map(|(i, id)| (ClassId(id.into()), class(i, id)))
            .collect(),
        ..ClassTable::default()
    }
}

fn unit(id: u32, class: &str, faction: Faction, pos: Pos, mov: StatValue) -> Unit {
    Unit {
        element: None,
        id: UnitId(id),
        character: None,
        name: format!("u{id}"),
        class: ClassId(class.into()),
        level: 1,
        exp: 0,
        class_records: BTreeMap::new(),
        stats: Stats::from_growable([10; 7], mov),
        hp: 10,
        faction,
        pos,
        acted: false,
        is_lord: false,
        role: crate::unit::Role::Regular,
        ai: crate::ai::AiBehavior::Aggressive,
        weapon_ranks: BTreeMap::new(),
        map_label: format!("u{id}"),
        weapon_exp: BTreeMap::new(),
        loadout: crate::item::Loadout::default(),
        personal_spells: vec![],
        learned: std::collections::BTreeSet::new(),
        spells: crate::spell::SpellState::default(),
        learned_skills: std::collections::BTreeSet::new(),
        effects: Vec::new(),
        mark: None,
        skill_uses: crate::skill::SkillUses::default(),
        defeat: crate::Defeat::Falls,
        talent: None,
        carried: Vec::new(),
        raider: false,
        mount: crate::mount::Mount::default(),
    }
}

fn at(i: usize) -> i32 {
    i32::try_from(i).unwrap()
}

#[derive(Debug, Clone)]
struct Scene {
    rows: Vec<String>,
    map: BattleMap,
    terrain: TerrainTable,
    classes: ClassTable,
    units: Vec<Unit>,
}

impl Scene {
    fn reach(&self, id: UnitId) -> Result<Reach, MoveError> {
        reachable(&self.map, &self.terrain, &self.classes, &self.units, id)
    }

    fn path_cost(&self, path: &[Pos]) -> Result<u32, PathError> {
        path_cost(
            &self.map,
            &self.terrain,
            &self.classes,
            &self.units,
            MOVER,
            path,
        )
    }

    fn threat(&self, id: UnitId, ranges: &[AttackRange]) -> Result<TileSet, MoveError> {
        threat_area(
            &self.map,
            &self.terrain,
            &self.classes,
            &self.units,
            id,
            ranges,
        )
    }

    /// Draws `reach` over the scene (see the module docs).
    fn render(&self, reach: &Reach) -> Vec<String> {
        self.picture(|pos, ch| match reach.cost(pos) {
            Some(c) if reach.is_stoppable(pos) => char::from_digit(c, 36).unwrap_or('?'),
            Some(_) => '+',
            None => ch,
        })
    }

    /// Draws `set` over the scene: `*` for members.
    fn draw(&self, set: &TileSet) -> Vec<String> {
        self.picture(|pos, ch| if set.contains(pos) { '*' } else { ch })
    }

    fn picture(&self, cell: impl Fn(Pos, char) -> char) -> Vec<String> {
        (0..)
            .zip(&self.rows)
            .map(|(y, row)| {
                (0..)
                    .zip(row.chars())
                    .map(|(x, ch)| cell(Pos::new(x, y), ch))
                    .collect()
            })
            .collect()
    }
}

/// Parses an ASCII scene. Every unit is of `class` with Mov `mov`; `@` (the
/// mover, [`MOVER`]) is of faction `mover`; other units get ids from 1 in
/// reading order.
fn scene_as(rows: &[&str], class: &str, mov: StatValue, mover: Faction) -> Scene {
    let height = u16::try_from(rows.len()).unwrap();
    let width = u16::try_from(rows[0].chars().count()).unwrap();
    let mut tiles = Vec::new();
    let mut units = Vec::new();
    let mut next_id = 1;
    for (y, row) in rows.iter().enumerate() {
        assert_eq!(row.chars().count(), usize::from(width), "ragged scene");
        for (x, ch) in row.chars().enumerate() {
            let pos = Pos::new(at(x), at(y));
            let faction = match ch {
                '@' => Some(mover),
                'p' => Some(Faction::Player),
                'a' => Some(Faction::Ally),
                'e' => Some(Faction::Enemy),
                'n' => Some(Faction::Neutral),
                'b' => Some(Faction::Beast),
                _ => None,
            };
            let terrain = if let Some(f) = faction {
                let id = if ch == '@' { 0 } else { next_id };
                next_id += u32::from(ch != '@');
                units.push(unit(id, class, f, pos, mov));
                0
            } else {
                TERRAIN_CHARS.iter().position(|&c| c == ch).unwrap()
            };
            tiles.push(TerrainId(u16::try_from(terrain).unwrap()));
        }
    }
    Scene {
        rows: rows.iter().map(|&r| r.to_owned()).collect(),
        map: BattleMap::new("test", Grid::from_cells(width, height, tiles).unwrap()),
        terrain: terrain(),
        classes: classes(),
        units,
    }
}

fn scene(rows: &[&str], class: &str, mov: StatValue) -> Scene {
    scene_as(rows, class, mov, Faction::Player)
}

/// Asserts the reach picture of `@` in `rows`.
fn check_as(rows: &[&str], class: &str, mov: StatValue, mover: Faction, expected: &[&str]) {
    let s = scene_as(rows, class, mov, mover);
    let reach = s.reach(MOVER).unwrap();
    assert_eq!(s.render(&reach), expected, "{class}, Mov {mov}, {mover:?}");
}

fn check(rows: &[&str], class: &str, mov: StatValue, expected: &[&str]) {
    check_as(rows, class, mov, Faction::Player, expected);
}

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

// ---------------------------------------------------------------- scenarios

/// Each search adds one to the thread's count (1247).
#[test]
fn each_search_is_counted() {
    let s = scene(&["@.."], "foot", 2);
    let before = searches();
    s.reach(MOVER).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(searches() - before, 1);
    s.reach(MOVER).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(searches() - before, 2);
}

#[test]
fn wall_blocks() {
    check(
        &["@.#..", ".##..", "....."],
        "foot",
        4,
        &["01#..", "1##..", "234.."],
    );
}

#[test]
fn forest_costs_two_on_foot_three_mounted() {
    check(&["@F.", "..."], "foot", 2, &["02.", "12."]);
    check(&["@F.", "..."], "mounted", 3, &["03.", "123"]);
    check(&["@F.", "..."], "armored", 2, &["02.", "12."]);
}

#[test]
fn mountains_by_movement_type() {
    check(&["@^."], "foot", 4, &["034"]);
    check(&["@^."], "mounted", 6, &["056"]);
    check(&["@^."], "armored", 9, &["0^."]);
    check(&["@^."], "flying", 2, &["012"]);
}

#[test]
fn sea_is_impassable_for_foot() {
    check(&["@.=."], "foot", 9, &["01=."]);
    check(&["@.=."], "mounted", 9, &["01=."]);
}

#[test]
fn rivers_are_wadeable_on_foot_only() {
    check(&["@~."], "foot", 6, &["056"]);
    check(&["@~."], "foot", 4, &["0~."]);
    check(&["@~."], "mounted", 9, &["0~."]);
    check(&["@~."], "armored", 9, &["0~."]);
}

#[test]
fn flying_pays_one_everywhere_but_peaks_and_walls() {
    check(&["@F^~=A#."], "flying", 12, &["012347#."]);
    // On foot: forest 2, mountain 3, river 5 (total 10 = "a"), sea blocks.
    check(&["@F^~=A#."], "foot", 12, &["025a=A#."]);
}

#[test]
fn passes_through_friends_but_cant_stop_on_them() {
    let rows = ["#####", "@pan.", "#####"];
    check(&rows, "foot", 4, &["#####", "0+++4", "#####"]);
    // Out of move on a friend's tile: passable, not stoppable.
    check(&["@p"], "foot", 3, &["0+"]);
}

#[test]
fn blocked_by_enemies() {
    check(&["@e.."], "foot", 5, &["0e.."]);
    check(&["@e.", "..."], "foot", 3, &["0e.", "123"]);
    check(&["@e.", "..."], "foot", 4, &["0e4", "123"]);
}

#[test]
fn hostility_depends_on_the_movers_faction() {
    // An enemy passes neutrals, is blocked by players and allies.
    check_as(&["@n.p."], "foot", 4, Faction::Enemy, &["0+2p."]);
    check_as(&["@n.a."], "foot", 4, Faction::Enemy, &["0+2a."]);
    // A green ally passes players, is blocked by enemies.
    check_as(&["@p.e."], "foot", 4, Faction::Ally, &["0+2e."]);
    // A neutral passes everyone.
    check_as(&["@e.p."], "foot", 4, Faction::Neutral, &["0+2+4"]);
}

#[test]
fn zero_or_negative_mov_only_keeps_the_start() {
    check(&["@.."], "foot", 0, &["0.."]);
    check(&["@.."], "foot", -1, &["0.."]);
}

#[test]
fn exact_budget_is_reachable() {
    check(&["@...."], "foot", 3, &["0123."]);
}

#[test]
fn ties_prefer_the_smaller_y_x_key() {
    let s = scene(&["@..", "...", "..."], "foot", 4);
    let reach = s.reach(MOVER).unwrap();
    // (1,0) is expanded before (0,1), so paths go right first.
    assert_eq!(
        reach.path_to(p(1, 1)),
        Some(vec![p(0, 0), p(1, 0), p(1, 1)])
    );
    assert_eq!(
        reach.path_to(p(2, 2)),
        Some(vec![p(0, 0), p(1, 0), p(2, 0), p(2, 1), p(2, 2)])
    );
    assert_eq!(
        reach.path_to(p(0, 2)),
        Some(vec![p(0, 0), p(0, 1), p(0, 2)])
    );
}

#[test]
fn paths_take_the_cheapest_route() {
    let s = scene(&["@F.", "..."], "foot", 3);
    let reach = s.reach(MOVER).unwrap();
    // Through the forest (2 + 1) beats around it (4).
    assert_eq!(
        reach.path_to(p(2, 0)),
        Some(vec![p(0, 0), p(1, 0), p(2, 0)])
    );
    assert_eq!(reach.cost(p(2, 0)), Some(3));
    let s = scene(&["@F.", "..."], "mounted", 4);
    let reach = s.reach(MOVER).unwrap();
    // Mounted: through (3 + 1) and around (4) tie.
    assert_eq!(reach.cost(p(2, 0)), Some(4));
    let s = scene(&["@^.", "..."], "foot", 4);
    let reach = s.reach(MOVER).unwrap();
    // On foot, climbing (3) beats walking round to the mountain (1 + 1 + 3).
    assert_eq!(reach.cost(p(1, 0)), Some(3));
    let s = scene(&["@^.", "..."], "mounted", 9);
    let reach = s.reach(MOVER).unwrap();
    // Mounted: 1 + 1 + 1 + 1 around beats 5 + 1 through.
    assert_eq!(
        reach.path_to(p(2, 0)),
        Some(vec![p(0, 0), p(0, 1), p(1, 1), p(2, 1), p(2, 0)])
    );
    assert_eq!(reach.cost(p(1, 0)), Some(5));
}

#[test]
fn reach_accessors() {
    let s = scene(&["#@p.", "...."], "foot", 2);
    let reach = s.reach(MOVER).unwrap();
    assert_eq!(reach.origin(), p(1, 0));
    assert_eq!(reach.budget(), 2);
    assert_eq!(s.render(&reach), ["#0+2", "212."]);
    assert!(reach.is_passable(p(2, 0)));
    assert!(!reach.is_stoppable(p(2, 0)));
    assert!(reach.is_stoppable(p(1, 0)));
    assert!(!reach.is_passable(p(0, 0)));
    assert!(!reach.is_passable(p(3, 1)));
    assert_eq!(reach.cost(p(9, 9)), None);
    assert_eq!(reach.cost(p(-1, 0)), None);
    assert_eq!(s.draw(&reach.passable()), ["#***", "***."]);
    assert_eq!(s.draw(reach.stoppable()), ["#*p*", "***."]);
    assert_eq!(reach.path_to(p(1, 0)), Some(vec![p(1, 0)]));
    assert_eq!(reach.path_to(p(3, 1)), None);
    assert_eq!(reach.path_to(p(0, 0)), None);
    assert_eq!(
        reach.path_to(p(3, 0)),
        Some(vec![p(1, 0), p(2, 0), p(3, 0)])
    );
}

#[test]
fn reachable_errors() {
    let mut s = scene(&["@.."], "foot", 3);
    assert_eq!(
        s.reach(UnitId(9)).unwrap_err(),
        MoveError::UnknownUnit(UnitId(9))
    );
    s.units[0].class = ClassId("boat".into());
    assert_eq!(
        s.reach(MOVER).unwrap_err(),
        MoveError::UnknownClass(ClassId("boat".into()))
    );
    for off in [p(-1, 0), p(3, 0), p(0, 1), p(0, -1)] {
        let mut s = scene(&["@.."], "foot", 3);
        s.units[0].pos = off;
        assert_eq!(s.reach(MOVER).unwrap_err(), MoveError::OffMap(MOVER));
    }
}

// ---------------------------------------------------------------- path_cost

#[test]
fn path_cost_accepts_legal_paths() {
    let s = scene(&["@F.e", "..#."], "foot", 4);
    assert_eq!(s.path_cost(&[p(0, 0)]), Ok(0));
    assert_eq!(s.path_cost(&[p(0, 0), p(1, 0), p(2, 0)]), Ok(3));
    // Back and forth is legal, and costs every step.
    assert_eq!(s.path_cost(&[p(0, 0), p(0, 1), p(0, 0), p(0, 1)]), Ok(3));
    // Exactly the budget.
    assert_eq!(s.path_cost(&[p(0, 0), p(0, 1), p(1, 1), p(1, 0)]), Ok(4));
    // Through a friend.
    let s = scene(&["@p."], "foot", 2);
    assert_eq!(s.path_cost(&[p(0, 0), p(1, 0), p(2, 0)]), Ok(2));
}

#[test]
fn path_cost_rejects_illegal_paths() {
    let s = scene(&["@F.e", "..#."], "foot", 4);
    assert_eq!(s.path_cost(&[]), Err(PathError::Empty));
    assert_eq!(s.path_cost(&[p(1, 0)]), Err(PathError::WrongStart));
    assert_eq!(
        s.path_cost(&[p(0, 0), p(1, 1)]),
        Err(PathError::NotAdjacent { index: 1 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(0, 0)]),
        Err(PathError::NotAdjacent { index: 1 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(0, 1), p(0, 3)]),
        Err(PathError::NotAdjacent { index: 2 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(0, 1), p(1, 1), p(2, 1)]),
        Err(PathError::Impassable { index: 3 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(0, -1)]),
        Err(PathError::Impassable { index: 1 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(1, 0), p(2, 0), p(3, 0)]),
        Err(PathError::Hostile { index: 3 })
    );
    assert_eq!(
        s.path_cost(&[p(0, 0), p(0, 1), p(1, 1), p(1, 0), p(2, 0)]),
        Err(PathError::OverBudget { cost: 5, budget: 4 })
    );
    assert_eq!(
        path_cost(&s.map, &s.terrain, &s.classes, &s.units, UnitId(7), &[]),
        Err(PathError::Mover(MoveError::UnknownUnit(UnitId(7))))
    );
}

#[test]
fn error_messages() {
    let cases: [(Box<dyn std::error::Error>, &str); 10] = [
        (
            Box::new(MoveError::UnknownUnit(UnitId(3))),
            "no unit with id 3",
        ),
        (
            Box::new(MoveError::UnknownClass(ClassId("boat".into()))),
            "unknown class \"boat\"",
        ),
        (
            Box::new(MoveError::OffMap(UnitId(4))),
            "unit 4 is outside the map",
        ),
        (
            Box::new(PathError::Mover(MoveError::OffMap(UnitId(4)))),
            "unit 4 is outside the map",
        ),
        (Box::new(PathError::Empty), "the path is empty"),
        (
            Box::new(PathError::WrongStart),
            "the path doesn't start at the unit",
        ),
        (
            Box::new(PathError::NotAdjacent { index: 2 }),
            "step 2 isn't to a neighbouring tile",
        ),
        (
            Box::new(PathError::Impassable { index: 3 }),
            "step 3 is impassable",
        ),
        (
            Box::new(PathError::Hostile { index: 4 }),
            "step 4 enters an enemy's tile",
        ),
        (
            Box::new(PathError::OverBudget { cost: 7, budget: 5 }),
            "the path costs 7 but the unit has 5 move",
        ),
    ];
    for (error, message) in cases {
        assert_eq!(error.to_string(), message);
    }
}

// ------------------------------------------------------------- attack tiles

fn attack_picture(rows: &[&str], mov: StatValue, min: u32, max: u32) -> Vec<String> {
    let s = scene(rows, "foot", mov);
    s.draw(&attack_tiles(&s.reach(MOVER).unwrap(), min, max))
}

const OPEN_5: [&str; 5] = [".....", ".....", "..@..", ".....", "....."];

#[test]
fn attack_tiles_range_1() {
    assert_eq!(
        attack_picture(&OPEN_5, 0, 1, 1),
        [".....", "..*..", ".*@*.", "..*..", "....."]
    );
}

#[test]
fn attack_tiles_range_2() {
    assert_eq!(
        attack_picture(&OPEN_5, 0, 2, 2),
        ["..*..", ".*.*.", "*.@.*", ".*.*.", "..*.."]
    );
}

#[test]
fn attack_tiles_range_1_to_2() {
    assert_eq!(
        attack_picture(&OPEN_5, 0, 1, 2),
        ["..*..", ".***.", "**@**", ".***.", "..*.."]
    );
}

#[test]
fn attack_tiles_surround_the_move_area() {
    // Mov 1: stoppable is a plus; range 1 rings it.
    assert_eq!(
        attack_picture(&OPEN_5, 1, 1, 1),
        ["..*..", ".*.*.", "*.@.*", ".*.*.", "..*.."]
    );
    // Range 2 from the plus: the tiles at distance 2 and 3 from the centre.
    assert_eq!(
        attack_picture(&OPEN_5, 1, 2, 2),
        [".***.", "**.**", "*.@.*", "**.**", ".***."]
    );
}

#[test]
fn attack_tiles_include_friends_and_walls_and_clip_at_edges() {
    // The friend's tile is passable but not stoppable, so it is red.
    assert_eq!(attack_picture(&["@p."], 2, 1, 1), ["@*."]);
    // Walls are in range too.
    assert_eq!(attack_picture(&["@#."], 0, 1, 1), ["@*."]);
    // Corner: only the in-map tiles.
    assert_eq!(
        attack_picture(&["@..", "...", "..."], 0, 1, 2),
        ["@**", "**.", "*.."]
    );
}

#[test]
fn attack_tiles_degenerate_ranges() {
    assert_eq!(attack_picture(&OPEN_5, 0, 2, 1), OPEN_5);
    // Range 0 is the unit's own tile, which is stoppable.
    assert_eq!(attack_picture(&OPEN_5, 0, 0, 0), OPEN_5);
    // Huge ranges cover the whole map.
    assert_eq!(
        attack_picture(&["@..", "..."], 0, 1, u32::MAX),
        ["@**", "***"]
    );
    assert_eq!(
        attack_picture(&["@..", "..."], 0, 3, u32::MAX),
        ["@..", "..*"]
    );
}

// ------------------------------------------------------ threat, danger zone

#[test]
fn threat_area_is_stoppable_plus_attack() {
    let s = scene(&OPEN_5, "foot", 1);
    assert_eq!(
        s.draw(&s.threat(MOVER, &[(1, 1)]).unwrap()),
        ["..*..", ".***.", "*****", ".***.", "..*.."]
    );
    // Two weapons: the union of both rings.
    let s = scene(&OPEN_5, "foot", 0);
    assert_eq!(
        s.draw(&s.threat(MOVER, &[(1, 1), (2, 2)]).unwrap()),
        ["..*..", ".***.", "*****", ".***.", "..*.."]
    );
    // A bow only: its own tile and the ring at 2.
    assert_eq!(
        s.draw(&s.threat(MOVER, &[(2, 2)]).unwrap()),
        ["..*..", ".*.*.", "*.*.*", ".*.*.", "..*.."]
    );
}

#[test]
fn threat_area_of_a_mage_covers_spell_range() {
    // A 0-slot mage's attack spell (range 1-2) threatens the same tiles a
    // weapon of that range would.
    let s = scene(&OPEN_5, "foot", 0);
    assert_eq!(
        s.draw(&s.threat(MOVER, &[(1, 2)]).unwrap()),
        ["..*..", ".***.", "*****", ".***.", "..*.."]
    );
}

#[test]
fn threat_area_without_weapons_is_empty() {
    let s = scene(&OPEN_5, "foot", 3);
    assert!(s.threat(MOVER, &[]).unwrap().is_empty());
    assert_eq!(
        s.threat(UnitId(5), &[]),
        Err(MoveError::UnknownUnit(UnitId(5)))
    );
}

#[test]
fn danger_zone_unions_hostile_threats() {
    let s = scene(&["e...p...e"], "foot", 1);
    // Enemies: the left one has a sword (1), the right one a bow (2).
    let ranges = |u: &Unit| vec![if u.pos.x == 0 { (1, 1) } else { (2, 2) }];
    let zone = |f| danger_zone(&s.map, &s.terrain, &s.classes, &s.units, f, ranges).unwrap();
    assert_eq!(s.draw(&zone(Faction::Player)), ["***.p****"]);
    assert_eq!(s.draw(&zone(Faction::Ally)), ["***.p****"]);
    // The player (bow, Mov 1) threatens 1–7 for the enemies.
    assert_eq!(s.draw(&zone(Faction::Enemy)), ["e*******e"]);
    assert!(zone(Faction::Neutral).is_empty());
}

#[test]
fn a_beast_is_in_every_sides_danger_zone_and_every_side_in_its() {
    // Swords, Mov 1: the beast (x 4) threatens 2–6, the player 0–2, the
    // enemy 6–8.
    let s = scene(&["p...b...e"], "foot", 1);
    let zone = |f| {
        danger_zone(&s.map, &s.terrain, &s.classes, &s.units, f, |_| {
            vec![(1, 1)]
        })
        .unwrap()
    };
    assert_eq!(s.draw(&zone(Faction::Player)), ["p.*******"]);
    assert_eq!(s.draw(&zone(Faction::Enemy)), ["*******.e"]);
    assert_eq!(s.draw(&zone(Faction::Neutral)), ["p.*****.e"]);
    assert_eq!(s.draw(&zone(Faction::Beast)), ["***.b.***"]);
}

#[test]
fn danger_zone_reports_bad_units() {
    let mut s = scene(&["e.p"], "foot", 1);
    s.units[0].class = ClassId("boat".into());
    let r = danger_zone(
        &s.map,
        &s.terrain,
        &s.classes,
        &s.units,
        Faction::Player,
        |_| vec![(1, 1)],
    );
    assert_eq!(r, Err(MoveError::UnknownClass(ClassId("boat".into()))));
}

// ---------------------------------------------------------- threats to a tile

impl Scene {
    /// Who threatens [`MOVER`] standing on `at`, every unit with `ranges`.
    fn threats(&self, at: Pos, ranges: &[AttackRange]) -> Vec<u32> {
        let ids = threats_at(
            &self.map,
            &self.terrain,
            &self.classes,
            &self.units,
            MOVER,
            at,
            |_| ranges.to_vec(),
        );
        ids.unwrap().into_iter().map(|id| id.0).collect()
    }
}

#[test]
fn threats_are_the_hostile_units_whose_threat_area_holds_the_tile() {
    // Mov 2, swords: the enemy two tiles from x 3 walks next to it; the one
    // five tiles away can't. The ally and the other player never count.
    let s = scene(&["@..e.a.pe"], "foot", 2);
    assert_eq!(s.threats(p(0, 0), &[(1, 1)]), [1]);
    assert_eq!(s.threats(p(1, 0), &[(1, 1)]), [1]);
    // Between two enemies both reach: in the units' order.
    let s = scene(&["@..e...e."], "foot", 2);
    assert_eq!(s.threats(p(5, 0), &[(1, 1)]), [1, 2]);
    assert_eq!(s.threats(p(0, 0), &[(1, 1)]), [1]);
    // Nobody reaches with no weapon.
    assert_eq!(s.threats(p(5, 0), &[]), [] as [u32; 0]);
    // An enemy asks about the players' side.
    let s = scene_as(&["@..p.e"], "foot", 2, Faction::Enemy);
    assert_eq!(s.threats(p(0, 0), &[(1, 1)]), [1]);
    assert_eq!(s.threats(p(0, 0), &[(2, 2)]), [1]);
    // A beast threatens the player; the player and the enemy both
    // threaten a beast (1095).
    let s = scene(&["@..b"], "foot", 2);
    assert_eq!(s.threats(p(0, 0), &[(1, 1)]), [1]);
    let s = scene_as(&["p.@.e"], "foot", 1, Faction::Beast);
    assert_eq!(s.threats(p(2, 0), &[(1, 1)]), [1, 2]);
}

#[test]
fn threats_count_the_unit_on_the_tile_asked_about_not_where_it_stands() {
    // The mover blocks the corridor where it stands: the enemy can't get
    // past it to the tile behind. Asked about that tile, the mover is
    // there instead and the corridor is open.
    let s = scene(&["#####", ".@.e.", "#####"], "foot", 3);
    assert_eq!(s.threats(p(0, 1), &[(1, 1)]), [1]);
    assert_eq!(s.threats(p(1, 1), &[(1, 1)]), [1]);
    // Where the mover would stand is no longer a tile to attack from: an
    // archer (range 2 only) with Mov 0 two tiles from the mover's own tile
    // doesn't reach a mover that stepped next to it.
    let s = scene(&["@.e"], "foot", 0);
    assert_eq!(s.threats(p(0, 0), &[(2, 2)]), [1]);
    assert_eq!(s.threats(p(1, 0), &[(2, 2)]), [] as [u32; 0]);
    // The mover's old tile is free for the enemy to attack from.
    let s = scene(&["#####", "#.@e#", "#.###", "#####"], "foot", 1);
    assert_eq!(s.threats(p(1, 2), &[(1, 1)]), [] as [u32; 0]);
    let s = scene(&["#####", "#.@e#", "#.###", "#####"], "foot", 2);
    assert_eq!(s.threats(p(1, 2), &[(1, 1)]), [1]);
}

#[test]
fn a_unit_that_never_moves_threatens_only_from_its_own_tile() {
    use crate::ai::AiBehavior;
    let mut s = scene(&["@...e"], "foot", 5);
    assert_eq!(s.threats(p(0, 0), &[(1, 2)]), [1]);
    s.units[1].ai = AiBehavior::Stationary;
    assert_eq!(s.threats(p(0, 0), &[(1, 2)]), [] as [u32; 0]);
    assert_eq!(s.threats(p(1, 0), &[(1, 2)]), [] as [u32; 0]);
    assert_eq!(s.threats(p(2, 0), &[(1, 2)]), [1]);
    assert_eq!(s.threats(p(3, 0), &[(1, 2)]), [1]);
    // Its minimum range counts too.
    assert_eq!(s.threats(p(3, 0), &[(2, 2)]), [] as [u32; 0]);
    assert_eq!(s.threats(p(3, 0), &[]), [] as [u32; 0]);
    // One that waits for someone to come within reach moves to attack.
    s.units[1].ai = AiBehavior::Guard;
    assert_eq!(s.threats(p(0, 0), &[(1, 2)]), [1]);
}

#[test]
fn a_unit_that_never_moves_threatens_its_tile_and_what_its_ranges_reach_from_it() {
    use crate::ai::AiBehavior;
    // Mov 5 and a range 1-2 weapon, in the middle of an open field.
    let mut s = scene(
        &[
            "@........",
            ".........",
            ".........",
            ".........",
            "....e....",
            ".........",
            ".........",
            ".........",
            ".........",
        ],
        "foot",
        5,
    );
    let enemy = UnitId(1);
    let tiles = |s: &Scene| {
        threat_tiles(&s.map, &s.terrain, &s.classes, &s.units, enemy, &[(1, 2)]).unwrap()
    };
    s.units[1].ai = AiBehavior::Stationary;
    let still = tiles(&s);
    assert_eq!(still.iter().count(), 13);
    assert!(still.iter().all(|t| Pos::manhattan(t, p(4, 4)) <= 2));
    assert_eq!(
        s.draw(&still)[2..7],
        [
            "....*....",
            "...***...",
            "..*****..",
            "...***...",
            "....*...."
        ]
    );
    // No weapon: nothing, as for one that moves.
    let none = threat_tiles(&s.map, &s.terrain, &s.classes, &s.units, enemy, &[]);
    assert!(none.unwrap().is_empty());
    // One that moves to attack threatens its whole threat area.
    for ai in [AiBehavior::Guard, AiBehavior::Aggressive] {
        s.units[1].ai = ai;
        let area = s.threat(enemy, &[(1, 2)]).unwrap();
        assert_eq!(tiles(&s), area, "{ai:?}");
        assert!(area.iter().count() > 13, "{ai:?}");
    }
    assert_eq!(
        threat_tiles(
            &s.map,
            &s.terrain,
            &s.classes,
            &s.units,
            UnitId(9),
            &[(1, 2)]
        ),
        Err(MoveError::UnknownUnit(UnitId(9)))
    );
}

#[test]
fn the_danger_zone_counts_a_unit_that_never_moves_only_from_its_tile() {
    use crate::ai::AiBehavior;
    let mut s = scene(&["@......e"], "foot", 5);
    let zone = |s: &Scene| {
        danger_zone(
            &s.map,
            &s.terrain,
            &s.classes,
            &s.units,
            Faction::Player,
            |_| vec![(1, 2)],
        )
        .unwrap()
    };
    assert_eq!(s.draw(&zone(&s)), ["********"]);
    s.units[1].ai = AiBehavior::Stationary;
    assert_eq!(s.draw(&zone(&s)), ["@....***"]);
}

#[test]
fn hold_units_threaten_what_guard_units_do() {
    use crate::ai::AiBehavior;
    let mut s = scene(&["@......e", "........", "...F...."], "foot", 5);
    let seen = |s: &Scene| {
        let zone = danger_zone(
            &s.map,
            &s.terrain,
            &s.classes,
            &s.units,
            Faction::Player,
            |_| vec![(1, 2)],
        )
        .unwrap();
        let arrows: Vec<Vec<u32>> = s
            .map
            .tiles
            .positions()
            .map(|at| s.threats(at, &[(1, 2)]))
            .collect();
        (s.draw(&zone), arrows)
    };
    s.units[1].ai = AiBehavior::Guard;
    let guard = seen(&s);
    s.units[1].ai = AiBehavior::Hold;
    assert_eq!(seen(&s), guard);
    // A unit that never moves threatens less.
    s.units[1].ai = AiBehavior::Stationary;
    assert_ne!(seen(&s), guard);
}

#[test]
fn threats_report_bad_units() {
    let mut s = scene(&["@.e"], "foot", 1);
    let ask = |s: &Scene, id| {
        threats_at(
            &s.map,
            &s.terrain,
            &s.classes,
            &s.units,
            id,
            p(0, 0),
            |_| vec![(1, 1)],
        )
    };
    assert_eq!(ask(&s, UnitId(9)), Err(MoveError::UnknownUnit(UnitId(9))));
    s.units[1].class = ClassId("boat".into());
    assert_eq!(
        ask(&s, MOVER),
        Err(MoveError::UnknownClass(ClassId("boat".into())))
    );
}

// ---------------------------------------------------- the threat planner

impl Scene {
    /// A [`ThreatPlanner`] for unit `id`, every unit with `ranges`.
    fn planner(&self, id: UnitId, ranges: &[AttackRange]) -> Result<ThreatPlanner, MoveError> {
        ThreatPlanner::new(
            &self.map,
            &self.terrain,
            &self.classes,
            &self.units,
            id,
            |_| ranges.to_vec(),
        )
    }

    /// Who threatens the planner's unit on `at`, by its answer.
    fn planned(&self, planner: &ThreatPlanner, at: Pos) -> Vec<u32> {
        let ids = planner.threats_at(&self.map, &self.terrain, &self.classes, &self.units, at);
        ids.unwrap().into_iter().map(|id| id.0).collect()
    }
}

#[test]
fn the_planner_searches_each_hostile_unit_once_then_rarely() {
    // The mover blocks the corridor where it stands; two enemies east.
    let s = scene(&["#######", ".@.e.e.", "#######"], "foot", 3);
    let before = searches();
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    assert_eq!(planner.unit(), MOVER);
    assert_eq!(searches() - before, 2);
    // Tiles out of reach, and tiles an enemy attacks from the near side:
    // no search.
    let expected: Vec<_> = (0..7).map(|x| s.threats(p(x, 1), &[(1, 1)])).collect();
    let before = searches();
    let answers: Vec<_> = (0..2).map(|x| s.planned(&planner, p(x, 1))).collect();
    assert_eq!(searches() - before, 0);
    assert_eq!(answers, expected[..2]);
    assert_eq!(answers[0], [1]);
    // Beside the near enemy, the far one's every path to a tile beside it
    // goes through it, and east of the far enemy the near one's: each
    // searched again.
    for x in [2, 6] {
        let before = searches();
        assert_eq!(s.planned(&planner, p(at(x), 1)), expected[x]);
        assert_eq!(searches() - before, 1);
    }
}

#[test]
fn the_planner_settles_a_tile_out_of_reach_without_a_search() {
    // An archer (range 2) with Mov 1 that walks to x 1 can shoot x 3,
    // which it never walks onto; x 5 is beyond it.
    let s = scene(&["e....@"], "foot", 1);
    let planner = s.planner(MOVER, &[(2, 2)]).unwrap();
    let before = searches();
    assert_eq!(s.planned(&planner, p(3, 0)), [1]);
    assert_eq!(s.planned(&planner, p(5, 0)), [] as [u32; 0]);
    assert_eq!(searches() - before, 0);
}

#[test]
fn the_planner_settles_a_tile_by_a_clear_path_without_a_search() {
    // Holding the ford on x 3, the enemy's path to x 2 goes on only from
    // x 1, two tiles away: it isn't stopped.
    let mut s = scene(&["e..@"], "foot", 2);
    hold(&mut s, 0);
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    let expected = s.threats(p(3, 0), &[(1, 1)]);
    let before = searches();
    assert_eq!(s.planned(&planner, p(3, 0)), expected);
    assert_eq!(expected, [1]);
    assert_eq!(searches() - before, 0);
    // Without the stance, a path that goes on from a tile next to the
    // mover is clear: the enemy at (0, 0) walks past its friend at (1, 0)
    // and (2, 0) to (2, 1).
    let s = scene(&["ee.", "#@."], "foot", 3);
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    let expected = s.threats(p(1, 1), &[(1, 1)]);
    let before = searches();
    assert_eq!(s.planned(&planner, p(1, 1)), expected);
    assert_eq!(expected, [1, 2]);
    assert_eq!(searches() - before, 0);
}

#[test]
fn the_planner_never_counts_a_path_through_the_unit() {
    // The enemy at x 0 walks past its friend at x 1 to x 3 only through
    // the mover's tile x 2, and its friend's tile is no tile to stop on:
    // with the mover on x 2, only the friend reaches it.
    let s = scene(&["ee..@"], "foot", 3);
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    assert_eq!(s.planned(&planner, p(2, 0)), [2]);
    assert_eq!(s.threats(p(2, 0), &[(1, 1)]), [2]);
}

#[test]
fn the_planner_counts_a_hold_the_ford_user_on_the_tile() {
    // The enemy at (0, 1) walks past its friend at (1, 1) and round the
    // corner to (2, 2), next to (1, 2); with the mover holding the ford on
    // (1, 2), its friend's tile stops it and it can't stop there.
    let mut s = scene(&["###@", "ee.#", "#..#", "####"], "foot", 3);
    hold(&mut s, 0);
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    assert_eq!(s.planned(&planner, p(1, 2)), [2]);
    assert_eq!(s.threats(p(1, 2), &[(1, 1)]), [2]);
    // An archer (range 2) the same way can't walk onto the sea at (3, 1)
    // the mover stands on, but would shoot it from (2, 0), round the tile
    // next to it.
    let mut s = scene(&["##.##", "ee.=@", "#####"], "foot", 3);
    hold(&mut s, 0);
    let planner = s.planner(MOVER, &[(2, 2)]).unwrap();
    assert_eq!(s.planned(&planner, p(3, 1)), [2]);
    assert_eq!(s.threats(p(3, 1), &[(2, 2)]), [2]);
}

#[test]
fn the_planner_counts_a_hold_the_ford_user_in_a_corridor() {
    // The mover holds the ford: an enemy can't walk past the tiles next
    // to it, so the far side of the corridor is safe.
    let mut s = scene(&["#######", ".@...e.", "#######"], "foot", 5);
    hold(&mut s, 0);
    let planner = s.planner(MOVER, &[(1, 1)]).unwrap();
    for x in 0..7 {
        let at = p(x, 1);
        assert_eq!(s.planned(&planner, at), s.threats(at, &[(1, 1)]), "{at:?}");
    }
}

#[test]
fn the_planner_reports_bad_units() {
    let mut s = scene(&["@.e"], "foot", 1);
    let err = s.planner(UnitId(9), &[(1, 1)]).unwrap_err();
    assert_eq!(err, MoveError::UnknownUnit(UnitId(9)));
    s.units[1].class = ClassId("boat".into());
    let err = s.planner(MOVER, &[(1, 1)]).unwrap_err();
    assert_eq!(err, MoveError::UnknownClass(ClassId("boat".into())));
}

// ------------------------------------------------------------------ perf

/// `cargo test -p trpg-core --release -- --ignored reachable_is_fast`
#[test]
#[ignore = "timing; run in release"]
fn reachable_is_fast() {
    let rows: Vec<String> = (0..64)
        .map(|y| {
            (0..64)
                .map(|x| if (x, y) == (32, 32) { '@' } else { '.' })
                .collect()
        })
        .collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let s = scene(&rows, "foot", 10);
    let runs = 1000;
    #[expect(clippy::disallowed_methods, reason = "a test of the search's time")]
    let start = std::time::Instant::now();
    for _ in 0..runs {
        let reach = s.reach(MOVER).unwrap();
        assert_eq!(reach.stoppable().len(), 221);
    }
    let per_run = start.elapsed() / runs;
    assert!(
        per_run < std::time::Duration::from_millis(1),
        "{per_run:?} per run"
    );
}

// ------------------------------------------------------------- properties

/// A random map (plain-heavy) with 1–8 units on distinct tiles; the first is
/// the mover.
fn arb_scene() -> impl Strategy<Value = Scene> {
    (1u16..=10, 1u16..=10)
        .prop_flat_map(|(w, h)| {
            let n = usize::from(w) * usize::from(h);
            let tile = prop_oneof![4 => Just(0u16), 3 => 0u16..7];
            let faction = prop_oneof![
                Just(Faction::Player),
                Just(Faction::Enemy),
                Just(Faction::Ally),
                Just(Faction::Neutral),
            ];
            (
                Just((w, h)),
                prop::collection::vec(tile, n),
                prop::collection::vec((0..n, faction, 0usize..4), 1..=8),
                -1..=12,
            )
        })
        .prop_map(|((w, h), tiles, specs, mov)| {
            let mut seen = BTreeSet::new();
            let units = specs
                .into_iter()
                .filter(|&(i, _, _)| seen.insert(i))
                .zip(0..)
                .map(|((i, faction, class), id)| {
                    let pos = Pos::new(at(i % usize::from(w)), at(i / usize::from(w)));
                    unit(id, CLASSES[class], faction, pos, mov)
                })
                .collect();
            let tiles = tiles.into_iter().map(TerrainId).collect();
            let rows = (0..h)
                .map(|_| ".".repeat(usize::from(w)))
                .collect::<Vec<_>>();
            Scene {
                rows,
                map: BattleMap::new("random", Grid::from_cells(w, h, tiles).unwrap()),
                terrain: terrain(),
                classes: classes(),
                units,
            }
        })
}

impl Scene {
    fn mover(&self) -> &Unit {
        &self.units[0]
    }

    fn movement_type(&self) -> MovementTypeId {
        self.classes.get(&self.mover().class).unwrap().movement_type
    }

    /// The cost for the mover to enter `pos`, or `None` if it can't (off the
    /// map, impassable, or a hostile unit is there).
    fn step_cost(&self, pos: Pos) -> Option<u32> {
        let hostile = self
            .units
            .iter()
            .any(|u| u.pos == pos && u.faction.is_hostile_to(self.mover().faction));
        if hostile {
            return None;
        }
        let t = *self.map.tiles.get(pos)?;
        self.terrain
            .move_cost(t, self.movement_type())
            .map(u32::from)
    }

    /// Cheapest costs by brute-force relaxation (Bellman–Ford), within Mov.
    fn oracle_costs(&self) -> BTreeMap<Pos, u32> {
        let budget = u32::try_from(self.mover().stats.mov).unwrap_or(0);
        let mut best = BTreeMap::from([(self.mover().pos, 0)]);
        loop {
            let mut changed = false;
            for (&pos, &c) in &best.clone() {
                for next in self.map.tiles.neighbors4(pos) {
                    let Some(step) = self.step_cost(next) else {
                        continue;
                    };
                    let nc = c + step;
                    if nc <= budget && best.get(&next).is_none_or(|&old| nc < old) {
                        best.insert(next, nc);
                        changed = true;
                    }
                }
            }
            if !changed {
                return best;
            }
        }
    }

    fn occupied_by_other(&self, pos: Pos) -> bool {
        self.units[1..].iter().any(|u| u.pos == pos)
    }
}

// --------------------------------------------------------------- area tiles

fn area_picture(rows: &[&str], radius: u32) -> Vec<String> {
    let s = scene(rows, "foot", 0);
    let (w, h) = (s.map.tiles.width(), s.map.tiles.height());
    s.draw(&area_tiles(w, h, s.mover().pos, radius))
}

#[test]
fn area_tiles_are_a_diamond_without_the_centre() {
    assert_eq!(
        area_picture(&OPEN_5, 2),
        ["..*..", ".***.", "**@**", ".***.", "..*.."]
    );
    assert_eq!(
        area_picture(&OPEN_5, 1),
        [".....", "..*..", ".*@*.", "..*..", "....."]
    );
    assert_eq!(area_picture(&OPEN_5, 0), OPEN_5);
}

#[test]
fn area_tiles_clip_at_the_map_edge() {
    assert_eq!(
        area_picture(&["@....", ".....", "....."], 2),
        ["@**..", "**...", "*...."]
    );
}

proptest! {
    #[test]
    fn area_tiles_are_exactly_the_tiles_within_the_radius(
        w in 1u16..12, h in 1u16..12, cx in 0i32..12, cy in 0i32..12, radius in 0u32..30,
    ) {
        let center = Pos::new(cx % i32::from(w), cy % i32::from(h));
        let area = area_tiles(w, h, center, radius);
        let grid = Grid::filled(w, h, ());
        for pos in grid.positions() {
            let within = pos != center && Pos::manhattan(pos, center) <= radius;
            prop_assert_eq!(area.contains(pos), within, "{:?}", pos);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn costs_are_optimal_and_within_budget(s in arb_scene()) {
        let reach = s.reach(MOVER).unwrap();
        let oracle = s.oracle_costs();
        let budget = u32::try_from(s.mover().stats.mov).unwrap_or(0);
        prop_assert_eq!(reach.budget(), budget);
        for pos in s.map.tiles.positions() {
            prop_assert_eq!(reach.cost(pos), oracle.get(&pos).copied(), "{:?}", pos);
            if let Some(c) = reach.cost(pos) {
                prop_assert!(c <= budget);
            }
        }
    }

    #[test]
    fn paths_are_contiguous_and_sum_to_the_cost(s in arb_scene()) {
        let reach = s.reach(MOVER).unwrap();
        for t in reach.passable().iter() {
            let path = reach.path_to(t).unwrap();
            prop_assert_eq!(path.first(), Some(&s.mover().pos));
            prop_assert_eq!(path.last(), Some(&t));
            let mut sum = 0;
            for pair in path.windows(2) {
                prop_assert_eq!(Pos::manhattan(pair[0], pair[1]), 1);
                sum += s.step_cost(pair[1]).unwrap();
            }
            prop_assert_eq!(Some(sum), reach.cost(t));
        }
    }

    #[test]
    fn paths_never_enter_hostile_or_impassable_tiles(s in arb_scene()) {
        let reach = s.reach(MOVER).unwrap();
        let mt = s.movement_type();
        for t in reach.passable().iter() {
            for &pos in &reach.path_to(t).unwrap()[1..] {
                let hostile = s.units.iter()
                    .any(|u| u.pos == pos && u.faction.is_hostile_to(s.mover().faction));
                prop_assert!(!hostile, "{:?}", pos);
                let terrain = *s.map.tiles.get(pos).unwrap();
                prop_assert!(s.terrain.move_cost(terrain, mt).is_some(), "{:?}", pos);
            }
        }
    }

    #[test]
    fn stoppable_is_passable_and_unoccupied(s in arb_scene()) {
        let reach = s.reach(MOVER).unwrap();
        prop_assert!(reach.is_stoppable(s.mover().pos));
        for pos in s.map.tiles.positions() {
            let expected = reach.is_passable(pos)
                && (pos == s.mover().pos || !s.occupied_by_other(pos));
            prop_assert_eq!(reach.is_stoppable(pos), expected, "{:?}", pos);
        }
        prop_assert!(reach.stoppable().iter().all(|t| reach.passable().contains(t)));
    }

    #[test]
    fn more_move_never_removes_a_tile(s in arb_scene(), extra in 1i32..6) {
        let reach = s.reach(MOVER).unwrap();
        let mut more = s;
        more.units[0].stats.mov += extra;
        let bigger = more.reach(MOVER).unwrap();
        for t in reach.passable().iter() {
            prop_assert!(bigger.is_passable(t), "{:?}", t);
            prop_assert!(bigger.cost(t) <= reach.cost(t));
        }
        for t in reach.stoppable().iter() {
            prop_assert!(bigger.is_stoppable(t), "{:?}", t);
        }
    }

    #[test]
    fn path_cost_of_path_to_is_the_cost(s in arb_scene()) {
        let reach = s.reach(MOVER).unwrap();
        for t in reach.passable().iter() {
            let path = reach.path_to(t).unwrap();
            prop_assert_eq!(s.path_cost(&path), Ok(reach.cost(t).unwrap()));
        }
    }

    #[test]
    fn a_unit_is_a_threat_exactly_when_the_tile_is_in_its_threat_area(
        s in arb_scene(),
        (x, y) in (0i32..10, 0i32..10),
        min in 0u32..3,
        len in 0u32..3,
    ) {
        let at = p(x, y);
        let ranges = [(min, min + len)];
        let listed = threats_at(
            &s.map, &s.terrain, &s.classes, &s.units, MOVER, at, |_| ranges.to_vec(),
        );
        // The same units with the mover on the tile asked about.
        let mut moved = s.clone();
        moved.units[0].pos = at;
        let mut expected = Vec::new();
        for u in &moved.units {
            if u.faction.is_hostile_to(s.mover().faction)
                && moved.threat(u.id, &ranges).unwrap().contains(at)
            {
                expected.push(u.id);
            }
        }
        prop_assert_eq!(listed, Ok(expected));
    }

    /// A tile the mover can stand on is in the danger zone exactly when
    /// [`threats_at`] lists someone for it standing there (ticket 0450),
    /// with units that never move and each unit's own ranges.
    #[test]
    fn the_danger_zone_holds_a_tile_exactly_when_threats_at_lists_someone(
        s in arb_scene(),
        pick in any::<prop::sample::Index>(),
        units in prop::collection::vec(
            (any::<bool>(), prop::option::of((0u32..3, 0u32..3))),
            8,
        ),
    ) {
        let mut s = s;
        // A tile of the map no other unit stands on.
        let free: Vec<Pos> = s
            .map
            .tiles
            .positions()
            .filter(|&t| s.units.iter().skip(1).all(|u| u.pos != t))
            .collect();
        prop_assume!(!free.is_empty());
        let at = free[pick.index(free.len())];
        let mut ranges = BTreeMap::new();
        for (u, &(still, range)) in s.units.iter_mut().zip(&units) {
            if still {
                u.ai = crate::ai::AiBehavior::Stationary;
            }
            let range = range.map(|(min, len)| vec![(min, min + len)]);
            ranges.insert(u.id, range.unwrap_or_default());
        }
        s.units[0].pos = at;
        let range = |u: &Unit| ranges[&u.id].clone();
        let faction = s.mover().faction;
        let zone = danger_zone(&s.map, &s.terrain, &s.classes, &s.units, faction, range);
        let listed = threats_at(&s.map, &s.terrain, &s.classes, &s.units, MOVER, at, range);
        prop_assert_eq!(
            zone.map(|z| z.contains(at)),
            listed.map(|l| !l.is_empty())
        );
    }

    /// The planner answers as [`threats_at`] does, for any unit and tile,
    /// with stances that stop enemies, units that never move, blocked
    /// tiles and each unit's own Mov and ranges.
    #[test]
    fn the_planner_answers_as_threats_at_does(
        s in arb_scene(),
        pick in 0usize..8,
        tiles in prop::collection::vec((-1i32..11, -1i32..11), 1..6),
        units in prop::collection::vec(
            (any::<bool>(), any::<bool>(), -1i32..=8, prop::option::of((0u32..3, 0u32..3))),
            8,
        ),
        blocked in prop::collection::vec((0i32..10, 0i32..10), 0..3),
    ) {
        let mut s = s;
        let mut ranges = BTreeMap::new();
        for (u, &(_, still, mov, range)) in s.units.iter_mut().zip(&units) {
            u.stats.mov = mov;
            if still {
                u.ai = crate::ai::AiBehavior::Stationary;
            }
            let range = range.map(|(min, len)| vec![(min, min + len)]);
            ranges.insert(u.id, range.unwrap_or_default());
        }
        let holders: Vec<u32> = s
            .units
            .iter()
            .zip(&units)
            .filter(|(_, (holds, ..))| *holds)
            .map(|(u, _)| u.id.0)
            .collect();
        for id in holders {
            hold(&mut s, id);
        }
        s.map.blocked = blocked
            .into_iter()
            .map(|(x, y)| p(x, y))
            .filter(|&pos| s.units.iter().all(|u| u.pos != pos))
            .collect();
        let id = s.units[pick % s.units.len()].id;
        let range = |u: &Unit| ranges[&u.id].clone();
        let planner = ThreatPlanner::new(&s.map, &s.terrain, &s.classes, &s.units, id, range);
        // Started from the battle's threat areas (1259), of either side.
        let from_areas = |faction| {
            let areas =
                ThreatAreas::new(&s.map, &s.terrain, &s.classes, &s.units, faction, range)?;
            ThreatPlanner::with_areas(&s.map, &s.terrain, &s.classes, &s.units, id, range, &areas)
        };
        let planners = [planner, from_areas(Faction::Player), from_areas(Faction::Enemy)];
        for (x, y) in tiles {
            let at = p(x, y);
            let expected =
                threats_at(&s.map, &s.terrain, &s.classes, &s.units, id, at, range);
            for (i, planner) in planners.iter().enumerate() {
                // A battle that fails fails the same with or without areas.
                let planned = planner
                    .clone()
                    .and_then(|pl| pl.threats_at(&s.map, &s.terrain, &s.classes, &s.units, at));
                prop_assert_eq!(&planned, &expected, "planner {} for {:?} at {:?}", i, id, at);
            }
        }
    }

    /// The battle's threat areas answer as [`threats_at`] does for every
    /// unit of their faction on its own tile, with stances that stop
    /// enemies, units that never move, blocked tiles and each unit's own
    /// Mov and ranges; for a unit of another faction, nothing.
    #[test]
    fn the_battle_threat_areas_answer_as_threats_at_does(
        s in arb_scene(),
        units in prop::collection::vec(
            (any::<bool>(), any::<bool>(), -1i32..=8, prop::option::of((0u32..3, 0u32..3))),
            8,
        ),
        blocked in prop::collection::vec((0i32..10, 0i32..10), 0..3),
        enemy_side in any::<bool>(),
    ) {
        let mut s = s;
        let mut ranges = BTreeMap::new();
        for (u, &(holds, still, mov, range)) in s.units.iter_mut().zip(&units) {
            u.stats.mov = mov;
            if still {
                u.ai = crate::ai::AiBehavior::Stationary;
            }
            if holds {
                u.add_effect(crate::skill::TimedEffect {
                    source: crate::skill::EffectSource::Art(crate::art::ArtId::new("hold")),
                    mods: crate::skill::TimedMods {
                        stops_enemies: true,
                        ..crate::skill::TimedMods::default()
                    },
                    until: crate::battle::Phase::Player,
                });
            }
            let range = range.map(|(min, len)| vec![(min, min + len)]);
            ranges.insert(u.id, range.unwrap_or_default());
        }
        s.map.blocked = blocked
            .into_iter()
            .map(|(x, y)| p(x, y))
            .filter(|&pos| s.units.iter().all(|u| u.pos != pos))
            .collect();
        let faction = if enemy_side { Faction::Enemy } else { Faction::Player };
        let range = |u: &Unit| ranges[&u.id].clone();
        let areas = ThreatAreas::new(&s.map, &s.terrain, &s.classes, &s.units, faction, range);
        for u in &s.units {
            let answer = areas.clone().map(|a| a.threats_to(u));
            if u.faction == faction {
                let expected =
                    threats_at(&s.map, &s.terrain, &s.classes, &s.units, u.id, u.pos, range);
                prop_assert_eq!(answer, expected.map(Some), "{:?}", u.id);
            } else if let Ok(answer) = answer {
                prop_assert_eq!(answer, None, "{:?}", u.id);
            }
        }
    }
}

// ------------------------------------------- the battle's threat areas

#[test]
fn the_battle_threat_areas_search_each_moving_enemy_once_then_never() {
    use crate::ai::AiBehavior;
    // Two players, an ally, and three enemies: one never moves.
    let mut s = scene(&["@..e..p.e.a.e"], "foot", 2);
    s.units[5].ai = AiBehavior::Stationary;
    let ranges = |_: &Unit| vec![(1, 2)];
    let before = searches();
    let areas = ThreatAreas::new(
        &s.map,
        &s.terrain,
        &s.classes,
        &s.units,
        Faction::Player,
        ranges,
    )
    .unwrap();
    assert_eq!(searches() - before, 2);
    let before = searches();
    // The mover: the first enemy walks next to it. The other player sits
    // between the first two enemies.
    assert_eq!(ids_of(&areas, &s.units[0]), Some(vec![1]));
    assert_eq!(ids_of(&areas, &s.units[2]), Some(vec![1, 3]));
    // An enemy, an ally: not the side these were made for.
    assert_eq!(ids_of(&areas, &s.units[1]), None);
    assert_eq!(ids_of(&areas, &s.units[4]), None);
    assert_eq!(searches() - before, 0);
    // The one that never moves reaches two tiles from its own: the ally.
    let areas = ThreatAreas::new(
        &s.map,
        &s.terrain,
        &s.classes,
        &s.units,
        Faction::Ally,
        ranges,
    )
    .unwrap();
    assert_eq!(ids_of(&areas, &s.units[4]), Some(vec![3, 5]));
}

#[test]
fn a_planner_started_from_the_battle_threat_areas_searches_only_enemies_near_the_unit() {
    // Mov 2: the enemy at x 3 walks to x 1, next to the mover; the one at
    // x 8 never comes within two tiles of it, nor the one at x 12.
    let mut s = scene(&["@..e....e...e"], "foot", 2);
    let ranges = |_: &Unit| vec![(1, 1)];
    // The planner from the areas of `s`, and the searches it ran.
    let plan = |s: &Scene| {
        let areas = ThreatAreas::new(
            &s.map,
            &s.terrain,
            &s.classes,
            &s.units,
            Faction::Player,
            ranges,
        )
        .unwrap();
        let before = searches();
        let planner = ThreatPlanner::with_areas(
            &s.map, &s.terrain, &s.classes, &s.units, MOVER, ranges, &areas,
        );
        (planner.unwrap(), searches() - before)
    };
    let (planner, searched) = plan(&s);
    assert_eq!(searched, 1);
    for x in 0..13 {
        assert_eq!(s.planned(&planner, p(x, 0)), s.threats(p(x, 0), &[(1, 1)]));
    }
    // A planner whose ranges aren't those of the areas keeps their moves
    // but works out its own threat areas: from x 6 the enemy on x 8 shoots
    // x 4 two tiles away, which the areas' swords don't reach.
    let areas = ThreatAreas::new(
        &s.map,
        &s.terrain,
        &s.classes,
        &s.units,
        Faction::Player,
        ranges,
    )
    .unwrap();
    let bows = |_: &Unit| vec![(1, 2)];
    let planner = ThreatPlanner::with_areas(
        &s.map, &s.terrain, &s.classes, &s.units, MOVER, bows, &areas,
    )
    .unwrap();
    assert_eq!(s.planned(&planner, p(4, 0)), [1, 2]);
    for x in 0..13 {
        assert_eq!(s.planned(&planner, p(x, 0)), s.threats(p(x, 0), &[(1, 2)]));
    }
    // The mover on x 4: the enemies on x 0 and x 8 walk to two tiles from
    // it, never next to it. Neither is searched again...
    s.units[0].pos = p(4, 0);
    s.units[1].pos = p(0, 0);
    assert_eq!(plan(&s).1, 0);
    // ...unless it holds the ford, stopping enemies next to it: both are.
    hold(&mut s, 0);
    let (planner, searched) = plan(&s);
    assert_eq!(searched, 2);
    for x in 0..13 {
        assert_eq!(s.planned(&planner, p(x, 0)), s.threats(p(x, 0), &[(1, 1)]));
    }
}

/// Who threatens `unit` on its own tile, by `areas`.
fn ids_of(areas: &ThreatAreas, unit: &Unit) -> Option<Vec<u32>> {
    let ids = areas.threats_to(unit)?;
    Some(ids.into_iter().map(|id| id.0).collect())
}

#[test]
fn the_battle_threat_areas_report_bad_units() {
    let mut s = scene(&["@.e"], "foot", 1);
    s.units[1].class = ClassId("boat".into());
    let made = ThreatAreas::new(
        &s.map,
        &s.terrain,
        &s.classes,
        &s.units,
        Faction::Player,
        |_| vec![(1, 1)],
    );
    assert_eq!(
        made.map(|_| ()),
        Err(MoveError::UnknownClass(ClassId("boat".into())))
    );
}

// ------------------------------------------------- Hold the Ford (0329)

/// Gives unit `id` of `s` Hold the Ford's stance: hostile units stepping
/// next to it stop.
fn hold(s: &mut Scene, id: u32) {
    let unit = s.units.iter_mut().find(|u| u.id == UnitId(id)).unwrap();
    unit.add_effect(crate::skill::TimedEffect {
        source: crate::skill::EffectSource::Art(crate::art::ArtId::new("hold_the_ford")),
        mods: crate::skill::TimedMods {
            stops_enemies: true,
            ..crate::skill::TimedMods::default()
        },
        until: crate::battle::Phase::Player,
    });
}

/// A corridor past an enemy (unit 1) in a wall: the tile next to it is
/// (2, 1).
const FORD: [&str; 3] = ["#####", "@....", "##e##"];

#[test]
fn a_path_past_a_hold_the_ford_user_stops_next_to_it() {
    let mut s = scene(&FORD, "foot", 4);
    assert_eq!(
        s.render(&s.reach(MOVER).unwrap()),
        ["#####", "01234", "##e##"]
    );
    hold(&mut s, 1);
    let reach = s.reach(MOVER).unwrap();
    assert_eq!(s.render(&reach), ["#####", "012..", "##e##"]);
    assert_eq!(
        reach.path_to(p(2, 1)),
        Some(vec![p(0, 1), p(1, 1), p(2, 1)])
    );
    // Fliers are stopped too.
    let mut s = scene(&FORD, "flying", 4);
    hold(&mut s, 1);
    assert_eq!(
        s.render(&s.reach(MOVER).unwrap()),
        ["#####", "012..", "##e##"]
    );
}

#[test]
fn a_unit_starting_next_to_a_hold_the_ford_user_moves_away_freely() {
    let mut s = scene(&["#####", "..@..", "##e##"], "foot", 4);
    hold(&mut s, 1);
    assert_eq!(
        s.render(&s.reach(MOVER).unwrap()),
        ["#####", "21012", "##e##"]
    );
}

#[test]
fn hold_the_ford_stops_only_hostile_units() {
    // The holder is a player unit: the player mover walks on.
    let mut s = scene(&["#####", "@....", "##p##"], "foot", 4);
    hold(&mut s, 1);
    assert_eq!(
        s.render(&s.reach(MOVER).unwrap()),
        ["#####", "01234", "##+##"]
    );
}

#[test]
fn an_occupied_stopping_tile_cant_be_passed() {
    let mut s = scene(&["#####", "@.p..", "##e##"], "foot", 4);
    hold(&mut s, 2);
    assert_eq!(
        s.render(&s.reach(MOVER).unwrap()),
        ["#####", "01p..", "##e##"]
    );
}

#[test]
fn a_drawn_path_must_stop_on_a_stopping_tile() {
    let mut s = scene(&FORD, "foot", 4);
    hold(&mut s, 1);
    let to = |x| (0..=x).map(|x| p(x, 1)).collect::<Vec<_>>();
    assert_eq!(s.path_cost(&to(2)), Ok(2));
    assert_eq!(s.path_cost(&to(3)), Err(PathError::Stopped { index: 2 }));
}

#[test]
fn the_threat_of_an_enemy_stops_at_a_hold_the_ford_user() {
    // The enemy mover can't walk past the player holding the ford.
    let mut s = scene_as(&["#####", "@....", "##p##"], "foot", 4, Faction::Enemy);
    hold(&mut s, 1);
    let threat = s.threat(MOVER, &[(1, 1)]).unwrap();
    assert_eq!(s.draw(&threat), ["***##", "****.", "***##"]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    /// Hold the Ford: no move goes on from a tile next to a hostile unit
    /// holding the stance, except from the mover's own tile; every tile
    /// reached still costs what its path costs.
    #[test]
    fn no_path_goes_past_a_hold_the_ford_user(
        s in arb_scene(),
        holders in prop::collection::vec(any::<bool>(), 8),
    ) {
        let mut s = s;
        let ids: Vec<u32> = s.units[1..].iter().map(|u| u.id.0).collect();
        for (id, _) in ids.into_iter().zip(&holders).filter(|(_, h)| **h) {
            hold(&mut s, id);
        }
        let faction = s.mover().faction;
        let stopping = |pos: Pos| {
            s.units.iter().any(|u| {
                u.faction.is_hostile_to(faction)
                    && u.effects.iter().any(|e| e.mods.stops_enemies)
                    && Pos::manhattan(u.pos, pos) == 1
            })
        };
        let reach = s.reach(MOVER).unwrap();
        for t in reach.passable().iter() {
            let path = reach.path_to(t).unwrap();
            let between = path.len().saturating_sub(2);
            for &pos in path.iter().skip(1).take(between) {
                prop_assert!(!stopping(pos), "{:?} on the way to {:?}", pos, t);
            }
            prop_assert_eq!(s.path_cost(&path), Ok(reach.cost(t).unwrap()));
            if stopping(t) && t != s.mover().pos {
                prop_assert!(reach.is_stoppable(t), "{:?}", t);
            }
        }
    }
}
