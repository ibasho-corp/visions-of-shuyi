//! The arts menu of the attack flow (tickets 0414 and 0442,
//! `docs/design/combat-arts.md` → *The arts menu*): `Arts` in the action
//! menu lists the Combat Arts of the weapons the unit carries, then its
//! combat actives that swing a weapon, each with its cost and source. What
//! can't be used from there is dimmed with the reason. Every check is
//! [`BattleState::preview_attack`], so the menu never offers what the core
//! would refuse (ADR-0004). An art used as an action of its own (Overwatch,
//! ticket 0326) reads `ends action`, needs no target and is checked as its
//! `Act` ([`BattleState::check`]): it is chosen at once. A spell active is a line of the spell list
//! instead (`Fire + Overcast`, [`super::magic`]).

use crate::prelude::*;
use trpg_core::{
    ArtArea, ArtDef, ArtEffect, ArtId, ArtNote, BattleState, CastTarget, CombatMods, CombatRules,
    Command, CommandError, CostError, Equipped, Event, Faction, MitigationStat, Pos, PowerStat,
    SkillCost, SkillId, StatKind, Unit, UnitAction, UnitId, UnitTag, WEAPON_SLOTS, WeaponTrait,
};

use super::attack::{AttackFrom, spell_uses_of, weapon_durability_of};
use super::info::stat_name;
use super::mode::{Line, Selection};
use super::skills::{effect_text, mods_text, skill_cost, skill_name, timed_text};
use super::view::{MenuHeader, UsesView};
use crate::screens::pad_cells;
use crate::widgets::menu::{Menu, MenuItem, SuffixKind};
use crate::words::Words;
use shuyi_assets::lang::text_width;

/// What an attack is made with: the plain weapon, a Combat Art or a combat
/// active (one at most, `combat-arts.md`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Technique {
    /// A plain attack.
    #[default]
    Attack,
    /// A Combat Art.
    Art(ArtId),
    /// A combat active.
    Active(SkillId),
}

impl Technique {
    /// The attack on `target` with `with` (a weapon's slot, or an attack
    /// spell, which has no arts), using this.
    pub fn action(&self, target: UnitId, with: &Equipped) -> UnitAction {
        let (art, active) = match self {
            Technique::Attack => (None, None),
            Technique::Art(id) => (Some(id.clone()), None),
            Technique::Active(id) => (None, Some(id.clone())),
        };
        match with {
            Equipped::Weapon(slot) => UnitAction::Attack {
                target,
                slot: *slot,
                active,
                art,
            },
            Equipped::Spell(spell) => UnitAction::Cast {
                spell: spell.clone(),
                target: CastTarget::Unit(target),
                active,
            },
        }
    }

    /// Whether it is an art used as an action of its own, with no target
    /// (Overwatch).
    pub fn is_action(&self, state: &BattleState) -> bool {
        match self {
            Technique::Art(id) => state.arts().get(id).is_some_and(|a| a.effect.is_action()),
            Technique::Attack | Technique::Active(_) => false,
        }
    }

    /// Its name as the arts menu and the forecast show it (none for a
    /// plain attack).
    pub fn name(&self, state: &BattleState, words: Words<'_>) -> String {
        match self {
            Technique::Attack => String::new(),
            Technique::Art(id) => art_name(state, words, id),
            Technique::Active(id) => skill_name(state, words, id),
        }
    }

    /// What it does in a few words, as the menus describe the focused
    /// line: `plain attack`, the art's [`art_effect_text`] or the active's
    /// [`effect_text`] (empty if the table lacks it).
    pub fn effect_text(&self, state: &BattleState, words: Words<'_>) -> String {
        match self {
            Technique::Attack => words.text("battle.art.desc.attack").to_owned(),
            Technique::Art(id) => state
                .arts()
                .get(id)
                .map_or_default(|a| art_effect_text(words, a)),
            Technique::Active(id) => state
                .skills()
                .get(id)
                .map_or_default(|s| effect_text(words, s)),
        }
    }
}

/// The name of a class tag (`Mounted`).
fn tag_name(words: Words<'_>, tag: UnitTag) -> &str {
    words.text(match tag {
        UnitTag::Mounted => "class.tag.mounted",
        UnitTag::Flying => "class.tag.flying",
        UnitTag::Armored => "class.tag.armored",
    })
}

/// `×3 vs Mounted`: `mult` times the might against units tagged `tag`.
pub fn effective_text(words: Words<'_>, tag: UnitTag, mult: u8) -> String {
    let tag = tag_name(words, tag);
    words.text_with(
        "battle.art.desc.effective",
        &[("mult", &mult), ("tag", &tag)],
    )
}

/// What a weapon kind's trait does, in a few words (ticket 0489):
/// `follow-up ×6/5`, `×2 vs Mounted`, `min damage 5`, `+15 avo`; `None`
/// for no trait. The sword's ratio comes from `rules`.
pub fn trait_text(words: Words<'_>, rules: &CombatRules, trait_: WeaponTrait) -> Option<String> {
    Some(match trait_ {
        WeaponTrait::None => return None,
        WeaponTrait::SwordFollowUp => {
            let (num, den) = rules.sword_followup;
            words.text_with("battle.art.desc.followup", &[("num", &num), ("den", &den)])
        }
        WeaponTrait::Effective(tag, mult) => effective_text(words, tag, mult),
        WeaponTrait::AxeMinDamage(n) => words.text_with("battle.art.desc.axe_min", &[("n", &n)]),
        WeaponTrait::GauntletAvoid(n) => mods_text(
            words,
            &CombatMods {
                avoid: n,
                ..CombatMods::default()
            },
        ),
    })
}

/// An art's effect in a few words, built from its data: the number
/// changes first (`+10 hit`, `×3 vs Mounted`, `min range 1`), then what the
/// forecast's numbers don't show ([`note_text`], but `then strikes the
/// unit behind` for Line Pierce), apart by `; `.
pub fn art_effect_text(words: Words<'_>, art: &ArtDef) -> String {
    let e = &art.effect;
    let mut parts = vec![];
    if e.hit != 0 {
        let mods = CombatMods {
            hit: e.hit,
            ..CombatMods::default()
        };
        parts.push(mods_text(words, &mods));
    }
    if let Some((num, den)) = e.sword_followup {
        parts.push(words.text_with("battle.art.desc.followup", &[("num", &num), ("den", &den)]));
    }
    for &(tag, mult) in &e.effective {
        parts.push(effective_text(words, tag, mult));
    }
    if let Some(n) = e.axe_min_damage {
        parts.push(words.text_with("battle.art.desc.axe_min", &[("n", &n)]));
    }
    // An area's own words say where it reaches.
    if let Some(n) = e.min_range.filter(|_| e.area.is_none()) {
        parts.push(words.text_with("battle.art.desc.min_range", &[("n", &n)]));
    }
    if let Some(n) = e.max_range.filter(|_| e.area.is_none()) {
        parts.push(words.text_with("battle.art.desc.max_range", &[("n", &n)]));
    }
    if e.crit != 0 {
        parts.push(words.text_with("battle.art.desc.crit", &[("n", &e.crit)]));
    }
    if let Some(n) = e.axe_min_damage_max_hp_div {
        parts.push(words.text_with("battle.art.desc.axe_min_hp", &[("n", &n)]));
    }
    if e.cascade != 0 {
        parts.push(words.text_with("battle.art.desc.cascade", &[("n", &e.cascade)]));
    }
    if let Some((per, max)) = e.pack_might {
        parts.push(words.text_with("battle.art.desc.pack", &[("per", &per), ("max", &max)]));
    }
    if let Some(power) = e.power {
        parts.push(power_text(words, power));
    }
    if let Some(stat) = e.mitigation {
        parts.push(hits_text(words, stat));
    }
    let notes = e.notes();
    // Several debuffs of one size read as one (`lowers: Str, Def −4`).
    let same = e
        .on_first_hit
        .windows(2)
        .all(|w| w[0].amount == w[1].amount);
    let grouped = e.on_first_hit.len() > 1 && same;
    if grouped {
        let stats: Vec<_> = e
            .on_first_hit
            .iter()
            .map(|d| stat_name(words, d.stat))
            .collect();
        parts.push(words.text_with(
            "battle.art.note.lowers",
            &[
                ("stat", &stats.join(", ")),
                ("amount", &e.on_first_hit[0].amount),
            ],
        ));
    }
    parts.extend(notes.iter().filter_map(|note| match note {
        ArtNote::Pierces => Some(words.text("battle.art.desc.pierces").to_owned()),
        ArtNote::Area(area) => Some(area_text(words, *area, e)),
        ArtNote::Chain => Some(words.text("battle.art.desc.chain").to_owned()),
        ArtNote::Debuff(_) if grouped => None,
        _ => Some(note_text(words, note)),
    }));
    parts.join("; ")
}

/// What an area art strikes, for its description: `hits front and both
/// sides, no counter`, `hits a line of 3, no counter`, `at 2–3: hits
/// target and all beside it`.
fn area_text(words: Words<'_>, area: ArtArea, e: &ArtEffect) -> String {
    match area {
        ArtArea::Cleave => words.text("battle.art.desc.cleave").to_owned(),
        ArtArea::Line(n) => words.text_with("battle.art.desc.line", &[("n", &n)]),
        ArtArea::Burst => {
            let (min, max) = (e.min_range.unwrap_or(1), e.max_range.unwrap_or(1));
            words.text_with("battle.art.desc.burst", &[("min", &min), ("max", &max)])
        }
    }
}

/// `uses Str`, or `higher of Str/Mag`: the stat the power uses.
fn power_text(words: Words<'_>, power: PowerStat) -> String {
    let (str, mag) = (
        stat_name(words, StatKind::Str),
        stat_name(words, StatKind::Mag),
    );
    match power {
        PowerStat::Str => words.text_with("battle.art.desc.power", &[("stat", &str)]),
        PowerStat::Mag => words.text_with("battle.art.desc.power", &[("stat", &mag)]),
        PowerStat::Higher => {
            words.text_with("battle.art.desc.power_higher", &[("a", &str), ("b", &mag)])
        }
    }
}

/// `hits Res`: the stat that mitigates the strikes.
pub fn hits_text(words: Words<'_>, stat: MitigationStat) -> String {
    let stat = match stat {
        MitigationStat::Def => StatKind::Def,
        MitigationStat::Res => StatKind::Res,
    };
    words.text_with("battle.art.desc.hits", &[("stat", &stat_name(words, stat))])
}

/// The name of art `id` (its id if the table lacks it).
pub fn art_name(state: &BattleState, words: Words<'_>, id: &ArtId) -> String {
    let art = state.arts().get(id);
    art.map_or(id.0.as_str(), |a| words.art(a)).to_owned()
}

/// One line of the arts menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtLine {
    /// What the line attacks with.
    pub technique: Technique,
    /// The weapon slots it can attack someone with from there, in slot
    /// order. Empty: the line is dimmed.
    pub slots: Vec<usize>,
    /// The slot of the weapon its forecast opens with: the equipped weapon
    /// if that is one of `slots`, else the first of them; for a dimmed
    /// line, the weapon whose cost or range stands in the way.
    pub slot: usize,
    /// What stands in the way, for a dimmed line: its cost
    /// ([`Fit::Cost`]: `broken`) or its range ([`Fit::Far`]: `out of
    /// range`). `None` if it can be chosen.
    pub blocked: Option<Fit>,
}

impl ArtLine {
    /// Whether the line can be chosen.
    pub fn usable(&self) -> bool {
        !self.slots.is_empty()
    }
}

/// Why a cost can't be paid, as a menu shows it.
pub fn reason_text(words: Words<'_>, error: &CostError) -> String {
    match error {
        CostError::WeaponBroken => words.text("battle.reason.broken").to_owned(),
        CostError::NotEnoughUses { left } => {
            words.text_with("battle.reason.uses_left", &[("left", left)])
        }
        CostError::NoUsesLeft => words.text("battle.reason.no_uses_left").to_owned(),
        CostError::NoWeapon | CostError::WrongSource => {
            words.text("battle.reason.cant_pay").to_owned()
        }
    }
}

/// Why a dimmed line can't be chosen, as a menu shows it after the line
/// (nothing for one that can).
pub fn blocked_text(words: Words<'_>, blocked: &Fit) -> String {
    match blocked {
        Fit::Cost(error) => reason_text(words, error),
        Fit::Far => words.text("battle.reason.out_of_range").to_owned(),
        Fit::Hits | Fit::No => String::new(),
    }
}

/// What stands between a technique with one weapon or spell and an attack
/// on someone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fit {
    /// Nothing: it can attack someone.
    Hits,
    /// Its cost can't be paid.
    Cost(CostError),
    /// Nobody is in its range.
    Far,
    /// It doesn't go with that weapon or spell.
    No,
}

/// The action that uses the action art `art` (Overwatch) with the weapon
/// in `slot`.
fn action_art(art: &ArtId, slot: usize) -> UnitAction {
    UnitAction::UseArt {
        art: art.clone(),
        slot,
    }
}

/// The command that uses the action art `art` (Overwatch) with the weapon
/// in `slot`, for `sel`'s unit moved to its path's end (with its change of
/// mount there, 1455).
pub fn action_art_command(sel: &Selection, art: &ArtId, slot: usize) -> Command {
    Command::act(sel.unit, sel.dest(), action_art(art, slot)).mount(sel.mount_flag())
}

/// How `technique` with `with` fits an attack from where `attacks` says
/// (an action art: its use there): every check is the core's
/// ([`BattleState::preview_attack`] on each unit, or the `Act`'s
/// [`BattleState::check`]).
pub fn fit(attacks: &AttackFrom<'_>, with: &Equipped, technique: &Technique) -> Fit {
    if let (Technique::Art(art), Equipped::Weapon(slot)) = (technique, with)
        && technique.is_action(attacks.state)
    {
        return match attacks.check(&action_art(art, *slot)) {
            Ok(()) => Fit::Hits,
            Err(CommandError::CannotPayArt { error, .. }) => Fit::Cost(error),
            Err(_) => Fit::No,
        };
    }
    let how = |target: &Unit| match attacks.preview(&technique.action(target.id, with)) {
        Ok(_) => Fit::Hits,
        Err(CommandError::CannotPayArt { error, .. } | CommandError::CannotPay { error, .. }) => {
            Fit::Cost(error)
        }
        // (The core checks the cost before the range: never both.)
        Err(CommandError::OutOfRange { .. }) => Fit::Far,
        Err(_) => Fit::No,
    };
    let mut found = Fit::No;
    for target in attacks.units(true) {
        match how(target) {
            Fit::Hits => return Fit::Hits,
            Fit::No => {}
            other => found = other,
        }
    }
    if found != Fit::No {
        return found;
    }
    // Nobody near enough. The cost is checked before the target, so the
    // first unit beyond reach the core refuses for its cost or its range
    // says which for all of them (1247).
    attacks
        .units(false)
        .map(how)
        .find(|how| *how != Fit::No)
        .unwrap_or(Fit::No)
}

/// The techniques `u` may have for the weapon in `slot`: its arts (rank arts
/// lowest rank first, then the weapon's own), then the unit's combat
/// actives. Whether an active goes with that weapon is the core's to say
/// ([`fit`]).
fn techniques(state: &BattleState, u: &Unit, slot: usize) -> Vec<Technique> {
    let arts = u.arts_for(slot, state.classes(), state.items(), state.arts());
    let actives = u.usable_skills(state.classes(), state.skills());
    let arts = arts.into_iter().map(|a| Technique::Art(a.id.clone()));
    let actives = actives.into_iter().filter(|s| s.is_combat());
    arts.chain(actives.map(|s| Technique::Active(s.id.clone())))
        .collect()
}

/// The arts menu's lines for `unit` at `dest` (ticket 0442): the Combat
/// Arts of every weapon it carries, then its combat actives that swing a
/// weapon, each once. A line is dimmed with the reason when no weapon can
/// use it on anyone from there.
pub fn art_lines(state: &BattleState, unit: UnitId, dest: Pos) -> Vec<ArtLine> {
    lines_from(&AttackFrom::new(state, unit, dest))
}

/// [`art_lines`] for the attacks of a unit from a tile.
pub fn lines_from(attacks: &AttackFrom<'_>) -> Vec<ArtLine> {
    let state = attacks.state;
    let Some(u) = state.unit(attacks.unit) else {
        return vec![];
    };
    // Arts before actives, each in the order of the first weapon with it.
    let mut found: Vec<(Technique, Vec<(usize, Fit)>)> = vec![];
    for slot in 0..WEAPON_SLOTS {
        for technique in techniques(state, u, slot) {
            let how = fit(attacks, &Equipped::Weapon(slot), &technique);
            match found.iter_mut().find(|(t, _)| *t == technique) {
                Some((_, fits)) => fits.push((slot, how)),
                None => found.push((technique, vec![(slot, how)])),
            }
        }
    }
    found.sort_by_key(|(t, _)| matches!(t, Technique::Active(_)));
    let equipped = u.loadout.equipped_slot();
    let line = |(technique, fits): (Technique, Vec<(usize, Fit)>)| {
        let with = |want: fn(&Fit) -> bool| fits.iter().filter(move |(_, how)| want(how));
        let slots: Vec<usize> = with(|how| *how == Fit::Hits).map(|&(s, _)| s).collect();
        let (slot, blocked) = if let Some(&first) = slots.first() {
            let slot = equipped.filter(|e| slots.contains(e)).unwrap_or(first);
            (slot, None)
        } else {
            let cost = with(|how| matches!(how, Fit::Cost(_))).next();
            let (slot, how) = cost.or_else(|| with(|how| *how == Fit::Far).next())?;
            (*slot, Some(how.clone()))
        };
        Some(ArtLine {
            technique,
            slots,
            slot,
            blocked,
        })
    };
    found.into_iter().filter_map(line).collect()
}

/// Whether `Arts` is enabled: some line can be chosen.
pub fn can_use_art(lines: &[ArtLine]) -> bool {
    lines.iter().any(ArtLine::usable)
}

/// Whether some line attacks with an art or an active and can be chosen:
/// not an art used as an action of its own (Overwatch).
pub fn can_attack_with_art(state: &BattleState, lines: &[ArtLine]) -> bool {
    lines
        .iter()
        .any(|l| l.usable() && !l.technique.is_action(state))
}

/// Whether `cmd` is an attack chosen from the arts menu: a weapon's
/// attack with an art or an active (ticket 0490, the lesson item
/// `ArtAttacked`). A plain attack, a spell and an action art aren't.
pub fn attacks_with_art(cmd: &Command) -> bool {
    matches!(
        cmd,
        Command::Act {
            action: UnitAction::Attack { art, active, .. },
            ..
        } if art.is_some() || active.is_some()
    )
}

/// What a line costs: `−4 dur` or `+1 use` (empty for `Attack`). A cost in
/// the skill's own uses reads `−1 use`, though no combat active has one.
pub fn cost_label(state: &BattleState, words: Words<'_>, technique: &Technique) -> String {
    let cost = match technique {
        Technique::Attack => None,
        Technique::Art(id) => state.arts().get(id).map(ArtDef::skill_cost),
        Technique::Active(id) => state.skills().get(id).and_then(skill_cost),
    };
    match cost {
        Some(SkillCost::Durability(n)) => {
            words.text_with("battle.art.cost.durability", &[("n", &n)])
        }
        Some(SkillCost::ExtraSpellUse) => words.text("battle.art.cost.spell_use").to_owned(),
        Some(SkillCost::Uses(_)) => words.text("battle.art.cost.use").to_owned(),
        None => String::new(),
    }
}

/// Where a line comes from: the art's rank (`E`, `D`), `weapon` for a
/// weapon's own art, `active` for a class active (empty for `Attack`).
pub fn source_label(state: &BattleState, words: Words<'_>, technique: &Technique) -> String {
    match technique {
        Technique::Attack => String::new(),
        Technique::Art(id) => match state.arts().get(id).and_then(|a| a.rank) {
            Some(rank) => format!("{rank:?}"),
            None => words.text("battle.art.source.weapon").to_owned(),
        },
        Technique::Active(_) => words.text("battle.art.source.active").to_owned(),
    }
}

/// Width of the name column, in cells.
const NAME_W: usize = 14;
/// Width of the cost column, in cells (right-aligned).
const COST_W: usize = 6;
/// Width of the source column, in cells.
const SOURCE_W: usize = 6;

/// The arts menu: `Guard Break     −4 dur  D`, `Overwatch  −5 dur  B  ends
/// action` for an art used as an action of its own, a dimmed line with its
/// reason after it, focused on the first line that can be chosen. The
/// focused line's effect shows under the list (ticket 0429), dimmed lines
/// too: the focus stops on them; an attack's reads `Attack: …` (0490).
pub fn arts_menu(state: &BattleState, words: Words<'_>, lines: &[ArtLine]) -> Menu<Line> {
    let items = lines
        .iter()
        .map(|c| {
            // Padded in cells, not characters, so wide names line up
            // (tickets 0263, 1422).
            let widths = words.widths();
            let name = pad_cells(&c.technique.name(state, words), NAME_W, widths);
            let cost = cost_label(state, words, &c.technique);
            let cost_pad = " ".repeat(COST_W.saturating_sub(text_width(&cost, widths)));
            let source = source_label(state, words, &c.technique);
            let label = if c.technique.is_action(state) {
                let ends = words.text("battle.art.ends_action");
                format!("{name}  {cost_pad}{cost}  {source}  {ends}")
            } else {
                let source = pad_cells(&source, SOURCE_W, widths);
                format!("{name}  {cost_pad}{cost}  {source}")
            };
            let item = MenuItem::new(label).with_value(Line::Art(c.clone()));
            let item = match &c.blocked {
                None => item,
                Some(why) => {
                    let why = format!(" {}", blocked_text(words, why));
                    item.with_enabled(false)
                        .with_suffix(why, SuffixKind::Warning)
                }
            };
            item.with_note(line_note(state, words, &c.technique))
        })
        .collect();
    Menu::new(items).browsing_disabled()
}

/// The note under the arts menu for a focused line: what it does, said
/// to be an attack (`Attack: crit +20`, ticket 0490) unless it is an art
/// used as an action of its own, whose line reads `ends action`.
fn line_note(state: &BattleState, words: Words<'_>, technique: &Technique) -> String {
    let effect = technique.effect_text(state, words);
    if technique.is_action(state) {
        effect
    } else {
        words.text_with("battle.art.note.attack", &[("effect", &effect)])
    }
}

/// A weapon's durability as its lines show it: `20/20`, or `broken` at 0.
pub fn durability_text(words: Words<'_>, left: u32, max: u32) -> String {
    if left == 0 {
        words.text("battle.weapon.broken").to_owned()
    } else {
        format!("{left}/{max}")
    }
}

/// What a menu shows in its top border: the name and durability of
/// `unit`'s weapon (`Iron Sword 20/20`) or the name and uses of its spell
/// (`Fire 6/10`); `None` if it has no such weapon or spell.
pub fn header(
    (state, words): (&BattleState, Words<'_>),
    (unit, with): (UnitId, &Equipped),
) -> Option<MenuHeader> {
    unit_header((state, words), state.unit(unit)?, with)
}

/// [`header`] for `unit` as given, on the map or not (a downed unit in the
/// side panel, 0484).
pub fn unit_header(
    (state, words): (&BattleState, Words<'_>),
    unit: &Unit,
    with: &Equipped,
) -> Option<MenuHeader> {
    let (name, left, max) = match with {
        Equipped::Weapon(slot) => weapon_durability_of(state, words, unit, *slot),
        Equipped::Spell(spell) => spell_uses_of(state, words, unit, spell),
    }?;
    let icon = match with {
        Equipped::Weapon(slot) => unit
            .loadout
            .weapon(*slot)
            .and_then(|copy| crate::frames::icons::of_item(state.items(), &copy.def)),
        Equipped::Spell(_) => None,
    };
    Some(MenuHeader {
        name,
        uses: Some(UsesView {
            text: durability_text(words, left, max),
            spent: left == 0,
        }),
        icon,
    })
}

/// The name of the art or active a boss or a green unit used in `events`
/// (`combat-arts.md`: "the forecast and playback show its name"), for the
/// playback's banner. `before` holds the units as they were before. The
/// player chose its own, so its units get none, but an Overwatch shot is
/// named whoever shoots: it comes on the other side's turn.
pub fn playback_banner(
    state: &BattleState,
    words: Words<'_>,
    events: &[Event],
    before: &[Unit],
) -> Option<String> {
    let not_player = |id: &UnitId| {
        before
            .iter()
            .any(|u| u.id == *id && u.faction != Faction::Player)
    };
    events.iter().find_map(|e| match e {
        Event::ArtUsed { unit, art, .. } if not_player(unit) => Some(art_name(state, words, art)),
        Event::SkillUsed { unit, skill } if not_player(unit) => {
            Some(skill_name(state, words, skill))
        }
        Event::OverwatchShot { art, .. } => Some(art_name(state, words, art)),
        _ => None,
    })
}

/// One of the art's non-number effects as text: `no counter`, `pierces`,
/// `pins: Mov −3`, `slows: Spd −3`, `stance: +20 avo`, `disarms on hit`,
/// `marks: hit +20, crit +10`, `if it falls: act again`.
pub fn note_text(words: Words<'_>, note: &ArtNote) -> String {
    match note {
        ArtNote::NoCounter => words.text("battle.art.note.no_counter").to_owned(),
        ArtNote::Pierces => words.text("battle.art.note.pierces").to_owned(),
        ArtNote::Area(_) => words.text("battle.art.note.area").to_owned(),
        ArtNote::Chain => words.text("battle.art.note.chain").to_owned(),
        ArtNote::Debuff(d) => {
            let key = match d.stat {
                StatKind::Mov => "battle.art.note.pins",
                StatKind::Spd => "battle.art.note.slows",
                StatKind::Def => "battle.art.note.rends",
                _ => "battle.art.note.lowers",
            };
            let stat = stat_name(words, d.stat);
            words.text_with(key, &[("stat", &stat), ("amount", &d.amount)])
        }
        ArtNote::AvoidDebuff(amount) => {
            words.text_with("battle.art.note.off_balance", &[("amount", amount)])
        }
        ArtNote::Stance(mods) => words.text_with(
            "battle.art.note.stance",
            &[("mods", &timed_text(words, mods))],
        ),
        ArtNote::Disarms => words.text("battle.art.note.disarms").to_owned(),
        ArtNote::Marks { hit, crit } => {
            words.text_with("battle.art.note.marks", &[("hit", hit), ("crit", crit)])
        }
        ArtNote::ActsAgain => words.text("battle.art.note.acts_again").to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use trpg_core::{CombatMods, Debuff, TimedMods};

    use super::*;

    /// Ticket 0489: each weapon kind's trait in a few words, the sword's
    /// ratio from the rules.
    #[test]
    fn each_kinds_trait_has_its_words() {
        let rules = CombatRules::default();
        let text = |t| trait_text(Words::ENGLISH, &rules, t);
        assert_eq!(
            text(WeaponTrait::SwordFollowUp).as_deref(),
            Some("follow-up ×6/5")
        );
        assert_eq!(
            text(WeaponTrait::Effective(UnitTag::Mounted, 2)).as_deref(),
            Some("×2 vs Mounted")
        );
        assert_eq!(
            text(WeaponTrait::AxeMinDamage(5)).as_deref(),
            Some("min damage 5")
        );
        assert_eq!(
            text(WeaponTrait::GauntletAvoid(15)).as_deref(),
            Some("+15 avo")
        );
        assert_eq!(text(WeaponTrait::None), None);
    }

    #[test]
    fn reasons_say_what_is_missing() {
        assert_eq!(
            reason_text(Words::ENGLISH, &CostError::WeaponBroken),
            "broken"
        );
        assert_eq!(
            reason_text(Words::ENGLISH, &CostError::NotEnoughUses { left: 1 }),
            "1 uses left"
        );
        assert_eq!(
            reason_text(Words::ENGLISH, &CostError::NoUsesLeft),
            "no uses left"
        );
        assert_eq!(
            reason_text(Words::ENGLISH, &CostError::NoWeapon),
            "can't pay"
        );
        assert_eq!(
            reason_text(Words::ENGLISH, &CostError::WrongSource),
            "can't pay"
        );
    }

    #[test]
    fn notes_read_as_the_design_writes_them() {
        assert_eq!(note_text(Words::ENGLISH, &ArtNote::NoCounter), "no counter");
        assert_eq!(note_text(Words::ENGLISH, &ArtNote::Pierces), "pierces");
        let pin = Debuff {
            stat: StatKind::Mov,
            amount: 3,
        };
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Debuff(pin)),
            "pins: Mov −3"
        );
        let slow = Debuff {
            stat: StatKind::Spd,
            ..pin
        };
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Debuff(slow)),
            "slows: Spd −3"
        );
        let other = Debuff {
            stat: StatKind::Res,
            ..pin
        };
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Debuff(other)),
            "lowers: Res −3"
        );
        let rend = Debuff {
            stat: StatKind::Def,
            amount: 5,
        };
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Debuff(rend)),
            "rends: Def −5"
        );
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Disarms),
            "disarms on hit"
        );
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Marks { hit: 20, crit: 10 }),
            "marks: hit +20, crit +10"
        );
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::ActsAgain),
            "if it falls: act again"
        );
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::AvoidDebuff(20)),
            "off balance: avoid −20"
        );
        let stance = TimedMods {
            stats: vec![],
            combat: CombatMods {
                avoid: 20,
                ..CombatMods::default()
            },
            ..Default::default()
        };
        assert_eq!(
            note_text(Words::ENGLISH, &ArtNote::Stance(stance)),
            "stance: +20 avo"
        );
    }

    #[test]
    fn costs_read_as_what_a_line_spends() {
        let c = crate::screen::tests::ctx();
        let (map, units) = crate::screens::battle::testing::quick_units(&c);
        let rout = trpg_core::Objective::Rout { turn_limit: None };
        let state = crate::screens::battle::testing::battle_with(&c, map, units, rout);
        let active =
            |id: &str| cost_label(&state, Words::ENGLISH, &Technique::Active(SkillId::new(id)));
        assert_eq!(cost_label(&state, Words::ENGLISH, &Technique::Attack), "");
        assert_eq!(
            cost_label(
                &state,
                Words::ENGLISH,
                &Technique::Art(ArtId::new("guard_break"))
            ),
            "−4 dur"
        );
        assert_eq!(active("keen_edge"), "−3 dur");
        assert_eq!(active("overcast"), "+1 use");
        // No combat active costs its own uses; a skill that does reads so.
        assert_eq!(active("brace"), "−1 use");
        assert_eq!(active("nope"), "");
    }

    #[test]
    fn every_art_says_what_it_does() {
        let c = crate::screen::tests::ctx();
        let arts = &c.game.content.arts;
        for art in arts.arts.values() {
            let text = art_effect_text(Words::ENGLISH, art);
            assert!(!text.is_empty(), "{} has no text", art.id.0);
            assert!(text.chars().count() <= 40, "{}: {text}", art.id.0);
        }
        let text = |id: &str| art_effect_text(Words::ENGLISH, arts.get(&ArtId::new(id)).unwrap());
        assert_eq!(text("guard_break"), "+10 hit; no counter");
        assert_eq!(text("pack_hunt"), "+2 might per ally beside target, max +6");
        assert_eq!(
            text("hold_the_ford"),
            "stance: enemies stepping next to it stop"
        );
        // The stances that react (0326).
        assert_eq!(text("riposte"), "stance: strikes first");
        assert_eq!(
            text("spear_wall"),
            "stance: counters at 1–2 counters hit +15"
        );
        assert_eq!(text("deflect"), "stance: deflects a hit and strikes back");
        assert_eq!(text("overwatch"), "stance: shoots an enemy moving in range");
        assert_eq!(text("moonwave"), "reaches 2; higher of Str/Mag; hits Res");
        assert_eq!(text("unhorse"), "+10 hit; ×3 vs Mounted");
        assert_eq!(text("armor_cleave"), "×2 vs Armored");
        assert_eq!(text("pinning_shot"), "pins: Mov −3");
        assert_eq!(text("pressure_point"), "slows: Spd −3");
        assert_eq!(text("flowing_cut"), "follow-up ×3/2");
        assert_eq!(text("crushing_swing"), "+20 hit; min damage 8");
        assert_eq!(text("close_shot"), "-10 hit; min range 1");
        assert_eq!(text("line_pierce"), "then strikes the unit behind");
        assert_eq!(text("sidestep"), "stance: +20 avo");
        assert_eq!(text("long_thrust"), "-10 hit; min range 1; reaches 2");
        assert_eq!(text("skull_splitter"), "crit +30");
        assert_eq!(text("felling_blow"), "min damage 1/3 of target max HP");
        assert_eq!(text("cascade"), "each hit +3 more");
        assert_eq!(text("rending_arrow"), "rends: Def −5");
        assert_eq!(text("off_balance"), "off balance: avoid −20");
        assert_eq!(text("vital_point"), "lowers: Str, Mag, Def, Res, Spd −4");
        // The arts that strike several units (0327).
        assert_eq!(text("wide_swing"), "hits front and both sides, no counter");
        assert_eq!(text("comet_lance"), "hits a line of 3, no counter");
        assert_eq!(text("arrow_rain"), "at 2–3: hits target and all beside it");
        assert_eq!(text("chain_strike"), "allies beside target strike it too");
    }

    #[test]
    fn techniques_say_what_they_do() {
        let c = crate::screen::tests::ctx();
        let (map, units) = crate::screens::battle::testing::quick_units(&c);
        let rout = trpg_core::Objective::Rout { turn_limit: None };
        let state = crate::screens::battle::testing::battle_with(&c, map, units, rout);
        let text = |t: Technique| t.effect_text(&state, Words::ENGLISH);
        assert_eq!(text(Technique::Attack), "plain attack");
        assert_eq!(
            text(Technique::Art(ArtId::new("guard_break"))),
            "+10 hit; no counter"
        );
        assert_eq!(
            text(Technique::Active(SkillId::new("keen_edge"))),
            "Sword: +30 hit +10 crit"
        );
        // Neither in the tables.
        assert_eq!(text(Technique::Art(ArtId::new("nope"))), "");
        assert_eq!(text(Technique::Active(SkillId::new("nope"))), "");
    }

    #[test]
    fn durability_reads_left_of_max_or_broken() {
        assert_eq!(durability_text(Words::ENGLISH, 20, 20), "20/20");
        assert_eq!(durability_text(Words::ENGLISH, 3, 20), "3/20");
        assert_eq!(durability_text(Words::ENGLISH, 0, 20), "broken");
    }

    #[test]
    fn a_plain_attack_has_no_art_or_active() {
        let t = Technique::default();
        assert_eq!(t, Technique::Attack);
        assert_eq!(
            t.action(UnitId(4), &Equipped::Weapon(1)),
            UnitAction::Attack {
                target: UnitId(4),
                slot: 1,
                active: None,
                art: None,
            }
        );
        let art = Technique::Art(ArtId::new("guard_break"));
        assert!(matches!(
            art.action(UnitId(4), &Equipped::Weapon(0)),
            UnitAction::Attack {
                art: Some(_),
                active: None,
                ..
            }
        ));
        let active = Technique::Active(SkillId::new("keen_edge"));
        assert!(matches!(
            active.action(UnitId(4), &Equipped::Weapon(0)),
            UnitAction::Attack {
                art: None,
                active: Some(_),
                ..
            }
        ));
    }

    #[test]
    fn only_an_attack_with_an_art_or_an_active_is_an_art_attack() {
        let act = |t: &Technique, with: &Equipped| {
            Command::act(UnitId(1), Pos::new(0, 0), t.action(UnitId(4), with))
        };
        let sword = Equipped::Weapon(0);
        let art = Technique::Art(ArtId::new("guard_break"));
        let active = Technique::Active(SkillId::new("keen_edge"));
        assert!(attacks_with_art(&act(&art, &sword)));
        assert!(attacks_with_art(&act(&active, &sword)));
        assert!(!attacks_with_art(&act(&Technique::Attack, &sword)));
        let fire = Equipped::Spell(trpg_core::SpellId::new("fire"));
        let overcast = Technique::Active(SkillId::new("overcast"));
        assert!(!attacks_with_art(&act(&overcast, &fire)));
        let overwatch = ArtId::new("overwatch");
        let cmd = act(&Technique::Art(overwatch), &sword);
        let cmd = match cmd {
            Command::Act { unit, dest, .. } => {
                Command::act(unit, dest, action_art(&ArtId::new("overwatch"), 0))
            }
            other => other,
        };
        assert!(!attacks_with_art(&cmd));
        assert!(!attacks_with_art(&Command::EndPhase));
    }

    #[test]
    fn with_a_spell_the_attack_is_a_cast_at_the_unit() {
        let fire = Equipped::Spell(trpg_core::SpellId::new("fire"));
        let cast = |active| UnitAction::Cast {
            spell: trpg_core::SpellId::new("fire"),
            target: CastTarget::Unit(UnitId(4)),
            active,
        };
        assert_eq!(Technique::Attack.action(UnitId(4), &fire), cast(None));
        let overcast = SkillId::new("overcast");
        assert_eq!(
            Technique::Active(overcast.clone()).action(UnitId(4), &fire),
            cast(Some(overcast))
        );
    }
}
