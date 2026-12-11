//! The baseline bot plays every shipped battle file (ticket 0505), on the
//! engine's playtest runner (ticket 0506).

use shuyi_core::bots::playtest::play_tries;
use trpg_bots::{BaselineBot, BattleEntrant, BattleStage, Player};
use trpg_content::{Content, battle_campaign};
use trpg_core::{BattleDef, BattleState, GameMode, LeadGender, LeadProfile};

/// `def` as the playtest fields it: the characters of its player slots.
fn stage(content: &Content, def: &BattleDef) -> BattleStage {
    let setup = |mode| {
        let lead = LeadProfile::new("Bot", LeadGender::Male);
        battle_campaign(content, def, mode, lead).battle_setup(def, &content.tables())
    };
    BattleStage::new(setup(GameMode::Classic), setup(GameMode::Casual))
}

fn baseline(content: &Content, stage: &BattleStage) -> BattleEntrant {
    BattleEntrant::new(
        "baseline",
        GameMode::Classic,
        Player::Baseline,
        content.ai,
        stage,
    )
}

#[test]
fn baseline_bot_plays_a_battle_to_the_end() {
    let content = trpg_content::load_embedded().unwrap();
    assert!(!content.battles.is_empty());
    for (id, def) in &content.battles {
        let stage = stage(&content, def);
        let tries = play_tries(&stage, &baseline(&content, &stage), 1..6, 60)
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let finished = tries.iter().filter(|t| t.outcome.is_some()).count();
        assert!(finished > 0, "{id}: no try ended in 60 turns");
    }
}

/// Chapter 1's difficulty sim (ticket 0803; a test of the content, ADR-0118
/// (a)): the baseline bot, a mindless
/// player, plays it with 200 seeds. The target is 30-70% won: a thinking
/// player should win comfortably, a mindless one shouldn't always win. Run
/// it after changing Chapter 1's units or the combat numbers:
///
/// ```text
/// cargo test -p trpg-bots --test baseline -- --ignored
/// ```
///
/// `cargo xtask playtest ch01 --bot baseline --runs 200` plays the same
/// tries and prints every try; `--bot all` has the personas play it too.
#[test]
#[ignore = "a manual measurement: 200 battles"]
fn chapter_1_difficulty() {
    const TRIES: u64 = 200;
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let content = trpg_content::load_embedded().unwrap();
    let stage = stage(&content, &content.battles["ch01"]);
    let tries = play_tries(&stage, &baseline(&content, &stage), 1..TRIES + 1, 60)
        .unwrap_or_else(|e| panic!("{e}"));
    let won: i64 = tries.iter().map(|t| t.measures["won"]).sum();
    let fallen: i64 = tries.iter().map(|t| t.measures["deaths"]).sum();
    let rate = won * 100 / 200;
    assert!(
        (30..=70).contains(&rate),
        "won {won} of {TRIES} ({rate}%), outside 30-70%; {fallen} player units lost in all"
    );
}

/// Every persona plays the rule battles of the test files (ticket 0516):
/// each try ends in 60 turns, the escape is won at least once, and Hardcore
/// wins 2 of 3 of the escape and the retreat (0518).
#[test]
fn the_personas_finish_the_rule_battles() {
    let content = trpg_content::load_embedded().unwrap();
    let personas = trpg_bots::personas_from_ron(include_str!("../personas.ron")).unwrap();
    for id in ["test_escape", "test_retreat", "test_hold", "test_green"] {
        let stage = stage(&content, &content.battles[id]);
        let mut won = 0;
        for (name, persona) in &personas {
            let entrant = BattleEntrant::persona(name, persona.clone(), content.ai, &stage);
            let tries = play_tries(&stage, &entrant, 1..4, 60)
                .unwrap_or_else(|e| panic!("{id}, {name}: {e}"));
            let unfinished: Vec<u64> = tries
                .iter()
                .filter(|t| t.outcome.is_none())
                .map(|t| t.seed)
                .collect();
            assert!(
                unfinished.is_empty(),
                "{id}, {name}: no end in 60 turns, seeds {unfinished:?}"
            );
            let wins = tries.iter().filter(|t| t.measures["won"] == 1).count();
            // Hardcore, the best player, keeps its lead alive (0518).
            if name == "hardcore" && matches!(id, "test_escape" | "test_retreat") {
                assert!(wins >= 2, "{id}, hardcore: won {wins} of 3");
            }
            won += wins;
        }
        if id == "test_escape" {
            assert!(won > 0, "no persona won the escape");
        }
    }
}

/// A try: every command with its events, and the state it ended in.
type Try = (
    Vec<(trpg_core::Command, Vec<trpg_core::Event>)>,
    BattleState,
);

/// One try of battle `id` with `seed`, the baseline bot on the player's
/// side and the AI on the others, for at most 60 turns: every command
/// and its events, in order, and the state it ends in.
fn recorded(id: &str, seed: u64) -> Try {
    use shuyi_core::bots::play_observed;
    use shuyi_core::prelude::Bot;
    use trpg_core::Phase;
    let content = trpg_content::load_embedded().unwrap_or_else(|e| panic!("{e}"));
    let def = &content.battles[id];
    let lead = LeadProfile::new("Bot", LeadGender::Male);
    let campaign = battle_campaign(&content, def, GameMode::Classic, lead);
    let mut setup = campaign.battle_setup(def, &content.tables());
    setup.seed = seed;
    let (mut state, _) = BattleState::new(setup);
    let (mut player, mut enemy, mut beast, mut other) = (
        BaselineBot::new(content.ai),
        BaselineBot::new(content.ai),
        BaselineBot::new(content.ai),
        BaselineBot::new(content.ai),
    );
    let mut bots: [(Phase, &mut dyn Bot<BattleState>); 4] = [
        (Phase::Player, &mut player),
        (Phase::Enemy, &mut enemy),
        (Phase::Beast, &mut beast),
        (Phase::Other, &mut other),
    ];
    let mut record = Vec::new();
    play_observed(&mut state, &mut bots, 60, |_, command, events| {
        record.push((command.clone(), events.to_vec()));
    })
    .unwrap_or_else(|e| panic!("{id}, seed {seed}: {e}"));
    (record, state)
}

/// Ticket 0319's test battles (an escape, a boss who retreats, a boss who
/// can't be killed), 0513's (a green unit with Potions of its own),
/// 0313's (a village to save, with raiders) and 1095's (a beast, whose
/// phase comes and which fights the brigands): the
/// bots finish them, each rule happens in some try,
/// and every try's commands replay to the same events and the same end.
#[test]
fn the_act_1_rule_battles_finish_and_replay_identically() {
    use trpg_core::Event;
    let content = trpg_content::load_embedded().unwrap();
    let happened = |id: &str, seeds: &[Try]| {
        seeds.iter().any(|(record, _)| {
            record.iter().flat_map(|(_, e)| e).any(|e| match id {
                "test_escape" => matches!(e, Event::UnitEscaped { .. }),
                "test_hold" => matches!(e, Event::UnitDowned { .. }),
                "test_village" => matches!(e, Event::HouseBurned { .. }),
                "test_green" => {
                    matches!(e, Event::ItemUsed { unit, .. } if *unit == trpg_core::UnitId(4))
                }
                "test_beast" => beast_fought_a_brigand(e),
                _ => matches!(e, Event::UnitFell { unit } if *unit == trpg_core::UnitId(5)),
            })
        })
    };
    for id in [
        "test_escape",
        "test_retreat",
        "test_hold",
        "test_green",
        "test_village",
        "test_beast",
    ] {
        let tries: Vec<_> = (1..=5).map(|seed| recorded(id, seed)).collect();
        for (seed, (record, end)) in (1..).zip(&tries) {
            assert!(
                end.outcome().is_some(),
                "{id}, seed {seed}: no end in 60 turns"
            );
            // The replay: the same setup, the same commands.
            let def = &content.battles[id];
            let lead = LeadProfile::new("Bot", LeadGender::Male);
            let campaign = battle_campaign(&content, def, GameMode::Classic, lead);
            let mut setup = campaign.battle_setup(def, &content.tables());
            setup.seed = seed;
            let (mut replay, _) = BattleState::new(setup);
            for (command, events) in record {
                assert_eq!(
                    replay.apply(command).as_ref(),
                    Ok(events),
                    "{id}, seed {seed}"
                );
            }
            assert_eq!(&replay, end, "{id}, seed {seed}");
        }
        assert!(happened(id, &tries), "{id}: its rule never came up");
    }
}

/// Chapter 1 is won the moment its captain (`red_captain`) falls, with
/// the rest of the enemies still on the map, and they run (ticket 0845):
/// the lead, unable to miss, strikes the captain at 1 HP from a tile next
/// to them on turn 1. A test of the content (ADR-0118 (a)).
#[test]
fn chapter_1_is_won_by_defeating_its_captain_and_the_rest_flee() {
    use trpg_core::{CharacterId, Command, Event, Faction, Objective, Outcome, Pos, UnitAction};
    if trpg_content::bundle::skip_without_the_game() {
        return;
    }
    let content = trpg_content::load_embedded().unwrap();
    let def = &content.battles["ch01"];
    let lead = LeadProfile::new("Bot", LeadGender::Male);
    let campaign = battle_campaign(&content, def, GameMode::Classic, lead);
    let base = campaign.battle_setup(def, &content.tables());
    let captain_id = Some(CharacterId("red_captain".into()));
    let captain = base
        .units
        .iter()
        .find(|u| u.character == captain_id)
        .unwrap();
    let (captain, at) = (captain.id, captain.pos);
    assert!(matches!(base.objective, Objective::DefeatUnit { unit, .. } if unit == captain));
    let enemies = base
        .units
        .iter()
        .filter(|u| u.faction == Faction::Enemy)
        .count();
    // The first tile next to the captain the lead can stand on and strike from.
    let next_to = [(0, 1), (-1, 0), (1, 0), (0, -1)].map(|(dx, dy)| Pos::new(at.x + dx, at.y + dy));
    let won = next_to.into_iter().find_map(|pos| {
        if base.units.iter().any(|u| u.pos == pos) {
            return None;
        }
        let mut setup = base.clone();
        for u in &mut setup.units {
            if u.id == captain {
                u.hp = 1;
            }
            if u.id == trpg_core::UnitId(1) {
                (u.pos, u.stats.dex, u.stats.str) = (pos, 99, 99);
            }
        }
        let (mut state, _) = BattleState::new(setup);
        let action = UnitAction::Attack {
            target: captain,
            slot: 0,
            active: None,
            art: None,
        };
        let unit = trpg_core::UnitId(1);
        let events = state
            .apply(&Command::Act {
                unit,
                dest: pos,
                action,
                mount: None,
            })
            .ok()?;
        Some((state, events))
    });
    let (state, events) = won.expect("no tile next to the captain to strike from");
    assert_eq!(state.outcome(), Some(Outcome::Victory));
    assert_eq!(state.turn(), 1);
    // Everyone else ran: none defeated, none left on the map.
    assert_eq!(state.fled().len(), enemies - 1);
    assert!(state.units().iter().all(|u| u.faction != Faction::Enemy));
    assert!(events.iter().any(|e| matches!(e, Event::Fled { .. })));
}

/// The baseline bot plays the test delve's three floors (ticket 1277), in
/// the dark (1278: it sees and targets only what its side sees):
/// down the holes of floors 1 and 2, a stop at the Way Out floor 3 whose
/// `Leave` would take the haul home, then floor 3's rout, which ends the
/// visit with the haul.
#[test]
fn baseline_bot_plays_the_test_delve_down_to_its_way_out() {
    use shuyi_core::prelude::Bot;
    use trpg_core::{Campaign, CharacterId, Command, DelveEvent, Outcome, Phase, Stock};
    let content = trpg_content::load_embedded().unwrap();
    let def = content.delve("test_delve").unwrap().clone();
    let ids: Vec<CharacterId> = ["lead", "test_knight", "test_archer", "test_mage"]
        .into_iter()
        .map(|id| CharacterId(id.into()))
        .collect();
    let lead = LeadProfile::new("Bot", LeadGender::Male);
    let roster = trpg_content::roster_units(&content, &ids);
    let mut game = Campaign::new_game(GameMode::Classic, lead, "", roster, 0, Stock::default());
    game.start_delve(&def, "mine", &ids, 1).unwrap();
    let mut bot = BaselineBot::new(content.ai);
    let mut home = false;
    for floor in 1..=def.floors {
        assert_eq!(game.delve.as_ref().map(|d| d.floor), Some(floor));
        if def.is_way_out(floor) {
            let mut leaving = game.clone();
            let left = leaving.leave_delve(&content.items).unwrap();
            assert!(matches!(left[..], [DelveEvent::Home(_)]));
        }
        game.go_on().ok();
        let battle = trpg_content::delve::floor_battle(&content, &game).unwrap();
        let (mut s, _) = BattleState::new(game.battle_setup(&battle, &content.tables()));
        assert!(s.is_dark(), "floor {floor}");
        while s.outcome().is_none() && s.turn() <= 40 {
            let command = if s.phase() == Phase::Player {
                bot.choose(&s)
            } else {
                trpg_core::next_command(&s, &content.ai).unwrap_or(Command::EndPhase)
            };
            s.apply(&command).unwrap();
        }
        assert_eq!(s.outcome(), Some(Outcome::Victory), "floor {floor}");
        let events = game
            .finish_floor(&def, &s, s.rewind_charges(), &content.items)
            .unwrap();
        home = matches!(events.last(), Some(DelveEvent::Home(_)));
    }
    assert!(home && game.delve.is_none());
}

/// In `test_beast`, a fight between the beast (unit 7) and a brigand
/// (units 4 to 6), either way round.
fn beast_fought_a_brigand(e: &trpg_core::Event) -> bool {
    let trpg_core::Event::CombatResolved {
        attacker, defender, ..
    } = e
    else {
        return false;
    };
    let brigand = |u: &trpg_core::UnitId| (4..=6).contains(&u.0);
    (attacker.0 == 7 && brigand(defender)) || (defender.0 == 7 && brigand(attacker))
}

/// `test_beast`'s turns run Player, Enemy, Beast, Other: the Beast phase
/// starts, between the Enemy phase and the next turn.
#[test]
fn the_beast_phase_comes_after_the_enemy_phase() {
    use trpg_core::{Event, Phase};
    let (record, _) = recorded("test_beast", 1);
    let phases: Vec<(u32, Phase)> = record
        .iter()
        .flat_map(|(_, events)| events)
        .filter_map(|e| match e {
            Event::PhaseStarted { turn, phase } => Some((*turn, *phase)),
            _ => None,
        })
        .take(3)
        .collect();
    assert_eq!(
        phases,
        [(1, Phase::Enemy), (1, Phase::Beast), (2, Phase::Player)]
    );
}
