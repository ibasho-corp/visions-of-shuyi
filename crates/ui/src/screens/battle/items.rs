//! The `Item` and `Equip` menus (ticket 0407): the battle pack grouped by
//! item, who each item can be used on, the equip list of a unit's weapons
//! and attack spells (0410), and the item target mode with its `HP 12 → 22` preview. Legality is the
//! core's ([`Command`]s it refuses change nothing); this module only decides
//! what to offer, so the player is never shown a use that heals nothing.

use crate::prelude::*;
use trpg_core::{
    BattleState, Command, ConsumableEffect, Equipped, ItemId, Pos, SpellDef, StatValue, Unit,
    UnitAction, UnitId, WEAPON_SLOTS,
};

use super::attack::{spell_uses, weapon_name};
use super::info::range_text;
use super::mode::{Line, Selection};
use crate::screens::pad_cells;
use crate::widgets::menu::{Menu, MenuItem, SuffixKind};
use crate::widgets::wrap_step;
use crate::words::Words;
use shuyi_assets::lang::text_width;

/// One line of the pack list: every copy of one consumable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackGroup {
    /// The item.
    pub item: ItemId,
    /// Index in the battle pack of its first copy (what `UseItem` sends).
    pub index: usize,
    /// How many copies the pack holds.
    pub count: usize,
    /// Who it can be used on: the unit itself and adjacent allies that are
    /// hurt, in `(y, x)` order of their tiles. Empty: the line is disabled.
    pub targets: Vec<UnitId>,
}

/// HP `effect` restores on a unit with `hp` of `max` HP.
pub fn heal_amount(effect: ConsumableEffect, hp: StatValue, max: StatValue) -> StatValue {
    let healed = match effect {
        ConsumableEffect::Heal(amount) => hp.saturating_add(amount.max(0)).min(max),
        ConsumableEffect::HealFull => max,
    };
    healed.max(hp) - hp
}

/// The units `unit` could use an item on from `dest`: itself and allies on
/// the four tiles around `dest`, that are hurt, in `(y, x)` order.
pub fn item_targets(state: &BattleState, unit: UnitId, dest: Pos) -> Vec<UnitId> {
    let Some(user) = state.unit(unit) else {
        return vec![];
    };
    let mut found: Vec<(Pos, UnitId)> = state
        .units()
        .iter()
        .filter(|u| {
            let near = u.id == unit || Pos::manhattan(dest, u.pos) == 1;
            near && !user.faction.is_hostile_to(u.faction) && u.hp < u.stats.hp
        })
        .map(|u| (if u.id == unit { dest } else { u.pos }, u.id))
        .collect();
    found.sort_by_key(|(p, _)| (p.y, p.x));
    found.into_iter().map(|(_, id)| id).collect()
}

/// The consumables of the pack grouped by id, in the order each first
/// appears, with who each could be used on from `dest`.
pub fn pack_groups(state: &BattleState, unit: UnitId, dest: Pos) -> Vec<PackGroup> {
    let mut groups: Vec<PackGroup> = vec![];
    for (index, id) in state.pack().items.iter().enumerate() {
        if state.items().consumable(id).is_none() {
            continue;
        }
        match groups.iter_mut().find(|g| &g.item == id) {
            Some(g) => g.count += 1,
            None => groups.push(PackGroup {
                item: id.clone(),
                index,
                count: 1,
                targets: vec![],
            }),
        }
    }
    let targets = item_targets(state, unit, dest);
    for g in &mut groups {
        // Every consumable so far heals, and `targets` are hurt units.
        g.targets.clone_from(&targets);
    }
    groups
}

/// Whether `Item` is enabled: some item in the pack can be used on someone.
pub fn can_use_item(groups: &[PackGroup]) -> bool {
    groups.iter().any(|g| !g.targets.is_empty())
}

/// `Pack 4/6`: how many items the pack holds of how many it could bring.
pub fn pack_header(state: &BattleState, words: Words<'_>) -> String {
    let (packed, cap) = (state.pack().items.len(), state.pack().cap);
    words.text_with("battle.pack.header", &[("packed", &packed), ("cap", &cap)])
}

/// What a consumable does, in a few words.
pub fn effect_text(words: Words<'_>, effect: ConsumableEffect) -> String {
    match effect {
        ConsumableEffect::Heal(n) => words.text_with("battle.item.heal", &[("n", &n)]),
        ConsumableEffect::HealFull => words.text("battle.item.heal_full").to_owned(),
    }
}

/// The name of item `id` (its id if the table lacks it).
fn item_name(state: &BattleState, words: Words<'_>, id: &ItemId) -> String {
    words.item(id, state.items()).to_owned()
}

/// The pack list: `Potion ×3  Restore 10 HP` per group.
pub fn pack_menu(state: &BattleState, words: Words<'_>, groups: &[PackGroup]) -> Menu<Line> {
    let name = |g: &PackGroup| item_name(state, words, &g.item);
    let widths = words.widths();
    let name_w = groups.iter().map(|g| text_width(&name(g), widths)).max();
    let items = groups
        .iter()
        .map(|g| {
            let effect = state
                .items()
                .consumable(&g.item)
                .map_or_default(|c| effect_text(words, c.effect));
            let name = pad_cells(&name(g), name_w.unwrap_or(0), widths);
            let text = format!("{name} ×{}  {effect}", g.count);
            MenuItem::new(text)
                .with_value(Line::Item(g.clone()))
                .with_enabled(!g.targets.is_empty())
        })
        .collect();
    Menu::new(items)
}

/// Picking who an item is used on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemTargeting {
    /// The unit using the item and its path (it stands at the path's end).
    pub sel: Selection,
    /// The pack list it was opened from (Cancel goes back to it).
    pub menu: Menu<Line>,
    /// The group being used.
    pub group: PackGroup,
    /// The target under the cursor, an index of the group's targets.
    pub index: usize,
}

impl ItemTargeting {
    /// Targeting for `group`, a line of `menu`, starting on the user if
    /// it is a target. `None` if the group has no target.
    pub fn new(sel: Selection, menu: Menu<Line>, group: PackGroup) -> Option<Self> {
        if group.targets.is_empty() {
            return None;
        }
        let index = group
            .targets
            .iter()
            .position(|&t| t == sel.unit)
            .unwrap_or(0);
        Some(Self {
            sel,
            menu,
            group,
            index,
        })
    }

    /// The group being used.
    fn used(&self) -> &PackGroup {
        // Its targets are never empty ([`Self::new`]).
        &self.group
    }

    /// The target under the cursor.
    pub fn target(&self) -> UnitId {
        self.used().targets[self.index]
    }

    /// Who the item can be used on.
    pub fn targets(&self) -> &[UnitId] {
        &self.used().targets
    }

    /// Moves to the next target (or the previous one), wrapping.
    pub fn cycle(&mut self, forward: bool) {
        self.index = wrap_step(self.index, self.used().targets.len(), forward);
    }

    /// The command that uses the item.
    pub fn command(&self) -> Command {
        Command::act(
            self.sel.unit,
            self.sel.dest(),
            UnitAction::UseItem {
                pack_index: self.used().index,
                target: self.target(),
            },
        )
        .mount(self.sel.mount_flag())
    }

    /// The name of the item being used (`Potion`).
    pub fn name(&self, state: &BattleState, words: Words<'_>) -> String {
        item_name(state, words, &self.used().item)
    }

    /// The preview line, e.g. `Potion on Rex: HP 12 → 22`.
    pub fn preview(&self, state: &BattleState, words: Words<'_>) -> String {
        let name = self.name(state, words);
        let Some(target) = state.unit(self.target()) else {
            return name;
        };
        let gain = self.heal(state).map_or(0, |(_, gain)| gain);
        heal_preview(words, &name, target, gain)
    }

    /// The unit the item is aimed at and the HP it would gain; `None`
    /// if the item isn't a consumable or the unit is gone.
    pub fn heal(&self, state: &BattleState) -> Option<(UnitId, StatValue)> {
        let target = state.unit(self.target())?;
        let effect = state.items().consumable(&self.used().item)?.effect;
        Some((target.id, heal_amount(effect, target.hp, target.stats.hp)))
    }
}

/// The preview line of healing `target` by `gain` with `what` (an item's
/// or a spell's name): `Potion on Rex: HP 12 → 22`.
pub fn heal_preview(words: Words<'_>, what: &str, target: &Unit, gain: StatValue) -> String {
    words.text_with(
        "battle.heal_preview",
        &[
            ("what", &what),
            ("unit", &words.unit(target)),
            ("hp", &target.hp),
            ("then", &(target.hp + gain)),
        ],
    )
}

/// A line of the equip list: a weapon slot or an attack spell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipChoice {
    /// What it equips.
    pub what: Equipped,
    /// Whether the unit can fight with it: a weapon it can wield, a spell
    /// with a use left (the others are dimmed and can't be chosen).
    pub usable: bool,
}

/// The filled weapon slots of `unit`, in slot order, then its attack spells
/// in id order.
pub fn equip_choices(state: &BattleState, unit: UnitId) -> Vec<EquipChoice> {
    let Some(u) = state.unit(unit) else {
        return vec![];
    };
    let Some(class) = state.classes().get(&u.class) else {
        return vec![];
    };
    let weapons = (0..WEAPON_SLOTS)
        .filter(|&slot| u.loadout.weapon(slot).is_some())
        .map(|slot| EquipChoice {
            what: Equipped::Weapon(slot),
            usable: u.usable_weapon(slot, class, state.items()).is_some(),
        });
    let attack = |id: &&trpg_core::SpellId| state.spells().get(id).is_some_and(SpellDef::is_attack);
    let spells = u.learned.iter().filter(attack).map(|id| EquipChoice {
        what: Equipped::Spell(id.clone()),
        usable: u.castable_attack(id, state.spells()).is_some(),
    });
    weapons.chain(spells).collect()
}

/// Whether `Equip` is enabled: at least two usable weapons or spells.
pub fn can_equip(choices: &[EquipChoice]) -> bool {
    choices.iter().filter(|c| c.usable).count() >= 2
}

/// The name of what a line equips (empty if the unit lacks it).
fn equip_name(state: &BattleState, words: Words<'_>, unit: UnitId, what: &Equipped) -> String {
    match what {
        Equipped::Weapon(slot) => weapon_name(state, words, unit, *slot),
        Equipped::Spell(spell) => {
            spell_uses(state, words, unit, spell).map_or_else(String::new, |(name, ..)| name)
        }
    }
}

/// The line of a weapon or spell: a marker if equipped, its name and stats
/// and durability (a spell's uses), e.g. `* Iron Sword  Mt 5 Hit 90 Crit 0
/// Wt 2 Rng1 20/20`.
fn equip_label(
    (state, words): (&BattleState, Words<'_>),
    unit: UnitId,
    what: &Equipped,
    name_w: usize,
) -> String {
    let Some(u) = state.unit(unit) else {
        return String::new();
    };
    // Name, combat numbers, and what is left of it.
    let found = match what {
        Equipped::Weapon(slot) => u.loadout.weapon(*slot).and_then(|copy| {
            let def = state.items().weapon(&copy.def)?;
            let left = (copy.durability_left, def.durability);
            let name = words.item(&copy.def, state.items()).to_owned();
            Some((name, state.items().weapon_stats(copy)?, left))
        }),
        Equipped::Spell(spell) => state.spells().get(spell).and_then(|def| {
            let left = u32::from(u.spells.uses_left(spell));
            Some((
                words.spell(def).to_owned(),
                def.weapon_stats()?,
                (left, u32::from(def.uses)),
            ))
        }),
    };
    let Some((name, numbers, (left, max))) = found else {
        return String::new();
    };
    let marker = if u.loadout.equipped.as_ref() == Some(what) {
        '*'
    } else {
        ' '
    };
    let name = format!("{marker} {}", pad_cells(&name, name_w, words.widths()));
    let (might, hit, crit, weight) = (
        format!("{:>2}", numbers.might),
        format!("{:>3}", numbers.hit),
        format!("{:>2}", numbers.crit),
        format!("{:>2}", numbers.weight),
    );
    words.text_with(
        "battle.equip.line",
        &[
            ("name", &name),
            ("might", &might),
            ("hit", &hit),
            ("crit", &crit),
            ("weight", &weight),
            ("range", &range_text(numbers.min_range, numbers.max_range)),
            ("left", &format!("{left:>2}")),
            ("max", &max),
        ],
    )
}

/// The equip list: one line per weapon or attack spell, the equipped one
/// marked and focused, unusable ones dimmed, broken weapons tagged in the
/// warning colour.
pub fn equip_menu(
    state: &BattleState,
    words: Words<'_>,
    unit: UnitId,
    choices: &[EquipChoice],
) -> Menu<Line> {
    let name_w = choices
        .iter()
        .map(|c| text_width(&equip_name(state, words, unit, &c.what), words.widths()))
        .max()
        .unwrap_or(0);
    let broken = |what: &Equipped| match what {
        Equipped::Weapon(slot) => state
            .unit(unit)
            .and_then(|u| u.loadout.weapon(*slot))
            .is_some_and(trpg_core::WeaponInstance::is_broken),
        Equipped::Spell(_) => false,
    };
    let items = choices
        .iter()
        .map(|c| {
            let label = equip_label((state, words), unit, &c.what, name_w);
            let item = MenuItem::new(label)
                .with_value(Line::Equip(c.clone()))
                .with_enabled(c.usable);
            if broken(&c.what) {
                item.with_suffix(words.text("battle.equip.broken"), SuffixKind::Warning)
            } else {
                item
            }
        })
        .collect();
    let equipped = state.unit(unit).and_then(|u| u.loadout.equipped.as_ref());
    let focus = choices
        .iter()
        .position(|c| Some(&c.what) == equipped)
        .unwrap_or(0);
    Menu::new(items).focused(focus)
}

/// The command that equips `what`.
pub fn equip_command(unit: UnitId, what: Equipped) -> Command {
    Command::Equip {
        unit,
        equipped: what,
    }
}
