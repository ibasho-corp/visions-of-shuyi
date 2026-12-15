//! What the player's units left to act could still do this turn, for the
//! lessons (ticket 0464, `docs/design/tutorial.md`, *The lessons*): a lesson
//! that asks for something none of them can do doesn't open, or is put
//! away. Every answer is the core's reach and the menus' own checks, never
//! the screen's cells.

use trpg_content::DoneWhen;
use trpg_core::{BattleState, CastTarget, Faction, Phase, TerrainId, Unit};

use super::art_list::{art_lines, can_attack_with_art, can_use_art};
use super::attack::aimed_options;
use super::magic::{knows_spells, spell_choices};
use super::mode::Selection;

/// What the units left to act could do, each worked out the first time a
/// lesson asks and kept until the battle changes (the screen starts a new
/// one after every command and rewind).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Doable {
    /// Some unit is left to act.
    unit: Option<bool>,
    /// Some unit left could reach an enemy.
    attack: Option<bool>,
    /// Some unit left has an art it could use from a tile it can reach.
    art: Option<bool>,
    /// Some unit left has an art or active it could attack with from a
    /// tile it can reach.
    art_attack: Option<bool>,
    /// Some unit left could aim a spell at a tile from a tile it can reach.
    tile_spell: Option<bool>,
    /// Some unit left could attack an enemy with more than one weapon or
    /// spell from one tile, so the forecast swaps them.
    swap: Option<bool>,
}

impl Doable {
    /// Whether some unit left to act in `state` could do `done` this turn.
    /// What takes no unit ([`DoneWhen::needs_unit`]) can always be done.
    pub fn can(&mut self, state: &BattleState, done: DoneWhen) -> bool {
        match done {
            DoneWhen::ForecastOpened | DoneWhen::Attacked | DoneWhen::ForecastClosed => *self
                .attack
                .get_or_insert_with(|| any_left(state, reaches_enemy)),
            DoneWhen::ArtsOpened => *self.art.get_or_insert_with(|| any_left(state, has_art)),
            DoneWhen::ArtAttacked => *self
                .art_attack
                .get_or_insert_with(|| any_left(state, attacks_with_art)),
            DoneWhen::TileAimed => *self
                .tile_spell
                .get_or_insert_with(|| any_left(state, aims_tile)),
            DoneWhen::WeaponSwapped => *self.swap.get_or_insert_with(|| any_left(state, swaps)),
            d if d.needs_unit() => *self
                .unit
                .get_or_insert_with(|| any_left(state, |_, _| true)),
            _ => true,
        }
    }
}

/// Whether some unit of the player's left to act in the player's phase,
/// selected where it stands, passes `test`.
fn any_left(state: &BattleState, test: fn(&BattleState, &Selection) -> bool) -> bool {
    state.phase() == Phase::Player
        && state
            .units()
            .iter()
            .filter(|u| u.faction == Faction::Player && !u.acted)
            .filter_map(|u| Selection::new(state, u.id))
            .any(|sel| test(state, &sel))
}

/// Whether `sel` could reach a unit not the player's: on a tile it can move
/// through or attack after moving (what the danger zone and the threat
/// arrows use, and the Attacking lesson's trigger).
pub fn reaches_enemy(state: &BattleState, sel: &Selection) -> bool {
    let reached = |u: &Unit| {
        u.faction != Faction::Player && (sel.moves.contains(u.pos) || sel.attack.contains(u.pos))
    };
    state.units().iter().any(reached)
}

/// Whether `sel` could step into terrain `water`: a tile of it in its
/// move range, which a unit that can't enter it never has (the Wading
/// tip's trigger, ticket 0483).
pub fn wades_in_reach(state: &BattleState, sel: &Selection, water: TerrainId) -> bool {
    let tiles = &state.map().tiles;
    sel.moves.iter().any(|p| tiles.get(p) == Some(&water))
}

/// Whether `sel` has an art its menu would let it use from some tile it
/// can stop on.
fn has_art(state: &BattleState, sel: &Selection) -> bool {
    reaches_enemy(state, sel)
        && sel
            .reach
            .stoppable()
            .iter()
            .any(|dest| can_use_art(&art_lines(state, sel.unit, dest)))
}

/// Whether `sel` has an art or an active it could attack with from some
/// tile it can stop on: [`has_art`] but for an art used as an action of
/// its own (Overwatch), which is no attack (ticket 0490).
fn attacks_with_art(state: &BattleState, sel: &Selection) -> bool {
    reaches_enemy(state, sel)
        && sel
            .reach
            .stoppable()
            .iter()
            .any(|dest| can_attack_with_art(state, &art_lines(state, sel.unit, dest)))
}

/// Whether `sel` could attack an enemy with more than one weapon or spell
/// from some tile it can stop on: the forecast lets it swap them (1304).
fn swaps(state: &BattleState, sel: &Selection) -> bool {
    reaches_enemy(state, sel)
        && sel.reach.stoppable().iter().any(|dest| {
            state
                .units()
                .iter()
                .any(|u| aimed_options(state, sel.unit, dest, u.id).len() > 1)
        })
}

/// Whether `sel` has a spell it could aim at a tile from some tile it can
/// stop on.
fn aims_tile(state: &BattleState, sel: &Selection) -> bool {
    let on_tile = |t: &CastTarget| matches!(t, CastTarget::Tile(_));
    knows_spells(state, sel.unit)
        && sel.reach.stoppable().iter().any(|dest| {
            spell_choices(state, sel.unit, dest)
                .iter()
                .any(|c| c.targets.iter().any(on_tile))
        })
}

#[cfg(test)]
mod tests {
    use trpg_content::Action;
    use trpg_core::{Command, Pos, UnitId};

    use super::*;

    /// The Quick Battle (a test battle) at its start: the lord, the knight
    /// and the archer each reach an enemy and have an art for it; the mage
    /// reaches one too, has no art, and has a spell to aim at a tile.
    fn quick() -> BattleState {
        let c = crate::screen::tests::ctx();
        super::super::quick_battle(&c.game.content).unwrap_or_else(|e| panic!("{e}"))
    }

    /// The id of the player's unit on `at`.
    fn on(state: &BattleState, at: Pos) -> UnitId {
        let u = state.units().iter().find(|u| u.pos == at);
        u.unwrap_or_else(|| panic!("nobody on {at:?}")).id
    }

    /// Makes the unit on `at` wait where it stands.
    fn wait(state: &mut BattleState, at: Pos) {
        let unit = on(state, at);
        let cmd = Command::act(unit, at, trpg_core::UnitAction::Wait);
        state.apply(&cmd).unwrap_or_else(|e| panic!("{e:?}"));
    }

    /// The units with an art in reach.
    const WITH_ARTS: [Pos; 3] = [Pos::new(3, 5), Pos::new(4, 6), Pos::new(2, 4)];
    const MAGE: Pos = Pos::new(3, 6);

    fn can(state: &BattleState, done: DoneWhen) -> bool {
        Doable::default().can(state, done)
    }

    /// Turn 1: every unit reaches an enemy, three have an art for it and
    /// the mage a spell for a tile. Each goes when its units have acted;
    /// with nobody left, nothing that takes a unit can be done, and what
    /// takes none always can.
    #[test]
    fn turn_1_can_do_what_its_units_left_can() {
        let mut s = quick();
        for done in [
            DoneWhen::UnitSelected,
            DoneWhen::ForecastOpened,
            DoneWhen::Attacked,
            DoneWhen::ArtsOpened,
            DoneWhen::ArtAttacked,
            DoneWhen::TileAimed,
        ] {
            assert!(can(&s, done), "{done:?}");
        }
        for at in WITH_ARTS {
            wait(&mut s, at);
        }
        assert!(can(&s, DoneWhen::Attacked));
        assert!(can(&s, DoneWhen::ForecastOpened));
        assert!(!can(&s, DoneWhen::ArtsOpened));
        assert!(!can(&s, DoneWhen::ArtAttacked));
        assert!(can(&s, DoneWhen::TileAimed));
        assert!(can(&s, DoneWhen::ThreatPointed));
        assert!(can(&s, DoneWhen::UnitMoved));
        wait(&mut s, MAGE);
        assert!(!can(&s, DoneWhen::TileAimed));
        assert!(!can(&s, DoneWhen::Attacked));
        assert_eq!(s.phase(), Phase::Player);
        for done in [
            DoneWhen::UnitSelected,
            DoneWhen::UnitMoved,
            DoneWhen::ActionMenuOpened,
            DoneWhen::SafePointed,
        ] {
            assert!(!can(&s, done), "{done:?}");
        }
        for done in [
            DoneWhen::Pressed(Action::CursorUp),
            DoneWhen::CursorMoved,
            DoneWhen::RewindOpened,
            DoneWhen::TurnEnded,
            DoneWhen::OptionsOpened,
        ] {
            assert!(can(&s, done), "{done:?}");
        }
    }

    /// An answer is kept: the screen starts a new `Doable` when the battle
    /// changes.
    #[test]
    fn an_answer_is_kept_until_a_new_one_is_started() {
        let mut s = quick();
        let mut d = Doable::default();
        assert!(d.can(&s, DoneWhen::ArtsOpened));
        for at in WITH_ARTS {
            wait(&mut s, at);
        }
        assert!(d.can(&s, DoneWhen::ArtsOpened));
        assert!(!Doable::default().can(&s, DoneWhen::ArtsOpened));
    }

    /// Reaching an enemy isn't having an art for it: the mage, the only one
    /// left to act, could attack but has no art.
    #[test]
    fn a_unit_in_reach_without_an_art_cant_open_arts() {
        let mut s = quick();
        for at in WITH_ARTS {
            wait(&mut s, at);
        }
        assert!(can(&s, DoneWhen::Attacked));
        assert!(!can(&s, DoneWhen::ArtsOpened));
        assert!(!can(&s, DoneWhen::ArtAttacked));
    }

    /// Ticket 1304: the lord alone with his two swords could swap them in
    /// a forecast; with one sword, nobody could.
    #[test]
    fn swapping_takes_a_unit_with_two_weapons_for_an_enemy() {
        let c = crate::screen::tests::ctx();
        let quick = quick();
        let alone = |swords: usize| {
            let mut units: Vec<Unit> = quick
                .units()
                .iter()
                .enumerate()
                .filter(|(i, u)| *i == 0 || u.faction != Faction::Player)
                .map(|(_, u)| u.clone())
                .collect();
            if swords == 1 {
                units[0].loadout.weapons[1] = None;
            }
            let rout = trpg_core::Objective::Rout { turn_limit: None };
            super::super::testing::battle_with(&c, quick.map().clone(), units, rout)
        };
        let two = alone(2);
        assert!(can(&two, DoneWhen::Attacked));
        assert!(can(&two, DoneWhen::WeaponSwapped));
        let one = alone(1);
        assert!(can(&one, DoneWhen::Attacked));
        assert!(!can(&one, DoneWhen::WeaponSwapped));
    }
}
