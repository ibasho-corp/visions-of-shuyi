//! What the unit info screen shows (ticket 0405, ADR-0054): everything
//! about one unit, in the player's language. Built by
//! [`info::view`](super::super::info::view). The lists are whole: the skin
//! shows as many as it has room for.

use crate::prelude::*;
use crate::tips::view::FaceView;
use trpg_core::{Element, Faction, StatValue};

/// The line of a unit's innate element (1441): what the line calls it
/// (`Element`) and the element's name (`Fire`), and the element, whose mark
/// goes after them (1537).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementLineView {
    /// Which element: the skin's mark.
    pub element: Element,
    /// What the line calls it: `Element`.
    pub label: String,
    /// Its name: `Fire`.
    pub name: String,
}

/// A weapon kind on the info screen (ticket 0489): `Spear  D  ×2 vs
/// Mounted`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoRankView {
    /// The kind's name.
    pub kind: String,
    /// The unit's rank in it.
    pub rank: String,
    /// What the kind's trait does; `None` for none.
    pub trait_: Option<String>,
}

/// The unit info screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoView {
    /// What stands in the portrait's place when there is no [`face`]
    /// (a generic unit, or a character without a portrait).
    ///
    /// [`face`]: Self::face
    pub portrait: String,
    /// The unit's portrait and expression, if it is a named character
    /// with one (ticket 1295).
    pub face: Option<FaceView>,
    /// The unit's name.
    pub name: String,
    /// Its faction.
    pub faction: Faction,
    /// Its class and level (`Lord  Lv 1`).
    pub class_level: String,
    /// What EXP is called.
    pub exp_name: String,
    /// Its EXP towards its next level; `None` at the level cap.
    pub exp: Option<u32>,
    /// The name of the HP stat.
    pub hp_name: String,
    /// Its HP now.
    pub hp: StatValue,
    /// Its max HP.
    pub max: StatValue,
    /// The heading over the stats.
    pub stats_title: String,
    /// Its stats but HP (shown on the HP line), as its timed effects make
    /// them.
    pub stats: Vec<InfoStatView>,
    /// The heading over the timed effects.
    pub effects_title: String,
    /// Its timed effects.
    pub effects: Vec<InfoEffectView>,
    /// The heading over the skills.
    pub skills_title: String,
    /// The skills it can use.
    pub skills: Vec<InfoSkillView>,
    /// What Mov is called.
    pub mov_name: String,
    /// Its movement points.
    pub mov: StatValue,
    /// Its class's movement type, if known.
    pub movement: Option<String>,
    /// Its class's tags that are on, by name.
    pub tags: Vec<String>,
    /// The heading over the weapon ranks.
    pub ranks_title: String,
    /// Each weapon kind it can wield, its rank and its trait.
    pub ranks: Vec<InfoRankView>,
    /// Its innate element, if it has one (1441).
    pub element: Option<ElementLineView>,
    /// The heading over the affinities.
    pub affinities_title: String,
    /// What its class makes of each element (`Fire`, `Weak`); empty if
    /// nothing.
    pub affinities: Vec<(String, String)>,
    /// The heading over the supports.
    pub supports_title: String,
    /// Each partner it has a support rank with, and the rank (`Mira`,
    /// `B`), in the support table's order; empty if none (1003).
    pub supports: Vec<(String, String)>,
    /// The heading over the weapons.
    pub weapons_title: String,
    /// The mark on what is equipped (`E`).
    pub equipped_mark: String,
    /// Its weapon slots, an empty one `None`.
    pub weapons: Vec<Option<InfoWeaponView>>,
    /// Its armour.
    pub armour: GearView,
    /// Its accessory.
    pub accessory: GearView,
    /// The heading over the spells.
    pub spells_title: String,
    /// The spells it has learned.
    pub spells: Vec<InfoSpellView>,
    /// The page shown, on a skin that shows the screen a page at a time
    /// (the Playdate's, ticket 1039; [`info::turn_page`]). Always 0 on
    /// the PC.
    ///
    /// [`info::turn_page`]: super::super::info::turn_page
    pub page: u8,
}

/// A stat on the info screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoStatView {
    /// Its short name (`Str`).
    pub name: String,
    /// Its value, with the timed effects.
    pub value: StatValue,
    /// Whether a timed effect changes it.
    pub changed: bool,
}

/// A timed effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoEffectView {
    /// What gave it.
    pub name: String,
    /// What it changes.
    pub mods: String,
    /// Until when it lasts.
    pub until: String,
}

/// A skill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoSkillView {
    /// Its mark: active (`A`) or passive (`P`).
    pub mark: String,
    /// Its name.
    pub name: String,
    /// An active's cost; `None` for a passive.
    pub cost: Option<String>,
    /// What it does.
    pub effect: String,
}

/// A weapon in a slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoWeaponView {
    /// Its name.
    pub name: String,
    /// Whether it is equipped.
    pub equipped: bool,
    /// What a broken one is called, if it is broken.
    pub broken: Option<String>,
    /// Its durability left.
    pub left: u32,
    /// Its durability when new.
    pub max: u32,
    /// Its might, hit, crit, range and weight.
    pub numbers: String,
}

/// A piece of gear and its heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GearView {
    /// The heading.
    pub title: String,
    /// Its name and bonus; `None` if there is none.
    pub item: Option<(String, String)>,
}

/// A learned spell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoSpellView {
    /// Its name.
    pub name: String,
    /// Whether it is equipped.
    pub equipped: bool,
    /// Its uses left this battle.
    pub left: u8,
    /// Its uses per battle.
    pub uses: u8,
}
