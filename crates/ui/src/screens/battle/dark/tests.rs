//! Tests of a dark floor on the battle screen (ticket 1278): what the
//! scene, the threat arrows, the danger zone and the cursor show of the
//! units the player can't see, and where the hints go. They read the
//! scene and the state (ADR-0038).

use trpg_core::{Amount, BattleState, Compass, Faction, Hint, Nearness, Pos, UnitId, in_sight};

use super::super::testing::{battle, p, quick_units};
use super::super::{BattleScreen, Mode};
use super::{eyes, glow, pairs, player_sight};
use crate::FrameInput;
use crate::input::Action;
use crate::map_view::scene::dark;
use crate::screen::tests::ctx;
use crate::screen::{Ctx, Screen};
use crate::settings::UnseenEnemies;

/// The Quick Battle on a dark map: the lord at (3, 5), the brigand at
/// (7, 4) out of everyone's sight.
fn dark_quick(c: &Ctx) -> BattleState {
    let (mut map, units) = quick_units(c);
    map.dark = true;
    battle(c, map, units)
}

/// The units the scene shows, by id.
fn shown(s: &BattleScreen, c: &Ctx) -> Vec<UnitId> {
    s.scene(c).units.iter().map(|u| u.id).collect()
}

/// Whether any of the player's units sees `pos` in `state`.
fn seen(state: &BattleState, pos: Pos) -> bool {
    state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player)
        .any(|u| in_sight(u.pos, pos))
}

#[test]
fn the_scene_leaves_out_the_units_in_the_dark_and_darkens_their_tiles() {
    let c = ctx();
    let state = dark_quick(&c);
    let brigand = state.units().iter().find(|u| u.pos == p(7, 4)).unwrap().id;
    assert!(!seen(&state, p(7, 4)));
    let s = BattleScreen::new(state.clone());
    let units = shown(&s, &c);
    for u in state.units() {
        let expected = u.faction == Faction::Player || seen(&state, u.pos);
        assert_eq!(units.contains(&u.id), expected, "{u:?}");
    }
    assert!(!units.contains(&brigand));
    let scene = s.scene(&c);
    let unlit: Vec<Pos> = dark::tiles(&scene, dark::UNLIT).collect();
    assert!(unlit.contains(&p(7, 4)));
    assert!(!unlit.contains(&p(3, 5)));
    for &t in &unlit {
        assert!(!seen(&state, t), "{t:?}");
    }
    // In the light: everybody, no dark.
    let (map, units) = quick_units(&c);
    let lit = BattleScreen::new(battle(&c, map, units));
    assert_eq!(shown(&lit, &c).len(), state.units().len());
    assert_eq!(dark::tiles(&lit.scene(&c), dark::UNLIT).count(), 0);
}

#[test]
fn a_unit_in_the_dark_is_not_hovered_and_its_threat_isnt_shown() {
    let c = ctx();
    let mut s = BattleScreen::new(dark_quick(&c));
    // The lord's threat arrows would point at the brigand at (7, 4).
    assert_eq!(s.scene(&c).threat, None);
    s.cursor.jump(p(7, 4));
    assert!(s.hovered().is_none() && s.looked_at().is_none());
    // Confirm on it opens the map menu, as on an empty tile, not its
    // threat area.
    let mut c = c;
    s.update(&mut c, &FrameInput::new(vec![Action::Confirm], 0.0, vec![]));
    assert!(
        !matches!(s.mode, Mode::Idle { threat: Some(_) }),
        "{:?}",
        s.mode
    );
}

#[test]
fn the_danger_zone_counts_only_the_enemies_the_player_sees() {
    let c = ctx();
    let state = dark_quick(&c);
    let zone = super::super::threat::danger_tiles(&state);
    let seen_enemies = state
        .units()
        .iter()
        .any(|u| u.faction == Faction::Enemy && seen(&state, u.pos));
    if !seen_enemies {
        assert!(zone.is_empty());
    }
    let (map, units) = quick_units(&c);
    assert!(!super::super::threat::danger_tiles(&battle(&c, map, units)).is_empty());
}

#[test]
fn the_eyes_are_on_dark_open_tiles_in_the_hints_direction_never_on_a_unit() {
    let c = ctx();
    let (mut map, units) = quick_units(&c);
    map.dark = true;
    for shift in 0..6 {
        let mut units = units.clone();
        for u in units.iter_mut().filter(|u| u.faction == Faction::Player) {
            u.pos.y = (u.pos.y - shift).max(0);
        }
        // Units moved onto each other are left out.
        let mut taken = Vec::new();
        units.retain(|u| {
            let free = !taken.contains(&u.pos);
            taken.push(u.pos);
            free
        });
        let state = battle(&c, map.clone(), units);
        let sight = player_sight(&state, None);
        let hints = state.hints(Faction::Player);
        let most: usize = hints.iter().map(|h| pairs(h.amount)).sum();
        for turn_eyes in [eyes(&state, &sight, &hints)] {
            assert!(turn_eyes.len() <= most);
            for e in &turn_eyes {
                assert!(!sight.contains(*e), "{e:?} is lit");
                assert!(state.units().iter().all(|u| u.pos != *e), "{e:?}");
            }
        }
    }
}

#[test]
fn each_hint_shows_one_pair_more_than_its_amount_and_the_glow_its_strength() {
    assert_eq!(pairs(Amount::One), 2);
    assert_eq!(pairs(Amount::Few), 3);
    assert_eq!(pairs(Amount::Many), 4);
    let c = ctx();
    let state = dark_quick(&c);
    let sight = player_sight(&state, None);
    let hint = |amount, nearness| Hint {
        dir: Compass::E,
        amount,
        nearness,
    };
    let level = |h: Hint| {
        let g = glow(&state, &sight, &[h]);
        g.iter().position(|tiles| !tiles.is_empty())
    };
    assert_eq!(level(hint(Amount::One, Nearness::Far)), Some(0));
    assert_eq!(level(hint(Amount::Few, Nearness::Near)), Some(1));
    assert_eq!(level(hint(Amount::Many, Nearness::Close)), Some(2));
    // The glow lies on lit tiles at the edge of the light.
    for &t in &glow(&state, &sight, &[hint(Amount::One, Nearness::Far)])[0] {
        assert!(sight.contains(t));
    }
}

#[test]
fn the_options_pick_eyes_or_a_red_glow_never_both() {
    let mut c = ctx();
    let s = BattleScreen::new(dark_quick(&c));
    assert_eq!(c.settings().game.unseen_enemies, UnseenEnemies::Eyes);
    let count = |s: &BattleScreen, c: &Ctx| {
        let scene = s.scene(c);
        let glow: usize = dark::GLOW
            .iter()
            .map(|&g| dark::tiles(&scene, g).count())
            .sum();
        (dark::tiles(&scene, dark::EYES).count(), glow)
    };
    let (eyes, glow) = count(&s, &c);
    assert!(eyes > 0 && glow == 0, "{eyes} {glow}");
    c.change_settings(|s| s.game.unseen_enemies = UnseenEnemies::RedGlow)
        .unwrap();
    let (eyes, glow) = count(&s, &c);
    assert!(eyes == 0 && glow > 0, "{eyes} {glow}");
}

#[test]
fn the_eyes_stay_put_through_a_turn() {
    let c = ctx();
    let state = dark_quick(&c);
    let sight = player_sight(&state, None);
    let hints = state.hints(Faction::Player);
    assert_eq!(eyes(&state, &sight, &hints), eyes(&state, &sight, &hints));
}

#[test]
fn on_a_dark_floor_the_players_own_units_are_still_hovered() {
    let c = ctx();
    let mut s = BattleScreen::new(dark_quick(&c));
    s.cursor.jump(p(3, 5));
    assert_eq!(s.hovered().map(|u| u.id), Some(UnitId(1)));
}

#[test]
fn eyes_and_glow_lie_the_hints_way_and_eyes_never_side_by_side() {
    let c = ctx();
    let state = dark_quick(&c);
    let sight = player_sight(&state, None);
    let party: Vec<Pos> = state
        .units()
        .iter()
        .filter(|u| u.faction == Faction::Player)
        .map(|u| u.pos)
        .collect();
    let centre = trpg_core::battle::centre(&party).unwrap();
    let way = |t: Pos| Compass::of(t.x - centre.x, t.y - centre.y);
    for dir in Compass::ALL {
        for nearness in [Nearness::Close, Nearness::Near, Nearness::Far] {
            let hint = [Hint {
                dir,
                amount: Amount::Many,
                nearness,
            }];
            let shown = eyes(&state, &sight, &hint);
            for (i, &e) in shown.iter().enumerate() {
                assert_eq!(way(e), dir, "{e:?}");
                let away = party.iter().map(|&u| Pos::manhattan(u, e)).min();
                assert!(away.is_some_and(|d| d <= trpg_core::HINT_REACH), "{e:?}");
                for &other in &shown[i + 1..] {
                    assert!(Pos::manhattan(e, other) > 1, "{e:?} {other:?}");
                }
            }
            for &t in glow(&state, &sight, &hint).iter().flatten() {
                assert_eq!(way(t), dir, "{t:?}");
                // On the light's edge: lit, with a dark tile beside it.
                let tiles = &state.map().tiles;
                assert!(sight.contains(t), "{t:?}");
                assert!(tiles.neighbors4(t).any(|n| !sight.contains(n)), "{t:?}");
            }
        }
    }
}

#[test]
fn an_enemy_acting_in_the_dark_isnt_shown_one_in_sight_is() {
    let c = ctx();
    let (mut map, mut units) = quick_units(&c);
    map.dark = true;
    // The brigand at (7, 4) out of sight; another brought next to the
    // lord, in sight.
    let near = units.iter().position(|u| u.pos == p(8, 2)).unwrap();
    units[near].pos = p(4, 5);
    let mut s = BattleScreen::new(battle(&c, map, units));
    s.send(&trpg_core::Command::EndPhase);
    let hidden = s
        .state()
        .units()
        .iter()
        .find(|u| u.pos == p(7, 4))
        .unwrap()
        .id;
    let wait =
        |unit: UnitId, at: Pos| trpg_core::Command::act(unit, at, trpg_core::UnitAction::Wait);
    s.apply_ai(&wait(hidden, p(7, 4)));
    assert!(!matches!(s.mode, Mode::AiAction(_)), "{:?}", s.mode);
    let seen = s
        .state()
        .units()
        .iter()
        .find(|u| u.pos == p(4, 5))
        .unwrap()
        .id;
    s.apply_ai(&wait(seen, p(4, 5)));
    assert!(matches!(s.mode, Mode::AiAction(_)), "{:?}", s.mode);
}

#[test]
fn the_eyes_go_where_the_turns_hash_puts_them() {
    // Pinned: the dark Quick Battle's hints (a few enemies far to the
    // north-east, a few near to the east) put five pairs here on turn 1.
    let c = ctx();
    let state = dark_quick(&c);
    let sight = player_sight(&state, None);
    let hints = state.hints(Faction::Player);
    assert_eq!(
        eyes(&state, &sight, &hints),
        [p(6, 0), p(9, 1), p(8, 0), p(8, 5), p(10, 6)]
    );
}
