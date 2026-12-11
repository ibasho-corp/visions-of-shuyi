//! A persona's memo (ticket 0537): the walks to the objective's goals (the
//! engine's [`GoalDistance`], each with its flow field for every movement
//! type asked) and the enemies' threat areas its order and scoring work
//! out, kept and
//! handed back when they are asked for again. A persona scores tens of
//! thousands of copies a try, and most ask what one asked before: every
//! copy of a decision has the same goals, and the copies of one partial
//! turn (one per sample) stand their units on the same tiles.
//!
//! Each is a pure function of what it is keyed by, compared whole, so a
//! hit is what working it out again would give: the scores, and so every
//! choice, stay the same (the property tests compare them). A memo is for
//! one battle (its terrain and class tables) and one bot; it drops what it
//! keeps when it holds [`KEPT`] of a kind, so its memory stays flat over a
//! long try.

use std::cell::RefCell;
use std::rc::Rc;

use shuyi_core::GoalDistance;
use shuyi_core::prelude::Grid;
use trpg_core::{
    BattleMap, BattleState, Faction, MovementTypeId, Pos, TileSet, Unit, UnitId, threat_tiles,
};

/// How many walks, and how many arrangements of the units, a memo keeps
/// before it drops them all.
const KEPT: usize = 64;

/// The walks and threat areas of one battle, as one bot asks them.
#[derive(Debug, Default)]
pub struct Memo {
    walks: RefCell<Vec<Walk>>,
    boards: RefCell<Vec<Board>>,
}

/// The walk to `goals` over `tiles`.
#[derive(Debug)]
struct Walk {
    goals: Vec<Pos>,
    tiles: Grid<trpg_core::TerrainId>,
    distance: Rc<RefCell<GoalDistance<MovementTypeId>>>,
}

/// One arrangement of the units on one map, with the threat areas worked
/// out on it.
#[derive(Debug)]
struct Board {
    map: BattleMap,
    pieces: Vec<Piece>,
    /// Each enemy as it was, and its threat area (`None`: none listed).
    areas: Vec<(Unit, Option<Rc<TileSet>>)>,
}

/// What [`trpg_core::reachable`] reads of a unit other than the one
/// moving: where it stands, its side, and whether it holds a stance that
/// stops enemies.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Piece {
    id: UnitId,
    pos: Pos,
    faction: Faction,
    stops: bool,
}

impl Piece {
    fn of(unit: &Unit) -> Piece {
        Piece {
            id: unit.id,
            pos: unit.pos,
            faction: unit.faction,
            stops: unit.effects.iter().any(|e| e.mods.stops_enemies),
        }
    }
}

impl Memo {
    /// The walk to `goals` over `state`'s map: how far, walking, each
    /// tile is from the nearest of them (stepping onto a goal's tile is
    /// free), as the enemy AI walks, its field for a movement type worked
    /// out the first time it is asked.
    pub fn goals(
        &self,
        state: &BattleState,
        goals: Vec<Pos>,
    ) -> Rc<RefCell<GoalDistance<MovementTypeId>>> {
        let tiles = &state.map().tiles;
        let same = |w: &&Walk| w.goals == goals && w.tiles == *tiles;
        if let Some(found) = self.walks.borrow().iter().find(same) {
            return Rc::clone(&found.distance);
        }
        let distance = GoalDistance::new(tiles.width(), tiles.height(), goals.clone());
        let distance = Rc::new(RefCell::new(distance));
        let mut walks = self.walks.borrow_mut();
        if walks.len() >= KEPT {
            walks.clear();
        }
        walks.push(Walk {
            goals,
            tiles: tiles.clone(),
            distance: Rc::clone(&distance),
        });
        distance
    }

    /// Each unit hostile to the player in `state`, in unit order, with
    /// its threat area (`threat_tiles` with its threat ranges: what the
    /// danger zone counts for it, ticket 0450); one whose area can't be
    /// worked out is left out.
    pub fn threats(&self, state: &BattleState) -> Vec<(UnitId, Rc<TileSet>)> {
        let pieces: Vec<Piece> = state.units().iter().map(Piece::of).collect();
        let board = self.board(state.map(), &pieces);
        let enemies = state
            .units()
            .iter()
            .filter(|u| u.faction.is_hostile_to(Faction::Player));
        enemies
            .filter_map(|enemy| {
                let known = self.boards.borrow()[board]
                    .areas
                    .iter()
                    .find(|(u, _)| u == enemy)
                    .map(|(_, area)| area.clone());
                let area = known.unwrap_or_else(|| {
                    let area = work_out_threat(state, enemy).map(Rc::new);
                    let mut boards = self.boards.borrow_mut();
                    boards[board].areas.push((enemy.clone(), area.clone()));
                    area
                });
                Some((enemy.id, area?))
            })
            .collect()
    }

    /// The index of the board of `map` and `pieces`, added if new.
    fn board(&self, map: &BattleMap, pieces: &[Piece]) -> usize {
        let mut boards = self.boards.borrow_mut();
        // The latest first: copies of one partial turn come in a row.
        let found = boards
            .iter()
            .rposition(|b| b.pieces == pieces && b.map == *map);
        if let Some(found) = found {
            return found;
        }
        if boards.len() >= KEPT {
            boards.clear();
        }
        boards.push(Board {
            map: map.clone(),
            pieces: pieces.to_vec(),
            areas: Vec::new(),
        });
        boards.len() - 1
    }
}

/// An enemy's threat area in `state`, worked out ([`Memo::threats`]).
pub fn work_out_threat(state: &BattleState, enemy: &Unit) -> Option<TileSet> {
    threat_tiles(
        state.map(),
        state.terrain(),
        state.classes(),
        state.units(),
        enemy.id,
        &state.threat_ranges(enemy),
    )
    .ok()
}

#[cfg(test)]
mod tests;
