//! Classes and the per-tier progression tables (`docs/design/progression.md`).
//! Skills and spells are referenced by id only; their effects are in
//! [`crate::skill`] and [`crate::spell`].

use crate::prelude::*;

use alloc::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::skill::SkillId;
use crate::spell::SpellId;
use crate::stats::{Growths, StatValue, Stats};
use crate::terrain::MovementTypeId;
use crate::weapon::{WeaponKind, WeaponRank};

/// String id of a class, e.g. `"swordsman"`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ClassId(pub String);

/// A class tier: a plain number from 1. Nothing assumes 3 is the top.
pub type Tier = u8;

/// A class level (1 to the class level cap).
pub type ClassLevel = u8;

/// Class points.
pub type ClassPoints = u32;

/// A unit tag, used by weapon effectiveness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum UnitTag {
    /// Land cavalry (spears are effective).
    Mounted,
    /// Fliers (bows are effective). Not `Mounted`.
    Flying,
    /// Armoured units.
    Armored,
}

/// The set of tags a class gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub struct UnitTags {
    /// Has [`UnitTag::Mounted`].
    pub mounted: bool,
    /// Has [`UnitTag::Flying`].
    pub flying: bool,
    /// Has [`UnitTag::Armored`].
    pub armored: bool,
}

impl UnitTags {
    /// Tags from a list (duplicates are harmless).
    pub fn from_tags(tags: &[UnitTag]) -> Self {
        Self {
            mounted: tags.contains(&UnitTag::Mounted),
            flying: tags.contains(&UnitTag::Flying),
            armored: tags.contains(&UnitTag::Armored),
        }
    }

    /// Whether `tag` is in the set.
    pub fn has(self, tag: UnitTag) -> bool {
        match tag {
            UnitTag::Mounted => self.mounted,
            UnitTag::Flying => self.flying,
            UnitTag::Armored => self.armored,
        }
    }
}

/// An armour weight, lightest first (`weapons-and-items.md`, *Armour*,
/// ticket 0073). A class wears its max weight and every lighter one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ArmourWeight {
    /// Cloth armour (robes).
    Cloth,
    /// Leather armour.
    Leather,
    /// Chain armour.
    Chain,
    /// Plate armour.
    Plate,
}

/// A weapon kind a class can use, with the rank a unit is raised to on
/// entering the class and the highest rank it can reach in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WeaponProficiency {
    /// The weapon kind.
    pub kind: WeaponKind,
    /// Rank given on entering the class (never lowers a rank).
    pub start: WeaponRank,
    /// Highest rank reachable while in the class.
    pub max: WeaponRank,
}

/// One class.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassDef {
    /// String id.
    pub id: ClassId,
    /// Display name.
    pub name: String,
    /// Tier, from 1.
    pub tier: Tier,
    /// How terrain costs are looked up.
    pub movement_type: MovementTypeId,
    /// How terrain costs are looked up for a unit of this class that got
    /// off its horse (`terrain.md`, *Getting off and back on a horse*):
    /// `Some` only for a class whose movement type is `mounted`, the only
    /// classes that may get off; `armored` for one tagged `Armored`, else
    /// `foot`. Worked out by `content` from the names.
    pub on_foot: Option<MovementTypeId>,
    /// Mov of a unit in this class.
    pub move_points: StatValue,
    /// Stats of a level-1 generic unit; also used for the promotion bonus.
    /// `base.mov == move_points`.
    pub base: Stats,
    /// Growth rates in percent.
    pub growths: Growths,
    /// Weapon kinds this class can use.
    pub weapons: Vec<WeaponProficiency>,
    /// The heaviest armour weight this class wears; `None` wears no armour.
    pub max_armour: Option<ArmourWeight>,
    /// Tags for weapon effectiveness.
    pub tags: UnitTags,
    /// Classes one tier up this class promotes to.
    pub promotes_to: Vec<ClassId>,
    /// Usable from unlock; permanent on mastery.
    pub active: Option<SkillId>,
    /// Learned on mastery.
    pub passives: Vec<SkillId>,
    /// Only enemies use this class.
    pub enemy_only: bool,
    /// Only the lord can be in this class.
    pub lord_only: bool,
    /// Weapons a unit can carry in this class (3, or 0 for tier-3+ magic).
    pub weapon_slots: u8,
    /// Spells learned at a class level.
    pub spells: Vec<(ClassLevel, SpellId)>,
}

impl ClassDef {
    /// The proficiency for `kind`, if this class can use it.
    pub fn weapon(&self, kind: WeaponKind) -> Option<&WeaponProficiency> {
        self.weapons.iter().find(|w| w.kind == kind)
    }

    /// Whether this class wears armour of `weight`: its max weight and every
    /// lighter one; nothing when it has no max.
    pub fn can_wear(&self, weight: ArmourWeight) -> bool {
        self.max_armour.is_some_and(|max| weight <= max)
    }
}

/// Every class plus the progression tables that go with the class tree.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClassTable {
    /// Classes by id.
    pub classes: BTreeMap<ClassId, ClassDef>,
    /// Minimum stat gains per level up; index = tier − 1.
    pub min_gains: Vec<u8>,
    /// Class points per class level; index = tier − 1.
    pub cp_per_class_level: Vec<ClassPoints>,
    /// Highest class level (mastery).
    pub class_level_cap: ClassLevel,
    /// Highest character level.
    pub level_cap: u32,
    /// The EXP pace (`progression.md`, *Pace*): `(from_level, percent)`,
    /// levels rising from 1. A unit gets `percent`% of every unit EXP award
    /// from `from_level` up to the next entry ([`Self::exp_percent`]).
    pub exp_pace: Vec<(u32, u32)>,
    /// Absolute limits no stat may exceed.
    pub hard_ceilings: Stats,
}

impl ClassTable {
    /// The class with id `id`.
    pub fn get(&self, id: &ClassId) -> Option<&ClassDef> {
        self.classes.get(id)
    }

    /// Minimum stat gains per level up for classes of `tier`.
    pub fn min_gains(&self, tier: Tier) -> Option<u8> {
        tier_entry(&self.min_gains, tier)
    }

    /// The percent of every unit EXP award a unit of character `level`
    /// gets: the last [`exp_pace`](Self::exp_pace) entry at or below
    /// `level`; 100 when there is none.
    pub fn exp_percent(&self, level: u32) -> u32 {
        self.exp_pace
            .iter()
            .take_while(|&&(from, _)| from <= level)
            .last()
            .map_or(100, |&(_, percent)| percent)
    }

    /// Class points per class level for classes of `tier`.
    pub fn cp_per_class_level(&self, tier: Tier) -> Option<ClassPoints> {
        tier_entry(&self.cp_per_class_level, tier)
    }
}

fn tier_entry<T: Copy>(table: &[T], tier: Tier) -> Option<T> {
    let index = usize::from(tier).checked_sub(1)?;
    table.get(index).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing;

    #[test]
    fn tags_from_list() {
        let t = UnitTags::from_tags(&[UnitTag::Armored, UnitTag::Mounted]);
        assert!(t.has(UnitTag::Mounted));
        assert!(t.has(UnitTag::Armored));
        assert!(!t.has(UnitTag::Flying));
        let f = UnitTags::from_tags(&[UnitTag::Flying]);
        assert_eq!(
            f,
            UnitTags {
                mounted: false,
                flying: true,
                armored: false
            }
        );
        assert!(f.has(UnitTag::Flying));
        assert!(!f.has(UnitTag::Mounted));
        assert!(!f.has(UnitTag::Armored));
    }

    #[test]
    fn tier_tables_are_one_based() {
        let t = ClassTable {
            min_gains: vec![2, 2, 3],
            cp_per_class_level: vec![10, 17, 25],
            ..ClassTable::default()
        };
        assert_eq!(t.min_gains(0), None);
        assert_eq!(t.min_gains(1), Some(2));
        assert_eq!(t.min_gains(3), Some(3));
        assert_eq!(t.min_gains(4), None);
        assert_eq!(t.cp_per_class_level(0), None);
        assert_eq!(t.cp_per_class_level(2), Some(17));
        assert_eq!(t.cp_per_class_level(4), None);
    }

    #[test]
    fn weapon_lookup() {
        let prof = |kind| WeaponProficiency {
            kind,
            start: WeaponRank::E,
            max: WeaponRank::C,
        };
        let class = ClassDef {
            name: "Rider".into(),
            movement_type: MovementTypeId(1),
            move_points: 7,
            weapons: vec![prof(WeaponKind::Sword), prof(WeaponKind::Spear)],
            ..testing::class("rider")
        };
        assert_eq!(
            class.weapon(WeaponKind::Spear).map(|w| w.kind),
            Some(WeaponKind::Spear)
        );
        assert_eq!(class.weapon(WeaponKind::Axe), None);
    }

    #[test]
    fn can_wear_its_max_and_every_lighter_weight() {
        use ArmourWeight::{Chain, Cloth, Leather, Plate};
        let wears = |max_armour| {
            let class = ClassDef {
                name: "C".into(),
                movement_type: MovementTypeId(1),
                move_points: 5,
                max_armour,
                ..testing::class("c")
            };
            [Cloth, Leather, Chain, Plate].map(|w| class.can_wear(w))
        };
        assert_eq!(wears(Some(Plate)), [true; 4]);
        assert_eq!(wears(Some(Leather)), [true, true, false, false]);
        assert_eq!(wears(None), [false; 4]);
    }
}
