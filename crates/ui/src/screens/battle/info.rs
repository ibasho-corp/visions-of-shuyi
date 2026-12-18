//! The unit info screen (ticket 0405): everything about one unit, over the
//! map and side panel. The character's portrait in its first (neutral)
//! expression (ticket 1295), an unnamed enemy's the shared soldier face
//! (ticket 1303), a placeholder for any other unit; then the unit's name,
//! level, EXP, HP and stats as plain numbers
//! (`Str 7`; no class caps, ticket 0423), and its loadout, spells and
//! skills. Under the weapon ranks, the class's elemental affinities
//! (`Fire  Weak`, ticket 0410), then its support partners and ranks
//! (`Mira  B`, ticket 1003: only the pairs with a rank gained).
//! [`view`] says what it shows; the battle skin paints it (ADR-0054).

use crate::prelude::*;

use alloc::collections::BTreeMap;
use trpg_content::Portrait;
use trpg_core::lead::LeadProfile;
use trpg_core::skill::effect_bonuses;
use trpg_core::{
    Affinity, BattleState, EffectSource, Element, Faction, StatKind, Stats, TimedEffect, Unit,
    UnitTags, WEAPON_SLOTS,
};

use super::art_list::art_name;
use super::art_list::{durability_text, trait_text};
use super::skills::{
    cost_text, effect_text, kind_name, skill_cost, skill_name, timed_text, until_text,
};
use super::view::{
    ElementLineView, GearView, InfoEffectView, InfoRankView, InfoSkillView, InfoSpellView,
    InfoStatView, InfoView, InfoWeaponView,
};
use crate::input::Action;
use crate::tips::view::FaceView;
use crate::widgets::wrap_step;
use crate::words::Words;
use trpg_content::Names;

/// The portrait of every unnamed enemy: the one shared soldier face Nick
/// picked in ticket 0706 ("soldier B"), "the one face of every unnamed
/// enemy" (`assets/portraits/README.md`). Bought art, in the private
/// repository only (ticket 1303).
// check-text: not a data name (a portrait id)
pub const UNNAMED_ENEMY_PORTRAIT: &str = "soldier";

/// The face the info screen shows of `unit` (ticket 1295): its
/// character's portrait (the lead's is the picked gender's), or for a
/// generic enemy the shared [`UNNAMED_ENEMY_PORTRAIT`] (ticket 1303), in
/// the portrait's first expression, its neutral one; `None` for a unit
/// with no portrait (a generic unit of another side, or a build without
/// the private portraits).
pub fn face(
    (portraits, lead): (&BTreeMap<String, Portrait>, &LeadProfile),
    unit: &Unit,
) -> Option<FaceView> {
    let id = match &unit.character {
        Some(c) => Some(c.0.as_str()),
        None => (unit.faction == Faction::Enemy).then_some(UNNAMED_ENEMY_PORTRAIT),
    };
    let (id, art) = super::progress::portrait_of(portraits, lead, id)?;
    Some(FaceView {
        portrait: id.to_owned(),
        // check-text: not a data name (an expression's)
        expression: art.pictures.first()?.name.clone(),
    })
}

/// The stat's short name, as the design docs write it.
pub fn stat_name(words: Words<'_>, kind: StatKind) -> &str {
    words.text(match kind {
        StatKind::Hp => "stat.hp",
        StatKind::Str => "stat.str",
        StatKind::Mag => "stat.mag",
        StatKind::Dex => "stat.dex",
        StatKind::Spd => "stat.spd",
        StatKind::Def => "stat.def",
        StatKind::Res => "stat.res",
        StatKind::Mov => "stat.mov",
    })
}

/// The class tags that are on, by name: `Mounted Flying`.
pub fn tag_names(words: Words<'_>, tags: UnitTags) -> Vec<&str> {
    [
        (tags.mounted, "class.tag.mounted"),
        (tags.flying, "class.tag.flying"),
        (tags.armored, "class.tag.armored"),
    ]
    .iter()
    .filter(|(on, _)| *on)
    .map(|&(_, key)| words.text(key))
    .collect()
}

/// The name of an element (`Fire`).
pub fn element_name(words: Words<'_>, element: Element) -> &str {
    words.text(match element {
        Element::Fire => "battle.element.fire",
        Element::Ice => "battle.element.ice",
        Element::Water => "battle.element.water",
        Element::Lightning => "battle.element.lightning",
        Element::Wind => "battle.element.wind",
        Element::Oil => "battle.element.oil",
        Element::None => "battle.element.none",
    })
}

/// What a class makes of an element (`Weak`).
fn affinity_name(words: Words<'_>, affinity: Affinity) -> &str {
    words.text(match affinity {
        Affinity::Weak => "battle.affinity.weak",
        Affinity::Resist => "battle.affinity.resist",
        Affinity::Absorb => "battle.affinity.absorb",
    })
}

/// The line of `unit`'s innate element, if it has one: `Element`, `Fire`
/// (1441).
pub fn element_line(words: Words<'_>, unit: &Unit) -> Option<ElementLineView> {
    let element = unit.element.filter(|&e| e != Element::None)?;
    Some(ElementLineView {
        element,
        label: words.text("battle.info.element").to_owned(),
        name: element_name(words, element).to_owned(),
    })
}

/// A gear bonus as text: its non-zero stats with their signs, `Def +8  Res -3`.
pub fn bonus_text(words: Words<'_>, bonus: &Stats) -> String {
    StatKind::ALL
        .iter()
        .filter(|&&k| bonus.get(k) != 0)
        .map(|&k| format!("{} {:+}", stat_name(words, k), bonus.get(k)))
        .collect::<Vec<_>>()
        .join("  ")
}

/// A class and a level on one line: `Knight  Lv 3`.
pub fn class_level(words: Words<'_>, class: &str, level: impl shuyi_ui::text::ToArg) -> String {
    words.text_with(
        "battle.class_level",
        &[("class", &class), ("level", &level)],
    )
}

/// A range as text: `1` or `1-2`.
pub(crate) fn range_text(min: u32, max: u32) -> String {
    if min == max {
        min.to_string()
    } else {
        format!("{min}-{max}")
    }
}

/// The stats unit info lists: the numbers a fight uses, gear included
/// (0484); only a timed effect marks a stat as raised or lowered.
fn listed_stats((state, words): (&BattleState, Words<'_>), unit: &Unit) -> Vec<InfoStatView> {
    let (shown, without_effects) = state.stat_card(unit).map_or_else(
        || (effect_bonuses(&unit.effects).apply(unit.stats), unit.stats),
        |card| (card.stats, card.without_effects),
    );
    StatKind::GROWABLE
        .into_iter()
        .filter(|&k| k != StatKind::Hp)
        .map(|kind| InfoStatView {
            name: stat_name(words, kind).to_owned(),
            value: shown.get(kind),
            changed: shown.get(kind) != without_effects.get(kind),
        })
        .collect()
}

/// What the info screen of `unit` of `state` shows.
pub fn view((state, words): (&BattleState, Words<'_>), unit: &Unit) -> InfoView {
    let class = state.classes().get(&unit.class);
    let class_name = words.class_of(&unit.class, state.classes());
    let at_cap = unit.level >= state.classes().level_cap;
    let movement = class.and_then(|c| {
        state
            .terrain()
            .movement_types
            .get(usize::from(unit.movement_type(c).0))
    });
    let tags = class.map_or_default(|c| unit.tags(c));
    let affinities = class.map_or_default(|c| c.affinities.as_slice());
    let listed = listed_stats((state, words), unit);
    let effects = unit
        .effects
        .iter()
        .map(|effect| InfoEffectView {
            name: effect_name(state, words, effect),
            mods: timed_text(words, &effect.mods),
            until: until_text(words, effect).to_owned(),
        })
        .collect();
    let text = |key| words.text(key).to_owned();
    let rules = state.items().combat_rules();
    InfoView {
        portrait: text("battle.portrait"),
        face: None,
        name: words.unit(unit).to_owned(),
        faction: unit.faction,
        class_level: class_level(words, class_name, unit.level),
        exp_name: text("battle.exp"),
        exp: (!at_cap).then_some(unit.exp),
        hp_name: stat_name(words, StatKind::Hp).to_owned(),
        hp: unit.hp,
        max: unit.stats.hp,
        stats_title: text("battle.info.stats"),
        stats: listed,
        effects_title: text("battle.info.effects"),
        effects,
        skills_title: text("battle.info.skills"),
        skills: skills(state, words, unit),
        mov_name: stat_name(words, StatKind::Mov).to_owned(),
        mov: unit.move_points(),
        movement: movement.cloned(),
        tags: tag_names(words, tags)
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ranks_title: text("battle.info.weapon_ranks"),
        ranks: unit
            .weapon_ranks
            .iter()
            .map(|(kind, rank)| InfoRankView {
                kind: kind_name(words, *kind).to_owned(),
                rank: format!("{rank:?}"),
                trait_: trait_text(words, &rules, state.items().trait_of(*kind)),
            })
            .collect(),
        element: element_line(words, unit),
        affinities_title: text("battle.info.affinities"),
        affinities: affinities
            .iter()
            .map(|&(element, affinity)| {
                let element = element_name(words, element).to_owned();
                (element, affinity_name(words, affinity).to_owned())
            })
            .collect(),
        supports_title: text("battle.info.supports"),
        supports: Vec::new(),
        weapons_title: text("battle.info.weapons"),
        equipped_mark: text("battle.info.mark.equipped"),
        weapons: weapons(state, words, unit),
        armour: GearView {
            title: text("battle.info.armour"),
            item: unit.loadout.armour.as_ref().and_then(|id| {
                let a = state.items().armour(id)?;
                let name = words.item(id, state.items()).to_owned();
                Some((name, bonus_text(words, &a.bonus)))
            }),
        },
        accessory: GearView {
            title: text("battle.info.accessory"),
            item: unit.loadout.accessory.as_ref().and_then(|id| {
                let a = state.items().accessory(id)?;
                let name = words.item(id, state.items()).to_owned();
                Some((name, bonus_text(words, &a.bonus)))
            }),
        },
        spells_title: text("battle.info.spells"),
        spells: spells(state, words, unit),
        page: 0,
    }
}

/// The support partners of `unit` with a rank gained, and that rank
/// (`B`), in the support table's order: a partner on the map by its
/// unit's name, else by `names` (benched, or fallen).
pub fn supports(
    (state, words): (&BattleState, Words<'_>),
    names: &Names,
    unit: &Unit,
) -> Vec<(String, String)> {
    let Some(me) = &unit.character else {
        return Vec::new();
    };
    let table = state.support_table();
    let pairs = table.pairs().filter(|d| d.pair.has(me));
    pairs
        .filter_map(|def| {
            let rank = state.supports().rank(&def.pair)?;
            let [a, b] = def.pair.members();
            let partner = if a == me { b } else { a };
            let on_map = state
                .units()
                .iter()
                .find(|u| u.character.as_ref() == Some(partner));
            let name = on_map.map_or_else(|| words.name(names, &partner.0), |u| words.unit(u));
            Some((name.to_owned(), format!("{rank:?}")))
        })
        .collect()
}

/// The info screen's page after `action` on page `page` of `pages`: Left
/// and Right turn the pages, wrapping, on a skin that shows the screen a
/// page at a time (the Playdate's, ticket 1039). `None` if `action`
/// turns no page or there is only the one.
pub fn turn_page(action: Action, page: u8, pages: u8) -> Option<u8> {
    let forward = match action {
        Action::CursorRight => true,
        Action::CursorLeft => false,
        _ => return None,
    };
    (pages > 1).then(|| {
        let page = wrap_step(usize::from(page), usize::from(pages), forward);
        u8::try_from(page).unwrap_or(0)
    })
}

/// What gave a timed effect: a skill's or an art's id, or an element, as
/// a name.
fn effect_name(state: &BattleState, words: Words<'_>, effect: &TimedEffect) -> String {
    match &effect.source {
        EffectSource::Skill(id) => skill_name(state, words, id),
        EffectSource::Art(id) => art_name(state, words, id),
        EffectSource::Element(element) => element_name(words, *element).to_owned(),
        EffectSource::Reaction(id) => {
            super::forecast::reaction_name(words, &id.0).map_or_else(|| id.0.clone(), str::to_owned)
        }
    }
}

/// The skills the unit can use: passive (always on) or active, the cost
/// of an active (for a non-attack active its uses left this battle,
/// `2/3`), and what each does.
fn skills(state: &BattleState, words: Words<'_>, unit: &Unit) -> Vec<InfoSkillView> {
    unit.usable_skills(state.classes(), state.skills())
        .into_iter()
        .map(|skill| {
            let cost = skill_cost(skill);
            let mark = words.text(if cost.is_some() {
                "battle.info.mark.active"
            } else {
                "battle.info.mark.passive"
            });
            let left = unit.skill_uses.uses_left(&skill.id);
            InfoSkillView {
                mark: mark.to_owned(),
                name: words.skill(skill).to_owned(),
                cost: cost.map(|cost| cost_text(words, cost, left)),
                effect: effect_text(words, skill),
            }
        })
        .collect()
}

/// The weapon slots: each weapon, whether it is equipped, its durability
/// and numbers.
fn weapons(state: &BattleState, words: Words<'_>, unit: &Unit) -> Vec<Option<InfoWeaponView>> {
    let items = state.items();
    let loadout = &unit.loadout;
    (0..WEAPON_SLOTS)
        .map(|slot| {
            let inst = loadout.weapon(slot)?;
            let def = items.weapon(&inst.def)?;
            let numbers = words.text_with(
                "battle.info.weapon_numbers",
                &[
                    ("might", &def.might),
                    ("hit", &def.hit),
                    ("crit", &def.crit),
                    ("range", &range_text(def.min_range, def.max_range)),
                    ("weight", &def.weight),
                ],
            );
            Some(InfoWeaponView {
                name: words.item(&inst.def, items).to_owned(),
                equipped: loadout.equipped_slot() == Some(slot),
                broken: inst
                    .is_broken()
                    .then(|| durability_text(words, 0, def.durability)),
                left: inst.durability_left,
                max: def.durability,
                numbers,
            })
        })
        .collect()
}

/// The spells the unit has learned, with their uses left.
fn spells(state: &BattleState, words: Words<'_>, unit: &Unit) -> Vec<InfoSpellView> {
    unit.learned
        .iter()
        .filter_map(|id| state.spells().get(id))
        .map(|spell| InfoSpellView {
            name: words.spell(spell).to_owned(),
            equipped: unit.loadout.equipped_spell() == Some(&spell.id),
            left: unit.spells.uses_left(&spell.id),
            uses: spell.uses,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ticket 1185: Left and Right turn the pages, wrapping at both ends;
    /// other keys and a single page turn none.
    #[test]
    fn turn_page_wraps_at_both_ends() {
        use Action::{Confirm, CursorLeft, CursorRight};
        assert_eq!(turn_page(CursorRight, 0, 3), Some(1));
        assert_eq!(turn_page(CursorRight, 2, 3), Some(0), "last to first");
        assert_eq!(turn_page(CursorLeft, 0, 3), Some(2), "first to last");
        assert_eq!(turn_page(CursorLeft, 2, 3), Some(1));
        assert_eq!(turn_page(Confirm, 1, 3), None);
        assert_eq!(turn_page(CursorRight, 0, 1), None);
    }

    #[test]
    fn a_named_characters_face_is_its_portraits_neutral_one() {
        use crate::screen::tests::ctx;
        use crate::screens::battle::quick_battle;
        use trpg_core::CharacterId;
        use trpg_core::lead::{LEAD_ID, LeadGender};
        let c = ctx();
        let state = quick_battle(&c.game.content).unwrap();
        let portraits = &c.game.content.portraits;
        let face = |gender, unit: &Unit| {
            let lead = LeadProfile::new("Ren", gender);
            face((portraits, &lead), unit).map(|f| (f.portrait, f.expression))
        };
        let pair = |id: &str| Some((id.to_owned(), "neutral".to_owned()));
        let lord = state
            .units()
            .iter()
            .find(|u| u.character.is_some())
            .unwrap();
        let id = lord.character.as_ref().unwrap().0.clone();
        assert_eq!(face(LeadGender::Male, lord), pair(&id));
        let mut lead = lord.clone();
        lead.character = Some(CharacterId(LEAD_ID.into()));
        assert_eq!(face(LeadGender::Male, &lead), pair("lead_m"));
        assert_eq!(face(LeadGender::Female, &lead), pair("lead_f"));
        let generic = state
            .units()
            .iter()
            .find(|u| u.faction == Faction::Enemy && u.character.is_none())
            .unwrap();
        // The test content has no soldier portrait (1303): no face.
        assert_eq!(face(LeadGender::Male, generic), None);
        // A character with no portrait: no face, the placeholder.
        lead.character = Some(CharacterId("nobody".into()));
        assert_eq!(face(LeadGender::Male, &lead), None);
    }

    #[test]
    fn tags_elements_and_affinities_are_named() {
        let w = Words::ENGLISH;
        let all = UnitTags {
            mounted: true,
            flying: true,
            armored: true,
        };
        assert_eq!(tag_names(w, all), ["Mounted", "Flying", "Armored"]);
        assert_eq!(tag_names(w, UnitTags::default()), Vec::<&str>::new());
        let flier = UnitTags {
            flying: true,
            ..UnitTags::default()
        };
        assert_eq!(tag_names(w, flier), ["Flying"]);
        assert_eq!(
            [Element::Fire, Element::Ice, Element::None].map(|e| element_name(w, e)),
            ["Fire", "Ice", "None"]
        );
        assert_eq!(
            [Affinity::Weak, Affinity::Resist, Affinity::Absorb].map(|a| affinity_name(w, a)),
            ["Weak", "Resist", "Absorb"]
        );
        assert_eq!(class_level(w, "Knight", 3), "Knight  Lv 3");
    }

    #[test]
    fn stat_names_bonuses_and_ranges() {
        assert_eq!(
            StatKind::ALL.map(|kind| stat_name(Words::ENGLISH, kind)),
            ["HP", "Str", "Mag", "Dex", "Spd", "Def", "Res", "Mov"]
        );
        let mut bonus = Stats::default();
        assert_eq!(bonus_text(Words::ENGLISH, &bonus), "");
        bonus.def = 2;
        bonus.res = 1;
        assert_eq!(bonus_text(Words::ENGLISH, &bonus), "Def +2  Res +1");
        assert_eq!(
            (range_text(1, 1), range_text(1, 2)),
            ("1".into(), "1-2".into())
        );
    }

    #[test]
    fn a_negative_bonus_reads_minus_not_plus_minus() {
        let bonus = Stats {
            def: 8,
            res: -3,
            ..Stats::default()
        };
        assert_eq!(bonus_text(Words::ENGLISH, &bonus), "Def +8  Res -3");
    }

    #[test]
    fn the_view_reads_the_unit_its_effects_and_its_loadout() {
        use trpg_core::{Phase, SkillId, TimedMods, UnitId};

        use crate::screen::tests::ctx;
        use crate::screens::battle::quick_battle;

        let c = ctx();
        let state = quick_battle(&c.game.content).unwrap();
        let mut lord = state.unit(UnitId(1)).unwrap().clone();
        let plain = view((&state, Words::ENGLISH), &lord);
        assert_eq!(
            (plain.name.as_str(), plain.hp, plain.max),
            ("Test Lord", lord.hp, lord.stats.hp)
        );
        assert_eq!(plain.exp, Some(lord.exp));
        assert_eq!(plain.mov, lord.move_points());
        assert_eq!(plain.stats.len(), 6);
        assert!(plain.stats.iter().all(|s| !s.changed), "{:?}", plain.stats);
        assert_eq!(
            plain.effects,
            [] as [crate::screens::battle::view::InfoEffectView; 0]
        );
        let equipped = lord.loadout.equipped_slot().unwrap();
        let weapons: Vec<bool> = plain.weapons.iter().flatten().map(|w| w.equipped).collect();
        assert_eq!(weapons.iter().filter(|&&e| e).count(), 1);
        assert!(plain.weapons[equipped].as_ref().is_some_and(|w| w.equipped));
        // A timed effect raises Def: shown raised and marked; the others
        // stay as they are.
        lord.effects.push(TimedEffect {
            source: EffectSource::Skill(SkillId::new("keen_edge")),
            mods: TimedMods {
                stats: vec![(StatKind::Def, 2)],
                ..TimedMods::default()
            },
            until: Phase::Player,
        });
        let raised = view((&state, Words::ENGLISH), &lord);
        let def = raised.stats.iter().find(|s| s.name == "Def").unwrap();
        // Its Leather Vest counts too, and isn't marked.
        let plain_def = plain.stats.iter().find(|s| s.name == "Def").unwrap();
        assert!(plain_def.value > lord.stats.def && !plain_def.changed);
        assert_eq!((def.value, def.changed), (plain_def.value + 2, true));
        let str_ = raised.stats.iter().find(|s| s.name == "Str").unwrap();
        assert_eq!((str_.value, str_.changed), (lord.stats.str, false));
        assert_eq!(raised.effects.len(), 1);
        assert_eq!(raised.effects[0].mods, "Def +2");
        // A pair reaction's effect is named by the reaction (1536).
        lord.effects[0].source =
            EffectSource::Reaction(trpg_core::element::ReactionId::new("brittle"));
        let brittle = view((&state, Words::ENGLISH), &lord);
        assert_eq!(brittle.effects[0].name, "Brittle");
        lord.effects[0].source = EffectSource::Reaction(trpg_core::element::ReactionId::new("odd"));
        assert_eq!(view((&state, Words::ENGLISH), &lord).effects[0].name, "odd");
        lord.effects.clear();
        // At the level cap: no EXP.
        lord.level = state.classes().level_cap;
        assert_eq!(view((&state, Words::ENGLISH), &lord).exp, None);
        // A broken weapon says so.
        if let Some(w) = lord.loadout.weapons[equipped].as_mut() {
            w.durability_left = 0;
        }
        let broken = view((&state, Words::ENGLISH), &lord);
        let shown = broken.weapons[equipped].as_ref().unwrap();
        assert_eq!((shown.broken.as_deref(), shown.left), (Some("broken"), 0));
    }
}
