//! The battle map: a named grid of terrain, plus shops and chests on some
//! tiles, the tiles a downed unit blocks, the element states on tiles and
//! the powder kegs. Units live elsewhere (0302).

use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::element::TileStates;
use crate::geom::{Grid, Pos};
use crate::shop::{Loot, Shop};
use crate::terrain::TerrainId;

/// Something on a map tile that a unit standing there can use.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TileFeature {
    /// A shop (the `Shop` action).
    Shop(Shop),
    /// A chest (the `Open` action); whether it was opened is battle state.
    Chest(Loot),
}

/// A powder keg on a tile (`magic.md`, *Powder kegs*; the rules are
/// [`crate::battle`]'s, *Powder kegs*). It blocks its tile as a downed
/// unit does.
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

/// A battle map: its name, the terrain of every tile and its features.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BattleMap {
    /// Human-readable map name, e.g. `"Test Field"`.
    pub name: String,
    /// The terrain of each tile, indexing a [`crate::TerrainTable`].
    pub tiles: Grid<TerrainId>,
    /// Shops and chests, by tile.
    #[serde(default)]
    pub features: BTreeMap<Pos, TileFeature>,
    /// Tiles no unit may enter or stop on, as if impassable for every
    /// movement type: where a downed unit lies
    /// ([`Defeat::GoesDown`](crate::Defeat::GoesDown)). Battle state, set
    /// by the battle; a map file has none. Left out of a save while empty.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub blocked: BTreeSet<Pos>,
    /// The element states stored on tiles ([`crate::element`]): battle
    /// state, but a battle file may start some. Left out of a save while
    /// empty.
    #[serde(default, skip_serializing_if = "TileStates::is_empty")]
    pub states: TileStates,
    /// Whether the map is dark (a delve's floor, ticket 1278): each unit
    /// sees only the tiles near it ([`crate::battle`]'s sight). Left out
    /// of a save while lit.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub dark: bool,
    /// The powder kegs still on the map, in the battle file's order: battle
    /// state, but a battle file places them. Left out of a save while
    /// empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kegs: Vec<Keg>,
}

impl BattleMap {
    /// A map with no features.
    pub fn new(name: impl Into<String>, tiles: Grid<TerrainId>) -> Self {
        Self {
            name: name.into(),
            tiles,
            features: BTreeMap::new(),
            blocked: BTreeSet::new(),
            states: TileStates::default(),
            dark: false,
            kegs: Vec::new(),
        }
    }

    /// Whether no unit may enter or stop on `pos`: a downed unit
    /// ([`Self::blocked`]) or a keg lies there.
    pub fn blocks(&self, pos: Pos) -> bool {
        self.blocked.contains(&pos) || self.keg_at(pos).is_some()
    }

    /// The keg on `pos`, if any.
    pub fn keg_at(&self, pos: Pos) -> Option<&Keg> {
        self.kegs.iter().find(|k| k.pos == pos)
    }

    /// The shop at `pos`, if any.
    pub fn shop(&self, pos: Pos) -> Option<&Shop> {
        match self.features.get(&pos)? {
            TileFeature::Shop(s) => Some(s),
            TileFeature::Chest(_) => None,
        }
    }

    /// The chest at `pos` (opened or not), if any.
    pub fn chest(&self, pos: Pos) -> Option<&Loot> {
        match self.features.get(&pos)? {
            TileFeature::Chest(l) => Some(l),
            TileFeature::Shop(_) => None,
        }
    }
}
