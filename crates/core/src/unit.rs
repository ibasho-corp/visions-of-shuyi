//! Units on the battle map, the named-character data they are made from, and
//! factions (`docs/design/progression.md`).

use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};
use core::fmt;

use serde::{Deserialize, Serialize};

use crate::ai::AiBehavior;
use crate::class::{ClassDef, ClassId, ClassLevel, ClassPoints, ClassTable};
use crate::element::Mark;
use crate::geom::Pos;
use crate::item::{ItemId, Loadout, LoadoutDef, LoadoutError};
use crate::magic::Element;
use crate::mount::Mount;
use crate::skill::{SkillId, SkillUses, TimedEffect};
use crate::spell::{SpellId, SpellState};
use crate::stats::{StatKind, StatValue, Stats};
use crate::weapon::{WeaponKind, WeaponRank};

/// A character level. Never resets; the cap is data and may become huge.
pub type Level = u32;

/// Which side a unit fights for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Faction {
    /// The player's army.
    Player,
    /// Enemies of the player and allies.
    Enemy,
    /// Friendly, AI-controlled (green) units.
    Ally,
    /// Hostile to nobody (but a [`Beast`](Faction::Beast), as every
    /// faction is).
    Neutral,
    /// A legendary beast (`beasts.md`, *A third army*): its own army, in
    /// its own Beast Phase, hostile to every other faction and they to it.
    Beast,
}

impl Faction {
    /// Whether units of `self` and `other` fight each other. Player and Ally
    /// are friends; Enemy is hostile to both; Neutral is hostile to nobody
    /// but a beast; a Beast is hostile to every faction but its own, and
    /// every other faction to it (ticket 0087: in a three-way lair fight
    /// the rival column and the beast fight each other).
    pub fn is_hostile_to(self, other: Faction) -> bool {
        use Faction::{Ally, Beast, Enemy, Player};
        self != other
            && (self == Beast
                || other == Beast
                || matches!(
                    (self, other),
                    (Enemy, Player | Ally) | (Player | Ally, Enemy)
                ))
    }

    /// Whether units of `self` and `other` are on the same side: the same
    /// faction, or Player and Ally. Heal spells target allies.
    pub fn is_allied_to(self, other: Faction) -> bool {
        use Faction::{Ally, Player};
        self == other || matches!((self, other), (Player, Ally) | (Ally, Player))
    }
}

/// What part a unit plays in its battle, besides its faction. Decides who
/// uses Combat Arts and active skills (`combat-arts.md`, *Enemies: bosses
/// only; combat green units too*).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Role {
    /// An ordinary unit.
    #[default]
    Regular,
    /// A boss: the only enemies that use arts and actives.
    Boss,
    /// A non-combat unit (a villager to protect, a wild beast): never uses
    /// arts or actives, even when green.
    Noncombatant,
}

/// What becomes of a unit whose HP reaches 0 (`turn-structure.md`, *Act 1's
/// battle rules*). Set by chapter data; only enemies are anything but
/// [`Falls`](Self::Falls) (content checks it).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Defeat {
    /// It falls: it leaves the map ([`Event::UnitFell`](crate::Event::UnitFell)).
    #[default]
    Falls,
    /// It retreats instead of falling (a boss who gets away): it leaves the
    /// map alive, as a fall does in the battle ([`Event::UnitFell`](crate::Event::UnitFell)),
    /// and counts as defeated.
    Retreats,
    /// It can't be killed: it goes down and stays on its tile, out of the
    /// fight but blocking it ([`Event::UnitDowned`](crate::Event::UnitDowned)),
    /// and counts as defeated.
    GoesDown,
}

impl Defeat {
    /// Whether this is [`Falls`](Self::Falls), the default a save leaves
    /// out.
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's skip_serializing_if passes a reference"
    )]
    fn is_falls(&self) -> bool {
        *self == Defeat::Falls
    }
}

/// Identifies a unit within a battle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct UnitId(pub u32);

/// String id of a named character, e.g. `"test_lord"`: the engine's
/// (ticket 1105), which dialogue speakers use too. Serialised as the bare
/// string, so battle files (0801) name characters as `"ana"` in their
/// triggers ([`Trigger`](crate::Trigger)).
pub use shuyi_core::CharacterId;

/// A unit's progress in one class it has unlocked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ClassRecord {
    /// Class level, from 1.
    pub class_level: ClassLevel,
    /// Class points earned in this class.
    pub class_points: ClassPoints,
}

impl ClassRecord {
    /// The record of a class just unlocked: class level 1, no CP.
    pub const UNLOCKED: ClassRecord = ClassRecord {
        class_level: 1,
        class_points: 0,
    };
}

/// A named character's data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharacterDef {
    /// String id.
    pub id: CharacterId,
    /// Display name.
    pub name: String,
    /// Starting class.
    pub class: ClassId,
    /// Starting character level.
    pub level: Level,
    /// Whether this is the lord (game over on death; lord-only classes).
    pub is_lord: bool,
    /// The personal +20% growth stat (never Mov).
    pub talent: StatKind,
    /// Starting stats (≤ the hard ceilings). Mov comes from the class.
    pub base: Stats,
    /// Starting weapon ranks.
    pub weapon_ranks: BTreeMap<WeaponKind, WeaponRank>,
    /// Personal spells learned at a character level (0–2).
    pub personal_spells: Vec<(Level, SpellId)>,
    /// Overrides the default [map label](default_map_label) (two letters).
    pub map_label: Option<String>,
    /// The character's innate element (`magic.md`, *Who carries which
    /// element*); the lead's is picked before each battle instead.
    pub element: Option<Element>,
    /// Starting loadout; apply it with [`Unit::with_loadout`].
    pub loadout: LoadoutDef,
}

/// A unit on the battle map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    /// Battle-unique id.
    pub id: UnitId,
    /// The named character, or `None` for a generic unit.
    pub character: Option<CharacterId>,
    /// Display name.
    pub name: String,
    /// Current class.
    pub class: ClassId,
    /// Character level (never resets).
    pub level: Level,
    /// EXP towards the next character level.
    pub exp: u32,
    /// Progress in every unlocked class.
    pub class_records: BTreeMap<ClassId, ClassRecord>,
    /// Current permanent stats. ≤ the hard ceilings.
    pub stats: Stats,
    /// Current HP, `0..=stats.hp`.
    pub hp: StatValue,
    /// Side.
    pub faction: Faction,
    /// Map position.
    pub pos: Pos,
    /// Whether the unit has acted this phase.
    pub acted: bool,
    /// Whether this is the lord.
    pub is_lord: bool,
    /// A boss, a non-combat unit or neither. Set by chapter data (0803).
    #[serde(default)]
    pub role: Role,
    /// How the AI plays it (Enemy and Other phases). Set by chapter data.
    #[serde(default)]
    pub ai: AiBehavior,
    /// What becomes of it at 0 HP. Set by chapter data. Left out of a save
    /// at [`Defeat::Falls`] (every roster unit), and a save without it
    /// loads as `Falls`, so older saves still load and read back the same
    /// (ADR-0039: a deliberate `#[serde(default)]`, as for the campaign's
    /// tutorial level).
    #[serde(default, skip_serializing_if = "Defeat::is_falls")]
    pub defeat: Defeat,
    /// Weapon rank per kind (kept for kinds the current class can't use).
    pub weapon_ranks: BTreeMap<WeaponKind, WeaponRank>,
    /// The two letters drawn for the unit on the map (ADR-0018).
    pub map_label: String,
    /// Total weapon EXP per kind (see [`crate::item`]).
    pub weapon_exp: BTreeMap<WeaponKind, u32>,
    /// Weapons, armour and accessory. The equipped weapon attacks and
    /// counters; with none the unit can't.
    pub loadout: Loadout,
    /// The character's personal spells, learned at a character level.
    pub personal_spells: Vec<(Level, SpellId)>,
    /// Every spell the unit knows now; see [`crate::spell`].
    pub learned: BTreeSet<SpellId>,
    /// Spell uses left in the current battle.
    pub spells: SpellState,
    /// Passive skills learned by mastering classes; see [`crate::skill`].
    pub learned_skills: BTreeSet<SkillId>,
    /// Timed effects on the unit; see [`crate::skill`].
    pub effects: Vec<TimedEffect>,
    /// The element left on it by a hit, if any (`magic.md`, *An element
    /// left on a unit*; [`crate::battle`], *Marks*). Left out of a save
    /// while it has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mark: Option<Mark>,
    /// Uses left of its non-attack actives in the current battle; see
    /// [`crate::skill`].
    #[serde(default)]
    pub skill_uses: SkillUses,
    /// The personal +20% growth stat of a named character (never Mov);
    /// generic units have none. See [`crate::progression`].
    #[serde(default)]
    pub talent: Option<StatKind>,
    /// A green unit's own consumables (ticket 0513), set by chapter data and
    /// used with [`UnitAction::UseOwnItem`](crate::UnitAction::UseOwnItem).
    /// Every other unit's is empty. Left out of a save when empty, so older
    /// saves still load (ADR-0039).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub carried: Vec<ItemId>,
    /// An enemy that burns the houses it ends its action on or next to
    /// (`turn-structure.md`, *Save the village*; [`crate::battle`]). Set by
    /// chapter data. Left out of a save when false, so older saves still
    /// load (ADR-0039).
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub raider: bool,
    /// A rider's horse (`terrain.md`, *Getting off and back on a horse*;
    /// [`crate::mount`]): whether it is on foot, and whether it may still
    /// change this phase. Every battle starts mounted. Left out of a save
    /// while mounted and free, so older saves still load (ADR-0039).
    #[serde(default, skip_serializing_if = "Mount::is_default")]
    pub mount: Mount,
    /// A named character's innate element (`magic.md`, *Who carries which
    /// element*): its Combat Arts strike with it, and a hit of it does half
    /// and leaves no mark ([`crate::combat`]). Generic units have none.
    /// Left out of a save while `None`, so older saves still load
    /// (ADR-0039).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<Element>,
}

/// Letters in a map label.
pub const MAP_LABEL_LEN: usize = 2;

/// The default map label for a unit called `name` (a character's name, or
/// the class name for generic units): its first two letters, e.g. `"Al"`
/// for `"Aldo"`. Non-letters are skipped; a name with fewer letters is
/// padded with spaces.
pub fn default_map_label(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphabetic());
    letters
        .chain(core::iter::repeat(' '))
        .take(MAP_LABEL_LEN)
        .collect()
}

/// Whether `label` is a valid map label override: exactly two letters.
pub fn is_valid_map_label(label: &str) -> bool {
    label.chars().count() == MAP_LABEL_LEN && label.chars().all(char::is_alphabetic)
}

/// Why a unit could not be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnitError {
    /// The class id is not in the class table.
    UnknownClass(ClassId),
    /// A unit that isn't the lord was put in a lord-only class.
    LordOnlyClass(ClassId),
    /// The unit's loadout is invalid.
    Loadout(LoadoutError),
}

impl fmt::Display for UnitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UnitError::UnknownClass(c) => write!(f, "unknown class \"{}\"", c.0),
            UnitError::LordOnlyClass(c) => {
                write!(f, "class \"{}\" is only for the lord", c.0)
            }
            UnitError::Loadout(e) => write!(f, "loadout: {e}"),
        }
    }
}

impl core::error::Error for UnitError {}

impl From<LoadoutError> for UnitError {
    fn from(e: LoadoutError) -> Self {
        UnitError::Loadout(e)
    }
}

impl Unit {
    /// Whether this is the lead's unit (character [`LEAD_ID`]), whose
    /// element the player picks (1441). Not the same as
    /// [`Unit::is_lord`], which a battle file may set on another unit.
    ///
    /// [`LEAD_ID`]: crate::lead::LEAD_ID
    pub fn is_the_lead(&self) -> bool {
        self.character
            .as_ref()
            .is_some_and(|c| c.0 == crate::lead::LEAD_ID)
    }

    /// Creates the unit of named character `def` at its data level, in its
    /// starting class. Stats are clamped to `0..=cap`; Mov comes from the
    /// class; weapon ranks are raised to the class's start ranks; it has
    /// learned every spell it qualifies for. The loadout is empty: apply
    /// `def.loadout` with [`Unit::with_loadout`].
    pub fn from_character(
        id: UnitId,
        def: &CharacterDef,
        classes: &ClassTable,
        faction: Faction,
        pos: Pos,
    ) -> Result<Unit, UnitError> {
        let class = lookup(classes, &def.class, def.is_lord)?;
        let mut stats = def.base;
        stats.mov = class.move_points;
        for kind in StatKind::GROWABLE {
            stats.set(
                kind,
                stats.get(kind).min(classes.hard_ceilings.get(kind)).max(0),
            );
        }
        let mut weapon_ranks = def.weapon_ranks.clone();
        raise_to_start_ranks(&mut weapon_ranks, class);
        let mut unit = Unit {
            character: Some(def.id.clone()),
            name: def.name.clone(),
            map_label: def
                .map_label
                .clone()
                .unwrap_or_else(|| default_map_label(&def.name)),
            level: def.level,
            is_lord: def.is_lord,
            personal_spells: def.personal_spells.clone(),
            talent: Some(def.talent),
            element: def.element,
            ..Self::fresh(id, class, stats, faction, pos, weapon_ranks)
        };
        unit.refresh_spells(classes);
        Ok(unit)
    }

    /// Creates a generic unit of class `class` at character level `level`,
    /// with the fixed average stats of `progression.md`:
    /// `stat = min(hard ceiling, base + growth × (level − 1) / 100)`, knowing its
    /// class's class-level-1 spells.
    pub fn generic(
        id: UnitId,
        class: &ClassId,
        classes: &ClassTable,
        level: Level,
        faction: Faction,
        pos: Pos,
    ) -> Result<Unit, UnitError> {
        let class = lookup(classes, class, false)?;
        let levels = StatValue::try_from(level.saturating_sub(1)).unwrap_or(StatValue::MAX);
        let mut stats = class.base;
        stats.mov = class.move_points;
        for kind in StatKind::GROWABLE {
            let gain = StatValue::from(class.growths.get(kind)).saturating_mul(levels) / 100;
            let value = class.base.get(kind).saturating_add(gain);
            stats.set(kind, value.min(classes.hard_ceilings.get(kind)));
        }
        let mut weapon_ranks = BTreeMap::new();
        raise_to_start_ranks(&mut weapon_ranks, class);
        let mut unit = Unit {
            level,
            ..Self::fresh(id, class, stats, faction, pos, weapon_ranks)
        };
        unit.refresh_spells(classes);
        Ok(unit)
    }

    /// A generic, level-1 unit of `class` with the given stats.
    fn fresh(
        id: UnitId,
        class: &ClassDef,
        stats: Stats,
        faction: Faction,
        pos: Pos,
        weapon_ranks: BTreeMap<WeaponKind, WeaponRank>,
    ) -> Unit {
        Unit {
            id,
            character: None,
            name: class.name.clone(),
            class: class.id.clone(),
            level: 1,
            exp: 0,
            class_records: BTreeMap::from([(class.id.clone(), ClassRecord::UNLOCKED)]),
            stats,
            hp: stats.hp,
            faction,
            pos,
            acted: false,
            is_lord: false,
            role: Role::Regular,
            ai: AiBehavior::Aggressive,
            defeat: Defeat::Falls,
            weapon_ranks,
            map_label: default_map_label(&class.name),
            weapon_exp: BTreeMap::new(),
            loadout: Loadout::default(),
            personal_spells: Vec::new(),
            learned: BTreeSet::new(),
            spells: SpellState::default(),
            learned_skills: BTreeSet::new(),
            effects: Vec::new(),
            mark: None,
            skill_uses: SkillUses::default(),
            talent: None,
            carried: Vec::new(),
            raider: false,
            mount: Mount::default(),
            element: None,
        }
    }
}

fn lookup<'a>(
    classes: &'a ClassTable,
    id: &ClassId,
    is_lord: bool,
) -> Result<&'a ClassDef, UnitError> {
    let class = classes
        .get(id)
        .ok_or_else(|| UnitError::UnknownClass(id.clone()))?;
    if class.lord_only && !is_lord {
        return Err(UnitError::LordOnlyClass(id.clone()));
    }
    Ok(class)
}

/// Raises each rank in a kind `class` can use to at least its start rank.
pub(crate) fn raise_to_start_ranks(ranks: &mut BTreeMap<WeaponKind, WeaponRank>, class: &ClassDef) {
    for w in &class.weapons {
        let rank = ranks.entry(w.kind).or_insert(w.start);
        *rank = (*rank).max(w.start);
    }
}

#[cfg(test)]
mod tests {
    use crate::testing;
    use proptest::prelude::*;

    use super::*;
    use crate::class::WeaponProficiency;
    use crate::stats::Growths;

    fn class(id: &str) -> ClassDef {
        ClassDef {
            name: "Brigand".into(),
            move_points: 5,
            base: Stats::from_growable([20, 6, 0, 2, 4, 3, 0], 5),
            growths: Growths([80, 50, 0, 30, 30, 25, 5]),
            weapons: vec![
                WeaponProficiency {
                    kind: WeaponKind::Axe,
                    start: WeaponRank::D,
                    max: WeaponRank::C,
                },
                WeaponProficiency {
                    kind: WeaponKind::Sword,
                    start: WeaponRank::E,
                    max: WeaponRank::C,
                },
            ],
            ..testing::class(id)
        }
    }

    fn table(classes: Vec<ClassDef>) -> ClassTable {
        ClassTable {
            classes: classes.into_iter().map(|c| (c.id.clone(), c)).collect(),
            hard_ceilings: Stats::from_growable([45, 24, 8, 16, 18, 18, 10], 5),
            ..ClassTable::default()
        }
    }

    fn character(class: &str) -> CharacterDef {
        CharacterDef {
            id: CharacterId("hero".into()),
            name: "Hero".into(),
            class: ClassId(class.into()),
            level: 3,
            is_lord: false,
            talent: StatKind::Spd,
            base: Stats::from_growable([22, 7, 1, 5, 6, 4, 2], 0),
            weapon_ranks: BTreeMap::from([
                (WeaponKind::Axe, WeaponRank::C),
                (WeaponKind::Bow, WeaponRank::B),
            ]),
            personal_spells: vec![],
            map_label: None,
            element: None,
            loadout: LoadoutDef::default(),
        }
    }

    const POS: Pos = Pos::new(3, 4);

    #[test]
    fn hostility_truth_table() {
        use Faction::{Ally, Beast, Enemy, Neutral, Player};
        let all = [Player, Enemy, Ally, Neutral, Beast];
        let hostile = [
            // Player, Enemy, Ally, Neutral, Beast
            [false, true, false, false, true],  // Player
            [true, false, true, false, true],   // Enemy
            [false, true, false, false, true],  // Ally
            [false, false, false, false, true], // Neutral
            [true, true, true, true, false],    // Beast
        ];
        for (i, &a) in all.iter().enumerate() {
            for (j, &b) in all.iter().enumerate() {
                assert_eq!(a.is_hostile_to(b), hostile[i][j], "{a:?} vs {b:?}");
            }
        }
    }

    #[test]
    fn alliance_truth_table() {
        use Faction::{Ally, Beast, Enemy, Neutral, Player};
        let all = [Player, Enemy, Ally, Neutral, Beast];
        let allied = [
            // Player, Enemy, Ally, Neutral, Beast
            [true, false, true, false, false],  // Player
            [false, true, false, false, false], // Enemy
            [true, false, true, false, false],  // Ally
            [false, false, false, true, false], // Neutral
            [false, false, false, false, true], // Beast
        ];
        for (i, &a) in all.iter().enumerate() {
            for (j, &b) in all.iter().enumerate() {
                assert_eq!(a.is_allied_to(b), allied[i][j], "{a:?} vs {b:?}");
            }
        }
    }

    #[test]
    fn from_character_copies_the_data() {
        let classes = table(vec![class("brigand")]);
        let unit = Unit::from_character(
            UnitId(7),
            &character("brigand"),
            &classes,
            Faction::Player,
            POS,
        );
        let expected = Unit {
            id: UnitId(7),
            character: Some(CharacterId("hero".into())),
            name: "Hero".into(),
            class: ClassId("brigand".into()),
            level: 3,
            exp: 0,
            class_records: BTreeMap::from([(ClassId("brigand".into()), ClassRecord::UNLOCKED)]),
            stats: Stats::from_growable([22, 7, 1, 5, 6, 4, 2], 5),
            hp: 22,
            faction: Faction::Player,
            pos: POS,
            acted: false,
            is_lord: false,
            role: Role::Regular,
            ai: AiBehavior::Aggressive,
            weapon_ranks: BTreeMap::from([
                // Kept: already above the class start rank.
                (WeaponKind::Axe, WeaponRank::C),
                // Kept although the class can't use bows.
                (WeaponKind::Bow, WeaponRank::B),
                // Raised to the class start rank.
                (WeaponKind::Sword, WeaponRank::E),
            ]),
            map_label: "He".into(),
            weapon_exp: BTreeMap::new(),
            loadout: Loadout::default(),
            personal_spells: Vec::new(),
            learned: BTreeSet::new(),
            spells: SpellState::default(),
            learned_skills: BTreeSet::new(),
            effects: Vec::new(),
            mark: None,
            skill_uses: SkillUses::default(),
            defeat: crate::Defeat::Falls,
            talent: Some(StatKind::Spd),
            carried: Vec::new(),
            raider: false,
            mount: Mount::default(),
            element: None,
        };
        assert_eq!(unit, Ok(expected));
    }

    #[test]
    fn from_character_uses_the_label_override() {
        let classes = table(vec![class("brigand")]);
        let mut def = character("brigand");
        def.map_label = Some("Xy".into());
        let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS);
        assert_eq!(unit.map(|u| u.map_label), Ok("Xy".to_owned()));
    }

    /// 1441: only the character `lead` is the lead, lord or not.
    #[test]
    fn only_the_lead_character_is_the_lead() {
        let classes = table(vec![class("brigand")]);
        let mut def = character("brigand");
        let unit = |def: &CharacterDef| {
            Unit::from_character(UnitId(0), def, &classes, Faction::Player, POS)
                .map(|u| u.is_the_lead())
        };
        assert_eq!(unit(&def), Ok(false));
        def.id = CharacterId(crate::lead::LEAD_ID.into());
        assert_eq!(unit(&def), Ok(true));
        let generic = Unit::generic(
            UnitId(1),
            &ClassId("brigand".into()),
            &classes,
            1,
            Faction::Player,
            POS,
        );
        assert_eq!(generic.map(|u| u.is_the_lead()), Ok(false));
    }

    /// 1441: a named character brings its innate element.
    #[test]
    fn from_character_brings_its_element() {
        let classes = table(vec![class("brigand")]);
        let mut def = character("brigand");
        def.element = Some(Element::Oil);
        let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS);
        assert_eq!(unit.map(|u| u.element), Ok(Some(Element::Oil)));
    }

    #[test]
    fn default_map_labels() {
        assert_eq!(default_map_label("Aldo"), "Al");
        assert_eq!(default_map_label("Test Lord"), "Te");
        assert_eq!(default_map_label("  O'Brien"), "OB");
        assert_eq!(default_map_label("Éla"), "Él");
        assert_eq!(default_map_label("X"), "X ");
        assert_eq!(default_map_label(""), "  ");
    }

    #[test]
    fn map_label_validity() {
        assert!(is_valid_map_label("Al"));
        assert!(is_valid_map_label("éZ"));
        assert!(!is_valid_map_label("A"));
        assert!(!is_valid_map_label("Abc"));
        assert!(!is_valid_map_label("A1"));
        assert!(!is_valid_map_label("A "));
        assert!(!is_valid_map_label(""));
    }

    #[test]
    fn from_character_raises_ranks_below_start() {
        let classes = table(vec![class("brigand")]);
        let mut def = character("brigand");
        def.weapon_ranks = BTreeMap::from([(WeaponKind::Axe, WeaponRank::E)]);
        let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS);
        assert_eq!(
            unit.map(|u| u.weapon_ranks.get(&WeaponKind::Axe).copied()),
            Ok(Some(WeaponRank::D))
        );
    }

    #[test]
    fn from_character_clamps_stats_to_the_hard_ceilings() {
        let classes = table(vec![class("brigand")]);
        let mut def = character("brigand");
        def.base = Stats::from_growable([99, 7, -3, 17, 6, 4, 2], 12);
        let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Enemy, POS);
        let stats = Stats::from_growable([45, 7, 0, 16, 6, 4, 2], 5);
        assert_eq!(unit.as_ref().map(|u| u.stats), Ok(stats));
        assert_eq!(unit.map(|u| u.hp), Ok(45));
    }

    #[test]
    fn from_character_lord_only_classes() {
        let mut exile = class("exile");
        exile.lord_only = true;
        let classes = table(vec![exile]);
        let mut def = character("exile");
        assert_eq!(
            Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS),
            Err(UnitError::LordOnlyClass(ClassId("exile".into())))
        );
        def.is_lord = true;
        let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS);
        assert_eq!(unit.map(|u| u.is_lord), Ok(true));
    }

    #[test]
    fn from_character_unknown_class() {
        let classes = table(vec![]);
        assert_eq!(
            Unit::from_character(UnitId(0), &character("x"), &classes, Faction::Player, POS),
            Err(UnitError::UnknownClass(ClassId("x".into())))
        );
    }

    /// Hand-worked example: a level-5 Brigand (4 levels of growth).
    /// HP 20 + 80×4/100 = 23, Str 6 + 2 = 8, Mag 0, Dex 2 + 1 = 3,
    /// Spd 4 + 1 = 5, Def 3 + 1 = 4, Res 0 + 20/100 = 0, Mov 5.
    #[test]
    fn generic_matches_hand_worked_example() {
        let classes = table(vec![class("brigand")]);
        let unit = Unit::generic(
            UnitId(9),
            &ClassId("brigand".into()),
            &classes,
            5,
            Faction::Enemy,
            POS,
        );
        let expected = Unit {
            id: UnitId(9),
            character: None,
            name: "Brigand".into(),
            class: ClassId("brigand".into()),
            level: 5,
            exp: 0,
            class_records: BTreeMap::from([(ClassId("brigand".into()), ClassRecord::UNLOCKED)]),
            stats: Stats::from_growable([23, 8, 0, 3, 5, 4, 0], 5),
            hp: 23,
            faction: Faction::Enemy,
            pos: POS,
            acted: false,
            is_lord: false,
            role: Role::Regular,
            ai: AiBehavior::Aggressive,
            weapon_ranks: BTreeMap::from([
                (WeaponKind::Axe, WeaponRank::D),
                (WeaponKind::Sword, WeaponRank::E),
            ]),
            map_label: "Br".into(),
            weapon_exp: BTreeMap::new(),
            loadout: Loadout::default(),
            personal_spells: Vec::new(),
            learned: BTreeSet::new(),
            spells: SpellState::default(),
            learned_skills: BTreeSet::new(),
            effects: Vec::new(),
            mark: None,
            skill_uses: SkillUses::default(),
            defeat: crate::Defeat::Falls,
            talent: None,
            carried: Vec::new(),
            raider: false,
            mount: Mount::default(),
            element: None,
        };
        assert_eq!(unit, Ok(expected));
    }

    #[test]
    fn generic_level_one_is_base_and_high_levels_are_clamped_to_the_hard_ceilings() {
        let classes = table(vec![class("brigand")]);
        let id = ClassId("brigand".into());
        let at = |level| {
            Unit::generic(UnitId(0), &id, &classes, level, Faction::Enemy, POS).map(|u| u.stats)
        };
        let base = Stats::from_growable([20, 6, 0, 2, 4, 3, 0], 5);
        assert_eq!(at(1), Ok(base));
        assert_eq!(at(0), Ok(base));
        // Level 99: HP 20 + 78 capped at 45, Res 0 + 4 = 4.
        let capped = Stats::from_growable([45, 24, 0, 16, 18, 18, 4], 5);
        assert_eq!(at(99), Ok(capped));
        // Huge levels saturate instead of overflowing.
        let max = Stats::from_growable([45, 24, 0, 16, 18, 18, 10], 5);
        assert_eq!(at(Level::MAX), Ok(max));
    }

    #[test]
    fn generic_rejects_lord_only_and_unknown_classes() {
        let mut exile = class("exile");
        exile.lord_only = true;
        let classes = table(vec![exile]);
        let generic = |id: &str| {
            Unit::generic(
                UnitId(0),
                &ClassId(id.into()),
                &classes,
                1,
                Faction::Ally,
                POS,
            )
        };
        assert_eq!(
            generic("exile"),
            Err(UnitError::LordOnlyClass(ClassId("exile".into())))
        );
        assert_eq!(
            generic("nope"),
            Err(UnitError::UnknownClass(ClassId("nope".into())))
        );
    }

    #[test]
    fn error_messages() {
        let c = ClassId("exile".into());
        assert_eq!(
            UnitError::UnknownClass(c.clone()).to_string(),
            "unknown class \"exile\""
        );
        assert_eq!(
            UnitError::LordOnlyClass(c).to_string(),
            "class \"exile\" is only for the lord"
        );
    }

    fn arb_stats(lo: StatValue) -> impl Strategy<Value = Stats> {
        (prop::array::uniform7(lo..100), lo..20).prop_map(|(v, mov)| Stats::from_growable(v, mov))
    }

    proptest! {
        #[test]
        fn from_character_respects_the_hard_ceilings(
            base in arb_stats(-10),
            ceilings in arb_stats(0),
            mov in 0..15,
        ) {
            let mut c = class("c");
            c.move_points = mov;
            let ceilings = Stats { mov, ..ceilings };
            let mut classes = table(vec![c]);
            classes.hard_ceilings = ceilings;
            let mut def = character("c");
            def.base = base;
            let unit = Unit::from_character(UnitId(0), &def, &classes, Faction::Player, POS);
            prop_assert!(unit.is_ok());
            if let Ok(u) = unit {
                for kind in StatKind::ALL {
                    prop_assert!(u.stats.get(kind) <= ceilings.get(kind), "{:?}", kind);
                    prop_assert!(u.stats.get(kind) >= 0, "{:?}", kind);
                }
                prop_assert_eq!(u.stats.mov, mov);
                prop_assert_eq!(u.hp, u.stats.hp);
            }
        }
    }
}
