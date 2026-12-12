//! Tests of the AI. Scenarios are drawn in ASCII: terrain `.` plain, `f`
//! forest (cost 2, Def 1, Avoid 20: terrain bonus 3), `#` wall and `~`
//! water (both impassable), `d` a cost-1 tile with only Def 2 and `v` one
//! with only Avoid 10 (ticket 0528's good ground); units stand on plain, `L` a player lord, `P` a
//! player unit, `E` an enemy, `A` an ally, `N` a neutral unit, `B` a beast
//! (1095), numbered 1, 2… in reading order.
//!
//! Test units have 20 HP, Mov 4 and 0 in every other stat, and carry a
//! `sword` (might 5, hit 100, range 1), so combat is exact: every strike
//! hits for the weapon's might and each side strikes once.
//!
//! No test unit knows an art or an active unless a test gives it one: the
//! rank arts need rank D ([`ranked`]), the others come with a weapon
//! (`pike`, `trick`, `knack`), and actives are learned ([`knowing`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::time::Instant;

use proptest::prelude::*;

use super::*;
use crate::art::{ArtDef, ArtEffect, ArtTable, Debuff};
use crate::battle::{BattleSetup, Event, Objective, Reinforcement};
use crate::class::{ClassDef, ClassId, ClassTable, WeaponProficiency};
use crate::combat::{CombatMods, SideForecast};
use crate::item::{
    BattlePack, ConsumableDef, ConsumableEffect, ItemDef, ItemId, ItemTable, Loadout, Stock,
    WeaponDef, WeaponInstance,
};
use crate::magic::Element;
use crate::map::BattleMap;
use crate::skill::{
    Area, Condition, EffectSource, PassiveEffect, SkillDef, SkillId, SkillKind, SkillTable,
    TimedEffect, TimedMods, WeaponReq,
};
use crate::spell::{SpellDef, SpellState, SpellTable};
use crate::stats::{StatKind, Stats};
use crate::terrain::{TerrainId, TerrainRules, TerrainTable};
use crate::testing;
use crate::unit::Role;
use crate::weapon::{WeaponKind, WeaponRank};

fn p(x: i32, y: i32) -> Pos {
    Pos::new(x, y)
}

fn terrain() -> TerrainTable {
    let rules = |name: &str, cost, defense, avoid| TerrainRules {
        name: name.into(),
        move_cost: vec![cost],
        defense,
        avoid,
        heal_percent: 0,
    };
    TerrainTable {
        elements: crate::element::ElementRules::default(),
        movement_types: vec!["foot".into()],
        terrains: vec![
            rules("Plain", Some(1), 0, 0),
            rules("Forest", Some(2), 1, 20),
            rules("Wall", None, 0, 0),
            rules("Water", None, 0, 10),
            rules("Bulwark", Some(1), 2, 0),
            rules("Brush", Some(1), 0, 10),
        ],
    }
}

fn classes() -> ClassTable {
    let fighter = ClassDef {
        name: "Fighter".into(),
        weapons: [
            WeaponKind::Sword,
            WeaponKind::Bow,
            WeaponKind::Spear,
            WeaponKind::Axe,
        ]
        .map(|kind| WeaponProficiency {
            kind,
            start: WeaponRank::E,
            max: WeaponRank::S,
        })
        .to_vec(),
        ..testing::class("fighter")
    };
    ClassTable {
        classes: BTreeMap::from([(fighter.id.clone(), fighter)]),
        ..ClassTable::default()
    }
}

/// A sword-kind weapon.
fn weapon(name: &str, might: StatValue, hit: StatValue, (min, max): (u32, u32)) -> WeaponDef {
    WeaponDef {
        might,
        hit,
        min_range: min,
        max_range: max,
        durability: 20,
        ..testing::sword_def(name)
    }
}

/// `sword` (might 5), `blade` (3), `lance` (10), `flaky` (5, hit 50),
/// `javelin` (4, range 1–2), `bow` (a bow: 5, range 2), `potion` (heals 10).
/// With their own arts: `pike` (5; `line_pierce`), `trick` (5, hit 50;
/// `bash`, `aim`, `zeal`), `knack` (5, hit 50; `zeal`) and `moonblade` (5;
/// `moonwave`). Of other kinds, range 1: `spear` and `axe` (5). Ticket 0511:
/// `pinner` (a bow with `pinning_shot`) and `dodger` (5; `sidestep`).
fn items() -> ItemTable {
    let bow = WeaponDef {
        kind: WeaponKind::Bow,
        ..weapon("Bow", 5, 100, (2, 2))
    };
    let with_arts = |name: &str, hit, arts: &[&str]| {
        ItemDef::Weapon(WeaponDef {
            arts: arts.iter().map(|a| ArtId::new(a)).collect(),
            ..weapon(name, 5, hit, (1, 1))
        })
    };
    let of_kind = |name: &str, kind| {
        ItemDef::Weapon(WeaponDef {
            kind,
            ..weapon(name, 5, 100, (1, 1))
        })
    };
    let pinner = WeaponDef {
        arts: vec![ArtId::new("pinning_shot")],
        ..bow.clone()
    };
    let entries = [
        ("pinner", ItemDef::Weapon(pinner)),
        ("dodger", with_arts("Dodger", 100, &["sidestep"])),
        ("spear", of_kind("Spear", WeaponKind::Spear)),
        ("axe", of_kind("Axe", WeaponKind::Axe)),
        ("moonblade", with_arts("Moonblade", 100, &["moonwave"])),
        ("pike", with_arts("Pike", 100, &["line_pierce"])),
        ("trick", with_arts("Trick", 50, &["bash", "aim", "zeal"])),
        ("knack", with_arts("Knack", 50, &["zeal"])),
        ("sword", ItemDef::Weapon(weapon("Sword", 5, 100, (1, 1)))),
        ("blade", ItemDef::Weapon(weapon("Blade", 3, 100, (1, 1)))),
        ("lance", ItemDef::Weapon(weapon("Lance", 10, 100, (1, 1)))),
        ("flaky", ItemDef::Weapon(weapon("Flaky", 5, 50, (1, 1)))),
        (
            "javelin",
            ItemDef::Weapon(weapon("Javelin", 4, 100, (1, 2))),
        ),
        ("bow", ItemDef::Weapon(bow)),
        (
            "potion",
            ItemDef::Consumable(ConsumableDef {
                name: "Potion".into(),
                effect: ConsumableEffect::Heal(10),
                price: 0,
            }),
        ),
    ];
    ItemTable {
        items: entries
            .into_iter()
            .map(|(k, v)| (ItemId::new(k), v))
            .collect(),
        ..ItemTable::default()
    }
}

/// `fire` (attack: might 5, hit 100, range 1–2, 5 uses), `ember` (the same
/// with 1 use) and `heal` (power 5, range 1, 3 uses).
fn spells() -> SpellTable {
    let fire = SpellDef {
        name: "Fire".into(),
        kind: SpellKind::Attack {
            might: 5,
            hit: 100,
            crit: 0,
            effective: vec![],
        },
        element: Element::Fire,
        max_range: 2,
        uses: 5,
        ..testing::spell("fire")
    };
    let heal = SpellDef {
        name: "Heal".into(),
        kind: SpellKind::Heal { heal_power: 5 },
        uses: 3,
        ..testing::spell("heal")
    };
    let ember = SpellDef {
        id: SpellId::new("ember"),
        name: "Ember".into(),
        uses: 1,
        ..fire.clone()
    };
    SpellTable {
        spells: [fire, ember, heal]
            .into_iter()
            .map(|s| (s.id.clone(), s))
            .collect(),
    }
}

/// The rank D arts `guard_break` (sword, 4 durability: hit +10, no counter)
/// and `close_shot` (bow, 2: min range 1, hit −10), and the weapon arts
/// `line_pierce` (4) and `aim`, `bash` and `zeal` (1: hit +20). As the game
/// has them: `long_thrust` (spear C) and `hurl` (axe B), which reach 1–2 with
/// hit −10; `moonwave` (a weapon art), which reaches 2 and hits Res; and
/// `cascade` (sword A: each hit deals 3 more than the one before). Weapon
/// arts for ticket 0511: `pinning_shot` (3: Mov −3 on the first hit) and
/// `sidestep` (3: a stance of avoid +20).
fn arts() -> ArtTable {
    let art = |id: &str, kind, rank, cost, effect| ArtDef {
        kind,
        rank,
        cost,
        effect,
        ..testing::art(id)
    };
    let sure = || ArtEffect {
        hit: 20,
        ..ArtEffect::default()
    };
    let (sword, d) = (WeaponKind::Sword, Some(WeaponRank::D));
    let guard_break = ArtEffect {
        hit: 10,
        no_counter: true,
        ..ArtEffect::default()
    };
    let close_shot = ArtEffect {
        hit: -10,
        min_range: Some(1),
        ..ArtEffect::default()
    };
    let line_pierce = ArtEffect {
        line_pierce: true,
        ..ArtEffect::default()
    };
    let thrown = || ArtEffect {
        hit: -10,
        min_range: Some(1),
        max_range: Some(2),
        ..ArtEffect::default()
    };
    let moonwave = ArtEffect {
        max_range: Some(2),
        power: Some(crate::combat::PowerStat::Higher),
        mitigation: Some(crate::combat::MitigationStat::Res),
        ..ArtEffect::default()
    };
    let cascade = ArtEffect {
        cascade: 3,
        ..ArtEffect::default()
    };
    let pinning_shot = ArtEffect {
        on_first_hit: vec![Debuff {
            stat: StatKind::Mov,
            amount: 3,
        }],
        ..ArtEffect::default()
    };
    let sidestep = ArtEffect {
        stance: Some(TimedMods {
            combat: CombatMods {
                avoid: 20,
                ..CombatMods::default()
            },
            ..Default::default()
        }),
        ..ArtEffect::default()
    };
    let arts = [
        art(
            "long_thrust",
            WeaponKind::Spear,
            Some(WeaponRank::C),
            3,
            thrown(),
        ),
        art("hurl", WeaponKind::Axe, Some(WeaponRank::B), 4, thrown()),
        art("moonwave", sword, None, 4, moonwave),
        art("cascade", sword, Some(WeaponRank::A), 6, cascade),
        art("guard_break", sword, d, 4, guard_break),
        art("close_shot", WeaponKind::Bow, d, 2, close_shot),
        art("line_pierce", sword, None, 4, line_pierce),
        art("aim", sword, None, 1, sure()),
        art("bash", sword, None, 1, sure()),
        art("zeal", sword, None, 1, sure()),
        art("pinning_shot", WeaponKind::Bow, None, 3, pinning_shot),
        art("sidestep", sword, None, 3, sidestep),
    ];
    ArtTable {
        arts: arts.into_iter().map(|a| (a.id.clone(), a)).collect(),
    }
}

/// A combat active.
fn strike(id: &str, cost: SkillCost, with: WeaponReq, mods: CombatMods, range: u32) -> SkillDef {
    SkillDef {
        kind: SkillKind::Active {
            cost,
            effect: ActiveEffect::Strike {
                with,
                mods,
                range,
                stance: None,
                post_move: 0,
                drain: false,
            },
        },
        ..testing::skill(id)
    }
}

/// Combat active `def` with a move after the attack of `tiles` and `drain`.
fn riding(mut def: SkillDef, tiles: u32, drains: bool) -> SkillDef {
    if let SkillKind::Active {
        effect: ActiveEffect::Strike {
            post_move, drain, ..
        },
        ..
    } = &mut def.kind
    {
        *post_move = tiles;
        *drain = drains;
    }
    def
}

/// `skirmish`: after attacking with a bow, move 1 tile. `charge`: might +2
/// after moving 4 tiles or more. The actives, with their durability cost:
/// `keen` (3: might +1), `zeal` (1: hit +20), `long_shot` (3: a bow's max
/// range +1) and `overcast` (an extra spell use: a spell's might +2); and
/// `brace` (no attack, 2 uses per battle: Def +3 until the user's next
/// phase). Ticket 0511: `vault` (1: with a bow, move 1 tile after) and
/// `siphon` (an extra spell use: heal half the damage dealt).
fn skills() -> SkillTable {
    let might = |might| CombatMods {
        might,
        ..CombatMods::default()
    };
    let sure = CombatMods {
        hit: 20,
        ..CombatMods::default()
    };
    let dur = SkillCost::Durability;
    let bow = WeaponReq::Kind(WeaponKind::Bow);
    let brace = SkillDef {
        kind: SkillKind::Active {
            cost: SkillCost::Uses(2),
            effect: ActiveEffect::Buff {
                area: Area::Own,
                mods: TimedMods {
                    stats: vec![(StatKind::Def, 3)],
                    combat: CombatMods::default(),
                    ..Default::default()
                },
            },
        },
        ..strike("brace", dur(3), WeaponReq::Any, might(0), 0)
    };
    let actives = [
        strike("keen", dur(3), WeaponReq::Any, might(1), 0),
        strike("zeal", dur(1), WeaponReq::Any, sure, 0),
        strike("long_shot", dur(3), bow, might(0), 1),
        strike(
            "far_cast",
            SkillCost::ExtraSpellUse,
            WeaponReq::Spell,
            might(0),
            1,
        ),
        strike(
            "overcast",
            SkillCost::ExtraSpellUse,
            WeaponReq::Spell,
            might(2),
            0,
        ),
        brace,
        riding(strike("vault", dur(1), bow, might(0), 0), 1, false),
        riding(
            strike(
                "siphon",
                SkillCost::ExtraSpellUse,
                WeaponReq::Spell,
                might(0),
                0,
            ),
            0,
            true,
        ),
    ];
    let skirmish = SkillDef {
        name: "Skirmish".into(),
        kind: SkillKind::Passive(vec![PassiveEffect::PostActionMove {
            tiles: 1,
            when: Condition::WeaponKindEquipped(WeaponKind::Bow),
        }]),
        ..testing::skill("skirmish")
    };
    let charge = SkillDef {
        name: "Charge".into(),
        kind: SkillKind::Passive(vec![PassiveEffect::CombatMod {
            mods: CombatMods {
                might: 2,
                ..CombatMods::default()
            },
            when: Condition::MovedAtLeast(4),
        }]),
        ..testing::skill("charge")
    };
    SkillTable {
        skills: [skirmish, charge]
            .into_iter()
            .chain(actives)
            .map(|s| (s.id.clone(), s))
            .collect(),
    }
}

fn unit(id: u32, faction: Faction, pos: Pos) -> Unit {
    let u = Unit {
        id: UnitId(id),
        character: None,
        name: format!("u{id}"),
        class: ClassId("fighter".into()),
        level: 1,
        exp: 0,
        class_records: BTreeMap::new(),
        stats: Stats::from_growable([20, 0, 0, 0, 0, 0, 0], 4),
        hp: 20,
        faction,
        pos,
        acted: false,
        is_lord: false,
        role: Role::Regular,
        ai: AiBehavior::Aggressive,
        weapon_ranks: BTreeMap::new(),
        talent: None,
        carried: Vec::new(),
        raider: false,
        mount: crate::mount::Mount::default(),
        map_label: "Un".into(),
        weapon_exp: BTreeMap::new(),
        loadout: Loadout::default(),
        personal_spells: vec![],
        learned: BTreeSet::new(),
        spells: SpellState::default(),
        learned_skills: BTreeSet::new(),
        effects: Vec::new(),
        mark: None,
        skill_uses: crate::skill::SkillUses::default(),
        defeat: crate::Defeat::Falls,
    };
    carrying(u, &["sword"])
}

/// `u` carrying `weapons` in slots 0.., the first equipped (none: nothing).
fn carrying(u: Unit, weapons: &[&str]) -> Unit {
    let mut loadout = Loadout::default();
    for (slot, id) in weapons.iter().enumerate() {
        loadout.weapons[slot] = Some(WeaponInstance {
            def: ItemId::new(id),
            durability_left: 20,
        });
    }
    Unit { loadout, ..u }
}

/// The map and units of an ASCII scene (see the module docs).
fn scene(rows: &[&str]) -> (BattleMap, Vec<Unit>) {
    let mut cells = Vec::new();
    let mut units = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            let pos = p(i32::try_from(x).unwrap(), i32::try_from(y).unwrap());
            let id = u32::try_from(units.len() + 1).unwrap();
            let faction = match c {
                'L' | 'P' => Some(Faction::Player),
                'E' => Some(Faction::Enemy),
                'A' => Some(Faction::Ally),
                'N' => Some(Faction::Neutral),
                'B' => Some(Faction::Beast),
                _ => None,
            };
            if let Some(faction) = faction {
                units.push(Unit {
                    is_lord: c == 'L',
                    ..unit(id, faction, pos)
                });
            }
            cells.push(match c {
                'f' => TerrainId(1),
                '#' => TerrainId(2),
                '~' => TerrainId(3),
                'd' => TerrainId(4),
                'v' => TerrainId(5),
                _ => TerrainId(0),
            });
        }
    }
    let w = u16::try_from(rows[0].len()).unwrap();
    let h = u16::try_from(rows.len()).unwrap();
    let map = BattleMap::new("Test", Grid::from_cells(w, h, cells).unwrap());
    (map, units)
}

fn setup(map: BattleMap, units: Vec<Unit>) -> BattleSetup {
    BattleSetup {
        map,
        terrain: Arc::new(terrain()),
        classes: Arc::new(classes()),
        items: Arc::new(items()),
        spells: Arc::new(spells()),
        skills: Arc::new(skills()),
        arts: Arc::new(arts()),
        supports: Arc::default(),
        bonds: crate::SupportBook::default(),
        pack: BattlePack {
            items: vec![ItemId::new("potion")],
            cap: 3,
        },
        gold: 0,
        stock: Stock::default(),
        units,
        reinforcements: vec![],
        objective: Objective::Survive { turns: 99 },
        rewind_charges: 0,
        seed: 1,
        triggers: vec![],
        mode: crate::GameMode::Classic,
        battle_notes: vec![],
        village: None,
    }
}

/// The scene's battle, its units changed by `edit`, at the start of the
/// Enemy phase (or the Other phase when there are no enemies).
fn enemy_phase(rows: &[&str], edit: impl FnOnce(&mut Vec<Unit>)) -> BattleState {
    let (map, mut units) = scene(rows);
    edit(&mut units);
    let (mut state, _) = BattleState::new(setup(map, units));
    state.apply(&Command::EndPhase).unwrap();
    state
}

/// The scene's battle, as drawn, at the start of the Enemy phase.
fn scene_units(rows: &[&str]) -> BattleState {
    enemy_phase(rows, |_| {})
}

fn edit(units: &mut [Unit], id: u32, f: impl FnOnce(&mut Unit)) {
    f(units.iter_mut().find(|u| u.id == UnitId(id)).unwrap());
}

fn next(state: &BattleState) -> Command {
    next_command(state, &AiWeights::STARTING).unwrap()
}

/// The next command with the starting weights but for the two costs.
fn next_costing(state: &BattleState, durability: u32, spell_use: u32) -> Command {
    let weights = AiWeights {
        durability,
        spell_use,
        ..AiWeights::STARTING
    };
    next_command(state, &weights).unwrap()
}

/// Makes `u` a boss.
fn boss(u: &mut Unit) {
    u.role = Role::Boss;
}

/// Gives `u` rank D in swords and bows: the rank arts.
fn ranked(u: &mut Unit) {
    u.weapon_ranks = [WeaponKind::Sword, WeaponKind::Bow]
        .map(|kind| (kind, WeaponRank::D))
        .into();
}

/// Teaches `u` the skills `ids` (only those).
fn knowing(u: &mut Unit, ids: &[&str]) {
    u.learned_skills = ids.iter().map(|id| SkillId::new(id)).collect();
}

/// An attack with the weapon in slot 0 and an art.
fn art_attack(unit: u32, dest: Pos, target: u32, art: &str) -> Command {
    act(
        unit,
        dest,
        UnitAction::Attack {
            target: UnitId(target),
            slot: 0,
            active: None,
            art: Some(ArtId::new(art)),
        },
    )
}

/// An attack with the weapon in slot 0 and a combat active.
fn active_attack(unit: u32, dest: Pos, target: u32, active: &str) -> Command {
    act(
        unit,
        dest,
        UnitAction::Attack {
            target: UnitId(target),
            slot: 0,
            active: Some(SkillId::new(active)),
            art: None,
        },
    )
}

/// Casting `spell` at a unit, with or without Overcast.
fn cast(spell: &str, unit: u32, dest: Pos, target: u32, overcast: bool) -> Command {
    act(
        unit,
        dest,
        UnitAction::Cast {
            spell: SpellId::new(spell),
            target: CastTarget::Unit(UnitId(target)),
            active: overcast.then(|| SkillId::new("overcast")),
        },
    )
}

/// Using a non-combat active on nobody.
fn use_skill(unit: u32, dest: Pos, skill: &str) -> Command {
    act(
        unit,
        dest,
        UnitAction::UseSkill {
            skill: SkillId::new(skill),
            target: None,
        },
    )
}

fn act(unit: u32, dest: Pos, action: UnitAction) -> Command {
    Command::Act {
        unit: UnitId(unit),
        dest,
        action,
        mount: None,
    }
}

fn wait(unit: u32, dest: Pos) -> Command {
    act(unit, dest, UnitAction::Wait)
}

fn attack(unit: u32, dest: Pos, target: u32, slot: usize) -> Command {
    act(
        unit,
        dest,
        UnitAction::Attack {
            target: UnitId(target),
            slot,
            active: None,
            art: None,
        },
    )
}

/// The unit a command moves or acts with.
fn actor(command: &Command) -> Option<UnitId> {
    match command {
        Command::Act { unit, .. } | Command::MoveAfter { unit, .. } => Some(*unit),
        _ => None,
    }
}

/// What the game does next: the AI's command, else end the phase (`None`
/// once the battle is over).
fn step(state: &BattleState) -> Option<Command> {
    match next_command(state, &AiWeights::STARTING) {
        Some(command) => Some(command),
        None => state.outcome().is_none().then_some(Command::EndPhase),
    }
}

/// Applies the AI's commands until the phase ends (the last, `EndPhase`,
/// included), returning them.
fn play_phase(state: &mut BattleState) -> Vec<Command> {
    let mut commands = Vec::new();
    while let Some(command) = step(state) {
        state.apply(&command).unwrap();
        let end = command == Command::EndPhase;
        commands.push(command);
        if end {
            break;
        }
        // A phase is a command or two per unit: fail, don't hang, if the
        // battle stops changing.
        assert!(commands.len() < 1000, "the phase never ends");
    }
    commands
}

// --- Attack choice -------------------------------------------------------

#[test]
fn takes_a_guaranteed_kill_over_a_chip_hit() {
    // Both players take the same 5 damage; only player 1 falls to it.
    for (weak, other) in [(1, 3), (3, 1)] {
        let state = enemy_phase(&["P.E.P"], |u| edit(u, weak, |x| x.hp = 5));
        let dest = if weak == 1 { p(1, 0) } else { p(3, 0) };
        assert_eq!(
            next(&state),
            attack(2, dest, weak, 0),
            "kill {weak}, not {other}"
        );
    }
}

#[test]
fn prefers_more_damage() {
    // A blade (3) or a lance (10): the lance in slot 1, though `blade`
    // sorts first. Damage counts.
    let state = enemy_phase(&["P.E"], |u| {
        *u = vec![u[0].clone(), carrying(u[1].clone(), &["blade", "lance"])];
    });
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 1));
}

#[test]
fn prefers_the_lord_when_equal() {
    for (lord, other) in [(1, 3), (3, 1)] {
        let state = enemy_phase(&["P.E.P"], |u| edit(u, lord, |x| x.is_lord = true));
        let dest = if lord == 1 { p(1, 0) } else { p(3, 0) };
        assert_eq!(
            next(&state),
            attack(2, dest, lord, 0),
            "lord {lord}, not {other}"
        );
    }
}

#[test]
fn equal_attacks_go_to_the_lowest_target_then_tile() {
    // Two identical targets: the lower id.
    assert_eq!(next(&scene_units(&["P.E.P"])), attack(2, p(1, 0), 1, 0));
    // One target, four tiles next to it: the lowest (y, x) it can reach
    // ((2,0) is 5 steps away).
    let state = scene_units(&["....", "..P.", "....", "..E."]);
    assert_eq!(next(&state), attack(2, p(1, 1), 1, 0));
}

#[test]
fn equal_weapons_go_to_the_lowest_id_then_slot() {
    // Two swords (slots 0 and 1) and a blade weaker than both: slot 0.
    // Two blades behind a sword of equal numbers: `blade` < `sword`.
    let state = enemy_phase(&["P.E"], |u| {
        u[1] = carrying(u[1].clone(), &["sword", "sword"]);
    });
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
    let state = enemy_phase(&["P.E"], |u| {
        edit(u, 1, |x| x.hp = 3);
        u[1] = carrying(u[1].clone(), &["sword", "blade", "blade"]);
    });
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 1));
}

#[test]
fn scores_use_the_battles_own_forecast() {
    // Charge (might +2 from 4 tiles moved): walking 3 tiles gets no bonus,
    // walking 4 does. The AI's score matches the battle's own preview.
    for (rows, bonus) in [(["P...E"], false), (["P....E"], true)] {
        let state = enemy_phase(&rows, |u| {
            u[1].learned_skills = BTreeSet::from([SkillId::new("charge")]);
        });
        let Command::Act { dest, action, .. } = next(&state) else {
            panic!("expected an Act");
        };
        let preview = state.preview_attack(UnitId(2), dest, &action).unwrap();
        assert_eq!(preview.forecast.attacker.damage, if bonus { 7 } else { 5 });
        let weights = AiWeights::STARTING;
        let planner = Planner::new(&state, &weights);
        let unit = state.unit(UnitId(2)).unwrap();
        let reach = reachable(
            state.map(),
            state.terrain(),
            state.classes(),
            state.units(),
            UnitId(2),
        )
        .unwrap();
        let dests: Vec<Pos> = reach.stoppable().iter().collect();
        let (score, _) = planner.best_attack(unit, &reach, &dests).0.unwrap();
        let hp = |u: &Unit| CombatHp {
            current: u.hp,
            max: u.stats.hp,
        };
        let target = state.unit(UnitId(1)).unwrap();
        let odds = Odds::of(&preview.forecast, hp(unit), hp(target));
        assert_eq!(score, planner.score(&odds, false, 0));
    }
}

#[test]
fn avoids_a_counter_when_it_can() {
    // A javelin (range 1–2) against a sword (range 1): from 2 tiles away no
    // counter, so less risk.
    let state = enemy_phase(&["P...E"], |u| u[1] = carrying(u[1].clone(), &["javelin"]));
    assert_eq!(next(&state), attack(2, p(2, 0), 1, 0));
}

#[test]
fn prefers_cover_when_attacking() {
    // Tiles next to the target: (0,0) and (2,0) plain, (1,1) forest (cost
    // 2: still reachable). The forest wins.
    let state = scene_units(&[".P..", ".f..", "....", "..E."]);
    assert_eq!(next(&state), attack(2, p(1, 1), 1, 0));
}

#[test]
fn casts_attack_spells() {
    // No weapon, only Fire (range 1–2): it casts from 2 tiles away.
    let state = enemy_phase(&["P...E"], |u| {
        u[1] = carrying(u[1].clone(), &[]);
        u[1].learned = BTreeSet::from([SpellId::new("fire")]);
    });
    let expected = act(
        2,
        p(2, 0),
        UnitAction::Cast {
            spell: SpellId::new("fire"),
            target: CastTarget::Unit(UnitId(1)),
            active: None,
        },
    );
    assert_eq!(next(&state), expected);
}

#[test]
fn spells_without_uses_and_heals_are_not_attacks() {
    let state = enemy_phase(&["P.E"], |u| {
        u[1] = carrying(u[1].clone(), &["blade"]);
        u[1].learned = BTreeSet::from([SpellId::new("fire"), SpellId::new("heal")]);
    });
    let caster = state.unit(UnitId(2)).unwrap();
    let with = |u: &Unit| {
        arms(&state, u, &AiWeights::STARTING)
            .into_iter()
            .map(|a| a.with)
            .collect::<Vec<_>>()
    };
    // `blade` (slot 0) sorts before `fire`; Heal is no attack.
    assert_eq!(
        with(caster),
        [Equipped::Weapon(0), Equipped::Spell(SpellId::new("fire"))]
    );
    let mut spent = caster.clone();
    spent.spells.uses_left.insert(SpellId::new("fire"), 0);
    assert_eq!(with(&spent), [Equipped::Weapon(0)]);
    // A weapon it can't wield (an unknown class) isn't an arm either.
    let lost = Unit {
        class: ClassId("nobody".into()),
        ..spent
    };
    assert_eq!(with(&lost), [] as [crate::item::Equipped; 0]);
}

#[test]
fn neutral_units_attack_nobody() {
    let state = enemy_phase(&["PN"], |_| {});
    assert_eq!(state.phase(), Phase::Other);
    assert_eq!(next(&state), wait(2, p(1, 0)));
}

#[test]
fn allies_fight_enemies_in_the_other_phase() {
    let mut state = scene_units(&["A.E....P"]);
    // Enemy phase: the enemy attacks the ally (the player is too far).
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
    state.apply(&next(&state)).unwrap();
    state.apply(&Command::EndPhase).unwrap();
    assert_eq!(state.phase(), Phase::Other);
    assert_eq!(next(&state), attack(1, p(0, 0), 2, 0));
}

/// The scene's battle in the Other phase, its units changed by `edit`; the
/// enemies stand still.
fn other_phase(rows: &[&str], edit: impl FnOnce(&mut Vec<Unit>)) -> BattleState {
    let mut state = enemy_phase(rows, |units| {
        for u in units.iter_mut().filter(|u| u.faction == Faction::Enemy) {
            u.ai = AiBehavior::Stationary;
        }
        edit(units);
    });
    state.apply(&Command::EndPhase).unwrap();
    assert_eq!(state.phase(), Phase::Other);
    state
}

fn own_item(unit: u32, dest: Pos, index: usize) -> Command {
    act(
        unit,
        dest,
        UnitAction::UseOwnItem {
            index,
            target: UnitId(unit),
        },
    )
}

#[test]
fn a_wounded_green_unit_with_no_kill_uses_its_potion() {
    // The enemy (20 HP) takes 5 a strike: no kill, so it drinks, in place.
    let state = other_phase(&["A.E......P"], |units| {
        edit(units, 1, |u| {
            u.hp = 9;
            u.carried = vec![ItemId::new("sword"), ItemId::new("potion")];
        });
    });
    // Its first item the battle accepts (a sword isn't a consumable).
    assert_eq!(next(&state), own_item(1, p(0, 0), 1));
}

#[test]
fn a_wounded_green_unit_with_a_kill_attacks() {
    let state = other_phase(&["A.E......P"], |units| {
        edit(units, 1, |u| {
            u.hp = 9;
            u.carried = vec![ItemId::new("potion")];
        });
        edit(units, 2, |u| u.hp = 5);
    });
    assert_eq!(next(&state), attack(1, p(1, 0), 2, 0));
}

#[test]
fn a_kill_only_a_combat_active_could_make_counts() {
    // Keen (+1 might) turns 5 damage into the 6 the enemy has left.
    let wounded = |enemy_hp| {
        other_phase(&["A.E......P"], move |units| {
            edit(units, 1, |u| {
                u.hp = 9;
                u.carried = vec![ItemId::new("potion")];
                knowing(u, &["keen"]);
            });
            edit(units, 2, |u| u.hp = enemy_hp);
        })
    };
    assert_eq!(next(&wounded(6)), active_attack(1, p(1, 0), 2, "keen"));
    // With no kill even with it, it drinks.
    assert_eq!(next(&wounded(20)), own_item(1, p(0, 0), 0));
}

#[test]
fn green_units_drink_only_below_half_hp_and_never_for_others() {
    let carrying_potion = |hp| {
        move |units: &mut Vec<Unit>| {
            edit(units, 2, |u| {
                u.hp = hp;
                u.carried = vec![ItemId::new("potion")];
            });
            // A badly wounded neighbour gets nothing.
            edit(units, 1, |u| u.hp = 1);
        }
    };
    // At exactly half its HP it fights as usual.
    let state = other_phase(&["AA......E.P"], carrying_potion(10));
    assert!(!matches!(
        next(&state),
        Command::Act {
            action: UnitAction::UseOwnItem { .. },
            ..
        }
    ));
    let state = other_phase(&["AA......E.P"], carrying_potion(9));
    assert_eq!(next(&state), own_item(2, p(1, 0), 0));
}

#[test]
fn only_green_units_use_carried_items() {
    // A wounded enemy and player unit, given items anyway, never drink.
    let mut state = enemy_phase(&["P......E"], |units| {
        for u in units.iter_mut() {
            u.hp = 2;
            u.carried = vec![ItemId::new("potion")];
        }
    });
    assert_eq!(next(&state), wait(2, p(3, 0)));
    // No green units: the Other phase is skipped.
    state.apply(&Command::EndPhase).unwrap();
    assert_eq!(state.phase(), Phase::Player);
    assert_eq!(next(&state), wait(1, p(4, 0)));
}

// --- Behaviours ------------------------------------------------------------

#[test]
fn aggressive_units_charge_the_nearest_target() {
    // 8 tiles away with Mov 4: it walks 4 tiles straight at the target.
    let state = scene_units(&["P........E"]);
    assert_eq!(next(&state), wait(2, p(5, 0)));
}

#[test]
fn guard_holds_when_nothing_is_in_reach() {
    // On a plain, 9 tiles' walk from the tile next to its target: more
    // than twice its Mov 4, so it waits for someone to come closer.
    let state = enemy_phase(&["P.........E"], |u| u[1].ai = AiBehavior::Guard);
    assert_eq!(next(&state), wait(2, p(10, 0)));
}

#[test]
fn guard_on_open_ground_closes_in_within_two_moves() {
    // 8 tiles' walk (twice its Mov 4): it walks at the target as an
    // Aggressive unit does.
    let state = enemy_phase(&["P........E"], |u| u[1].ai = AiBehavior::Guard);
    assert_eq!(next(&state), wait(2, p(5, 0)));
    // With Mov 3 the same walk is more than two of its moves.
    let slower = enemy_phase(&["P........E"], |u| {
        u[1].ai = AiBehavior::Guard;
        u[1].stats.mov = 3;
    });
    assert_eq!(next(&slower), wait(2, p(9, 0)));
}

#[test]
fn guard_on_good_ground_holds_it() {
    // The same target, but the guard stands on a forest (Def 1, Avoid 20),
    // as one that walked onto it on its way would: it holds it.
    let state = enemy_phase(&["P........fE"], |u| {
        u[1].ai = AiBehavior::Guard;
        u[1].pos = p(9, 0);
    });
    assert_eq!(next(&state), wait(2, p(9, 0)));
    // Def alone, or Avoid alone, is good ground too.
    for ground in ["P........dE", "P........vE"] {
        let state = enemy_phase(&[ground], |u| {
            u[1].ai = AiBehavior::Guard;
            u[1].pos = p(9, 0);
        });
        assert_eq!(next(&state), wait(2, p(9, 0)), "{ground}");
    }
    // It still attacks what it can reach this turn.
    let state = enemy_phase(&["P....fE"], |u| {
        u[1].ai = AiBehavior::Guard;
        u[1].pos = p(5, 0);
    });
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
}

#[test]
fn a_guard_boss_holds_on_open_ground() {
    let state = enemy_phase(&["P........E"], |u| {
        u[1].ai = AiBehavior::Guard;
        boss(&mut u[1]);
    });
    assert_eq!(next(&state), wait(2, p(9, 0)));
}

#[test]
fn hold_units_hold_on_open_ground() {
    let state = enemy_phase(&["P........E"], |u| u[1].ai = AiBehavior::Hold);
    assert_eq!(next(&state), wait(2, p(9, 0)));
    // And attack what they can reach this turn, as a Guard does.
    let state = enemy_phase(&["P....E"], |u| u[1].ai = AiBehavior::Hold);
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
}

#[test]
fn guard_attacks_when_something_is_in_reach() {
    // 5 tiles away: Mov 4 + range 1 reaches.
    let state = enemy_phase(&["P....E"], |u| u[1].ai = AiBehavior::Guard);
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
}

#[test]
fn stationary_units_never_move() {
    let far = enemy_phase(&["P.E"], |u| u[1].ai = AiBehavior::Stationary);
    assert_eq!(next(&far), wait(2, p(2, 0)));
    let near = enemy_phase(&["PE"], |u| u[1].ai = AiBehavior::Stationary);
    assert_eq!(next(&near), attack(2, p(1, 0), 1, 0));
    // A javelin (range 1–2) still strikes a target next to it.
    let javelin = enemy_phase(&["PE"], |u| {
        u[1].ai = AiBehavior::Stationary;
        u[1] = carrying(u[1].clone(), &["javelin"]);
    });
    assert_eq!(next(&javelin), attack(2, p(1, 0), 1, 0));
    // A bow reaches 2 tiles from its own tile.
    let archer = enemy_phase(&["P.E"], |u| {
        u[1].ai = AiBehavior::Stationary;
        u[1] = carrying(u[1].clone(), &["bow"]);
    });
    assert_eq!(next(&archer), attack(2, p(2, 0), 1, 0));
}

#[test]
fn stationary_units_stay_put_for_a_whole_battle() {
    let mut state = enemy_phase(&["P.....", "......", "....EE"], |u| {
        u[1].ai = AiBehavior::Stationary;
    });
    for _ in 0..6 {
        play_phase(&mut state);
        if state.outcome().is_some() {
            break;
        }
        let start = state.unit(UnitId(2)).map(|u| u.pos);
        assert_eq!(start, Some(p(4, 2)));
    }
}

#[test]
fn never_walks_into_walls_water_or_hostile_tiles() {
    // The only way round the wall is along the bottom row, under the water:
    // 4 steps take it to (3,3).
    let state = scene_units(&[
        "P.#...", //
        "..#..E", //
        "..#~~.", //
        "......", //
    ]);
    assert_eq!(next(&state), wait(2, p(3, 3)));
    // A player blocking a corridor can't be walked through.
    let state = scene_units(&["#####", "L.P.E", "#####"]);
    assert_eq!(next(&state), attack(3, p(3, 1), 2, 0));
}

#[test]
fn unreachable_targets_leave_aggressive_units_in_place() {
    let state = scene_units(&["P.~.E"]);
    assert_eq!(next(&state), wait(2, p(4, 0)));
}

#[test]
fn healers_heal_the_most_injured_ally() {
    // Enemies 2 (−5 HP) and 4 (−8 HP) either side of the healer (3): it
    // heals 4. With both at −5, the lower id (2).
    let run = |hp4| {
        let state = enemy_phase(&["P.......", "..E.E.E."], |u| {
            edit(u, 2, |x| x.hp = 15);
            edit(u, 4, |x| x.hp = hp4);
            edit(u, 3, |x| {
                x.ai = AiBehavior::Healer;
                x.learned = BTreeSet::from([SpellId::new("heal")]);
            });
        });
        let weights = AiWeights::STARTING;
        let planner = Planner::new(&state, &weights);
        planner
            .decide(state.unit(UnitId(3)).unwrap())
            .unwrap()
            .command
    };
    let heal = |target| UnitAction::Cast {
        spell: SpellId::new("heal"),
        target: CastTarget::Unit(UnitId(target)),
        active: None,
    };
    assert!(matches!(run(12), Command::Act { action, .. } if action == heal(4)));
    assert!(matches!(run(15), Command::Act { action, .. } if action == heal(2)));
    // 4 unhurt: 2 is the only one to heal.
    assert!(matches!(run(20), Command::Act { action, .. } if action == heal(2)));
}

#[test]
fn healers_heal_from_outside_the_danger_zone() {
    // The wounded enemy 2 stands at (5,0); the player threatens every tile
    // up to 5 steps from (0,0), so (4,0) is in danger even as a forest. The
    // healer (3) heals from (6,0) or (5,1): the lower y, unless (5,1) is a
    // forest.
    let plan = |rows: &[&str]| {
        let state = enemy_phase(rows, |u| {
            edit(u, 2, |x| x.hp = 10);
            edit(u, 3, |x| {
                x.ai = AiBehavior::Healer;
                x.learned = BTreeSet::from([SpellId::new("heal")]);
            });
        });
        let weights = AiWeights::STARTING;
        let planner = Planner::new(&state, &weights);
        match planner
            .decide(state.unit(UnitId(3)).unwrap())
            .unwrap()
            .command
        {
            Command::Act { dest, .. } => dest,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(plan(&["P...fE..", "......E."]), p(6, 0));
    assert_eq!(plan(&["P....E..", ".....fE."]), p(5, 1));
}

#[test]
fn healers_with_nobody_to_heal_attack_or_keep_back() {
    let healer = |x: &mut Unit| {
        x.ai = AiBehavior::Healer;
        x.learned = BTreeSet::from([SpellId::new("heal")]);
    };
    // A target in reach: it attacks.
    let state = enemy_phase(&["P.E"], |u| edit(u, 2, healer));
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
    // No target in reach: it moves next to its ally, out of danger.
    let state = enemy_phase(&["P..........E....E"], |u| {
        edit(u, 3, healer);
        u[2] = carrying(u[2].clone(), &[]);
    });
    // Its ally (2) moves first (nearer the player); the healer's own plan:
    assert_eq!(actor(&next(&state)), Some(UnitId(2)));
    let weights = AiWeights::STARTING;
    let healer_plan = Planner::new(&state, &weights)
        .decide(state.unit(UnitId(3)).unwrap())
        .unwrap()
        .command;
    assert_eq!(healer_plan, wait(3, p(12, 0)));
}

// --- Arts and actives ------------------------------------------------------

/// Unit `attacker` at 5 HP, fast enough to strike twice (5, then 6), two
/// tiles from unit `target` at 10 HP: its two strikes would kill, but the
/// counter between them fells it first.
fn duel(rows: &[&str], attacker: u32, target: u32, change: impl FnOnce(&mut Unit)) -> BattleState {
    enemy_phase(rows, |u| {
        edit(u, target, |x| x.hp = 10);
        edit(u, attacker, |x| {
            ranked(x);
            x.hp = 5;
            x.stats.spd = 10;
            change(x);
        });
    })
}

#[test]
fn a_boss_breaks_the_guard_of_a_unit_it_can_only_kill_without_a_counter() {
    let state = duel(&["P.E"], 2, 1, boss);
    assert_eq!(next(&state), art_attack(2, p(1, 0), 1, "guard_break"));
    // The art's forecast: no counter, and the kill.
    let Command::Act { dest, action, .. } = next(&state) else {
        panic!("expected an Act");
    };
    let preview = state.preview_attack(UnitId(2), dest, &action).unwrap();
    assert_eq!(preview.forecast.defender, None);
    assert_eq!(preview.forecast.attacker.strikes, 2);
}

#[test]
fn an_ordinary_enemy_never_uses_an_art_or_an_active() {
    // The same duel: without Guard Break it attacks all the same, and falls.
    let state = duel(&["P.E"], 2, 1, |_| {});
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
    // Nor a combat active that would beat the plain attack...
    let state = enemy_phase(&["P.E"], |u| knowing(&mut u[1], &["keen"]));
    assert_eq!(next_costing(&state, 0, 0), attack(2, p(1, 0), 1, 0));
    // ...nor a non-combat one where a boss would (below).
    let state = enemy_phase(&["P..E"], |u| {
        knowing(&mut u[1], &["brace"]);
        u[1].ai = AiBehavior::Stationary;
    });
    assert_eq!(next(&state), wait(2, p(3, 0)));
}

#[test]
fn a_boss_never_picks_an_art_or_an_active_it_cannot_pay_for() {
    // A broken sword pays for no art: the duel's plain attack.
    let state = duel(&["P.E"], 2, 1, |x| {
        boss(x);
        x.loadout.weapons[0].as_mut().unwrap().durability_left = 0;
    });
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
    // Overcast needs two uses of the spell (the cast and the extra one):
    // Fire has 5, Ember only 1.
    for (spell, overcast) in [("fire", true), ("ember", false)] {
        let state = enemy_phase(&["P...E"], |u| {
            u[1] = carrying(u[1].clone(), &[]);
            boss(&mut u[1]);
            knowing(&mut u[1], &["overcast"]);
            u[1].learned = BTreeSet::from([SpellId::new(spell)]);
        });
        assert_eq!(next(&state), cast(spell, 2, p(2, 0), 1, overcast));
    }
}

#[test]
fn combat_green_units_use_arts_and_noncombatants_never_do() {
    // The duel, an ally (1) against an enemy (2), in the Other phase.
    let other_phase = |role| {
        let mut state = duel(&["A.E.......P"], 1, 2, |x| x.role = role);
        state.apply(&Command::EndPhase).unwrap();
        assert_eq!(state.phase(), Phase::Other);
        state
    };
    let state = other_phase(Role::Regular);
    assert_eq!(next(&state), art_attack(1, p(1, 0), 2, "guard_break"));
    let state = other_phase(Role::Noncombatant);
    assert_eq!(next(&state), attack(1, p(1, 0), 2, 0));
}

#[test]
fn an_art_must_be_worth_its_durability() {
    // At full HP Guard Break (4 durability) only spares the boss the
    // counter's 5 damage: worth 5 × 5 = 25.
    let state = enemy_phase(&["P.E"], |u| {
        boss(&mut u[1]);
        ranked(&mut u[1]);
    });
    let (art, plain) = (
        art_attack(2, p(1, 0), 1, "guard_break"),
        attack(2, p(1, 0), 1, 0),
    );
    assert_eq!(next(&state), art, "it costs 4 × 5 = 20");
    assert_eq!(next_costing(&state, 6, 0), art, "it costs 24");
    assert_eq!(next_costing(&state, 7, 0), plain, "it costs 28");
}

#[test]
fn a_combat_active_must_be_worth_its_durability() {
    // Keen (3 durability) deals 1 more damage: worth 10.
    let state = enemy_phase(&["P.E"], |u| {
        boss(&mut u[1]);
        knowing(&mut u[1], &["keen"]);
    });
    let (active, plain) = (
        active_attack(2, p(1, 0), 1, "keen"),
        attack(2, p(1, 0), 1, 0),
    );
    assert_eq!(next_costing(&state, 3, 0), active, "it costs 9");
    assert_eq!(next_costing(&state, 4, 0), plain, "it costs 12");
    assert_eq!(next(&state), plain, "it costs 15");
}

#[test]
fn a_spell_active_must_be_worth_its_spell_use() {
    // Overcast deals 2 more damage: worth 20.
    let state = enemy_phase(&["P...E"], |u| {
        u[1] = carrying(u[1].clone(), &[]);
        boss(&mut u[1]);
        knowing(&mut u[1], &["overcast"]);
        u[1].learned = BTreeSet::from([SpellId::new("fire")]);
    });
    assert_eq!(
        next(&state),
        cast("fire", 2, p(2, 0), 1, true),
        "it costs 15"
    );
    assert_eq!(
        next_costing(&state, 99, 19),
        cast("fire", 2, p(2, 0), 1, true)
    );
    assert_eq!(
        next_costing(&state, 0, 21),
        cast("fire", 2, p(2, 0), 1, false)
    );
}

#[test]
fn a_plain_attack_wins_a_tie_with_an_art() {
    // An archer next to the boss can't counter, and the boss hits anyway:
    // Guard Break changes nothing, so even free it isn't used.
    let state = enemy_phase(&["PE"], |u| {
        u[0] = carrying(u[0].clone(), &["bow"]);
        boss(&mut u[1]);
        ranked(&mut u[1]);
    });
    assert_eq!(next_costing(&state, 0, 0), attack(2, p(1, 0), 1, 0));
}

#[test]
fn equal_techniques_go_to_the_lowest_id_then_the_active() {
    // The Zeal active and the arts Aim, Bash and Zeal all give hit +20 for
    // 1 durability: Aim.
    let with = |weapon: &'static str| {
        enemy_phase(&["P.E"], |u| {
            u[1] = carrying(u[1].clone(), &[weapon]);
            boss(&mut u[1]);
            knowing(&mut u[1], &["zeal"]);
        })
    };
    assert_eq!(next(&with("trick")), art_attack(2, p(1, 0), 1, "aim"));
    // The Zeal active and the Zeal art: the active.
    assert_eq!(next(&with("knack")), active_attack(2, p(1, 0), 1, "zeal"));
    // An active the weapon doesn't fit is refused by the battle: no bow, no
    // Long Shot.
    let state = enemy_phase(&["P.E"], |u| {
        boss(&mut u[1]);
        knowing(&mut u[1], &["long_shot"]);
    });
    assert_eq!(next_costing(&state, 0, 0), attack(2, p(1, 0), 1, 0));
}

#[test]
fn techniques_that_change_the_range_reach_their_targets() {
    let archer = |rows: &[&str], skills: &'static [&'static str]| {
        enemy_phase(rows, |u| {
            u[1] = carrying(u[1].clone(), &["bow"]);
            boss(&mut u[1]);
            knowing(&mut u[1], skills);
            u[1].ai = AiBehavior::Stationary;
        })
    };
    // Long Shot (max range +1) reaches 3 tiles; without it, nothing does.
    let long = archer(&["P..E"], &["long_shot"]);
    assert_eq!(next(&long), active_attack(2, p(3, 0), 1, "long_shot"));
    assert_eq!(next(&archer(&["P..E"], &[])), wait(2, p(3, 0)));
    // At 2 tiles the bow reaches by itself.
    let near = archer(&["P.E"], &["long_shot"]);
    assert_eq!(next(&near), attack(2, p(2, 0), 1, 0));
    // Close Shot (min range 1) hits a unit next to the archer.
    let state = enemy_phase(&["PE"], |u| {
        u[1] = carrying(u[1].clone(), &["bow"]);
        boss(&mut u[1]);
        ranked(&mut u[1]);
        u[1].ai = AiBehavior::Stationary;
    });
    assert_eq!(next(&state), art_attack(2, p(1, 0), 1, "close_shot"));
}

/// `weapon` for a boss (unit 2 of `rows`), at `rank` in `kind`, holding its
/// tile; `change` then edits the boss.
fn holding_with(
    rows: &[&str],
    weapon: &'static str,
    (kind, rank): (WeaponKind, WeaponRank),
    change: impl FnOnce(&mut Unit),
) -> BattleState {
    enemy_phase(rows, |u| {
        u[1] = carrying(u[1].clone(), &[weapon]);
        boss(&mut u[1]);
        u[1].weapon_ranks = BTreeMap::from([(kind, rank)]);
        u[1].ai = AiBehavior::Stationary;
        change(&mut u[1]);
    })
}

/// A range-1 weapon, the art that makes it reach 2, and the rank it takes.
const THROWS: [(&str, &str, WeaponKind, WeaponRank); 3] = [
    ("spear", "long_thrust", WeaponKind::Spear, WeaponRank::C),
    ("axe", "hurl", WeaponKind::Axe, WeaponRank::B),
    ("moonblade", "moonwave", WeaponKind::Sword, WeaponRank::E),
];

#[test]
fn an_art_that_reaches_farther_than_every_weapon_is_considered() {
    for (weapon, art, kind, rank) in THROWS {
        let state = holding_with(&["P.E"], weapon, (kind, rank), |_| {});
        let command = next(&state);
        assert_eq!(command, art_attack(2, p(2, 0), 1, art));
        state.clone().apply(&command).unwrap();
    }
}

#[test]
fn a_walking_boss_throws_from_where_no_counter_reaches_it() {
    // From 2 tiles: 90% of 5 (45) less 3 durability (15). Next to the target:
    // 5 (50) less the sword's counter (25). The throw wins by 5.
    let state = enemy_phase(&["P...E"], |u| {
        u[1] = carrying(u[1].clone(), &["spear"]);
        boss(&mut u[1]);
        u[1].weapon_ranks = BTreeMap::from([(WeaponKind::Spear, WeaponRank::C)]);
    });
    assert_eq!(next(&state), art_attack(2, p(2, 0), 1, "long_thrust"));
}

#[test]
fn an_art_that_reaches_farther_is_still_used_close_up() {
    // Moonwave hits Res: 5 (50) less its 4 durability (20) beats the plain
    // attack's 2 (20), with the same counter.
    let state = enemy_phase(&["PE"], |u| {
        u[0].stats.def = 3;
        u[1] = carrying(u[1].clone(), &["moonblade"]);
        boss(&mut u[1]);
    });
    assert_eq!(next(&state), art_attack(2, p(1, 0), 1, "moonwave"));
}

#[test]
fn only_those_who_may_use_a_long_art_and_can_pay_for_it_reach_with_it() {
    for (weapon, _, kind, rank) in THROWS {
        let idle = wait(2, p(2, 0));
        // An ordinary enemy.
        let state = holding_with(&["P.E"], weapon, (kind, rank), |u| u.role = Role::Regular);
        assert_eq!(next(&state), idle);
        // A broken weapon pays for nothing.
        let state = holding_with(&["P.E"], weapon, (kind, rank), |u| {
            u.loadout.weapons[0].as_mut().unwrap().durability_left = 0;
        });
        assert_eq!(next(&state), idle);
    }
    // Below the art's rank.
    let low = (WeaponKind::Spear, WeaponRank::D);
    let state = holding_with(&["P.E"], "spear", low, |_| {});
    assert_eq!(next(&state), wait(2, p(2, 0)));
    // A noncombatant green unit never does; a combat one does.
    let green = |role| {
        let mut state = enemy_phase(&["A.E.......P"], |u| {
            u[0] = carrying(u[0].clone(), &["spear"]);
            u[0].weapon_ranks = BTreeMap::from([(WeaponKind::Spear, WeaponRank::C)]);
            u[0].ai = AiBehavior::Stationary;
            u[0].role = role;
        });
        state.apply(&Command::EndPhase).unwrap();
        next(&state)
    };
    assert_eq!(
        green(Role::Regular),
        art_attack(1, p(0, 0), 2, "long_thrust")
    );
    assert_eq!(green(Role::Noncombatant), wait(1, p(0, 0)));
}

/// A boss (unit 2), fast enough to strike twice for 5 each and able to use
/// Cascade, two tiles from unit 1 at `target_hp`, an archer that can't
/// counter it from the tile between them.
fn cascading(target_hp: StatValue) -> BattleState {
    enemy_phase(&["P.E"], |u| {
        u[0] = carrying(u[0].clone(), &["bow"]);
        u[0].hp = target_hp;
        boss(&mut u[1]);
        u[1].stats.spd = 10;
        u[1].weapon_ranks = BTreeMap::from([(WeaponKind::Sword, WeaponRank::A)]);
    })
}

#[test]
fn cascade_is_worth_the_damage_of_its_hits() {
    let (art, plain) = (
        art_attack(2, p(1, 0), 1, "cascade"),
        attack(2, p(1, 0), 1, 0),
    );
    // No kill: 3 more damage (30) against 6 durability.
    let state = cascading(20);
    assert_eq!(next(&state), plain, "it costs 30: a tie");
    assert_eq!(next_costing(&state, 4, 0), art, "it costs 24");
    // The plain attack's 10 leave 3 HP: only Cascade's 13 kill.
    assert_eq!(next(&cascading(13)), art);
    // 10 kill anyway, and Cascade would add nothing.
    assert_eq!(next_costing(&cascading(10), 0, 0), plain);
}

#[test]
fn cascades_odds_match_the_combat_it_fights() {
    for (target_hp, dealt, kill) in [(20, 13, 0), (13, 13, 1), (7, 7, 1)] {
        let state = cascading(target_hp);
        let action = UnitAction::Attack {
            target: UnitId(1),
            slot: 0,
            active: None,
            art: Some(ArtId::new("cascade")),
        };
        let forecast = state
            .preview_attack(UnitId(2), p(1, 0), &action)
            .unwrap()
            .forecast;
        let odds = Odds::of(&forecast, hp(20, 20), hp(target_hp, 20));
        assert_eq!(odds, whole(dealt, 0, kill), "at {target_hp} HP");
        let mut fought = state.clone();
        fought.apply(&act(2, p(1, 0), action)).unwrap();
        let left = fought.unit(UnitId(1)).map_or(0, |u| u.hp);
        assert_eq!(left, target_hp - dealt, "at {target_hp} HP");
    }
}

#[test]
fn line_pierce_counts_the_unit_behind_the_target() {
    // Players 1 and 2 in a row: the pierce's 5 damage (worth 50) pays for
    // the art's 4 durability (20).
    let pike = |u: &mut Vec<Unit>, id: usize| {
        u[id] = carrying(u[id].clone(), &["pike"]);
        boss(&mut u[id]);
    };
    let state = enemy_phase(&["PPE"], |u| pike(u, 2));
    assert_eq!(next(&state), art_attack(3, p(2, 0), 2, "line_pierce"));
    // Nobody behind the target: no pierce, so a plain attack.
    let state = enemy_phase(&["P.E"], |u| pike(u, 1));
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
}

#[test]
fn a_boss_holding_its_tile_braces_when_it_is_threatened() {
    let holding = |rows: &[&str], ai, skills: &'static [&'static str], durability| {
        enemy_phase(rows, |u| {
            boss(&mut u[1]);
            knowing(&mut u[1], skills);
            u[1].ai = ai;
            u[1].loadout.weapons[0].as_mut().unwrap().durability_left = durability;
        })
    };
    let still = AiBehavior::Stationary;
    // The player can walk up and attack it this turn; it can't attack.
    let mut state = holding(&["P..E"], still, &["brace"], 20);
    assert_eq!(next(&state), use_skill(2, p(3, 0), "brace"));
    // It braces while it has a use left (2 a battle), and then waits.
    for turn in 1..=3 {
        assert_eq!(state.turn(), turn);
        let command = next(&state);
        let expected = if turn <= 2 {
            use_skill(2, p(3, 0), "brace")
        } else {
            wait(2, p(3, 0))
        };
        assert_eq!(command, expected, "turn {turn}");
        state.apply(&command).unwrap();
        // The Other phase is skipped: on to the player's, then back.
        state.apply(&Command::EndPhase).unwrap();
        state.apply(&Command::EndPhase).unwrap();
        assert_eq!(state.phase(), Phase::Enemy);
    }
    // Bracing costs no durability and needs no weapon: a broken one, or
    // none, changes nothing.
    let state = holding(&["P..E"], still, &["brace"], 0);
    assert_eq!(next(&state), use_skill(2, p(3, 0), "brace"));
    let state = enemy_phase(&["P..E"], |u| {
        u[1] = carrying(u[1].clone(), &[]);
        boss(&mut u[1]);
        knowing(&mut u[1], &["brace"]);
        u[1].ai = still;
    });
    assert_eq!(next(&state), use_skill(2, p(3, 0), "brace"));
    // A Guard that can't reach anyone does the same.
    let state = enemy_phase(&["P..E"], |u| {
        boss(&mut u[1]);
        knowing(&mut u[1], &["brace"]);
        u[1].ai = AiBehavior::Guard;
        u[1].stats.mov = 0;
    });
    assert_eq!(next(&state), use_skill(2, p(3, 0), "brace"));
    // Out of every hostile unit's reach it just waits.
    let state = holding(&["P.......E"], still, &["brace"], 20);
    assert_eq!(next(&state), wait(2, p(8, 0)));
    // A combat active is no action of its own.
    let state = holding(&["P..E"], still, &["keen"], 20);
    assert_eq!(next(&state), wait(2, p(3, 0)));
    // A boss that can attack does that instead.
    let state = holding(&["PE"], still, &["brace"], 20);
    assert_eq!(next(&state), attack(2, p(1, 0), 1, 0));
}

// --- Order within the phase ------------------------------------------------

#[test]
fn attackers_act_first_best_score_first_then_movers_by_distance() {
    // 2 (Mov 1) can only chip player 1; 3 can kill player 4 (5 HP), as can
    // 6, then must walk; 5 must walk (6 is nearer).
    let mut state = enemy_phase(
        &[
            "PE.EP.......", //
            "............", //
            "...........E", //
            "......E.....", //
        ],
        |u| {
            edit(u, 4, |x| x.hp = 5);
            edit(u, 2, |x| x.stats.mov = 1);
        },
    );
    let order: Vec<Option<UnitId>> = play_phase(&mut state).iter().map(actor).collect();
    let ids = [3, 2, 6, 5].map(|i| Some(UnitId(i)));
    assert_eq!(&order[..4], &ids);
    assert_eq!(order[4..], [None], "then the phase ends");
}

#[test]
fn equal_movers_go_by_id() {
    let state = scene_units(&["E.......P.......E"]);
    assert_eq!(actor(&next(&state)), Some(UnitId(1)));
}

#[test]
fn decisions_order() {
    use Ordering::{Greater, Less};
    let d = |unit, rank| Decision {
        unit: UnitId(unit),
        rank,
        command: Command::EndPhase,
    };
    let order = |a: &Decision, b: &Decision| Decision::order(a, b);
    assert_eq!(order(&d(2, Rank::Attack(5)), &d(1, Rank::Attack(4))), Less);
    assert_eq!(
        order(&d(1, Rank::Attack(4)), &d(2, Rank::Attack(5))),
        Greater
    );
    assert_eq!(order(&d(1, Rank::Attack(4)), &d(2, Rank::Attack(4))), Less);
    assert_eq!(order(&d(2, Rank::Attack(-9)), &d(1, Rank::Other(0))), Less);
    assert_eq!(
        order(&d(1, Rank::Other(0)), &d(2, Rank::Attack(-9))),
        Greater
    );
    assert_eq!(order(&d(2, Rank::Other(3)), &d(1, Rank::Other(4))), Less);
    assert_eq!(order(&d(1, Rank::Other(4)), &d(2, Rank::Other(3))), Greater);
    assert_eq!(order(&d(2, Rank::Other(3)), &d(1, Rank::Other(3))), Greater);
}

#[test]
fn ends_the_phase_when_everyone_has_acted() {
    let mut state = scene_units(&["P........E"]);
    state.apply(&next(&state)).unwrap();
    assert_eq!(next_command(&state, &AiWeights::STARTING), None);
}

#[test]
fn reinforcements_that_just_arrived_dont_act() {
    let (map, units) = scene(&["P........."]);
    let newcomer = unit(9, Faction::Enemy, p(9, 0));
    let (mut state, _) = BattleState::new(BattleSetup {
        reinforcements: vec![Reinforcement {
            turn: 1,
            unit: newcomer,
        }],
        ..setup(map, units)
    });
    let events = state.apply(&Command::EndPhase).unwrap();
    assert!(events.contains(&Event::UnitsArrived {
        units: vec![UnitId(9)]
    }));
    assert_eq!(next_command(&state, &AiWeights::STARTING), None);
}

#[test]
fn nothing_to_do_once_the_battle_is_over() {
    let mut state = enemy_phase(&["P.E"], |u| edit(u, 1, |x| x.hp = 5));
    state.apply(&next(&state)).unwrap();
    assert!(state.outcome().is_some());
    assert_eq!(next_command(&state, &AiWeights::STARTING), None);
}

#[test]
fn units_the_battle_cant_move_are_skipped() {
    // An unknown class: the unit can't act, so the phase just ends.
    let state = enemy_phase(&["P.E"], |u| u[1].class = ClassId("nobody".into()));
    assert_eq!(next_command(&state, &AiWeights::STARTING), None);
}

// --- Move after an attack --------------------------------------------------

#[test]
fn a_move_after_an_attack_steps_away() {
    // An archer with Skirmish shoots from 2 tiles away, then steps back.
    let mut state = enemy_phase(&["P...E"], |u| {
        u[1] = carrying(u[1].clone(), &["bow"]);
        u[1].learned_skills = BTreeSet::from([SkillId::new("skirmish")]);
        u[1].stats.mov = 2;
    });
    let shot = next(&state);
    assert_eq!(shot, attack(2, p(2, 0), 1, 0));
    state.apply(&shot).unwrap();
    assert!(state.pending_move().is_some());
    assert_eq!(
        next(&state),
        Command::MoveAfter {
            unit: UnitId(2),
            to: Some(p(3, 0))
        }
    );
}

#[test]
fn a_move_after_an_attack_stays_when_nothing_is_farther() {
    // The archer (2) at (2,1) can only step to (1,1), nearer the player.
    let mut state = enemy_phase(&["###", "P.E", "###"], |u| {
        u[1] = carrying(u[1].clone(), &["bow"]);
        u[1].learned_skills = BTreeSet::from([SkillId::new("skirmish")]);
    });
    let shot = next(&state);
    assert_eq!(shot, attack(2, p(2, 1), 1, 0));
    state.apply(&shot).unwrap();
    assert_eq!(state.move_after_tiles(), [p(1, 1)]);
    let stay = Command::MoveAfter {
        unit: UnitId(2),
        to: None,
    };
    assert_eq!(next(&state), stay);
}

#[test]
fn move_after_keeps_the_first_of_equally_far_tiles() {
    // From (2,1), 2 from the player: (2,0), (3,1) and (2,2) are all 3 away;
    // the first in the battle's order wins.
    let mut state = enemy_phase(&["....", "P.E.", "...."], |u| {
        u[1] = carrying(u[1].clone(), &["bow"]);
        u[1].learned_skills = BTreeSet::from([SkillId::new("skirmish")]);
        u[1].ai = AiBehavior::Stationary;
    });
    state.apply(&next(&state)).unwrap();
    let tiles = state.move_after_tiles();
    let first_far = tiles
        .iter()
        .copied()
        .find(|&t| Pos::manhattan(t, p(0, 1)) == 3);
    assert!(first_far.is_some());
    assert_eq!(
        next(&state),
        Command::MoveAfter {
            unit: UnitId(2),
            to: first_far
        }
    );
}

// --- Numbers ---------------------------------------------------------------

fn side(damage: StatValue, followup: StatValue, hit: u8, strikes: u8) -> SideForecast {
    SideForecast {
        damage,
        followup_damage: followup,
        hit,
        crit: 0,
        strikes,
        cascade: 0,
        effective: false,
        broken: false,
        affinity: None,
    }
}

fn hp(current: StatValue, max: StatValue) -> CombatHp {
    CombatHp { current, max }
}

/// `n` hundredths of a point, of an HP or of a chance of 1.
fn hundredths(n: i32) -> Score {
    Score::from(n) * Score::from(CERTAIN) / 100
}

/// Odds of whole HP dealt and taken, and a chance of `kill` (0 or 1), of a
/// combat whose every strike hits: a target that took damage and stands
/// was hit.
fn whole(dealt: i32, taken: i32, kill: i32) -> Odds {
    let debuffed = i32::from(kill == 0 && dealt > 0);
    Odds {
        dealt: hundredths(dealt * 100),
        taken: hundredths(taken * 100),
        kill: hundredths(kill * 100),
        debuffed: hundredths(debuffed * 100),
    }
}

#[test]
fn odds_of_sure_strikes() {
    let f = Forecast {
        attacker: side(4, 4, 100, 1),
        defender: Some(side(3, 3, 100, 1)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    let o = Odds::of(&f, hp(10, 10), hp(10, 10));
    assert_eq!(o, whole(4, 3, 0));
    // A kill stops the counter.
    let o = Odds::of(&f, hp(10, 10), hp(4, 10));
    assert_eq!(o, whole(4, 0, 1));
    // Damage past 0 HP doesn't count.
    let o = Odds::of(&f, hp(10, 10), hp(2, 10));
    assert_eq!(o, whole(2, 0, 1));
}

#[test]
fn odds_count_a_first_hit_debuff_from_the_hit_on() {
    // 50% for 4, then sure for 6 once it has hit; a sure counter of 4, or 2
    // once it has hit.
    let f = Forecast {
        attacker: side(4, 4, 50, 2),
        defender: Some(side(4, 4, 100, 1)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: Some(crate::combat::AfterFirstHit {
            attacker: side(4, 6, 100, 2),
            defender: Some(side(2, 2, 100, 1)),
        }),
    };
    let o = Odds::of(&f, hp(20, 20), hp(20, 20));
    // Hit then sure: 10, half the time. Miss then 50%: 4 or 0.
    assert_eq!(o.dealt, hundredths(600), "{o:?}");
    assert_eq!(o.taken, hundredths(300), "{o:?}");
}

#[test]
fn odds_of_chancy_strikes() {
    // 50% to hit twice for 5 (follow-up 6), against 4 HP of counter at 25%.
    let f = Forecast {
        attacker: side(5, 6, 50, 2),
        defender: Some(side(4, 4, 25, 1)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    let o = Odds::of(&f, hp(10, 10), hp(10, 10));
    // Dealt: 0 (both miss), 5, 6, 11 → 10 max: (0 + 5 + 6 + 10) / 4.
    assert_eq!(o.dealt, hundredths(525), "{o:?}");
    assert_eq!(o.kill, hundredths(25), "{o:?}");
    assert_eq!(o.taken, hundredths(100), "{o:?}");
    // No counter, a missed strike never hits.
    let f = Forecast {
        attacker: side(5, 5, 0, 1),
        defender: None,
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    assert_eq!(Odds::of(&f, hp(10, 10), hp(10, 10)), Odds::default());
}

#[test]
fn odds_stop_when_the_attacker_falls() {
    // The counter kills the attacker (3 HP) before its follow-up.
    let f = Forecast {
        attacker: side(2, 2, 100, 2),
        defender: Some(side(5, 5, 100, 1)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    let o = Odds::of(&f, hp(3, 10), hp(10, 10));
    assert_eq!(o, whole(2, 3, 0));
}

#[test]
fn absorbed_strikes_heal() {
    let absorb = SideForecast {
        affinity: Some(Affinity::Absorb),
        ..side(3, 3, 100, 2)
    };
    let f = Forecast {
        attacker: absorb,
        defender: None,
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    // Healed up to max: nothing dealt.
    // A healing hit still lands (a first-hit debuff would stick).
    let landed = Odds {
        debuffed: CERTAIN.into(),
        ..Odds::default()
    };
    assert_eq!(Odds::of(&f, hp(10, 10), hp(8, 10)), landed);
    // It heals 3, up to max, then a first-hit debuff turns the next strike
    // into 7 of damage.
    let f = Forecast {
        attacker: absorb,
        defender: None,
        reactions: crate::combat::Reactions::default(),
        after_first_hit: Some(crate::combat::AfterFirstHit {
            attacker: side(3, 7, 100, 2),
            defender: None,
        }),
    };
    assert_eq!(Odds::of(&f, hp(10, 10), hp(8, 10)), whole(5, 0, 0));
    assert_eq!(Odds::of(&f, hp(10, 10), hp(5, 10)), whole(4, 0, 0));
}

/// [`side`] with Cascade's bonus.
fn cascade_side(damage: StatValue, followup: StatValue, hit: u8, strikes: u8) -> SideForecast {
    SideForecast {
        cascade: 3,
        ..side(damage, followup, hit, strikes)
    }
}

fn alone(attacker: SideForecast) -> Forecast {
    Forecast {
        attacker,
        defender: None,
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    }
}

#[test]
fn cascade_adds_to_each_hit_after_the_first() {
    let big = hp(99, 99);
    let o = Odds::of(&alone(cascade_side(5, 5, 100, 3)), big, big);
    assert_eq!(o, whole(5 + 8 + 11, 0, 0));
    // On top of the sword's follow-up damage.
    let o = Odds::of(&alone(cascade_side(5, 6, 100, 3)), big, big);
    assert_eq!(o, whole(5 + 9 + 12, 0, 0));
    // One strike has nothing to add to.
    let o = Odds::of(&alone(cascade_side(5, 5, 100, 1)), big, big);
    assert_eq!(o, whole(5, 0, 0));
}

#[test]
fn cascade_counts_hits_and_not_strikes() {
    let big = hp(99, 99);
    // Two strikes at 50%: 13, 5, 5 (the miss comes first: no bonus), 0.
    let o = Odds::of(&alone(cascade_side(5, 5, 50, 2)), big, big);
    assert_eq!(o.dealt, hundredths(575), "{o:?}");
    // Three: hit, miss, hit is 5 + 8, not 5 + 11. Eight branches: 24; 13
    // three times; 5 three times; 0.
    let o = Odds::of(&alone(cascade_side(5, 5, 50, 3)), big, big);
    assert_eq!(o.dealt, hundredths(975), "{o:?}");
}

#[test]
fn cascade_stops_with_the_combat() {
    // The target falls to the second hit's 8: the third strike never comes.
    let f = alone(cascade_side(5, 5, 100, 3));
    assert_eq!(Odds::of(&f, hp(9, 9), hp(13, 20)), whole(13, 0, 1));
    // The attacker falls to the counter after its first hit.
    let f = Forecast {
        defender: Some(side(9, 9, 100, 1)),
        ..f
    };
    assert_eq!(Odds::of(&f, hp(9, 9), hp(99, 99)), whole(5, 9, 0));
}

/// One side's numbers, hitting half the time and never critting.
fn any_side(strikes: u8) -> impl Strategy<Value = SideForecast> {
    (0..12, 0..12, 0..5, any::<bool>()).prop_map(move |(damage, followup, cascade, absorb)| {
        SideForecast {
            cascade,
            affinity: absorb.then_some(Affinity::Absorb),
            ..side(damage, followup, 50, strikes)
        }
    })
}

/// A forecast of up to 4 strikes a side, with or without a counter and a
/// first-hit debuff.
fn any_forecast() -> impl Strategy<Value = Forecast> {
    (1..=4u8, 1..=4u8).prop_flat_map(|(a, d)| {
        (
            any_side(a),
            proptest::option::of(any_side(d)),
            any_side(a),
            any_side(d),
            any::<bool>(),
        )
            .prop_map(|(attacker, defender, after_a, after_d, debuff)| Forecast {
                attacker,
                defender,
                reactions: crate::combat::Reactions::default(),
                after_first_hit: debuff.then_some(crate::combat::AfterFirstHit {
                    attacker: after_a,
                    defender: defender.map(|_| after_d),
                }),
            })
    })
}

proptest! {
    /// The odds are the average of every way the rolls can make the combat
    /// fall out, each resolved by the combat itself: whatever a forecast
    /// says, the walk can't read it differently.
    #[test]
    fn odds_are_what_resolve_does_on_average(
        forecast in any_forecast(),
        (a_hp, a_lost) in (1..40, 0..10),
        (d_hp, d_lost) in (1..40, 0..10),
    ) {
        let (attacker, defender) = (hp(a_hp, a_hp + a_lost), hp(d_hp, d_hp + d_lost));
        let strikes = strike_order(&forecast).len();
        let rules = items().combat_rules();
        let mut expected = Odds::default();
        for pattern in 0..1u32 << strikes {
            // A hit takes two rolls and a crit roll, a miss only the two.
            let rolls: Vec<u8> = (0..strikes)
                .flat_map(|i| {
                    if pattern >> i & 1 == 1 { vec![0, 0, 99] } else { vec![99, 99] }
                })
                .collect();
            let outcome = crate::combat::resolve(
                &rules,
                &forecast,
                attacker,
                defender,
                &mut crate::rng::ScriptedRng::new(rolls),
            );
            let share = Score::from(CERTAIN >> strikes);
            expected.dealt += share * Score::from((d_hp - outcome.defender_hp).max(0));
            expected.taken += share * Score::from((a_hp - outcome.attacker_hp).max(0));
            if outcome.defender_hp <= 0 {
                expected.kill += share;
            } else if outcome.strikes.iter().any(|s| s.by == Side::Attacker && s.hit) {
                expected.debuffed += share;
            }
        }
        prop_assert_eq!(Odds::of(&forecast, attacker, defender), expected);
    }
}

#[test]
fn scores_add_up_the_weights() {
    let state = scene_units(&["P.E"]);
    let weights = AiWeights {
        damage: 2,
        kill: 30,
        lord: 7,
        risk: 3,
        terrain: 5,
        durability: 9,
        spell_use: 9,
        ..AiWeights::default()
    };
    let planner = Planner::new(&state, &weights);
    let odds = Odds {
        dealt: hundredths(400),
        taken: hundredths(150),
        kill: hundredths(50),
        debuffed: 0,
    };
    // 2×4 + 30×0.5 + 7 − 3×1.5 + 5×3 = 8 + 15 + 7 − 4.5 + 15.
    assert_eq!(planner.score(&odds, true, 30), hundredths(4050));
    assert_eq!(planner.score(&odds, false, 0), hundredths(1850));
    // A tenth of terrain bonus, at 5 a point, is half a point.
    assert_eq!(planner.score(&odds, false, 1), hundredths(1900));
}

#[test]
fn terrain_bonus_is_def_plus_a_tenth_of_avoid() {
    let state = scene_units(&["Pf~E"]);
    assert_eq!(terrain_tenths(&state, p(0, 0)), 0);
    assert_eq!(terrain_tenths(&state, p(1, 0)), 30);
    assert_eq!(terrain_tenths(&state, p(2, 0)), 10);
    assert_eq!(terrain_tenths(&state, p(9, 9)), 0);
}

/// `n` strikes a side, each hitting 33% of the time for 1.
fn long_combat(n: u8) -> Forecast {
    Forecast {
        attacker: side(1, 1, 33, n),
        defender: Some(side(1, 1, 33, n)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    }
}

#[test]
fn the_longest_combat_counts_its_chances_exactly() {
    // 4 strikes a side, both on 1 HP: the first hit of either ends it. The
    // attacker lands strike 1, 3, 5 or 7 after all before it missed, the
    // defender strike 2, 4, 6 or 8; each term is a whole number of units.
    let term = |misses: u32| 33 * 67_i128.pow(misses) * 100_i128.pow(7 - misses);
    let o = Odds::of(&long_combat(4), hp(1, 1), hp(1, 1));
    let kill: Score = [0, 2, 4, 6].map(term).iter().sum();
    let fall: Score = [1, 3, 5, 7].map(term).iter().sum();
    assert_eq!(
        o,
        Odds {
            dealt: kill,
            taken: fall,
            kill,
            debuffed: 0,
        }
    );
}

#[test]
fn a_combat_past_the_exact_length_still_adds_up() {
    // 10 strikes, more than the rules give: its last chances round down, by
    // less than a unit a branch, and no branch is lost.
    let o = Odds::of(&long_combat(5), hp(99, 99), hp(99, 99));
    assert!((o.dealt - hundredths(165)).abs() < 10_000, "{o:?}");
    assert!((o.taken - hundredths(165)).abs() < 10_000, "{o:?}");
    // With nothing to round, it stays exact.
    let f = Forecast {
        attacker: side(1, 1, 100, 5),
        defender: Some(side(1, 1, 100, 5)),
        reactions: crate::combat::Reactions::default(),
        after_first_hit: None,
    };
    assert_eq!(Odds::of(&f, hp(99, 99), hp(99, 99)), whole(5, 5, 0));
}

#[test]
fn an_art_that_only_pays_for_itself_ties_with_the_plain_attack() {
    // Unhorse on a 10-damage strike: +10 hit is worth 1 HP, at 10 a point,
    // and its 2 durability cost 10. Floats put this art ahead by a rounding
    // error (0.7 and 0.8 have no exact binary form), against the tie rule.
    let state = scene_units(&["P.E"]);
    let weights = AiWeights {
        damage: 10,
        durability: 5,
        ..AiWeights::default()
    };
    let planner = Planner::new(&state, &weights);
    let at = |hit| {
        let f = Forecast {
            attacker: side(10, 10, hit, 1),
            defender: None,
            reactions: crate::combat::Reactions::default(),
            after_first_hit: None,
        };
        planner.score(&Odds::of(&f, hp(20, 20), hp(20, 20)), false, 0)
    };
    assert_eq!(at(70), points(70));
    assert_eq!(at(80) - points(5) * 2, at(70));
}

#[test]
fn flow_distances_walk_to_a_tile_next_to_a_target() {
    let state = scene_units(&[
        "P.f.#E", //
        "....#.", //
        "......", //
    ]);
    let weights = AiWeights::default();
    let planner = Planner::new(&state, &weights);
    let at = |x, y| planner.walk(Faction::Enemy, MovementTypeId(0), p(x, y));
    // Next to the player: 0. Then the cost of each tile walked onto.
    assert_eq!(at(0, 0), Some(0));
    assert_eq!(at(1, 0), Some(0));
    assert_eq!(at(0, 1), Some(0));
    assert_eq!(at(2, 0), Some(1));
    assert_eq!(at(3, 0), Some(3), "through the forest (2) or round it");
    assert_eq!(at(4, 0), None, "a wall");
    // Round the wall: (4,2), (3,2), (2,2), (1,2), (1,1), then (1,0).
    assert_eq!(at(5, 2), Some(6));
    assert_eq!(at(5, 0), Some(8));
    // No targets: no distances.
    let mut tiles = state.map().tiles.positions();
    assert!(tiles.all(|t| {
        planner
            .walk(Faction::Neutral, MovementTypeId(0), t)
            .is_none()
    }));
}

#[test]
fn approach_prefers_the_cheapest_of_equally_near_tiles() {
    let state = scene_units(&["P...E"]);
    let reach = reachable(
        state.map(),
        state.terrain(),
        state.classes(),
        state.units(),
        UnitId(2),
    )
    .unwrap();
    let weights = AiWeights::default();
    let planner = Planner::new(&state, &weights);
    let flow = |at| planner.walk(Faction::Enemy, MovementTypeId(0), at);
    let dests: Vec<Pos> = reach.stoppable().iter().collect();
    assert_eq!(approach(&reach, &dests, &flow), Some(p(1, 0)));
    // Already next to the target: stays.
    assert_eq!(approach(&reach, &[p(4, 0), p(1, 0)], &flow), Some(p(1, 0)));
    let near = [p(1, 0), p(4, 0)];
    let far = |at| planner.walk(Faction::Neutral, MovementTypeId(0), at);
    assert_eq!(approach(&reach, &near, &far), None);
}

// --- Validity and determinism ----------------------------------------------

#[test]
fn the_same_state_gives_the_same_command() {
    let state = enemy_phase(&["P..f....E", "..E...E..", "L....A..E"], |u| {
        edit(u, 3, |x| x.hp = 9);
    });
    let first = next(&state);
    assert_eq!(next(&state), first);
    assert_eq!(next(&state.clone()), first);
    // A boss with arts and actives to choose from, attacking or holding.
    for rows in [["P.E"], ["P..E"]] {
        let state = enemy_phase(&rows, |u| {
            u[1] = carrying(u[1].clone(), &["trick", "pike", "sword"]);
            boss(&mut u[1]);
            ranked(&mut u[1]);
            knowing(&mut u[1], &["brace", "keen", "zeal"]);
            u[1].stats.mov = 1;
        });
        let first = next(&state);
        assert_eq!(next(&state), first);
        assert_eq!(next(&state.clone()), first);
    }
}

#[test]
fn the_ai_plays_both_sides_to_the_end() {
    let mut state = enemy_phase(
        &[
            "L...f....E.", //
            ".P..f..E...", //
            "...~~......", //
            ".A.......EE", //
        ],
        |_| {},
    );
    let mut commands = 0;
    while let Some(command) = step(&state) {
        state.apply(&command).unwrap();
        commands += 1;
        assert!(commands < 2000, "no end in sight");
        if state.turn() > 30 {
            break;
        }
    }
}

prop_compose! {
    /// A unit of a random faction, behaviour, role and gear (worn weapons,
    /// arts and actives included) on a 9×7 map.
    fn any_unit(id: u32)(
        x in 0..9i32,
        y in 0..7i32,
        faction in prop::sample::select(vec![Faction::Player, Faction::Enemy, Faction::Ally, Faction::Neutral]),
        ai in prop::sample::select(vec![AiBehavior::Aggressive, AiBehavior::Guard, AiBehavior::Hold, AiBehavior::Stationary, AiBehavior::Healer]),
        hp in 1..=20,
        mov in 0..6,
        gear in 0..8usize,
        role in prop::sample::select(vec![Role::Regular, Role::Boss, Role::Noncombatant]),
        rank_d in any::<bool>(),
        wear in 0..=20u32,
        actives in prop::sample::subsequence(vec!["brace", "keen", "long_shot", "overcast", "zeal"], 0..=5),
    ) -> Unit {
        let weapons: &[&str] = [&["sword"][..], &["bow"], &["javelin", "blade"], &["flaky"], &[], &["lance", "bow"], &["pike", "trick"], &["knack", "bow"]][gear];
        let mut u = carrying(unit(id, faction, p(x, y)), weapons);
        u.hp = hp;
        u.ai = ai;
        u.stats.mov = mov;
        u.role = role;
        if gear == 4 {
            u.learned = BTreeSet::from([SpellId::new("fire"), SpellId::new("heal")]);
        }
        knowing(&mut u, &actives);
        if gear == 1 {
            u.learned_skills.insert(SkillId::new("skirmish"));
        }
        if rank_d {
            ranked(&mut u);
        }
        for weapon in u.loadout.weapons.iter_mut().flatten() {
            weapon.durability_left -= wear;
        }
        u
    }
}

fn any_battle() -> impl Strategy<Value = (Vec<Unit>, u64)> {
    let units = (1..=10u32).map(any_unit).collect::<Vec<_>>();
    (units, any::<u64>(), 1..=10usize).prop_map(|(units, seed, n)| {
        // One unit per tile; always a player unit (else the battle is over).
        let mut seen = BTreeSet::new();
        let mut kept: Vec<Unit> = units
            .into_iter()
            .take(n.max(2))
            .filter(|u| seen.insert(u.pos))
            .collect();
        kept[0].faction = Faction::Player;
        (kept, seed)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Every command the AI issues is accepted, for either side, and the
    /// same state always gives the same command.
    #[test]
    fn every_ai_command_is_valid((units, seed) in any_battle()) {
        let (map, _) = scene(&[".........", "..f..f...", ".........", "...#.#...", ".........", ".f.....f.", "........."]);
        let (mut state, _) = BattleState::new(BattleSetup { seed, ..setup(map, units) });
        for _ in 0..300 {
            let Some(command) = step(&state) else {
                break;
            };
            prop_assert_eq!(step(&state), Some(command.clone()));
            let result = state.apply(&command);
            prop_assert!(result.is_ok(), "{:?} refused: {:?}", command, result);
            if state.turn() > 8 {
                break;
            }
        }
    }
}

/// Ticket 0501's budget: planning a 20-unit enemy phase on a 30×30 map
/// takes under 50 ms in release. Run with
/// `cargo test -p trpg-core --release -- --ignored enemy_phase_planning_time --nocapture`.
#[test]
#[ignore = "a timing measurement: run in release"]
fn enemy_phase_planning_time() {
    // 20 players face 20 enemies (every third unit with a javelin, a bow
    // and a sword) across the middle of a 30×30 map with forests and
    // walls, so most enemies can attack: the costly case.
    let mut rows = vec![String::new(); 30];
    for (y, row) in rows.iter_mut().enumerate() {
        for x in 0..30 {
            let c = match (x, y) {
                (11 | 13, 5..=24) if y % 2 == 1 => 'P',
                (16 | 18, 5..=24) if y % 2 == 1 => 'E',
                _ if (x * 7 + y * 3) % 11 == 0 => 'f',
                _ if (x * 5 + y) % 23 == 0 => '#',
                _ => '.',
            };
            row.push(c);
        }
    }
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut state = enemy_phase(&rows, |u| {
        for x in u.iter_mut() {
            x.stats.mov = 6;
            if x.id.0 % 3 == 0 {
                *x = carrying(x.clone(), &["javelin", "bow", "sword"]);
            }
        }
    });
    let enemies = state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Enemy)
        .count();
    assert_eq!(enemies, 20);
    let mut planning = std::time::Duration::ZERO;
    let mut commands = 0;
    loop {
        #[expect(clippy::disallowed_methods, reason = "a test of the planning's time")]
        let t = Instant::now();
        let command = next_command(&state, &AiWeights::STARTING);
        planning += t.elapsed();
        let Some(command) = command else {
            break;
        };
        state.apply(&command).unwrap();
        commands += 1;
    }
    #[allow(clippy::print_stdout)]
    {
        println!("enemy phase: {commands} commands planned in {planning:?}");
    }
}

// ---- Escaping (0319) -------------------------------------------------------

/// The scene's battle with an escape objective (the exit: column 8), at
/// the start of the Player phase.
fn escaping(rows: &[&str]) -> BattleState {
    let (map, units) = scene(rows);
    let area = crate::battle::TileRect {
        x: 8,
        y: 0,
        w: 1,
        h: 2,
    };
    let objective = Objective::Escape { area };
    BattleState::new(BattleSetup {
        objective,
        ..setup(map, units)
    })
    .0
}

#[test]
fn a_player_unit_runs_for_the_exit_without_attacking() {
    // The enemy next to it is not attacked: the unit moves toward the exit.
    let state = escaping(&[
        "P........", //
        "E........", //
    ]);
    assert_eq!(next(&state), wait(1, p(4, 0)));
}

#[test]
fn a_player_unit_in_reach_of_the_exit_escapes() {
    let state = escaping(&[
        ".....P...", //
        "E........", //
    ]);
    assert_eq!(next(&state), act(1, p(8, 0), UnitAction::Escape));
}

#[test]
fn enemies_never_escape() {
    let mut state = escaping(&[
        "......P..", //
        ".......E.", //
    ]);
    state.apply(&Command::EndPhase).unwrap();
    // It attacks as usual, from a tile of the exit area or not.
    assert!(matches!(
        next(&state),
        Command::Act {
            action: UnitAction::Attack { .. },
            ..
        }
    ));
}

// ---- Saving the village (0313) ---------------------------------------------

/// The scene's battle with a village of its `h` tiles (save at least 1),
/// every enemy a raider when `raiders`, at the start of the Enemy phase
/// (`enemy`) or the Player phase.
fn village(rows: &[&str], raiders: bool, enemy: bool) -> BattleState {
    let (map, mut units) = scene(rows);
    for u in units.iter_mut().filter(|u| u.faction == Faction::Enemy) {
        u.raider = raiders;
    }
    let houses = map
        .tiles
        .positions()
        .filter(|pos| {
            let row = rows[usize::try_from(pos.y).unwrap()];
            row.as_bytes()[usize::try_from(pos.x).unwrap()] == b'h'
        })
        .collect();
    let goal = crate::VillageGoal {
        houses,
        minimum: 1,
        rewards: vec![],
        burnt: TerrainId(0),
    };
    let (mut state, _) = BattleState::new(BattleSetup {
        village: Some(goal),
        ..setup(map, units)
    });
    if enemy {
        state.apply(&Command::EndPhase).unwrap();
    }
    state
}

#[test]
fn a_raider_burns_a_house_rather_than_attack() {
    // It could strike the player unit; it goes beside the house instead.
    let state = village(&["P.E...h"], true, true);
    assert_eq!(next(&state), wait(2, p(5, 0)));
    // Not a raider: it attacks.
    let state = village(&["P.E...h"], false, true);
    assert!(matches!(
        next(&state),
        Command::Act {
            action: UnitAction::Attack { .. },
            ..
        }
    ));
}

#[test]
fn a_raider_attacks_from_a_tile_that_burns_a_house() {
    let state = village(
        &[
            "E...h", //
            "...P.", //
        ],
        true,
        true,
    );
    let Command::Act { dest, action, .. } = next(&state) else {
        panic!("not an act");
    };
    assert!(matches!(action, UnitAction::Attack { .. }), "{action:?}");
    assert!(Pos::manhattan(dest, p(4, 0)) <= 1, "{dest:?}");
}

#[test]
fn a_raider_out_of_reach_walks_to_the_nearest_house() {
    let rows = ["P.....E.......h"];
    assert_eq!(next(&village(&rows, true, true)), wait(2, p(10, 0)));
    // Not a raider: it walks to the player unit.
    assert_eq!(next(&village(&rows, false, true)), wait(2, p(2, 0)));
}

#[test]
fn a_player_unit_evacuates_a_house_in_reach() {
    let state = village(&["P..h....E"], true, false);
    assert_eq!(next(&state), act(1, p(3, 0), UnitAction::Evacuate));
}

// ------------------------------------------------- arts and actives' reach

/// A stationary enemy (unit 2) walled in at (4,1), so that the danger zone
/// (which still lets it walk, ticket 0450) shows only its ranges, with a
/// player at (0,0), carrying `weapon` in slot 0, with `change` applied.
fn holding(weapon: &str, change: impl FnOnce(&mut Unit)) -> BattleState {
    enemy_phase(&["P...#.", "...#E#", "....#."], |u| {
        u[1] = carrying(u[1].clone(), &[weapon]);
        u[1].ai = AiBehavior::Stationary;
        change(&mut u[1]);
    })
}

/// The enemy of [`holding`].
fn held(state: &BattleState) -> &Unit {
    state.unit(UnitId(2)).unwrap()
}

/// Rank C in spears: Long Thrust.
fn spear_c(u: &mut Unit) {
    u.weapon_ranks = BTreeMap::from([(WeaponKind::Spear, WeaponRank::C)]);
}

/// Breaks the weapon in slot 0.
fn broken(u: &mut Unit) {
    u.loadout.weapons[0].as_mut().unwrap().durability_left = 0;
}

/// Whether the enemy of [`holding`] strikes `tile`: the AI's danger zone and
/// the threats to the player there must agree.
fn strikes(state: &BattleState, tile: Pos) -> bool {
    let weights = AiWeights::STARTING;
    let in_zone = Planner::new(state, &weights)
        .danger(Faction::Player)
        .contains(tile);
    let listed = crate::movement::threats_at(
        state.map(),
        state.terrain(),
        state.classes(),
        state.units(),
        UnitId(1),
        tile,
        |u| state.threat_ranges(u),
    )
    .unwrap();
    assert_eq!(in_zone, listed == [UnitId(2)], "{tile:?}");
    in_zone
}

#[test]
fn a_boss_threatens_what_its_art_reaches() {
    let state = holding("spear", |u| {
        boss(u);
        spear_c(u);
    });
    assert_eq!(state.threat_ranges(held(&state)), [(1, 1), (1, 2)]);
    assert!(strikes(&state, p(2, 1)));
    assert!(!strikes(&state, p(1, 1)));
}

#[test]
fn an_art_it_cannot_use_or_pay_for_adds_no_reach() {
    let two_away = p(2, 1);
    assert!(!strikes(&holding("spear", boss), two_away));
    let snapped = holding("spear", |u| {
        boss(u);
        spear_c(u);
        broken(u);
    });
    assert!(!strikes(&snapped, two_away));
    assert!(!strikes(&holding("spear", spear_c), two_away));
}

#[test]
fn an_active_adds_to_the_weapon_it_fits() {
    let long_shot = |u: &mut Unit| {
        boss(u);
        knowing(u, &["long_shot"]);
    };
    // The bow reaches 2; Long Shot one more.
    let archer = holding("bow", long_shot);
    assert_eq!(archer.threat_ranges(held(&archer)), [(2, 2), (2, 3)]);
    assert!(strikes(&archer, p(1, 1)));
    assert!(!strikes(&archer, p(0, 1)));
    // It fits only a bow, one that can pay, and only someone who may use it.
    let sword = holding("sword", long_shot);
    assert_eq!(sword.threat_ranges(held(&sword)), [(1, 1)]);
    let snapped = holding("bow", |u| {
        long_shot(u);
        broken(u);
    });
    assert_eq!(snapped.threat_ranges(held(&snapped)), [(2, 2)]);
    let ordinary = holding("bow", |u| knowing(u, &["long_shot"]));
    assert_eq!(ordinary.threat_ranges(held(&ordinary)), [(2, 2)]);
}

#[test]
fn an_active_adds_to_a_spell_it_fits_if_a_second_use_is_left() {
    let state = holding("sword", |u| {
        boss(u);
        knowing(u, &["far_cast"]);
        u.learned = BTreeSet::from([SpellId::new("fire")]);
    });
    let far = (1, 3);
    let mut caster = held(&state).clone();
    assert!(state.threat_ranges(&caster).contains(&far));
    while caster.spells.uses_left(&SpellId::new("fire")) > 1 {
        caster.spells.spend(&SpellId::new("fire"));
    }
    let ranges = state.threat_ranges(&caster);
    assert!(ranges.contains(&(1, 2)) && !ranges.contains(&far));
}

#[test]
fn an_art_replaces_the_minimum_too() {
    // Close Shot, a bow art of rank D: an adjacent tile as well.
    let state = holding("bow", |u| {
        boss(u);
        ranked(u);
    });
    assert!(state.threat_ranges(held(&state)).contains(&(1, 2)));
}

#[test]
fn a_healer_moves_out_of_what_a_hostile_art_reaches() {
    // The wounded enemy 2 stands at (7,0). A player with a spear threatens up
    // to 5 steps from (0,0), or 6 with Long Thrust: only then is (6,0) unsafe.
    let plan = |change: fn(&mut Unit)| {
        let state = enemy_phase(&["P......E.", ".......E."], |u| {
            u[0] = carrying(u[0].clone(), &["spear"]);
            change(&mut u[0]);
            edit(u, 2, |x| x.hp = 10);
            edit(u, 3, |x| {
                x.ai = AiBehavior::Healer;
                x.learned = BTreeSet::from([SpellId::new("heal")]);
            });
        });
        let weights = AiWeights::STARTING;
        match Planner::new(&state, &weights)
            .decide(state.unit(UnitId(3)).unwrap())
            .unwrap()
            .command
        {
            Command::Act { dest, .. } => dest,
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(plan(|_| {}), p(6, 0));
    assert_eq!(plan(spear_c), p(8, 0));
}

// ── Ticket 0511: what the forecast doesn't show ──

/// The starting weights with the four of ticket 0511 at 0.
const WITHOUT_0511: AiWeights = AiWeights {
    debuff: 0,
    stance: 0,
    post_move: 0,
    drain: 0,
    ..AiWeights::STARTING
};

/// `effects`, lasting past the start of the Enemy phase a scene begins with
/// (until the Other phase, after it).
fn lasting(effects: &[TimedEffect]) -> Vec<TimedEffect> {
    effects
        .iter()
        .map(|e| TimedEffect {
            until: crate::battle::Phase::Other,
            ..e.clone()
        })
        .collect()
}

/// A boss archer two tiles from unit 1, which can't shoot back, with
/// `hp` of its 20 HP (the shot deals 5).
fn pinning(hp: StatValue, effects: Vec<TimedEffect>) -> BattleState {
    enemy_phase(&["P.E"], |u| {
        u[0].hp = hp;
        u[0].effects = effects;
        u[1] = carrying(u[1].clone(), &["pinner"]);
        boss(&mut u[1]);
    })
}

#[test]
fn a_boss_archer_pins_a_unit_it_cannot_kill() {
    let state = pinning(20, vec![]);
    let (pin, plain) = (
        art_attack(2, p(2, 0), 1, "pinning_shot"),
        attack(2, p(2, 0), 1, 0),
    );
    // Mov −3 on a sure hit, at 8 a point: 24, for 3 durability (15).
    assert_eq!(next(&state), pin);
    let weights = |debuff| AiWeights {
        debuff,
        ..AiWeights::STARTING
    };
    assert_eq!(next_command(&state, &weights(6)).unwrap(), pin, "18 > 15");
    assert_eq!(next_command(&state, &weights(5)).unwrap(), plain, "15");
    assert_eq!(next_command(&state, &weights(0)).unwrap(), plain);
}

#[test]
fn no_pin_on_a_unit_that_falls_or_is_already_pinned() {
    let plain = attack(2, p(2, 0), 1, 0);
    // The shot kills: nobody is left to pin.
    assert_eq!(next(&pinning(5, vec![])), plain);
    // The target already has this art's debuff: it would only refresh.
    let mut pinned = pinning(20, vec![]);
    pinned
        .apply(&art_attack(2, p(2, 0), 1, "pinning_shot"))
        .unwrap();
    let target = pinned.unit(UnitId(1)).unwrap();
    assert!(target.has_effect(&EffectSource::Art(ArtId::new("pinning_shot"))));
    assert_eq!(next(&pinning(20, lasting(&target.effects))), plain);
}

/// A stationary boss with a `dodger` next to unit 1, who has no weapon (so
/// no counter: Sidestep's avoid changes nothing in the combat), and a
/// swordsman `gap` tiles further on.
fn sidestepping(gap: usize, effects: Vec<TimedEffect>) -> BattleState {
    let row = format!("PE{}P", ".".repeat(gap));
    enemy_phase(&[&row], |u| {
        u[0] = carrying(u[0].clone(), &[]);
        u[1] = carrying(u[1].clone(), &["dodger"]);
        u[1].ai = AiBehavior::Stationary;
        u[1].effects = effects;
        boss(&mut u[1]);
    })
}

#[test]
fn a_boss_in_danger_takes_a_stance() {
    let (stance, plain) = (
        art_attack(2, p(1, 0), 1, "sidestep"),
        attack(2, p(1, 0), 1, 0),
    );
    // The swordsman (3 tiles off, Mov 4) can reach it: avoid +20, at 10 a
    // point of Avoid / 10, is 20, for 3 durability (15).
    let state = sidestepping(2, vec![]);
    assert_eq!(next(&state), stance);
    assert_eq!(next_command(&state, &WITHOUT_0511).unwrap(), plain);
    // Out of every hostile unit's reach (7 tiles off), it doesn't.
    assert_eq!(next(&sidestepping(6, vec![])), plain);
    // Nor does it take a stance it already has.
    let mut stood = state.clone();
    stood.apply(&stance).unwrap();
    let effects = lasting(&stood.unit(UnitId(2)).unwrap().effects);
    assert!(
        effects
            .iter()
            .any(|e| e.source == EffectSource::Art(ArtId::new("sidestep")))
    );
    assert_eq!(next(&sidestepping(2, effects)), plain);
}

/// A stationary boss archer two tiles from unit 1, who has no weapon, and a
/// swordsman `gap` tiles beyond the archer.
fn vaulting(gap: usize) -> BattleState {
    let row = format!("P.E{}P", ".".repeat(gap));
    enemy_phase(&[&row], |u| {
        u[0] = carrying(u[0].clone(), &[]);
        u[1] = carrying(u[1].clone(), &["bow"]);
        u[1].ai = AiBehavior::Stationary;
        boss(&mut u[1]);
        knowing(&mut u[1], &["vault"]);
    })
}

#[test]
fn a_boss_in_danger_shoots_and_steps_away() {
    let (vault, plain) = (
        active_attack(2, p(2, 0), 1, "vault"),
        attack(2, p(2, 0), 1, 0),
    );
    // In the swordsman's reach: a move after (10) for 1 durability (5).
    let state = vaulting(2);
    assert_eq!(next(&state), vault);
    assert_eq!(next_command(&state, &WITHOUT_0511).unwrap(), plain);
    // Out of reach, it stays.
    assert_eq!(next(&vaulting(6)), plain);
}

/// A stationary boss casting Fire (5 damage, no counter at 2 tiles) at unit
/// 1, with `hp` of its 20 HP and Siphon.
fn siphoning(hp: StatValue) -> BattleState {
    enemy_phase(&["P.E"], |u| {
        u[1] = carrying(u[1].clone(), &[]);
        u[1].ai = AiBehavior::Stationary;
        u[1].hp = hp;
        u[1].learned = BTreeSet::from([SpellId::new("fire")]);
        boss(&mut u[1]);
        knowing(&mut u[1], &["siphon"]);
    })
}

#[test]
fn a_wounded_boss_drains_what_it_is_missing() {
    let siphon = act(
        2,
        p(2, 0),
        UnitAction::Cast {
            spell: SpellId::new("fire"),
            target: CastTarget::Unit(UnitId(1)),
            active: Some(SkillId::new("siphon")),
        },
    );
    let plain = cast("fire", 2, p(2, 0), 1, false);
    // Heals half of 5, at 5 a point: 12.5, for a spell use costing 6.
    let state = siphoning(10);
    assert_eq!(next_costing(&state, 5, 6), siphon);
    assert_eq!(next(&state), plain, "a spell use costs 15");
    let weights = AiWeights {
        spell_use: 6,
        ..WITHOUT_0511
    };
    assert_eq!(next_command(&state, &weights).unwrap(), plain);
    // Missing only 1 HP, it heals 1: 5.
    assert_eq!(next_costing(&siphoning(19), 5, 6), plain);
    // Unhurt, it heals nothing: a tie, which goes to the plain cast.
    assert_eq!(next_costing(&siphoning(20), 5, 0), plain);
}

#[test]
fn without_the_new_weights_every_scene_plays_as_before() {
    // Before ticket 0511 an art or active only beat the plain attack on the
    // forecast's numbers, which are the same in every scene above.
    let plain = attack(2, p(2, 0), 1, 0);
    let without = |state: &BattleState| next_command(state, &WITHOUT_0511).unwrap();
    assert_eq!(without(&pinning(20, vec![])), plain);
    assert_eq!(without(&vaulting(2)), plain);
    assert_eq!(without(&sidestepping(2, vec![])), attack(2, p(1, 0), 1, 0));
    let weights = AiWeights {
        spell_use: 0,
        ..WITHOUT_0511
    };
    assert_eq!(
        next_command(&siphoning(10), &weights).unwrap(),
        cast("fire", 2, p(2, 0), 1, false)
    );
}

#[test]
fn utility_adds_up_each_effect_in_points() {
    // The boss of `sidestepping`, in danger, on unit 1, who stands.
    let state = sidestepping(2, vec![]);
    let (boss, target) = (
        state.unit(UnitId(2)).unwrap(),
        state.unit(UnitId(1)).unwrap(),
    );
    let weights = AiWeights {
        debuff: 2,
        stance: 3,
        post_move: 0,
        drain: 0,
        ..AiWeights::default()
    };
    let planner = Planner::new(&state, &weights);
    let odds = Odds {
        debuffed: CERTAIN.into(),
        ..Odds::default()
    };
    // Def −3, Spd −1 and avoid −20: 4 + 2 points.
    let lowered = TimedMods {
        stats: vec![(StatKind::Def, -3), (StatKind::Spd, -1)],
        combat: CombatMods {
            avoid_debuff: 20,
            ..CombatMods::default()
        },
        ..Default::default()
    };
    // Def +2, Res +1 and avoid +20 count, 3 + 2 points; Str +5 doesn't.
    let guarded = TimedMods {
        stats: vec![(StatKind::Def, 2), (StatKind::Res, 1), (StatKind::Str, 5)],
        combat: CombatMods {
            avoid: 20,
            ..CombatMods::default()
        },
        ..Default::default()
    };
    let source = EffectSource::Art(ArtId::new("test"));
    let outlook = AttackOutlook {
        forecast: long_combat(1),
        others: vec![],
        debuff: Some((source.clone(), lowered)),
        stance: Some((source, guarded)),
        post_move: 0,
        drain: false,
    };
    let utility = planner.utility(boss, p(1, 0), target, &odds, &outlook);
    assert_eq!(utility, points(2 * 6 + 3 * 5));
}

// --- The beast, a third army (1095) ---------------------------------------

/// The target of an attack command.
fn target_of(command: &Command) -> Option<UnitId> {
    match command {
        Command::Act {
            action: UnitAction::Attack { target, .. },
            ..
        } => Some(*target),
        _ => None,
    }
}

#[test]
fn an_enemy_attacks_the_beast_and_the_beast_attacks_the_enemy() {
    // The player is far off: the enemy's only target is the beast, and in
    // the Beast phase the beast's only target is the enemy.
    let mut state = scene_units(&["P.........BE"]);
    assert_eq!(state.phase(), Phase::Enemy);
    let command = next(&state);
    assert_eq!(
        (actor(&command), target_of(&command)),
        (Some(UnitId(3)), Some(UnitId(2)))
    );
    play_phase(&mut state);
    assert_eq!(state.phase(), Phase::Beast);
    let command = next(&state);
    assert_eq!(
        (actor(&command), target_of(&command)),
        (Some(UnitId(2)), Some(UnitId(3)))
    );
}

#[test]
fn the_beast_attacks_a_player_unit() {
    // The enemy is too far to reach anyone in its phase.
    let mut state = scene_units(&["PB.............E"]);
    play_phase(&mut state);
    assert_eq!(state.phase(), Phase::Beast);
    let command = next(&state);
    assert_eq!(
        (actor(&command), target_of(&command)),
        (Some(UnitId(2)), Some(UnitId(1)))
    );
}

#[test]
fn a_neutral_unit_attacks_only_a_beast() {
    // Other phase: the neutral unit next to the player and the beast
    // attacks the beast.
    let mut state = scene_units(&["PNB..........E"]);
    play_phase(&mut state);
    // The beast's phase: it attacks someone; then the Other phase.
    play_phase(&mut state);
    assert_eq!(state.phase(), Phase::Other);
    let command = next(&state);
    assert_eq!(
        (actor(&command), target_of(&command)),
        (Some(UnitId(2)), Some(UnitId(3)))
    );
}
