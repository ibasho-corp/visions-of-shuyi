//! The attack forecast (ticket 0404, `docs/design/look-and-feel.md` →
//! *Attack forecast*): while a target is chosen it replaces the side panel.
//! Both sides' names, weapons, HP (and what each would have left if every
//! strike hit), hit and crit; then every strike in the order it happens,
//! the strike that kills, and each side's total; then one row per strike
//! of the art at a unit (Line Pierce's, an area art's, Chain Strike's
//! allies'; ticket 0327). A spell's element against
//! the target's affinity (0410) is marked: as effective on the strikes for
//! Weak (as any effective attack), `(resist)` or `heals N` for the
//! striker. A strike effective by its weapon kind's trait gets a note that
//! says why (`Spear ×2 vs Mounted`, ticket 0489). The reactions it would
//! set off come first among the notes, a row per part
//! (`forecast/reactions.rs`, ticket 1440). All numbers come from [`AttackPreview`]; nothing is computed
//! here. [`view`] says what it shows; the battle skin paints it
//! (ADR-0054).

use crate::prelude::*;
use trpg_core::{
    Affinity, ArtNote, AttackPreview, BattleState, Equipped, PlannedStrike, Side, SideForecast,
    StatKind, StatValue, Unit, UnitId, UnitTag, WeaponKind, WeaponTrait,
};

use super::art_list::{art_name, hits_text, note_text, trait_text};
use super::attack::{Targeting, spell_uses, weapon_durability};
use super::info::stat_name;
use super::skills::{kind_name, skill_name};
use super::view::{
    ForecastHp, ForecastSideView, ForecastView, LeftView, SkillLineView, StrikeView, StruckView,
    TotalView,
};
use crate::words::Words;

/// What is left of what a side fights with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Left {
    /// A weapon's durability left and max (broken at 0).
    Durability(u32, u32),
    /// A spell's uses left and per battle.
    Uses(u32, u32),
}

/// What a side fights with.
#[derive(Default)]
struct Arms {
    /// Its name (empty with nothing).
    name: String,
    /// A weapon's short name, if it has one.
    short: Option<String>,
    /// What is left of it.
    left: Option<Left>,
}

/// What `unit` fights with when it uses `with` (a weapon's slot or a
/// spell; nothing for `None`).
fn arms((state, words): (&BattleState, Words<'_>), unit: &Unit, with: Option<&Equipped>) -> Arms {
    let short = |slot: usize| {
        let def = &unit.loadout.weapon(slot)?.def;
        words.short_name(def, state.items()).map(str::to_owned)
    };
    let found = match with {
        Some(Equipped::Weapon(slot)) => {
            weapon_durability(state, words, unit.id, *slot).map(|(name, left, max)| Arms {
                name,
                short: short(*slot),
                left: Some(Left::Durability(left, max)),
            })
        }
        Some(Equipped::Spell(id)) => {
            spell_uses(state, words, unit.id, id).map(|(name, left, max)| Arms {
                name,
                short: None,
                left: Some(Left::Uses(left, max)),
            })
        }
        None => None,
    };
    found.unwrap_or_default()
}

/// The marker for the target's affinity to a side's attack: `(resist)`, or
/// `heals 9` for Absorb (`n.damage` is then the HP a hit heals). Weak has
/// none of its own: its strikes are marked effective.
pub fn affinity_text(words: Words<'_>, n: &SideForecast) -> Option<String> {
    match n.affinity? {
        Affinity::Weak => None,
        Affinity::Resist => Some(words.text("battle.forecast.resist").to_owned()),
        Affinity::Absorb => Some(words.text_with("battle.forecast.heals", &[("n", &n.damage)])),
    }
}

/// What the forecast of `t` shows, or `None` if its attacker or target
/// is gone.
pub fn view((state, words): (&BattleState, Words<'_>), t: &Targeting) -> Option<ForecastView> {
    let attacker = state.unit(t.sel.unit)?;
    let target = state.unit(t.target())?;
    let p = &t.preview;
    let attacker_side = Column {
        unit: attacker,
        arms: arms((state, words), attacker, Some(&t.with)),
        numbers: Some(p.forecast.attacker),
        hp_after: p.plan.attacker_hp,
        by: Side::Attacker,
    };
    let target_side = Column {
        unit: target,
        arms: arms((state, words), target, target.loadout.equipped.as_ref()),
        numbers: p.forecast.defender,
        hp_after: p.plan.defender_hp,
        by: Side::Defender,
    };
    let no_counter = p
        .forecast
        .defender
        .is_none()
        .then(|| words.text("battle.forecast.no_counter").to_owned());
    // The reactions first: they change what the numbers mean (1440).
    let mut notes = reactions::reaction_notes((state, words), p, attacker.id);
    notes.extend(self::notes(words, p));
    for effect in kind_effects(state, t) {
        let note = effect_note((state, words), effect);
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    notes.extend(passive_note((state, words), attacker, Some(&t.with)));
    if p.forecast.defender.is_some() {
        let with = target.loadout.equipped.as_ref();
        notes.extend(passive_note((state, words), target, with));
    }
    Some(ForecastView {
        title: words.text("battle.forecast.title").to_owned(),
        skill: skill_line((state, words), p),
        sides: [
            side_view(words, p, attacker_side),
            side_view(words, p, target_side),
        ],
        hp_name: stat_name(words, StatKind::Hp).to_owned(),
        hit_name: words.text("battle.forecast.hit").to_owned(),
        crit_name: words.text("battle.forecast.crit").to_owned(),
        strikes: strikes(words, p),
        no_counter,
        total_name: words.text("battle.forecast.total").to_owned(),
        struck: struck((state, words), attacker.id, p),
        notes,
        tiles: [t.sel.dest(), target.pos],
        swap: None,
    })
}

/// A weapon kind's trait making a strike effective (ticket 0489): the
/// kind, and the tag and multiplier of its trait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindEffect {
    /// The weapon kind.
    pub kind: WeaponKind,
    /// The tag the target has.
    pub tag: UnitTag,
    /// What the weapon's might is multiplied by.
    pub mult: u8,
}

/// The strikes of `t`'s forecast made effective by their weapon kind's
/// trait (a spear on a mounted unit, a bow on a flying one): the
/// attacker's, then the target's counter if it has one. A spell's element
/// is not a weapon kind, so a Weak target adds none.
pub fn kind_effects(state: &BattleState, t: &Targeting) -> Vec<KindEffect> {
    let (Some(attacker), Some(target)) = (state.unit(t.sel.unit), state.unit(t.target())) else {
        return Vec::new();
    };
    let mut effects = Vec::new();
    effects.extend(kind_effect(state, attacker, Some(&t.with), target));
    if t.preview.forecast.defender.is_some() {
        let with = target.loadout.equipped.as_ref();
        effects.extend(kind_effect(state, target, with, attacker));
    }
    effects
}

/// The trait of the kind of weapon `unit` strikes `target` with (`with`),
/// if it is effective against `target`'s class.
fn kind_effect(
    state: &BattleState,
    unit: &Unit,
    with: Option<&Equipped>,
    target: &Unit,
) -> Option<KindEffect> {
    let Some(Equipped::Weapon(slot)) = with else {
        return None;
    };
    let kind = state.items().weapon(&unit.loadout.weapon(*slot)?.def)?.kind;
    let WeaponTrait::Effective(tag, mult) = state.items().trait_of(kind) else {
        return None;
    };
    let tags = target.tags(state.classes().get(&target.class)?);
    tags.has(tag).then_some(KindEffect { kind, tag, mult })
}

/// The note of `effect`: `Spear ×2 vs Mounted`.
fn effect_note((state, words): (&BattleState, Words<'_>), effect: KindEffect) -> String {
    let what = WeaponTrait::Effective(effect.tag, effect.mult);
    let trait_ = trait_text(words, &state.items().combat_rules(), what).unwrap_or_default();
    words.text_with(
        "battle.forecast.kind_trait",
        &[("kind", &kind_name(words, effect.kind)), ("trait", &trait_)],
    )
}

/// The rows of the art's strikes at units: the unit struck (an ally's
/// strike shows the ally), the hit and the struck unit's HP before and
/// after a hit.
fn struck(
    (state, words): (&BattleState, Words<'_>),
    attacker: UnitId,
    p: &AttackPreview,
) -> Vec<StruckView> {
    p.strikes
        .iter()
        .filter_map(|s| {
            let shown = if s.by == attacker { s.at } else { s.by };
            let unit = state.unit(shown)?;
            Some(StruckView {
                name: words.unit(unit).to_owned(),
                faction: unit.faction,
                hit: s.numbers.hit,
                hp: s.hp,
                effective: s.numbers.effective,
            })
        })
        .collect()
}

/// The art's effects that aren't numbers (`pierces`, `pins: Mov −3`…).
/// `no counter` already shows in the target's column, so it isn't
/// repeated.
fn notes(words: Words<'_>, p: &AttackPreview) -> Vec<String> {
    p.notes
        .iter()
        .filter(|n| **n != ArtNote::NoCounter)
        .map(|n| note_text(words, n))
        .collect()
}

/// The passive of the weapon `unit` strikes with (`with`), if it has
/// one: `moonlit: hits Res`.
fn passive_note(
    (state, words): (&BattleState, Words<'_>),
    unit: &Unit,
    with: Option<&Equipped>,
) -> Option<String> {
    let Some(Equipped::Weapon(slot)) = with else {
        return None;
    };
    let id = &unit.loadout.weapon(*slot)?.def;
    let passive = state.items().weapon(id)?.passive()?;
    let name = words.passive(id, state.items())?.to_lowercase();
    let effect = hits_text(words, passive.mitigation?);
    Some(words.text_with(
        "battle.forecast.passive",
        &[("name", &name), ("effect", &effect)],
    ))
}

/// The chosen art's or combat active's line: its name and the weapon's
/// durability before and after.
fn skill_line(
    (state, words): (&BattleState, Words<'_>),
    p: &AttackPreview,
) -> Option<SkillLineView> {
    let name = match (&p.art, &p.active) {
        (Some(art), _) => art_name(state, words, art),
        (None, Some(skill)) => skill_name(state, words, skill),
        (None, None) => return None,
    };
    Some(SkillLineView {
        name,
        durability: p.durability,
    })
}

/// One side of the forecast, as [`side_view`] reads it.
struct Column<'a> {
    /// The unit.
    unit: &'a Unit,
    /// What it fights with.
    arms: Arms,
    /// Its numbers (`None`: it can't strike back).
    numbers: Option<SideForecast>,
    /// Its HP if every strike hit.
    hp_after: StatValue,
    /// Which side it is.
    by: Side,
}

/// One side's block: name, weapon or spell, its durability or uses (or
/// that it is broken), HP, hit, crit, affinity marker and total.
fn side_view(words: Words<'_>, p: &AttackPreview, side: Column<'_>) -> ForecastSideView {
    let (unit, numbers) = (side.unit, side.numbers);
    let broken =
        numbers.is_some_and(|n| n.broken) || matches!(side.arms.left, Some(Left::Durability(0, _)));
    let left = if broken {
        Some(LeftView::Broken(
            words.text("battle.forecast.broken").to_owned(),
        ))
    } else {
        side.arms
            .left
            .map(
                |(Left::Durability(left, max) | Left::Uses(left, max))| LeftView::Count {
                    left,
                    max,
                },
            )
    };
    let total = numbers.map(|_| {
        let mine = p.plan.strikes.iter().filter(|s| s.by == side.by);
        TotalView {
            damage: mine.clone().map(|s| s.damage).sum(),
            strikes: mine.count(),
        }
    });
    ForecastSideView {
        name: words.unit(unit).to_owned(),
        faction: unit.faction,
        // check-text: not a data name (`arms` named it through `words`)
        weapon: side.arms.name,
        short: side.arms.short,
        left,
        hp: ForecastHp {
            now: unit.hp,
            after: side.hp_after,
            max: unit.stats.hp,
        },
        hit: numbers.map(|n| n.hit),
        crit: numbers.map(|n| n.crit),
        affinity: numbers.as_ref().and_then(|n| affinity_text(words, n)),
        total,
    }
}

/// The strike list, in combat order: each strike's damage, whether it is
/// effective, kills, or comes after a kill.
fn strikes(words: Words<'_>, p: &AttackPreview) -> Vec<StrikeView> {
    p.plan
        .strikes
        .iter()
        .map(|s| {
            let numbers = match s.by {
                Side::Attacker => Some(p.forecast.attacker),
                Side::Defender => p.forecast.defender,
            };
            StrikeView {
                by: s.by,
                text: strike_text(words, s),
                effective: numbers.is_some_and(|f| f.effective),
                kills: s.kills(),
                after_a_fall: s.after_a_fall,
            }
        })
        .collect()
}

/// A strike's damage as listed: `8 dmg`, or `+9 hp` for an Absorb heal.
pub fn strike_text(words: Words<'_>, s: &PlannedStrike) -> String {
    if s.healed {
        words.text_with("battle.forecast.strike_heal", &[("n", &s.damage)])
    } else {
        let n = format!("{:>2}", s.damage);
        words.text_with("battle.forecast.strike", &[("n", &n)])
    }
}

mod reactions;
#[cfg(test)]
pub(crate) mod tests;

pub use reactions::reaction_name;
