//! Powder kegs (`docs/design/magic.md`, *Powder kegs*): the keg a battle
//! file places on a map ([`BattleMap::kegs`](crate::map::BattleMap::kegs))
//! and the numbers all kegs share. The battle carries out their rules
//! (`battle/kegs.rs`).

use serde::{Deserialize, Serialize};

use crate::geom::Pos;
use crate::stats::StatValue;

/// A powder keg on a tile. It blocks its tile as a downed unit does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Keg {
    /// Which keg: its place in the battle file's list, for good.
    pub id: u8,
    /// Its tile.
    pub pos: Pos,
    /// The enemy actions its lit fuse still burns for; `None`: unlit.
    /// `Some(0)` goes off now.
    pub fuse: Option<u8>,
}

/// Powder kegs' numbers (each *tunable*). The default is the design's
/// starting values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KegRules {
    /// How far the blast reaches each way from the keg.
    pub reach: u32,
    /// Damage to each unit in the blast.
    pub damage: StatValue,
    /// The enemy actions a lit fuse burns for.
    pub fuse: u8,
}

impl Default for KegRules {
    fn default() -> Self {
        Self {
            reach: 2,
            damage: 10,
            fuse: 3,
        }
    }
}
