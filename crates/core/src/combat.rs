//! Combat maths: the forecast and the resolution of one combat.
//!
//! Sources: `docs/design/stats-and-combat.md` (formulas, 2RN hit rolls,
//! strike counts and order), `docs/design/weapons-and-items.md` (weapon-type
//! traits, effectiveness, attack speed, broken weapons; no weapon triangle)
//! and `docs/design/magic.md` (attack spells, elemental affinities).
//!
//! # Rules
//!
//! For a side `A` striking `B` (both sides use the same formulas):
//!
//! ```text
//! eff_mult   = largest multiplier among A's effective tags that B has, and
//!              the Weak affinity multiplier (magic only); else 1
//! might      = broken ? weapon.might / 2 : weapon.might
//! power      = (Physical ? A.Str : A.Mag) + might * eff_mult
//! mitigation = (Physical ? B.Def : B.Res) + terrain_B.defense
//! damage     = max(0, power - mitigation)
//!              → Resist: / 2   → Axe: max(damage, 5)
//! follow-up  = Sword ? damage * 6 / 5 : damage          (strikes 2..N)
//! crit dmg   = that strike's damage * 3
//! avoid_B    = B.Spd * 2 + terrain_B.avoid + (B wields a gauntlet ? 15 : 0)
//! hit        = clamp(weapon.hit - (broken ? 20 : 0) + A.Dex * 2 - avoid_B, 0, 100)
//! crit       = clamp(weapon.crit + A.Dex / 2 - B.Dex / 4, 0, 100)   (Absorb: 0)
//! burden     = max(0, weapon.weight + armour.weight - A.Str / 5)
//! AS         = A.Spd + rank_speed[rank] - burden
//! strikes    = 1 + number of steps k that AS_A - AS_B reaches, where
//!              need(k) = max(gap[k], max(0, AS_B) * share[k] / 100),
//!              gap = [4, 14, 24], share = [25, 75, 150]
//! ```
//!
//! A flying `B` gets no terrain Def or Avoid. Physical attacks ignore
//! affinities. A strike of `B`'s own innate element ([`CombatantInput::element`],
//! ticket 1441), physical or magical, counts as `Resist`, unless `B`'s class
//! absorbs it (a magical strike): the stronger applies, never both. An
//! Absorb hit heals `B` by `damage` (never above max HP). All
//! the numbers (`2`, `5`, `6/5`, `15`, the thresholds…) are fields of
//! [`CombatRules`]; its [`Default`] holds the design values.
//!
//! Strike order: attacker, defender (if it can counter), then the faster
//! side's strikes 2..N. Each strike rolls `r1`, `r2` and hits iff
//! `r1 + r2 < 2 * hit`; only a hit rolls `r3` and crits iff `r3 < crit`.
//! Combat stops as soon as a unit reaches 0 HP.
//!
//! Stances can change that ([`Reactions`], ticket 0326): with Riposte the
//! defender's first strike comes before the attacker's; with Deflect the
//! first strike at a side that would hit misses instead (no crit roll), and
//! that side at once strikes back once with its first-strike numbers (it
//! rolls hit and crit as usual, isn't countered, and doesn't count as one
//! of its strikes, its hits for Cascade or the attacker's first hit). A
//! side with no numbers in the forecast (it can't counter) only deflects.
//!
//! # Skill modifiers
//!
//! Each side carries [`CombatMods`] gathered from skills (ticket 0311,
//! [`crate::skill`]); all zero, they change nothing. For `A` striking `B`:
//!
//! ```text
//! might      = weapon.might + A.might      (then halved if broken, × eff_mult)
//! mitigation  = max(0, stat - A.pierce) + (A.ignore_terrain ? 0 : terrain)
//! avoid_B    += B.avoid                    (and no terrain avoid if A.ignore_terrain)
//! hit        += A.hit + B.hit_taken
//! crit        = (crit + A.crit + B.crit_taken) * (A.double_crit ? 2 : 1)   then clamped
//! AS         += A.attack_speed
//! strikes     = A.single_strike ? 1 : min(strikes + A.extra_strikes, max)
//! follow-up   = Sword ? damage * A.sword_followup (else 6/5) : damage
//! power stat  = A.power (Str, Mag or the higher), else the damage type's
//! mitigation  uses A.mitigation (Def or Res), else the damage type's
//! ```
//!
//! A weapon's passive (the Moonblade's Moonlit: Res) is in its wielder's
//! mods for every strike it makes, attacks and counters
//! ([`Unit::combat_input`](crate::unit::Unit::combat_input)).
//!
//! Combat Arts ([`crate::art`]) change these mods and the attacker's
//! [`WeaponStats`] (effectiveness, axe minimum, minimum range) the same way.
//!
//! When both sides have strikes 2..N (only possible with extra strikes),
//! those strikes alternate after the first two, attacker first
//! (*Claude's starting rule*).
//!
//! # First-hit debuffs
//!
//! A Combat Art's debuff starts on the attacker's first strike that hits
//! (ticket 0330). A forecast of such an art carries both sides' numbers from
//! then on ([`Forecast::after_first_hit`]), and every strike after that hit
//! uses them. The strike list stays the one the combat began with: a Spd
//! change adds, drops or reorders no strike until the next combat.

use crate::prelude::*;

use serde::{Deserialize, Serialize};

use crate::class::{UnitTag, UnitTags};
use crate::element::HitBoost;
use crate::magic::{Affinity, Element};
use crate::rng::RandomSource;
use crate::stats::{StatValue, Stats};
use crate::terrain::TerrainRules;
use crate::weapon::{WeaponKind, WeaponRank};

/// Whether an attack uses Str against Def or Mag against Res.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DamageType {
    /// Str + might against Def.
    Physical,
    /// Mag + might against Res.
    Magical,
}

/// The stat a strike's power uses, in place of its damage type's
/// (Moonwave: the higher of Str and Mag, `combat-arts.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerStat {
    /// Str.
    Str,
    /// Mag.
    Mag,
    /// Whichever of Str and Mag is higher.
    Higher,
}

/// The stat a strike is mitigated by, in place of its damage type's
/// (the Moonblade's Moonlit: Res).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MitigationStat {
    /// Def.
    Def,
    /// Res.
    Res,
}

/// A weapon type's special rule (`weapons-and-items.md`). Build one with
/// [`CombatRules::type_trait`] so its numbers come from the rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponTrait {
    /// No trait: spells and typeless test weapons.
    None,
    /// Strikes 2..N deal `damage * 6 / 5` ([`CombatRules::sword_followup`]).
    SwordFollowUp,
    /// A hit deals at least this much damage.
    AxeMinDamage(StatValue),
    /// The wielder's avoid rises by this much while it is equipped.
    GauntletAvoid(StatValue),
    /// Might is multiplied against targets with this tag.
    Effective(UnitTag, u8),
}

/// The combat numbers of an equipped weapon or attack spell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponStats {
    /// The weapon kind; `None` for spells (no rank, no rank speed).
    pub kind: Option<WeaponKind>,
    /// The type trait.
    pub trait_: WeaponTrait,
    /// Might.
    pub might: StatValue,
    /// Base hit.
    pub hit: StatValue,
    /// Base crit.
    pub crit: StatValue,
    /// Weight; feeds the burden. 0 for spells.
    pub weight: StatValue,
    /// Smallest range, in tiles (Manhattan).
    pub min_range: u32,
    /// Largest range, in tiles (Manhattan).
    pub max_range: u32,
    /// Str vs Def or Mag vs Res.
    pub damage_type: DamageType,
    /// Extra `(tag, multiplier)` pairs beyond the type trait.
    pub effective: Vec<(UnitTag, u8)>,
    /// At 0 durability: might halved, −20 hit. Never true for spells.
    pub broken: bool,
    /// The spell's element; `None` for weapons.
    pub element: Element,
}

impl WeaponStats {
    /// Whether a unit `distance` tiles away is in range.
    pub fn in_range(&self, distance: u32) -> bool {
        (self.min_range..=self.max_range).contains(&distance)
    }
}

/// One extra strike's price (ticket 0323): the attack speed gap over the
/// other side must reach `max(gap, slower AS * share_percent / 100)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrikeStep {
    /// The fixed attack speed gap.
    pub gap: StatValue,
    /// The share of the slower side's attack speed, in percent.
    pub share_percent: StatValue,
}

/// Every combat constant. [`Default`] is the design's values; balance tickets
/// change them here (or load them as data), never in the formulas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatRules {
    /// The steps that give strikes 2, 3, 4…: each needs a fixed gap or a
    /// share of the slower side's attack speed, whichever is bigger
    /// (`[(4, 25), (14, 75), (24, 150)]`).
    pub strike_steps: Vec<StrikeStep>,
    /// Attack speed bonus per weapon rank, E to S.
    pub rank_speed: [StatValue; 6],
    /// Str that carries 1 weight (5).
    pub str_per_weight: StatValue,
    /// Hit gained per Dex (2).
    pub hit_per_dex: StatValue,
    /// Avoid gained per Spd (2).
    pub avoid_per_spd: StatValue,
    /// Attacker's Dex is divided by this for crit (2).
    pub crit_dex_divisor: StatValue,
    /// Defender's Dex is divided by this for crit avoid (4).
    pub crit_avoid_dex_divisor: StatValue,
    /// Crit damage multiplier (3).
    pub crit_multiplier: StatValue,
    /// Sword follow-up damage ratio `(numerator, denominator)`, (6, 5).
    pub sword_followup: (StatValue, StatValue),
    /// Axe minimum damage on a hit (5).
    pub axe_min_damage: StatValue,
    /// Gauntlet avoid bonus (15).
    pub gauntlet_avoid: StatValue,
    /// Spear effectiveness (Mounted, ×2).
    pub spear_effective: (UnitTag, u8),
    /// Bow effectiveness (Flying, ×3).
    pub bow_effective: (UnitTag, u8),
    /// Broken weapon might divisor (2).
    pub broken_might_divisor: StatValue,
    /// Broken weapon hit penalty (20).
    pub broken_hit_penalty: StatValue,
    /// Weak affinity might multiplier (3).
    pub weak_multiplier: u8,
    /// Resist affinity damage divisor (2).
    pub resist_divisor: StatValue,
}

impl Default for CombatRules {
    fn default() -> Self {
        Self {
            strike_steps: [(4, 25), (14, 75), (24, 150)]
                .map(|(gap, share_percent)| StrikeStep { gap, share_percent })
                .to_vec(),
            rank_speed: [0, 0, 1, 2, 3, 4],
            str_per_weight: 5,
            hit_per_dex: 2,
            avoid_per_spd: 2,
            crit_dex_divisor: 2,
            crit_avoid_dex_divisor: 4,
            crit_multiplier: 3,
            sword_followup: (6, 5),
            axe_min_damage: 5,
            gauntlet_avoid: 15,
            spear_effective: (UnitTag::Mounted, 2),
            bow_effective: (UnitTag::Flying, 3),
            broken_might_divisor: 2,
            broken_hit_penalty: 20,
            weak_multiplier: 3,
            resist_divisor: 2,
        }
    }
}

impl CombatRules {
    /// The trait every weapon of `kind` has.
    pub fn type_trait(&self, kind: WeaponKind) -> WeaponTrait {
        match kind {
            WeaponKind::Sword => WeaponTrait::SwordFollowUp,
            WeaponKind::Spear => {
                WeaponTrait::Effective(self.spear_effective.0, self.spear_effective.1)
            }
            WeaponKind::Axe => WeaponTrait::AxeMinDamage(self.axe_min_damage),
            WeaponKind::Bow => WeaponTrait::Effective(self.bow_effective.0, self.bow_effective.1),
            WeaponKind::Gauntlet => WeaponTrait::GauntletAvoid(self.gauntlet_avoid),
        }
    }

    /// The attack speed bonus of `rank`.
    pub fn rank_speed(&self, rank: WeaponRank) -> StatValue {
        self.rank_speed[rank as usize]
    }

    /// The largest number of strikes one side can get.
    pub fn max_strikes(&self) -> u8 {
        u8::try_from(self.strike_steps.len() + 1).unwrap_or(u8::MAX)
    }

    /// Strikes for a side whose attack speed is `diff` above the other's,
    /// the other (slower) side having attack speed `slower_as`.
    pub fn strikes(&self, diff: StatValue, slower_as: StatValue) -> u8 {
        let base = slower_as.max(0);
        let reached = self
            .strike_steps
            .iter()
            .filter(|s| diff >= s.gap.max(base * s.share_percent / 100))
            .count();
        u8::try_from(reached + 1).unwrap_or(u8::MAX)
    }
}

/// Bonuses from skills to one side of a combat (see the module docs). The
/// default changes nothing. Written in skill data as e.g. `(hit: 30)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CombatMods {
    /// Added to hit.
    pub hit: StatValue,
    /// Added to crit.
    pub crit: StatValue,
    /// Added to the weapon's might (so it is halved when broken and
    /// multiplied by effectiveness, Nick).
    pub might: StatValue,
    /// Added to this side's avoid.
    pub avoid: StatValue,
    /// Taken off this side's avoid, but not below 0 (Off Balance).
    pub avoid_debuff: StatValue,
    /// Added to the hit of every strike at this side (Marked Shot's mark).
    pub hit_taken: StatValue,
    /// Added to the crit of every strike at this side (Marked Shot's mark).
    pub crit_taken: StatValue,
    /// Added to attack speed.
    pub attack_speed: StatValue,
    /// Strikes added after the attack-speed count (never above the maximum).
    pub extra_strikes: u8,
    /// This side strikes once only.
    pub single_strike: bool,
    /// Crit is doubled (then clamped to 100).
    pub double_crit: bool,
    /// The target's terrain Def and avoid don't count.
    pub ignore_terrain: bool,
    /// Lowers the target's Def (or Res) by this much, not below 0.
    pub pierce: StatValue,
    /// Replaces the sword follow-up ratio (Flowing Cut, `combat-arts.md`).
    pub sword_followup: Option<(StatValue, StatValue)>,
    /// Each hit deals this much more than the side's hit before it (Cascade:
    /// the n-th hit adds `cascade * (n - 1)`).
    pub cascade: StatValue,
    /// Replaces the power stat of the damage type (Moonwave).
    pub power: Option<PowerStat>,
    /// Replaces the stat that mitigates this side's strikes (Moonlit,
    /// Moonwave: Res).
    pub mitigation: Option<MitigationStat>,
}

impl CombatMods {
    /// Adds `other` to these: numbers add, flags combine with "or", and
    /// `other`'s follow-up ratio, power and mitigation stats, if any,
    /// replace these.
    pub fn add(&mut self, other: &CombatMods) {
        self.hit += other.hit;
        self.crit += other.crit;
        self.might += other.might;
        self.avoid += other.avoid;
        self.avoid_debuff += other.avoid_debuff;
        self.hit_taken += other.hit_taken;
        self.crit_taken += other.crit_taken;
        self.attack_speed += other.attack_speed;
        self.extra_strikes = self.extra_strikes.saturating_add(other.extra_strikes);
        self.single_strike |= other.single_strike;
        self.double_crit |= other.double_crit;
        self.ignore_terrain |= other.ignore_terrain;
        self.pierce += other.pierce;
        self.sword_followup = other.sword_followup.or(self.sword_followup);
        self.cascade += other.cascade;
        self.power = other.power.or(self.power);
        self.mitigation = other.mitigation.or(self.mitigation);
    }
}

/// One side of a combat, as the combat maths sees it. Built by the battle
/// state from a unit (tickets 0305/0306/0309), with its skills' bonuses
/// (0311).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CombatantInput<'a> {
    /// Gear-adjusted stats (`stats.hp` is max HP).
    pub stats: Stats,
    /// Class tags, for effectiveness and the flier terrain rule.
    pub tags: UnitTags,
    /// Elemental affinities.
    pub affinities: Vec<(Element, Affinity)>,
    /// The unit's own innate element: a strike of it does half
    /// ([`Affinity::Resist`]) unless an affinity absorbs it.
    pub element: Option<Element>,
    /// The equipped weapon or attack spell; `None` = can't attack or counter.
    pub weapon: Option<WeaponStats>,
    /// Rank in the equipped weapon's kind (ignored for spells).
    pub weapon_rank: WeaponRank,
    /// Weight of the equipped armour (0 without armour).
    pub armour_weight: StatValue,
    /// The terrain the unit stands on.
    pub terrain: &'a TerrainRules,
    /// Skill bonuses.
    pub mods: CombatMods,
}

impl CombatantInput<'_> {
    /// How this side takes a strike of `weapon`: its class affinity for a
    /// magical element; its own element counts as `Resist`, and `Absorb`
    /// beats it (1441).
    pub fn affinity_to(&self, weapon: &WeaponStats) -> Option<Affinity> {
        let element = weapon.element;
        if element == Element::None {
            return None;
        }
        let class = match weapon.damage_type {
            DamageType::Magical => self
                .affinities
                .iter()
                .find(|(e, _)| *e == element)
                .map(|&(_, aff)| aff),
            DamageType::Physical => None,
        };
        if self.element == Some(element) && class != Some(Affinity::Absorb) {
            Some(Affinity::Resist)
        } else {
            class
        }
    }

    /// Attack speed: `Spd + rank_speed - burden`.
    pub fn attack_speed(&self, rules: &CombatRules) -> StatValue {
        let (weight, rank_bonus) = match &self.weapon {
            Some(w) => (
                w.weight,
                w.kind.map_or(0, |_| rules.rank_speed(self.weapon_rank)),
            ),
            None => (0, 0),
        };
        let carried = self.stats.str / rules.str_per_weight;
        let burden = (weight + self.armour_weight - carried).max(0);
        self.stats.spd + rank_bonus - burden + self.mods.attack_speed
    }

    /// Terrain Def (0 for fliers, or when the attacker ignores terrain).
    fn terrain_defense(&self, ignore_terrain: bool) -> StatValue {
        if self.tags.flying || ignore_terrain {
            0
        } else {
            StatValue::from(self.terrain.defense)
        }
    }

    /// Avoid against an attack (which may ignore terrain).
    fn avoid(&self, rules: &CombatRules, ignore_terrain: bool) -> StatValue {
        let terrain = if self.tags.flying || ignore_terrain {
            0
        } else {
            StatValue::from(self.terrain.avoid)
        };
        let gauntlet = match self.weapon.as_ref().map(|w| w.trait_) {
            Some(WeaponTrait::GauntletAvoid(v)) => v,
            _ => 0,
        };
        let avoid = self.stats.spd * rules.avoid_per_spd + terrain + gauntlet + self.mods.avoid;
        // A debuff stops at 0, and never lowers an avoid already below it.
        (avoid - self.mods.avoid_debuff).max(avoid.min(0))
    }

    /// The weapon's might with the skill bonus, halved when broken (`None`
    /// without a weapon).
    fn might(&self, rules: &CombatRules) -> Option<StatValue> {
        let weapon = self.weapon.as_ref()?;
        let might = weapon.might + self.mods.might;
        Some(if weapon.broken {
            might / rules.broken_might_divisor
        } else {
            might
        })
    }

    /// The stat that powers its strikes with `weapon`: Str, or Mag for a
    /// magic weapon or spell, unless a skill says otherwise.
    fn power_stat(&self, weapon: &WeaponStats) -> StatValue {
        let power = match weapon.damage_type {
            DamageType::Physical => PowerStat::Str,
            DamageType::Magical => PowerStat::Mag,
        };
        match self.mods.power.unwrap_or(power) {
            PowerStat::Str => self.stats.str,
            PowerStat::Mag => self.stats.mag,
            PowerStat::Higher => self.stats.str.max(self.stats.mag),
        }
    }

    /// Its own hit, before the target's avoid counts.
    fn own_hit(&self, rules: &CombatRules) -> Option<StatValue> {
        let weapon = self.weapon.as_ref()?;
        let broken_penalty = if weapon.broken {
            rules.broken_hit_penalty
        } else {
            0
        };
        Some(weapon.hit - broken_penalty + self.stats.dex * rules.hit_per_dex + self.mods.hit)
    }

    /// Its own crit, before the target's Dex counts (and before a doubling).
    fn own_crit(&self, rules: &CombatRules) -> Option<StatValue> {
        let weapon = self.weapon.as_ref()?;
        Some(weapon.crit + self.stats.dex / rules.crit_dex_divisor + self.mods.crit)
    }

    /// Its side of any fight, standing where it stands, before a target
    /// counts (ticket 0484, `look-and-feel.md` *Side panel*).
    pub fn one_sided(&self, rules: &CombatRules) -> OneSided {
        OneSided {
            atk: self
                .weapon
                .as_ref()
                .zip(self.might(rules))
                .map(|(w, might)| self.power_stat(w) + might),
            hit: self.own_hit(rules),
            crit: self.own_crit(rules),
            avoid: self.avoid(rules, false),
            attack_speed: self.attack_speed(rules),
        }
    }
}

/// One unit's combat numbers before a target counts: what the side panel
/// shows. A fight's forecast against a target with no fight-only bonus is
/// `hit - the target's avoid` and `crit - the target's Dex / 4`, clamped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OneSided {
    /// The power stat plus the weapon's might (`None` without a weapon).
    pub atk: Option<StatValue>,
    /// The weapon's hit plus Dex × 2 (`None` without a weapon).
    pub hit: Option<StatValue>,
    /// The weapon's crit plus Dex / 2 (`None` without a weapon).
    pub crit: Option<StatValue>,
    /// Avoid on the tile it stands on.
    pub avoid: StatValue,
    /// Attack speed.
    pub attack_speed: StatValue,
}

/// One side's numbers in the forecast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SideForecast {
    /// First-strike damage (for Absorb: HP healed per hit).
    pub damage: StatValue,
    /// Damage of strikes 2..N (differs from `damage` only for swords).
    pub followup_damage: StatValue,
    /// Displayed hit, `0..=100`.
    pub hit: u8,
    /// Displayed crit, `0..=100`.
    pub crit: u8,
    /// Number of strikes, `1..=max_strikes`.
    pub strikes: u8,
    /// What each hit adds to the next one (Cascade); 0 without it.
    pub cascade: StatValue,
    /// Whether an effectiveness multiplier (tag or Weak) applies.
    pub effective: bool,
    /// Whether the weapon is broken.
    pub broken: bool,
    /// The target's affinity to this attack's element, if any applies.
    pub affinity: Option<Affinity>,
}

impl SideForecast {
    /// The damage of its strikes if every one hits (no crit).
    pub fn all_hit(&self) -> StatValue {
        let followups = StatValue::from(self.strikes.saturating_sub(1));
        // Cascade: the n-th hit adds `cascade * (n - 1)`, 0 + 1 + … + followups.
        self.damage
            + followups * self.followup_damage
            + self.cascade * followups * (followups + 1) / 2
    }
}

/// The combat forecast. The defender side is `None` when it can't counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Forecast {
    /// The attacker's numbers.
    pub attacker: SideForecast,
    /// The defender's numbers, if it counters.
    pub defender: Option<SideForecast>,
    /// The numbers from the attacker's first hit on, if it puts a debuff on
    /// the defender.
    #[serde(default)]
    pub after_first_hit: Option<AfterFirstHit>,
    /// The stances that change how the strikes go.
    #[serde(default)]
    pub reactions: Reactions,
}

/// Stances that change a combat's strikes rather than its numbers (see the
/// module docs). The default changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Reactions {
    /// The defender's first strike comes before the attacker's first
    /// (Riposte). Nothing without a counter.
    pub defender_first: bool,
    /// `[attacker, defender]`: the first strike at that side that would hit
    /// misses, and it strikes back at once (Deflect).
    pub deflects: [bool; 2],
    /// `[attacker, defender]`: what a pair reaction with the other side's
    /// mark does to the damage of that side's first hit that lands
    /// (`magic.md`, *An element left on a unit*: melt ×1.5, ignite +5).
    #[serde(skip_serializing_if = "no_boosts")]
    pub boosts: [Option<HitBoost>; 2],
}

fn no_boosts(boosts: &[Option<HitBoost>; 2]) -> bool {
    boosts.iter().all(Option::is_none)
}

/// How a strike came about, if a stance made it differ from the usual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StrikeReaction {
    /// It would have hit, but its target deflected it: it missed.
    Deflected,
    /// The strike back of a unit that deflected the strike before it.
    StrikeBack,
}

/// Both sides' numbers once a first-hit debuff is on the defender. Their
/// `strikes` are the forecast's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AfterFirstHit {
    /// The attacker's numbers.
    pub attacker: SideForecast,
    /// The defender's numbers, if it counters.
    pub defender: Option<SideForecast>,
}

impl Forecast {
    /// Sets [`Self::after_first_hit`] from `debuffed`, this combat's forecast
    /// with the debuff on the defender, keeping this forecast's strikes.
    pub fn set_after_first_hit(&mut self, debuffed: &Forecast) {
        let defender = self.defender.zip(debuffed.defender);
        self.after_first_hit = Some(AfterFirstHit {
            attacker: SideForecast {
                strikes: self.attacker.strikes,
                ..debuffed.attacker
            },
            defender: defender.map(|(now, after)| SideForecast {
                strikes: now.strikes,
                ..after
            }),
        });
    }

    /// `by`'s numbers for a strike, once the attacker has hit or before
    /// (`None`: a defender that doesn't counter).
    pub fn numbers(&self, by: Side, attacker_has_hit: bool) -> Option<SideForecast> {
        let after = self.after_first_hit.filter(|_| attacker_has_hit);
        match by {
            Side::Attacker => Some(after.map_or(self.attacker, |a| a.attacker)),
            Side::Defender => after.map_or(self.defender, |a| a.defender),
        }
    }

    /// The damage of the attacker's strikes if every one hits (no crit),
    /// its first hit's pair reaction included.
    pub fn attacker_all_hit(&self) -> StatValue {
        let first = self.boosted(Side::Attacker, self.attacker.damage);
        self.after_first_hit.map_or_else(
            || self.attacker.all_hit() - self.attacker.damage + first,
            |a| a.attacker.all_hit() - a.attacker.damage + first,
        )
    }

    /// `damage`, a hit of `by` that is its first to land, with its pair
    /// reaction's boost ([`Reactions::boosts`]).
    pub fn boosted(&self, by: Side, damage: StatValue) -> StatValue {
        let i = match by {
            Side::Attacker => 0,
            Side::Defender => 1,
        };
        self.reactions.boosts[i].map_or(damage, |b| b.apply(damage))
    }
}

/// The forecast of `attacker` attacking `defender` from `distance` tiles, or
/// `None` if the attacker has no weapon or the defender is out of its range.
pub fn forecast(
    rules: &CombatRules,
    attacker: &CombatantInput,
    defender: &CombatantInput,
    distance: u32,
) -> Option<Forecast> {
    let can_strike = |c: &CombatantInput| c.weapon.as_ref().is_some_and(|w| w.in_range(distance));
    if !can_strike(attacker) {
        return None;
    }
    let diff = attacker.attack_speed(rules) - defender.attack_speed(rules);
    let attacker_side = side(rules, attacker, defender, diff)?;
    let defender_side = if can_strike(defender) {
        side(rules, defender, attacker, -diff)
    } else {
        None
    };
    Some(Forecast {
        attacker: attacker_side,
        defender: defender_side,
        reactions: Reactions::default(),
        after_first_hit: None,
    })
}

/// `a`'s numbers striking `b`; `diff` is `AS_a - AS_b`.
fn side(
    rules: &CombatRules,
    a: &CombatantInput,
    b: &CombatantInput,
    diff: StatValue,
) -> Option<SideForecast> {
    let weapon = a.weapon.as_ref()?;
    let affinity = b.affinity_to(weapon);

    let tag_mult = weapon
        .effective
        .iter()
        .copied()
        .chain(match weapon.trait_ {
            WeaponTrait::Effective(tag, mult) => Some((tag, mult)),
            _ => None,
        })
        .filter(|&(tag, _)| b.tags.has(tag))
        .map(|(_, mult)| mult)
        .max();
    let weak_mult = (affinity == Some(Affinity::Weak)).then_some(rules.weak_multiplier);
    let eff_mult = tag_mult.max(weak_mult).unwrap_or(1).max(1);

    let might = a.might(rules)?;
    let mitigation = match weapon.damage_type {
        DamageType::Physical => MitigationStat::Def,
        DamageType::Magical => MitigationStat::Res,
    };
    let power_stat = a.power_stat(weapon);
    let mitigation_stat = match a.mods.mitigation.unwrap_or(mitigation) {
        MitigationStat::Def => b.stats.def,
        MitigationStat::Res => b.stats.res,
    };
    let power = power_stat + might * StatValue::from(eff_mult);
    let pierced = mitigation_stat - a.mods.pierce.clamp(0, mitigation_stat.max(0));
    let mitigation = pierced + b.terrain_defense(a.mods.ignore_terrain);
    let mut damage = (power - mitigation).max(0);
    if affinity == Some(Affinity::Resist) {
        damage /= rules.resist_divisor;
    }
    if let WeaponTrait::AxeMinDamage(min) = weapon.trait_ {
        damage = damage.max(min);
    }
    let followup_damage = if weapon.trait_ == WeaponTrait::SwordFollowUp {
        let (num, den) = a.mods.sword_followup.unwrap_or(rules.sword_followup);
        damage * num / den.max(1)
    } else {
        damage
    };

    let hit = a.own_hit(rules)? + b.mods.hit_taken - b.avoid(rules, a.mods.ignore_terrain);
    let crit = if affinity == Some(Affinity::Absorb) {
        0
    } else {
        let crit =
            a.own_crit(rules)? - b.stats.dex / rules.crit_avoid_dex_divisor + b.mods.crit_taken;
        if a.mods.double_crit { crit * 2 } else { crit }
    };
    let strikes = if a.mods.single_strike {
        1
    } else {
        rules
            .strikes(diff, b.attack_speed(rules))
            .saturating_add(a.mods.extra_strikes)
            .min(rules.max_strikes())
    };

    Some(SideForecast {
        damage,
        followup_damage,
        hit: percent(hit),
        crit: percent(crit),
        strikes,
        cascade: a.mods.cascade,
        effective: eff_mult > 1,
        broken: weapon.broken,
        affinity,
    })
}

fn percent(value: StatValue) -> u8 {
    u8::try_from(value.clamp(0, 100)).unwrap_or(0)
}

/// Which side of the combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    /// The unit that started the combat.
    Attacker,
    /// The unit that was attacked.
    Defender,
}

/// A unit's current and max HP going into combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CombatHp {
    /// Current HP.
    pub current: StatValue,
    /// Max HP (caps Absorb healing).
    pub max: StatValue,
}

/// One strike of a resolved combat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Strike {
    /// Who struck.
    pub by: Side,
    /// Whether it hit.
    pub hit: bool,
    /// Whether it crit (only on a hit).
    pub crit: bool,
    /// The strike's damage (crit included) if it hit, else 0. For an
    /// Absorb strike, the healing before the max-HP cap.
    pub damage: StatValue,
    /// Whether it healed the target (Absorb) instead of hurting it.
    pub healed: bool,
    /// A Deflect's miss or strike back, if it is one.
    #[serde(default)]
    pub reaction: Option<StrikeReaction>,
    /// The target's HP after the strike.
    pub target_hp_after: StatValue,
}

/// The result of a resolved combat.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CombatOutcome {
    /// Every strike, in order.
    pub strikes: Vec<Strike>,
    /// The attacker's HP at the end.
    pub attacker_hp: StatValue,
    /// The defender's HP at the end.
    pub defender_hp: StatValue,
}

/// The 2RN ("true hit") roll: two rolls, a hit iff `r1 + r2 < 2 * hit`.
/// Always takes exactly two rolls.
pub fn roll_hit(rng: &mut impl RandomSource, hit: u8) -> bool {
    let r1 = u32::from(rng.roll_percent());
    let r2 = u32::from(rng.roll_percent());
    r1 + r2 < 2 * u32::from(hit)
}

/// The order of `forecast`'s strikes if nobody falls: attacker, defender
/// (if it counters; first with Riposte, [`Reactions::defender_first`]),
/// then the strikes 2..N, alternating attacker first if both sides have
/// some. A Deflect's strike back isn't in it.
pub fn strike_order(forecast: &Forecast) -> Vec<Side> {
    let mut order = vec![Side::Attacker];
    if forecast.defender.is_some() {
        if forecast.reactions.defender_first {
            order.insert(0, Side::Defender);
        } else {
            order.push(Side::Defender);
        }
    }
    let extra = |s: Option<SideForecast>| s.map_or(0, |s| s.strikes.saturating_sub(1));
    let (a_extra, d_extra) = (extra(Some(forecast.attacker)), extra(forecast.defender));
    for i in 0..a_extra.max(d_extra) {
        if i < a_extra {
            order.push(Side::Attacker);
        }
        if i < d_extra {
            order.push(Side::Defender);
        }
    }
    order
}

/// Who strikes whom: `(striker, target)` indices into `[attacker,
/// defender]`, and the striker's numbers (`None`: a defender that doesn't
/// counter).
pub(crate) fn striker(
    forecast: &Forecast,
    by: Side,
    attacker_has_hit: bool,
) -> Option<(usize, usize, SideForecast)> {
    let numbers = forecast.numbers(by, attacker_has_hit)?;
    Some(match by {
        Side::Attacker => (0, 1, numbers),
        Side::Defender => (1, 0, numbers),
    })
}

/// A strike's damage before a crit: the first strike's, or the follow-up
/// damage from a side's second strike on, plus Cascade's bonus for the
/// `hits` the side has landed so far.
pub(crate) fn base_damage(numbers: &SideForecast, nth: u8, hits: u8) -> StatValue {
    let base = if nth > 1 {
        numbers.followup_damage
    } else {
        numbers.damage
    };
    base + numbers.cascade * StatValue::from(hits)
}

/// `target` after taking (or, for Absorb, being healed by) `damage`.
pub(crate) fn take(target: &mut CombatHp, damage: StatValue, healed: bool) {
    target.current = if healed {
        (target.current + damage).min(target.max)
    } else {
        (target.current - damage).max(0)
    };
}

/// Plays out `forecast` with `rng`: strikes in [`strike_order`], stopping
/// when a unit reaches 0 HP, with a Deflect's miss and strike back (the
/// module docs).
pub fn resolve(
    rules: &CombatRules,
    forecast: &Forecast,
    attacker: CombatHp,
    defender: CombatHp,
    rng: &mut impl RandomSource,
) -> CombatOutcome {
    let order = strike_order(forecast);
    let mut hp = [attacker, defender];
    let mut struck = [0u8; 2];
    let mut landed = [0u8; 2];
    // Whether each side's pair reaction boost is spent (its first hit).
    let mut reacted = [false; 2];
    let mut deflects = forecast.reactions.deflects;
    let mut strikes = Vec::with_capacity(order.len());
    for by in order {
        if hp[0].current <= 0 || hp[1].current <= 0 {
            break;
        }
        // A defender disarmed by the first hit has no counters left.
        let Some((me, target, numbers)) = striker(forecast, by, landed[0] > 0) else {
            continue;
        };
        struck[me] += 1;
        let base = base_damage(&numbers, struck[me], landed[me]);
        let healed = numbers.affinity == Some(Affinity::Absorb);
        let hit = roll_hit(rng, numbers.hit);
        if hit && deflects[target] {
            deflects[target] = false;
            strikes.push(Strike {
                by,
                hit: false,
                crit: false,
                damage: 0,
                healed,
                reaction: Some(StrikeReaction::Deflected),
                target_hp_after: hp[target].current,
            });
            strikes.extend(strike_back(
                rules,
                forecast,
                me,
                landed[0] > 0,
                &mut hp,
                &mut reacted,
                rng,
            ));
            continue;
        }
        let base = boost_once(forecast, by, base, hit && !healed, &mut reacted[me]);
        landed[me] += u8::from(hit);
        let crit = hit && rng.roll_percent() < numbers.crit;
        let damage = match (hit, crit) {
            (false, _) => 0,
            (true, false) => base,
            (true, true) => base * rules.crit_multiplier,
        };
        let t = &mut hp[target];
        take(t, damage, healed);
        strikes.push(Strike {
            by,
            hit,
            crit,
            damage,
            healed,
            reaction: None,
            target_hp_after: t.current,
        });
    }
    CombatOutcome {
        strikes,
        attacker_hp: hp[0].current,
        defender_hp: hp[1].current,
    }
}

/// `damage` of a hit by `by`, boosted by its pair reaction
/// ([`Reactions::boosts`]) if it `lands` and the boost isn't `spent` yet,
/// which it then is.
fn boost_once(
    forecast: &Forecast,
    by: Side,
    damage: StatValue,
    lands: bool,
    spent: &mut bool,
) -> StatValue {
    if !lands || *spent {
        return damage;
    }
    *spent = true;
    forecast.boosted(by, damage)
}

/// The strike back of the side that deflected a strike by side `me`
/// (`hp` and whether each side's reaction boost is spent, `reacted`, are
/// `[attacker, defender]`), if it has numbers in `forecast`.
fn strike_back(
    rules: &CombatRules,
    forecast: &Forecast,
    me: usize,
    attacker_has_hit: bool,
    hp: &mut [CombatHp; 2],
    reacted: &mut [bool; 2],
    rng: &mut impl RandomSource,
) -> Option<Strike> {
    let by = if me == 0 {
        Side::Defender
    } else {
        Side::Attacker
    };
    let numbers = forecast.numbers(by, attacker_has_hit)?;
    let healed = numbers.affinity == Some(Affinity::Absorb);
    let hit = roll_hit(rng, numbers.hit);
    let base = boost_once(
        forecast,
        by,
        numbers.damage,
        hit && !healed,
        &mut reacted[1 - me],
    );
    let crit = hit && rng.roll_percent() < numbers.crit;
    let damage = match (hit, crit) {
        (false, _) => 0,
        (true, false) => base,
        (true, true) => base * rules.crit_multiplier,
    };
    let t = &mut hp[me];
    take(t, damage, healed);
    Some(Strike {
        by,
        hit,
        crit,
        damage,
        healed,
        reaction: Some(StrikeReaction::StrikeBack),
        target_hp_after: t.current,
    })
}

/// One strike of a [`StrikePlan`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlannedStrike {
    /// Who strikes.
    pub by: Side,
    /// Its damage if it hits without a crit (for Absorb: the healing).
    pub damage: StatValue,
    /// Whether it heals the target (Absorb) instead of hurting it.
    pub healed: bool,
    /// A Deflect's miss (it changes no HP) or strike back, if it is one.
    #[serde(default)]
    pub reaction: Option<StrikeReaction>,
    /// The target's HP after it, if every strike so far hit.
    pub target_hp_after: StatValue,
    /// Whether a unit has already fallen by then, so the strike only
    /// happens if an earlier one misses. It changes no HP in the plan.
    pub after_a_fall: bool,
}

impl PlannedStrike {
    /// Whether this strike makes its target fall, if every strike hits.
    pub fn kills(&self) -> bool {
        !self.after_a_fall && !self.healed && self.target_hp_after <= 0
    }
}

/// What a combat does if every strike hits and none crits (the forecast's
/// kill mark, `docs/design/look-and-feel.md`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct StrikePlan {
    /// Every strike of the forecast, in [`strike_order`], including those
    /// after a fall.
    pub strikes: Vec<PlannedStrike>,
    /// The attacker's HP when the combat would end.
    pub attacker_hp: StatValue,
    /// The defender's HP when the combat would end.
    pub defender_hp: StatValue,
}

/// `forecast` played out as if every strike hit and none crit: the same
/// order, damage and HP rules as [`resolve`], so a Deflect still turns the
/// first strike at its side into a miss and a strike back.
pub fn if_all_hit(forecast: &Forecast, attacker: CombatHp, defender: CombatHp) -> StrikePlan {
    let mut hp = [attacker, defender];
    let mut struck = [0u8; 2];
    let mut landed = [0u8; 2];
    let mut reacted = [false; 2];
    let mut deflects = forecast.reactions.deflects;
    let mut strikes = Vec::new();
    for by in strike_order(forecast) {
        let Some((me, target, numbers)) = striker(forecast, by, landed[0] > 0) else {
            continue;
        };
        struck[me] = struck[me].saturating_add(1);
        let damage = base_damage(&numbers, struck[me], landed[me]);
        let healed = numbers.affinity == Some(Affinity::Absorb);
        let after_a_fall = hp[0].current <= 0 || hp[1].current <= 0;
        if !after_a_fall && deflects[target] {
            deflects[target] = false;
            strikes.push(PlannedStrike {
                by,
                damage: 0,
                healed,
                reaction: Some(StrikeReaction::Deflected),
                target_hp_after: hp[target].current,
                after_a_fall,
            });
            let back = if me == 0 {
                Side::Defender
            } else {
                Side::Attacker
            };
            if let Some(numbers) = forecast.numbers(back, landed[0] > 0) {
                let healed = numbers.affinity == Some(Affinity::Absorb);
                let damage = boost_once(
                    forecast,
                    back,
                    numbers.damage,
                    !healed,
                    &mut reacted[1 - me],
                );
                take(&mut hp[me], damage, healed);
                strikes.push(PlannedStrike {
                    by: back,
                    damage,
                    healed,
                    reaction: Some(StrikeReaction::StrikeBack),
                    target_hp_after: hp[me].current,
                    after_a_fall,
                });
            }
            continue;
        }
        let damage = boost_once(forecast, by, damage, !healed, &mut reacted[me]);
        landed[me] = landed[me].saturating_add(1);
        if !after_a_fall {
            take(&mut hp[target], damage, healed);
        }
        strikes.push(PlannedStrike {
            by,
            damage,
            healed,
            reaction: None,
            target_hp_after: hp[target].current,
            after_a_fall,
        });
    }
    StrikePlan {
        strikes,
        attacker_hp: hp[0].current,
        defender_hp: hp[1].current,
    }
}

#[cfg(test)]
mod tests;
