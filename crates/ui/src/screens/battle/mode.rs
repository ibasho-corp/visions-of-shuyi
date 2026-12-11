//! What the player is doing on the battle screen (ticket 0403), the Fire
//! Emblem move loop: browse ([`Mode::Idle`]), select a unit and steer its
//! path ([`Mode::Selected`]), watch it walk ([`Mode::Moving`]), pick an
//! action ([`Mode::ActionMenu`]); to attack (0404), pick a target with the
//! forecast ([`Mode::Targeting`]), where left and right swap the weapon, and
//! watch the combat ([`Mode::Combat`]); to attack with a Combat Art or a
//! combat active (0442), pick it in the arts list ([`Mode::List`])
//! first; to cast (0410), pick a spell (the same, [`ListKind::Spells`]) and
//! what to cast it on ([`Mode::CastTarget`]). The move
//! is only sent, as one
//! [`Command::Act`], when an action is chosen, so cancelling is free: until
//! then the unit's new tile is a drawing override ([`Mode::drawn_pos`]) and
//! the [`BattleState`] is untouched.
//!
//! Pointing the cursor at an enemy the selected unit can attack after moving
//! (0428), with a weapon or an attack spell (0430), aims the path at the
//! tile it will attack from; Confirm walks there and goes straight to the
//! forecast on that enemy with what the unit has equipped, where left and
//! right swap between the weapons and spells that reach it. Pointing at a
//! hurt ally with a unit that knows a heal spell (0451) aims the path the
//! same way at a tile a heal reaches it from; Confirm walks there and opens
//! the list of the unit's heals, then the heal's preview on that ally.
//!
//! Around it (0405): the map menu ([`Mode::MapMenu`], [`Mode::UnitList`],
//! [`Mode::Objective`]), the end-turn prompt ([`Mode::EndTurnPrompt`]), the
//! restart and suspend prompts ([`Mode::RestartPrompt`], 0801;
//! [`Mode::SuspendPrompt`], 0802) and
//! the unit info screen ([`Mode::Info`]). Talking (0705): `Talk` in the

//! action menu picks who to talk to ([`Mode::TalkTarget`]); it's free, so
//! the menu opens again after the scene. Kicking a powder keg (1443):
//! `Kick` picks which keg next to the unit ([`Mode::KickTarget`]). A rider's `Dismount` (`Mount`)
//! line and the Toggle mount key (1455) are [`super::mount`]'s: before
//! moving the change is sent at once and the unit selected again; after
//! moving it is remembered on the [`Selection`] and sent with the `Act`.
//!
//! Transitions are pure ([`step_with`], [`Mode::tick`]); the screen owns the
//! cursor and applies the [`Effect`]s.

use crate::prelude::*;
use shuyi_ui::input::frame_seconds;

use trpg_core::{
    ActionKind, BattleState, Command, Equipped, Faction, Phase, Pos, Reach, TileSet, UnitId,
    attack_tiles, path_cost, reachable, threat_tiles,
};

use super::ai_phase::AiAction;
use super::art_list::{ArtLine, arts_menu, can_use_art, lines_from};
use super::attack::{AttackFrom, Targeting, WeaponChoice, attack_tile, weapons_from};
use super::items::{
    EquipChoice, ItemTargeting, PackGroup, can_equip, can_use_item, equip_choices, equip_command,
    equip_menu, pack_groups, pack_menu,
};
use super::magic::{
    CastTargeting, SpellChoice, can_cast, heal_choices, heal_tile, knows_spells, reaches_an_enemy,
    spell_menu, spells_from, target_pos,
};
use super::map_menu::{MapEntry, map_menu_with, ready_players, unit_list};
use super::mount::{self, MountChange};
use super::path::steer;
use super::playback::Playback;
use super::skills::{
    SkillChoice, SkillTargeting, can_use_skill, has_skill_menu, skill_choices, skill_menu,
    use_command,
};
use super::split_keys;
use super::walk::{self, Gait};
use crate::audio::AudioQueue;
use crate::input::{Action, Device, Keymap};
use crate::screens::YES_NO;
use crate::widgets::Ask;
use crate::widgets::menu::{Menu, MenuEvent, MenuItem};
use crate::widgets::wrap_step;
use crate::words::Words;

pub use super::walk::WALK_TILES_PER_S;

/// How long Confirm must be held during a walk to skip to its end, in
/// seconds (so the tap that started the walk doesn't skip it). *Tunable.*
pub const HOLD_SKIP_S: f32 = 0.2;

/// A selected unit, its ranges and the path the player is steering.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    /// The unit.
    pub unit: UnitId,
    /// Where it can move.
    pub reach: Reach,
    /// Tiles it can move through (drawn in `move_range`).
    pub moves: TileSet,
    /// Tiles it could attack after moving, other than `moves` (drawn in
    /// `attack_range`).
    pub attack: TileSet,
    /// The path arrow: the unit's tile first, never empty.
    pub path: Vec<Pos>,
    /// The unit under the cursor the path is aimed at, if any: an enemy to
    /// attack (0428) or a hurt ally to heal (0451).
    pub target: Option<UnitId>,
    /// A rider's change of mount after moving, chosen in the action menu
    /// (1455, [`super::mount`]): sent with its `Act`.
    pub mount: Option<MountChange>,
}

impl Selection {
    /// Selects unit `id`: its reach and ranges in `state`, and a path of
    /// just its tile. `None` if it can't be found or placed.
    pub fn new(state: &BattleState, id: UnitId) -> Option<Self> {
        let unit = state.unit(id)?;
        let reach = reachable(
            state.map(),
            state.terrain(),
            state.classes(),
            state.units(),
            id,
        )
        .ok()?;
        let moves = reach.passable();
        let mut attack = TileSet::new(moves.width(), moves.height());
        for (min, max) in unit.attack_ranges(state.classes(), state.items(), state.spells()) {
            for pos in attack_tiles(&reach, min, max).iter() {
                if !moves.contains(pos) {
                    attack.insert(pos);
                }
            }
        }
        let path = vec![reach.origin()];
        Some(Self {
            unit: id,
            reach,
            moves,
            attack,
            path,
            target: None,
            mount: None,
        })
    }

    /// The unit's tile.
    pub fn origin(&self) -> Pos {
        self.reach.origin()
    }

    /// Where the path ends.
    pub fn dest(&self) -> Pos {
        self.path.last().copied().unwrap_or_else(|| self.origin())
    }

    /// Steers the path to `to` ([`steer`]).
    pub fn steer(&mut self, to: Pos, state: &BattleState) {
        let valid = |path: &[Pos]| {
            path_cost(
                state.map(),
                state.terrain(),
                state.classes(),
                state.units(),
                self.unit,
                path,
            )
            .is_ok()
        };
        self.path = steer(&self.path, to, &self.reach, valid);
    }
}

/// One entry of the action menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuEntry {
    /// Attack: enabled when a weapon can attack someone from there.
    Attack,
    /// Attack with a Combat Art or a combat active (0442): shown when the
    /// unit has one for a weapon it carries, enabled when one can be used
    /// on someone from there.
    Arts,
    /// Cast a spell (0410): shown when the unit knows one, enabled when
    /// one has something to be cast on from there.
    Magic,
    /// Seize the objective tile, when legal there.
    Seize,
    /// Leave the map through the exit area, when legal there (0319).
    Escape,
    /// Open the shop screen, on a shop tile (0409).
    Shop,
    /// Open the chest there, when it is unopened (0409).
    Open,
    /// Evacuate the house there, when it still stands (0409).
    Evacuate,
    /// Talk to an adjacent unit, when a talk trigger allows it (0705).
    Talk,
    /// Get off the horse, when the core offers it (1455,
    /// [`super::mount`]).
    Dismount,
    /// Get back on the horse, as [`MenuEntry::Dismount`].
    Mount,
    /// Kick a powder keg next to the unit (1443).
    Kick,
    /// Use a non-combat active skill (0412): shown when the unit knows one.
    Skill,
    /// Use a consumable from the battle pack (0407).
    Item,
    /// Change the equipped weapon (0407).
    Equip,
    /// End the unit's action.
    Wait,
}

/// The action menu's entry of each kind of tile action core offers
/// ([`BattleState::actions_at`]), the one table both ways.
const TILE_ENTRIES: [(ActionKind, MenuEntry); 10] = [
    (ActionKind::Seize, MenuEntry::Seize),
    (ActionKind::Escape, MenuEntry::Escape),
    (ActionKind::Shop, MenuEntry::Shop),
    (ActionKind::Open, MenuEntry::Open),
    (ActionKind::Evacuate, MenuEntry::Evacuate),
    (ActionKind::Talk, MenuEntry::Talk),
    (ActionKind::Dismount, MenuEntry::Dismount),
    (ActionKind::Mount, MenuEntry::Mount),
    (ActionKind::Kick, MenuEntry::Kick),
    (ActionKind::Wait, MenuEntry::Wait),
];

impl MenuEntry {
    /// The entry of a tile action `kind`.
    fn of(kind: ActionKind) -> MenuEntry {
        TILE_ENTRIES
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(MenuEntry::Wait, |&(_, e)| e)
    }

    /// The tile action kind of the entry, if it is one.
    fn kind(self) -> Option<ActionKind> {
        TILE_ENTRIES
            .iter()
            .find(|(_, e)| *e == self)
            .map(|&(k, _)| k)
    }

    /// The menu item, disabled if not `enabled`: its text in the player's
    /// language when it is painted.
    fn item(self, enabled: bool) -> MenuItem<MenuEntry> {
        let key = match self {
            MenuEntry::Attack => "battle.menu.attack",
            MenuEntry::Arts => "battle.menu.arts",
            MenuEntry::Magic => "battle.menu.magic",
            MenuEntry::Seize => "battle.menu.seize",
            MenuEntry::Escape => "battle.menu.escape",
            MenuEntry::Shop => "battle.menu.shop",
            MenuEntry::Open => "battle.menu.open",
            MenuEntry::Evacuate => "battle.menu.evacuate",
            MenuEntry::Talk => "battle.menu.talk",
            MenuEntry::Dismount => "battle.menu.dismount",
            MenuEntry::Mount => "battle.menu.mount",
            MenuEntry::Kick => "battle.menu.kick",
            MenuEntry::Skill => "battle.menu.skill",
            MenuEntry::Item => "battle.menu.item",
            MenuEntry::Equip => "battle.menu.equip",
            MenuEntry::Wait => "battle.menu.wait",
        };
        MenuItem::keyed(key).with_value(self).with_enabled(enabled)
    }

    /// Whether the entry can be chosen for `sel`'s unit: `Attack` if a
    /// weapon reaches someone, `Arts` if one of its `arts` can be chosen,
    /// another list if a line of it can be chosen
    /// ([`ListKind::can_choose`]).
    fn enabled(
        self,
        sel: &Selection,
        (weapons, arts): (&[WeaponChoice], &[ArtLine]),
        state: &BattleState,
    ) -> bool {
        match self {
            MenuEntry::Attack => !weapons.is_empty(),
            MenuEntry::Arts => can_use_art(arts),
            MenuEntry::Seize
            | MenuEntry::Escape
            | MenuEntry::Shop
            | MenuEntry::Open
            | MenuEntry::Evacuate
            | MenuEntry::Talk
            | MenuEntry::Dismount
            | MenuEntry::Mount
            | MenuEntry::Kick
            | MenuEntry::Wait => true,
            list => ListKind::of(list, sel, state).is_some_and(|kind| kind.can_choose()),
        }
    }
}

/// What a list the action menu opens lists (ticket 1161), with its lines.
#[derive(Debug, Clone, PartialEq)]
pub enum ListKind {
    /// The unit's Combat Arts and combat actives (0442).
    Arts(Vec<ArtLine>),
    /// The unit's spells (0410), or its heals for the ally it is aimed at
    /// (0451).
    Spells(Vec<SpellChoice>),
    /// The unit's non-combat active skills (0412).
    Skills(Vec<SkillChoice>),
    /// The battle pack's items, grouped (0407).
    Pack(Vec<PackGroup>),
    /// The unit's weapons and attack spells, to equip one (0407).
    Equip(Vec<EquipChoice>),
}

impl ListKind {
    /// The list `entry` opens for `sel`'s unit at its path's end; `None`
    /// for an entry that opens no list.
    fn of(entry: MenuEntry, sel: &Selection, state: &BattleState) -> Option<Self> {
        let (unit, dest) = (sel.unit, sel.dest());
        Some(match entry {
            MenuEntry::Arts => ListKind::Arts(lines_from(&sel.attacks(state))),
            MenuEntry::Magic => ListKind::Spells(spells_from(&sel.attacks(state))),
            MenuEntry::Skill => ListKind::Skills(skill_choices(state, sel)),
            MenuEntry::Item => ListKind::Pack(pack_groups(state, unit, dest)),
            MenuEntry::Equip => ListKind::Equip(equip_choices(state, unit)),
            // Attack, Seize, Talk and Wait.
            _ => return None,
        })
    }

    /// Whether a line can be chosen: an art or active usable on someone, a
    /// spell with a target, a usable skill, an item usable on someone, two
    /// usable weapons or attack spells.
    fn can_choose(&self) -> bool {
        match self {
            ListKind::Arts(lines) => can_use_art(lines),
            ListKind::Spells(choices) => can_cast(choices),
            ListKind::Skills(choices) => can_use_skill(choices),
            ListKind::Pack(groups) => can_use_item(groups),
            ListKind::Equip(choices) => can_equip(choices),
        }
    }

    /// The list's menu for `unit`, written in `words`.
    fn menu(&self, state: &BattleState, words: Words<'_>, unit: UnitId) -> Menu<Line> {
        match self {
            ListKind::Arts(lines) => arts_menu(state, words, lines),
            ListKind::Spells(choices) => spell_menu(state, words, unit, choices),
            ListKind::Skills(choices) => skill_menu(state, words, unit, choices),
            ListKind::Pack(groups) => pack_menu(state, words, groups),
            ListKind::Equip(choices) => equip_menu(state, words, unit, choices),
        }
    }

    /// The list open for `sel`, written in `words`.
    fn open(self, sel: Selection, state: &BattleState, words: Words<'_>) -> Mode {
        let menu = self.menu(state, words, sel.unit);
        Mode::List { sel, menu }
    }
}

/// A line of a list the action menu opens: what its menu item stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A Combat Art or a combat active, with the weapons it is used with.
    Art(ArtLine),
    /// A spell, maybe with an active, and what it can be cast on.
    Spell(SpellChoice),
    /// A non-combat active skill.
    Skill(SkillChoice),
    /// A group of the pack's items.
    Item(PackGroup),
    /// A weapon or attack spell to equip.
    Equip(EquipChoice),
}

impl Line {
    /// The action menu's entry whose list it is in (Cancel goes back to
    /// it).
    pub fn entry(&self) -> MenuEntry {
        match self {
            Line::Art(_) => MenuEntry::Arts,
            Line::Spell(_) => MenuEntry::Magic,
            Line::Skill(_) => MenuEntry::Skill,
            Line::Item(_) => MenuEntry::Item,
            Line::Equip(_) => MenuEntry::Equip,
        }
    }
}

/// The action menu's entry that opened the list `menu` (`Wait` for an
/// empty one, which no entry opens).
pub fn list_entry(menu: &Menu<Line>) -> MenuEntry {
    menu.value(0).map_or(MenuEntry::Wait, Line::entry)
}

/// The action menu for `sel`'s unit at its path's end: `Attack` (enabled if
/// some weapon can attack someone there), `Arts` if it has a Combat Art or a
/// combat active for a weapon it carries, `Magic` if the unit knows a spell
/// (enabled if one has a target there), then the tile actions core offers
/// there ([`BattleState::actions_at`]: `Seize`, `Escape`, `Shop`, `Open`,
/// `Evacuate`, `Talk`, `Dismount` or `Mount` unless a change is remembered
/// already: 1455, `Kick`: 1443), `Skill` if the unit knows a non-combat active,
/// `Item` and `Equip` (enabled when they can do something), `Wait`.
/// `attacks` are the unit's from there and `arts` its arts menu's lines,
/// worked out once for the menu (1247).
pub fn menu_entries(
    sel: &Selection,
    (attacks, arts): (&AttackFrom<'_>, &[ArtLine]),
) -> Vec<MenuEntry> {
    let state = attacks.state;
    let mut entries = vec![MenuEntry::Attack];
    if !arts.is_empty() {
        entries.push(MenuEntry::Arts);
    }
    if knows_spells(state, sel.unit) {
        entries.push(MenuEntry::Magic);
    }
    for kind in state.actions_at(sel.unit, sel.dest()) {
        let changes_mount = matches!(kind, ActionKind::Dismount | ActionKind::Mount);
        if changes_mount && sel.mount.is_some() {
            continue;
        }
        if kind == ActionKind::Wait {
            if has_skill_menu(state, sel.unit) {
                entries.push(MenuEntry::Skill);
            }
            entries.extend([MenuEntry::Item, MenuEntry::Equip]);
        }
        entries.push(MenuEntry::of(kind));
    }
    entries
}

/// [`menu_entries`] for `sel` in `state`.
#[cfg(test)]
pub fn entries_at(state: &BattleState, sel: &Selection) -> Vec<MenuEntry> {
    let attacks = sel.attacks(state);
    menu_entries(sel, (&attacks, &lines_from(&attacks)))
}

/// An other-faction unit's threat area shown in the browse mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Threat {
    /// The unit.
    pub unit: UnitId,
    /// Every tile it could attack this turn (drawn in `attack_range`).
    pub area: TileSet,
}

/// What the player is doing.
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// Browsing the map, maybe with a unit's threat area shown.
    Idle {
        /// The threat area shown, if any.
        threat: Option<Threat>,
    },
    /// A unit is selected; the cursor steers its path.
    Selected(Selection),
    /// The unit walks its path.
    Moving {
        /// The selection being carried out.
        sel: Selection,
        /// Seconds since the walk started.
        t: f32,
        /// Seconds Confirm has been held without a break.
        held: f32,
        /// Walking speed, in tiles per second: the map skin's
        /// ([`WALK_TILES_PER_S`] until the screen sets it).
        pace: f32,
    },
    /// The unit stands at its path's end; the player picks an action.
    ActionMenu {
        /// The selection (restored by Cancel).
        sel: Selection,
        /// The menu widget; each item stands for what it does.
        menu: Menu<MenuEntry>,
        /// The weapons that can attack from there (`Attack` is enabled if
        /// there are any).
        weapons: Vec<WeaponChoice>,
        /// The arts menu's lines there, worked out once when the menu
        /// opens (1247).
        arts: Vec<ArtLine>,
    },
    /// A list the action menu opened: the unit's arts (0442), spells
    /// (0410), skills (0412), pack (0407) or weapons to equip (0407).
    List {
        /// The selection.
        sel: Selection,
        /// The list, written in the player's language when it opened; each
        /// item stands for its line.
        menu: Menu<Line>,
    },
    /// The player picks a target and reads the forecast.
    Targeting(Box<Targeting>),
    /// The player picks what a spell is cast on: an enemy (with the
    /// forecast), a hurt ally or a tile.
    CastTarget(Box<CastTargeting>),
    /// The player picks who a skill (Shove) is used on.
    SkillTarget(Box<SkillTargeting>),
    /// The player picks who an item is used on.
    ItemTarget(Box<ItemTargeting>),
    /// The player picks who to talk to (0705).
    TalkTarget(TalkTargeting),
    /// The player picks which keg to kick (1443).
    KickTarget(KickTargeting),
    /// An attack's combat plays out.
    Combat(Box<Playback>),
    /// An AI unit's action is shown (0502): the camera pans to it, it
    /// walks, then its combat plays.
    AiAction(Box<AiAction>),
    /// A unit waits to move after its attack ([`BattleState::pending_move`]):
    /// Confirm on one of `tiles` moves it there, Confirm on the unit stays.
    MoveAfter {
        /// The unit.
        unit: UnitId,
        /// Where it may go ([`BattleState::move_after_tiles`]).
        tiles: Vec<Pos>,
    },
    /// The map menu is open.
    MapMenu {
        /// The menu widget; each item stands for what it is.
        menu: Menu<MapEntry>,
    },
    /// The map menu's list of player units.
    UnitList {
        /// The list, written in the player's language when it opened; each
        /// item stands for its unit.
        menu: Menu<UnitId>,
    },
    /// The objective and turn are shown.
    Objective,
    /// `End turn with N units ready?`: `EndTurn` again or Confirm ends the
    /// phase (or Confirm end turn instead of `EndTurn`, once it has a key;
    /// see [`Mode::route`]), Cancel backs out. Made by
    /// [`Mode::end_turn_prompt`].
    EndTurnPrompt {
        /// Units still ready.
        ready: usize,
        /// The question.
        ask: Ask<bool>,
    },
    /// `Restart the battle from turn 1?`: Confirm restarts
    /// ([`Effect::Restart`]), Cancel goes back to the map menu. Made by
    /// [`Mode::restart_prompt`].
    RestartPrompt(Ask<bool>),
    /// `Suspend the battle and return to the title?`: Confirm suspends
    /// ([`Effect::Suspend`]), Cancel goes back to the map menu. Made by
    /// [`Mode::suspend_prompt`].
    SuspendPrompt(Ask<bool>),
    /// The info screen for a unit.
    Info {
        /// The unit shown.
        unit: UnitId,
        /// Where closing it goes back to: the selected unit or its action
        /// menu when opened from there (1305), else browsing the map.
        back: Option<Box<Mode>>,
    },
}

impl Default for Mode {
    fn default() -> Self {
        Mode::Idle { threat: None }
    }
}

/// What the screen must do after a [`step_with`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Nothing.
    None,
    /// Apply this command to the battle, then continue from
    /// [`Mode::after_command`].
    Apply(Command),
    /// Apply this command, which doesn't end the unit's action (`Equip`,
    /// `Talk`), then reopen the action menu for the unit, still at the end
    /// of the path.
    ApplyStay(Command, Box<Selection>),
    /// Apply this command, which doesn't end the unit's action (a rider's
    /// `SetMount` before moving, 1455), then select the unit again, with
    /// the move range of the battle it leaves.
    Reselect(Command, UnitId),
    /// Put the cursor on this tile.
    Cursor(Pos),
    /// Start the battle again (the map menu's `Restart Battle`, confirmed).
    Restart,
    /// Save the battle and go back to the title (the map menu's `Suspend`,
    /// confirmed).
    Suspend,
    /// Open the Options screen (the map menu's `Options`); the map menu
    /// stays open under it.
    Options,
    /// Open the Guides list (the map menu's `Guides`, ticket 0458); the
    /// map menu stays open under it.
    Guides,
    /// Do what this action's key does, as if it were pressed now: a
    /// shortcut chosen in the map menu (ticket 1035), which has closed.
    Press(Action),
    /// Open the shop screen (0409) for the unit at its path's end; the
    /// action menu stays open under it.
    Shop {
        /// The unit.
        unit: UnitId,
        /// The shop's tile.
        dest: Pos,
        /// Its change of mount after moving there (1455): the visit's
        /// `Act` carries it.
        mount: Option<bool>,
    },
}

impl Mode {
    /// The end-turn prompt, with `ready` units still ready.
    pub fn end_turn_prompt(ready: usize) -> Self {
        let ask = Ask::yes_no("battle.end_turn_question", YES_NO);
        Mode::EndTurnPrompt { ready, ask }
    }

    /// The prompt before `Restart Battle`.
    pub fn restart_prompt() -> Self {
        Mode::RestartPrompt(Ask::yes_no("battle.restart_question", YES_NO))
    }

    /// The prompt before `Suspend`.
    pub fn suspend_prompt() -> Self {
        Mode::SuspendPrompt(Ask::yes_no("battle.suspend_question", YES_NO))
    }

    /// Whether the mode is a page over the map (a unit's info, the map
    /// menu, its lists and pages) or a question: the guide's tip and
    /// lesson step aside while it is open and come back as they were
    /// once it closes (1312).
    pub fn covers_guide(&self) -> bool {
        matches!(
            self,
            Mode::Info { .. }
                | Mode::MapMenu { .. }
                | Mode::UnitList { .. }
                | Mode::Objective
                | Mode::EndTurnPrompt { .. }
                | Mode::RestartPrompt(_)
                | Mode::SuspendPrompt(_)
        )
    }

    /// The mode after the battle changed: [`Mode::MoveAfter`] if a unit
    /// waits to move after its attack, else browsing.
    pub fn after_command(state: &BattleState) -> Mode {
        match state.pending_move() {
            Some(pending) => Mode::MoveAfter {
                unit: pending.unit,
                tiles: state.move_after_tiles(),
            },
            None => Mode::default(),
        }
    }

    /// Whether the cursor keys move the cursor (in the action menu they
    /// move the menu's focus; during a walk they do nothing).
    pub fn cursor_free(&self) -> bool {
        matches!(
            self,
            Mode::Idle { .. } | Mode::Selected(_) | Mode::MoveAfter { .. }
        )
    }

    /// Whether the map is what the player is looking at: browsing, a
    /// unit selected or walking, picking a target, the AI's moves. Not a
    /// menu, a prompt, the unit's page or a fight's playback. The Zoom map
    /// key works only here.
    pub fn shows_map(&self) -> bool {
        matches!(
            self,
            Mode::Idle { .. }
                | Mode::Selected(_)
                | Mode::Moving { .. }
                | Mode::MoveAfter { .. }
                | Mode::Targeting(_)
                | Mode::CastTarget(_)
                | Mode::SkillTarget(_)
                | Mode::ItemTarget(_)
                | Mode::TalkTarget(_)
                | Mode::KickTarget(_)
                | Mode::AiAction(_)
        )
    }

    /// Whether this mode picks something on the map with the cursor (a
    /// unit, its tile, a heal/item/talk target), which the Select key does
    /// once it has one; menus, prompts and the attack forecast (a spell's
    /// too) stay on Confirm (`docs/design/controls.md`, *Optional split
    /// keys*).
    pub fn picks_on_map(&self) -> bool {
        let cast_pick = matches!(self, Mode::CastTarget(t) if t.forecast().is_none());
        cast_pick
            || self.cursor_free()
            || matches!(
                self,
                Mode::SkillTarget(_)
                    | Mode::ItemTarget(_)
                    | Mode::TalkTarget(_)
                    | Mode::KickTarget(_)
            )
    }

    /// The action [`step_with`] sees for `action` in this mode with the player's
    /// `keymap`, or `None` to ignore it. [`step_with`] reads a pick on the map
    /// and accepting the end-turn prompt as Confirm; this makes the
    /// optional split keys do them instead: on the map
    /// [`split_keys::select_action`] picks (and Confirm does nothing once Select
    /// has a key), and in the prompt [`split_keys::end_turn_accept_actions`]
    /// accept (and End turn does nothing once Confirm end turn has a key).
    pub fn route(&self, action: Action, keymap: &Keymap, device: Device) -> Option<Action> {
        if self.picks_on_map() {
            if action == split_keys::select_action(keymap, device) {
                return Some(Action::Confirm);
            }
            if action == Action::Confirm {
                return None;
            }
        }
        if matches!(self, Mode::EndTurnPrompt { .. }) {
            if split_keys::end_turn_accept_actions(keymap, device).contains(&action) {
                return Some(Action::Confirm);
            }
            if action == Action::EndTurn {
                return None;
            }
        }
        Some(action)
    }

    /// The cursor moved to `to`: a selected unit's path follows it, or is
    /// aimed at the enemy it can attack (0428) or the hurt ally it can heal
    /// (0451) there.
    pub fn cursor_moved(&mut self, to: Pos, state: &BattleState) {
        if let Mode::Selected(sel) = self {
            let unit = seen_unit_at(state, to).map(|u| u.id);
            let tile = |id| attack_tile(state, sel, id).or_else(|| heal_tile(state, sel, id));
            let aim = unit.and_then(|id| tile(id).map(|t| (id, t)));
            if let Some((id, tile)) = aim {
                if tile != sel.dest() {
                    sel.path = sel.reach.path_to(tile).unwrap_or_else(|| sel.path.clone());
                }
                sel.target = Some(id);
            } else {
                sel.target = None;
                sel.steer(to, state);
            }
        }
    }

    /// The selected unit, while one is selected, walking or choosing.
    pub fn selection(&self) -> Option<&Selection> {
        match self {
            Mode::Selected(sel)
            | Mode::Moving { sel, .. }
            | Mode::ActionMenu { sel, .. }
            | Mode::List { sel, .. } => Some(sel),
            Mode::TalkTarget(t) => Some(&t.sel),
            Mode::KickTarget(t) => Some(&t.sel),
            Mode::Targeting(t) => Some(&t.sel),
            Mode::CastTarget(t) => Some(&t.sel),
            Mode::SkillTarget(t) => Some(&t.sel),
            Mode::ItemTarget(t) => Some(&t.sel),
            Mode::Idle { .. }
            | Mode::MoveAfter { .. }
            | Mode::Combat(_)
            | Mode::AiAction(_)
            | Mode::MapMenu { .. }
            | Mode::UnitList { .. }
            | Mode::Objective
            | Mode::EndTurnPrompt { .. }
            | Mode::RestartPrompt(_)
            | Mode::SuspendPrompt(_)
            | Mode::Info { .. } => None,
        }
    }

    /// The unit Info shows over this mode, going back to it: with a unit
    /// selected, the unit on the cursor's tile (1307), else the selected
    /// one (1305); in its action menu, the selected one. `None` elsewhere.
    pub fn info_unit(&self, cursor: Pos, state: &BattleState) -> Option<UnitId> {
        match self {
            Mode::Selected(sel) => {
                let here = seen_unit_at(state, cursor);
                Some(here.map_or(sel.unit, |u| u.id))
            }
            Mode::ActionMenu { sel, .. } => Some(sel.unit),
            _ => None,
        }
    }

    /// The info screen of [`info_unit`](Self::info_unit), going back to
    /// this mode when it closes; this mode itself if it has none.
    fn open_info(self, cursor: Pos, state: &BattleState) -> Mode {
        match self.info_unit(cursor, state) {
            Some(unit) => Mode::Info {
                unit,
                back: Some(Box::new(self)),
            },
            None => self,
        }
    }

    /// Where unit `id` is drawn, if not on its own tile: along its path
    /// while it walks, at the path's end while it chooses an action, an
    /// art or a target.
    pub fn drawn_pos(&self, id: UnitId) -> Option<Pos> {
        match self {
            Mode::Moving { sel, t, pace, .. } if sel.unit == id => Some(walk_pos(sel, t * pace)),
            Mode::Selected(_) | Mode::Moving { .. } => None,
            _ => self
                .selection()
                .filter(|s| s.unit == id)
                .map(Selection::dest),
        }
    }

    /// A walk at `pace` tiles per second (the map skin's); any other mode
    /// as it is.
    #[must_use]
    pub fn at_pace(self, pace: f32) -> Mode {
        match self {
            Mode::Moving { sel, t, held, .. } => Mode::Moving { sel, t, held, pace },
            other => other,
        }
    }

    /// During a walk (the player's or an AI unit's), the walking unit and
    /// how it looks between two tiles of its path ([`walk::gait`]); `None`
    /// in other modes, and once it has arrived.
    pub fn gait(&self) -> Option<(UnitId, Gait)> {
        match self {
            Mode::Moving { sel, t, pace, .. } => {
                Some((sel.unit, walk::gait(&sel.path, t * pace, *pace)?))
            }
            Mode::AiAction(a) => Some((a.unit(), a.gait()?)),
            _ => None,
        }
    }

    /// During a walk (the player's or an AI unit's), the walking unit and
    /// how many tiles it enters in the next [`tick`](Self::tick) with the
    /// same arguments (none if the hold skips the rest of the player's
    /// walk); `None` in other modes.
    pub fn tiles_entered(&self, dt: f32, confirm_held: bool) -> Option<(UnitId, usize)> {
        if let Mode::AiAction(a) = self {
            return Some((a.unit(), a.tiles_entered(dt, confirm_held)));
        }
        let Mode::Moving { sel, t, held, pace } = self else {
            return None;
        };
        let dt = frame_seconds(dt);
        let (to, held) = (t + dt, if confirm_held { held + dt } else { 0.0 });
        let skipped = held >= HOLD_SKIP_S && !walk_done(sel, to * pace);
        let entered = if skipped {
            0
        } else {
            walk_steps(sel, to * pace) - walk_steps(sel, t * pace)
        };
        Some((sel.unit, entered))
    }

    /// Advances a walk by `dt` seconds (`confirm_held`: Confirm is down this
    /// frame). The walk ends, opening the action menu, once the unit
    /// reaches the path's end or Confirm has been held [`HOLD_SKIP_S`].
    /// A combat's playback and an AI action play on (the AI action then
    /// goes on to its combat). Other modes are unchanged. A list the walk
    /// ends on (an aimed heal's) is written in `words`.
    #[must_use]
    pub fn tick(self, dt: f32, confirm_held: bool, state: &BattleState, words: Words<'_>) -> Mode {
        if let Mode::Combat(mut playback) = self {
            playback.tick(dt, confirm_held);
            return if playback.done() {
                Mode::after_command(state)
            } else {
                Mode::Combat(playback)
            };
        }
        if let Mode::AiAction(mut action) = self {
            action.tick(dt, confirm_held);
            return if action.done() {
                action.into_then()
            } else {
                Mode::AiAction(action)
            };
        }
        let Mode::Moving { sel, t, held, pace } = self else {
            return self;
        };
        let dt = frame_seconds(dt);
        let (t, held) = (t + dt, if confirm_held { held + dt } else { 0.0 });
        if held >= HOLD_SKIP_S || walk_done(&sel, t * pace) {
            walk_ended(sel, state, words).0
        } else {
            Mode::Moving { sel, t, held, pace }
        }
    }
}

// engine-friction: engine#3206, moves (game 1217 deletes it)
/// How many of `sel`'s path steps a walk has taken once it has gone
/// `tiles` tiles (at most all of them; none for a negative or NaN
/// distance).
fn walk_steps(sel: &Selection, tiles: f32) -> usize {
    walk::steps(sel.path.len(), tiles)
}

// engine-friction: engine#3206, moves (game 1217 deletes it)
/// Whether the walk along `sel`'s path is over once it has gone `tiles`
/// tiles.
fn walk_done(sel: &Selection, tiles: f32) -> bool {
    walk_steps(sel, tiles) + 1 >= sel.path.len()
}

// engine-friction: engine#3206, moves (game 1217 deletes it)
/// The tile a walk along `sel`'s path is on once it has gone `tiles`
/// tiles.
fn walk_pos(sel: &Selection, tiles: f32) -> Pos {
    sel.path
        .get(walk_steps(sel, tiles))
        .copied()
        .unwrap_or_else(|| sel.origin())
}

/// The target of `sel`'s aimed path, if the cursor is still on it.
fn aimed_at(sel: &Selection, cursor: Pos, state: &BattleState) -> Option<UnitId> {
    let t = sel.target?;
    (state.unit(t)?.pos == cursor).then_some(t)
}

/// A walk ended: the attack on the aimed enemy (0428) or the heal of the
/// aimed ally (0451), else the action menu.
fn walk_ended(sel: Selection, state: &BattleState, words: Words<'_>) -> (Mode, Effect) {
    if sel.target.is_some() {
        open_aimed(sel, state, words)
    } else {
        (open_menu(sel, state), Effect::None)
    }
}

/// The unit stands at the path's end, aimed at a unit. An enemy (0428,
/// 0430): the forecast on it with the equipped weapon or spell if that
/// reaches it, else the first that does; left and right swap between those
/// that do. A hurt ally (0451): the list of the unit's heals. The action
/// menu if nothing reaches it.
fn open_aimed(sel: Selection, state: &BattleState, words: Words<'_>) -> (Mode, Effect) {
    if let Some(t) = Targeting::aimed(state, sel.clone()) {
        return show_forecast(t, state);
    }
    match open_heals(&sel, state, words) {
        Some(mode) => (mode, Effect::None),
        None => (open_menu(sel, state), Effect::None),
    }
}

/// The heal list of `sel`'s unit for the ally it is aimed at (Nick, 0451):
/// its heal spells, those that can't reach that ally dimmed. Choosing one
/// opens its preview on that ally; Cancel goes to the action menu, on
/// `Magic`. `None` if no heal reaches it.
fn open_heals(sel: &Selection, state: &BattleState, words: Words<'_>) -> Option<Mode> {
    let heals = ListKind::Spells(heal_choices(state, sel.unit, sel.dest(), sel.target?));
    heals
        .can_choose()
        .then(|| heals.open(sel.clone(), state, words))
}

/// The action menu for `sel`.
pub(super) fn open_menu(sel: Selection, state: &BattleState) -> Mode {
    let attacks = sel.attacks(state);
    let arts = lines_from(&attacks);
    let entries = menu_entries(&sel, (&attacks, &arts));
    let weapons = weapons_from(&attacks);
    let items: Vec<_> = entries
        .iter()
        .map(|e| e.item(e.enabled(&sel, (&weapons, &arts), state)))
        .collect();
    // It opens on the first of Attack, Arts, Magic and Seize that is enabled
    // (Magic only when a spell reaches an enemy: a forest to burn or an ally
    // to heal doesn't make it the default), else Wait: Item, Equip and
    // Escape (leaving the battle, *Claude's starting rule*) are never the
    // default.
    let spells = spells_from(&attacks);
    let first = entries
        .iter()
        .position(|e| match e {
            MenuEntry::Attack | MenuEntry::Arts | MenuEntry::Seize => {
                e.enabled(&sel, (&weapons, &arts), state)
            }
            MenuEntry::Magic => reaches_an_enemy(state, &spells),
            _ => false,
        })
        .or_else(|| entries.iter().position(|&e| e == MenuEntry::Wait));
    let menu = Menu::new(items).focused(first.unwrap_or(0));
    Mode::ActionMenu {
        sel,
        menu,
        weapons,
        arts,
    }
}

/// The action menu for `sel`, focused on `entry` (back from what it opened).
pub(super) fn back_to_entry(sel: Selection, state: &BattleState, entry: MenuEntry) -> Mode {
    let mut mode = open_menu(sel, state);
    if let Mode::ActionMenu { menu, .. } = &mut mode
        && let Some(at) = menu.items().iter().position(|i| i.value == entry)
    {
        *menu = menu.clone().focused(at);
    }
    mode
}

/// The forecast `t`, with the cursor on its target.
fn show_forecast(t: Targeting, state: &BattleState) -> (Mode, Effect) {
    let at = state.unit(t.target()).map_or(t.sel.dest(), |u| u.pos);
    (Mode::Targeting(Box::new(t)), Effect::Cursor(at))
}

/// Whether `unit` belongs to the player and can still act this phase.
fn is_ready_player(state: &BattleState, id: UnitId) -> bool {
    state.unit(id).is_some_and(|u| {
        u.faction == Faction::Player && Phase::of(u.faction) == state.phase() && !u.acted
    })
}

/// What unit `id` threatens ([`threat_tiles`] with its attack ranges: one
/// that never moves only from its own tile).
fn threat_of(state: &BattleState, id: UnitId) -> Option<Threat> {
    let unit = state.unit(id)?;
    let ranges = state.threat_ranges(unit);
    let area = threat_tiles(
        state.map(),
        state.terrain(),
        state.classes(),
        state.units(),
        id,
        &ranges,
    )
    .ok()?;
    Some(Threat { unit: id, area })
}

/// One non-cursor action in `mode`, with the cursor on `cursor`. Cursor
/// movement and unit cycling are the screen's; see [`Mode::cursor_moved`].
/// The map menu lists none of the [shortcuts](MapEntry::SHORTCUTS) (as on
/// the PC); [`step_with`] gives it some. The lists it opens are written in
/// English, and its sounds dropped.
#[cfg(test)]
pub fn step(mode: Mode, action: Action, cursor: Pos, state: &BattleState) -> (Mode, Effect) {
    let audio = &mut crate::audio::unheard();
    step_with(mode, action, cursor, (state, Words::ENGLISH), &[], audio)
}

/// One non-cursor action in `mode`, with the cursor on `cursor`. Cursor
/// movement and unit cycling are the screen's; see [`Mode::cursor_moved`].
/// The lists it opens are written in `words`, the map menu lists
/// `shortcuts` (ticket 1035: those with no button on a platform without a
/// keyboard, `map_menu::shortcuts`), and a prompt's question plays on
/// `audio` (a yes/no never moves, so it plays nothing; the battle's menu
/// sounds are read off the step, `sounds::step_sound`).
pub fn step_with(
    mode: Mode,
    action: Action,
    cursor: Pos,
    (state, words): (&BattleState, Words<'_>),
    shortcuts: &[MapEntry],
    audio: &mut AudioQueue,
) -> (Mode, Effect) {
    let menu = MenuAt {
        state,
        words,
        cursor,
        shortcuts,
    };
    match mode {
        Mode::Idle { threat } => step_idle(threat, action, menu),
        Mode::Selected(sel) => match action {
            Action::Confirm if aimed_at(&sel, cursor, state).is_some() => {
                if sel.path.len() == 1 {
                    open_aimed(sel, state, words)
                } else {
                    let walk = Mode::Moving {
                        sel,
                        t: 0.0,
                        held: 0.0,
                        pace: WALK_TILES_PER_S,
                    };
                    (walk, Effect::None)
                }
            }
            Action::Confirm if cursor == sel.dest() && sel.reach.is_stoppable(cursor) => {
                if sel.path.len() == 1 {
                    (open_menu(sel, state), Effect::None)
                } else {
                    let walk = Mode::Moving {
                        sel,
                        t: 0.0,
                        held: 0.0,
                        pace: WALK_TILES_PER_S,
                    };
                    (walk, Effect::None)
                }
            }
            Action::Cancel => {
                let origin = sel.origin();
                (Mode::default(), Effect::Cursor(origin))
            }
            Action::Info => (Mode::Selected(sel).open_info(cursor, state), Effect::None),
            Action::ToggleMount => mount::toggle(Mode::Selected(sel), state),
            _ => (Mode::Selected(sel), Effect::None),
        },
        Mode::Moving { sel, .. } if action == Action::Confirm => walk_ended(sel, state, words),
        moving @ Mode::Moving { .. } => (moving, Effect::None),
        open @ Mode::ActionMenu { .. } if action == Action::Info => {
            (open.open_info(cursor, state), Effect::None)
        }
        open @ Mode::ActionMenu { .. } if action == Action::ToggleMount => {
            mount::toggle(open, state)
        }
        Mode::ActionMenu {
            sel,
            menu,
            weapons,
            arts,
        } => step_action_menu(sel, menu, (weapons, arts), action, (state, words)),
        Mode::List { sel, menu } => step_list(sel, menu, action, state),
        // When several weapons or spells can make the attack, left and
        // right swap between them instead of changing the target (0430,
        // 0442).
        Mode::Targeting(mut t) => match action {
            Action::CursorLeft | Action::CursorRight if t.can_swap() => {
                t.swap(action == Action::CursorRight, state);
                aim(*t, state)
            }
            _ => step_target(*t, action, state),
        },
        Mode::CastTarget(t) => step_target(*t, action, state),
        Mode::SkillTarget(t) => step_target(*t, action, state),
        Mode::ItemTarget(t) => step_target(*t, action, state),
        Mode::TalkTarget(t) => step_target(t, action, state),
        Mode::KickTarget(t) => step_target(t, action, state),
        Mode::Combat(mut playback) => {
            if action == Action::Cancel {
                playback.skip();
            }
            (Mode::Combat(playback), Effect::None)
        }
        action @ Mode::AiAction(_) => (action, Effect::None),
        Mode::MoveAfter { unit, tiles } => step_move_after(unit, tiles, action, cursor, state),
        other => step_around(other, action, menu, audio),
    }
}

/// Where the map menu opens: in `state`, its unit list written in
/// `words`, with the cursor on `cursor` (for `Unit Info`) and the
/// `shortcuts` the platform lists.
#[derive(Clone, Copy)]
struct MenuAt<'a> {
    state: &'a BattleState,
    words: Words<'a>,
    cursor: Pos,
    shortcuts: &'a [MapEntry],
}

impl MenuAt<'_> {
    /// The map menu, focused on `focus`.
    fn open(self, focus: MapEntry) -> Mode {
        let menu = map_menu_with(self.state, focus, self.shortcuts, self.cursor);
        Mode::MapMenu { menu }
    }
}

/// [`step`] while a unit waits to move after its attack: Confirm on one of
/// `tiles` moves it there, Confirm on the unit stays.
fn step_move_after(
    unit: UnitId,
    tiles: Vec<Pos>,
    action: Action,
    cursor: Pos,
    state: &BattleState,
) -> (Mode, Effect) {
    let here = state.unit(unit).map(|u| u.pos);
    let to = if Some(cursor) == here {
        Some(None)
    } else if tiles.contains(&cursor) {
        Some(Some(cursor))
    } else {
        None
    };
    match to {
        Some(to) if action == Action::Confirm => (
            Mode::default(),
            Effect::Apply(Command::MoveAfter { unit, to }),
        ),
        _ => (Mode::MoveAfter { unit, tiles }, Effect::None),
    }
}

/// [`step_with`] in the modes around the move loop: the map menu and what
/// it opens, the prompts (their questions' sounds on `audio`), the info
/// screen.
fn step_around(
    mode: Mode,
    action: Action,
    at: MenuAt<'_>,
    audio: &mut AudioQueue,
) -> (Mode, Effect) {
    let state = at.state;
    match mode {
        Mode::MapMenu { menu } => step_map_menu(menu, action, (state, at.words)),
        Mode::UnitList { mut menu } => match menu.handle(action) {
            Some(MenuEvent::Chosen(id)) => {
                let at = state.unit(id).map(|u| u.pos);
                (Mode::default(), at.map_or(Effect::None, Effect::Cursor))
            }
            Some(MenuEvent::Cancelled) => (at.open(MapEntry::Units), Effect::None),
            None => (Mode::UnitList { menu }, Effect::None),
        },
        Mode::Objective => match action {
            Action::Confirm | Action::Cancel => (at.open(MapEntry::Objective), Effect::None),
            _ => (Mode::Objective, Effect::None),
        },
        Mode::EndTurnPrompt { ready, mut ask } => {
            // Its own action answers yes too ([`Mode::route`] turns it off
            // once Confirm end turn has a key).
            let answer = if action == Action::EndTurn {
                Some(true)
            } else {
                ask.handle(action, audio)
            };
            match answer {
                Some(true) => (Mode::default(), Effect::Apply(Command::EndPhase)),
                Some(false) => (Mode::default(), Effect::None),
                None => (Mode::EndTurnPrompt { ready, ask }, Effect::None),
            }
        }
        Mode::RestartPrompt(mut ask) => match ask.handle(action, audio) {
            Some(true) => (Mode::default(), Effect::Restart),
            Some(false) => (at.open(MapEntry::Restart), Effect::None),
            None => (Mode::RestartPrompt(ask), Effect::None),
        },
        Mode::SuspendPrompt(mut ask) => match ask.handle(action, audio) {
            Some(true) => (Mode::default(), Effect::Suspend),
            Some(false) => (at.open(MapEntry::Suspend), Effect::None),
            None => (Mode::SuspendPrompt(ask), Effect::None),
        },
        Mode::Info { unit, back } => step_info(unit, back, action, state),
        other => (other, Effect::None),
    }
}

/// Ending the turn: the prompt if player units are still ready, else
/// `EndPhase` at once.
fn end_turn(state: &BattleState) -> (Mode, Effect) {
    match ready_players(state) {
        0 => (Mode::default(), Effect::Apply(Command::EndPhase)),
        ready => (Mode::end_turn_prompt(ready), Effect::None),
    }
}

/// [`step`] in the action menu: an action chosen sends it or opens what
/// it needs (a target, a list); Cancel goes back to steering the path.
fn step_action_menu(
    sel: Selection,
    mut menu: Menu<MenuEntry>,
    (weapons, arts): (Vec<WeaponChoice>, Vec<ArtLine>),
    action: Action,
    (state, words): (&BattleState, Words<'_>),
) -> (Mode, Effect) {
    match menu.handle(action) {
        Some(MenuEvent::Chosen(entry)) => {
            let action = match entry {
                tile if let Some(action) = tile.kind().and_then(ActionKind::action) => action,
                MenuEntry::Dismount => return mount::change(sel, true, state),
                MenuEntry::Mount => return mount::change(sel, false, state),
                MenuEntry::Shop => {
                    let (unit, dest, mount) = (sel.unit, sel.dest(), sel.mount_flag());
                    let mode = Mode::ActionMenu {
                        sel,
                        menu,
                        weapons,
                        arts,
                    };
                    return (mode, Effect::Shop { unit, dest, mount });
                }
                MenuEntry::Talk => return choose_talk(sel, state),
                MenuEntry::Kick => return choose_kick(sel, state),
                MenuEntry::Attack => return choose_attack(sel, &weapons, state),
                list => return open_list(list, sel, (state, words)),
            };
            let cmd = Command::Act {
                unit: sel.unit,
                dest: sel.dest(),
                action,
                mount: sel.mount_flag(),
            };
            apply(cmd)
        }
        Some(MenuEvent::Cancelled) => {
            // Back to steering the path: a change of mount is dropped.
            let mut sel = sel;
            sel.target = None;
            sel.mount = None;
            (Mode::Selected(sel), Effect::None)
        }
        None => {
            let mode = Mode::ActionMenu {
                sel,
                menu,
                weapons,
                arts,
            };
            (mode, Effect::None)
        }
    }
}

/// [`step`] in the map menu; the unit list it opens is written in
/// `words`.
fn step_map_menu(
    mut menu: Menu<MapEntry>,
    action: Action,
    (state, words): (&BattleState, Words<'_>),
) -> (Mode, Effect) {
    match menu.handle(action) {
        Some(MenuEvent::Chosen(entry)) => match entry {
            MapEntry::Units => {
                let menu = unit_list(state, words);
                (Mode::UnitList { menu }, Effect::None)
            }
            MapEntry::Objective => (Mode::Objective, Effect::None),
            MapEntry::Restart => (Mode::restart_prompt(), Effect::None),
            MapEntry::Suspend => (Mode::suspend_prompt(), Effect::None),
            MapEntry::EndTurn => end_turn(state),
            MapEntry::Options => (Mode::MapMenu { menu }, Effect::Options),
            MapEntry::Guides => (Mode::MapMenu { menu }, Effect::Guides),
            // A shortcut (ticket 1035): the menu closes and its key acts.
            shortcut @ (MapEntry::DangerZone | MapEntry::AutoEnd | MapEntry::UnitInfo) => (
                Mode::default(),
                shortcut.action().map_or(Effect::None, Effect::Press),
            ),
        },
        Some(MenuEvent::Cancelled) => (Mode::default(), Effect::None),
        None => (Mode::MapMenu { menu }, Effect::None),
    }
}

/// The units the info screen cycles through from `id`: its faction's that
/// the player sees (1278), in reading order `(y, x)`.
fn same_faction(state: &BattleState, id: UnitId) -> Vec<UnitId> {
    let Some(faction) = state.unit(id).map(|u| u.faction) else {
        return vec![];
    };
    let mut units: Vec<_> = state
        .units()
        .iter()
        .filter(|u| u.faction == faction && state.sees(Faction::Player, u.pos))
        .collect();
    units.sort_by_key(|u| (u.pos.y, u.pos.x));
    units.iter().map(|u| u.id).collect()
}

/// [`step`] on the info screen: Down or `NextUnit` shows the next unit of
/// the same faction, Up or `PrevUnit` the previous one (wrapping); Cancel
/// or Info closes it with the cursor on the unit last shown, or back to
/// `back` (the selection it was opened from) with the cursor where it was.
fn step_info(
    unit: UnitId,
    back: Option<Box<Mode>>,
    action: Action,
    state: &BattleState,
) -> (Mode, Effect) {
    let forward = match action {
        Action::CursorDown | Action::NextUnit => true,
        Action::CursorUp | Action::PrevUnit => false,
        Action::Cancel | Action::Info => {
            if let Some(back) = back {
                return (*back, Effect::None);
            }
            let at = state.unit(unit).map(|u| u.pos);
            return (Mode::default(), at.map_or(Effect::None, Effect::Cursor));
        }
        _ => return (Mode::Info { unit, back }, Effect::None),
    };
    let units = same_faction(state, unit);
    let next = units
        .iter()
        .position(|&u| u == unit)
        .map_or(unit, |i| units[wrap_step(i, units.len(), forward)]);
    (Mode::Info { unit: next, back }, Effect::None)
}

/// `Attack` chosen in the action menu: the forecast with the equipped weapon
/// if it reaches someone, else the first that does (0442; the action menu
/// again if none does, which the enabled entry rules out).
fn choose_attack(sel: Selection, weapons: &[WeaponChoice], state: &BattleState) -> (Mode, Effect) {
    match Targeting::attack(state, sel.clone(), weapons) {
        Some(t) => show_forecast(t, state),
        None => (back_to_entry(sel, state, MenuEntry::Attack), Effect::None),
    }
}

/// A list chosen in the action menu (`Arts`, `Magic`, `Skill`, `Item`,
/// `Equip`): the list, or the action menu again, on `entry`, if no line of
/// it can be chosen (which the enabled entry rules out). The list is
/// written in `words`.
fn open_list(
    entry: MenuEntry,
    sel: Selection,
    (state, words): (&BattleState, Words<'_>),
) -> (Mode, Effect) {
    let mode = match ListKind::of(entry, &sel, state) {
        Some(kind) if kind.can_choose() => kind.open(sel, state, words),
        _ => back_to_entry(sel, state, entry),
    };
    (mode, Effect::None)
}

/// [`step`] in a list: Confirm does what the line does ([`choose_line`]),
/// Cancel goes back to the action menu, on the entry that opened it.
fn step_list(
    sel: Selection,
    mut menu: Menu<Line>,
    action: Action,
    state: &BattleState,
) -> (Mode, Effect) {
    match menu.handle(action) {
        Some(MenuEvent::Chosen(line)) => choose_line(sel, menu, &line, state),
        Some(MenuEvent::Cancelled) => {
            let entry = list_entry(&menu);
            (back_to_entry(sel, state, entry), Effect::None)
        }
        None => (Mode::List { sel, menu }, Effect::None),
    }
}

/// `line` of the list `menu` chosen: an art opens its forecast (an art used
/// as an action of its own, Overwatch, is used at once); a spell
/// picks what it is cast on, an item who it is used on, the cursor on the
/// first; a skill that needs no target is used at once, Shove picks who it
/// is used on; a weapon or spell is equipped and the action menu reopens
/// (the unit hasn't acted). The list stays as it is if the line can't be
/// chosen.
fn choose_line(
    sel: Selection,
    menu: Menu<Line>,
    line: &Line,
    state: &BattleState,
) -> (Mode, Effect) {
    let (s, m) = (sel.clone(), menu.clone());
    let chosen = match line {
        // (The menu never chooses a dimmed, unusable art.)
        Line::Art(art) => match &art.technique {
            super::art_list::Technique::Art(id) if art.technique.is_action(state) => Some(apply(
                super::art_list::action_art_command(&sel, id, art.slot),
            )),
            _ => Targeting::art(state, s, m, art).map(|t| show_forecast(t, state)),
        },
        Line::Spell(c) => CastTargeting::new(state, s, m, c.clone()).map(|t| aim(t, state)),
        // (The menu never chooses a dimmed, unusable skill.)
        Line::Skill(c) if !c.needs_target => Some(apply(use_command(&sel, &c.skill, None))),
        Line::Skill(c) => SkillTargeting::new(s, m, c.clone()).map(|t| aim(t, state)),
        Line::Item(group) => ItemTargeting::new(s, m, group.clone()).map(|t| aim(t, state)),
        // (The menu never chooses a dimmed, unusable weapon.)
        Line::Equip(c) => {
            let cmd = equip_command(sel.unit, c.what.clone());
            Some((Mode::default(), Effect::ApplyStay(cmd, Box::new(s))))
        }
    };
    chosen.unwrap_or((Mode::List { sel, menu }, Effect::None))
}

/// Sending `cmd`, which ends the unit's action.
fn apply(cmd: Command) -> (Mode, Effect) {
    (Mode::default(), Effect::Apply(cmd))
}

/// `Talk` chosen: pick who to talk to, the cursor on the first (the action
/// menu again if nobody is there, which the menu rules out).
fn choose_talk(sel: Selection, state: &BattleState) -> (Mode, Effect) {
    let targets = state.talk_targets(sel.unit, sel.dest());
    let Some(at) = targets
        .first()
        .and_then(|&id| state.unit(id))
        .map(|u| u.pos)
    else {
        return (back_to_entry(sel, state, MenuEntry::Talk), Effect::None);
    };
    let mode = Mode::TalkTarget(TalkTargeting {
        sel,
        targets,
        index: 0,
    });
    (mode, Effect::Cursor(at))
}

/// `Kick` chosen: pick which keg next to the unit's path end to kick, the
/// cursor on the first (the action menu again if none is there, which the
/// menu rules out).
fn choose_kick(sel: Selection, state: &BattleState) -> (Mode, Effect) {
    let kegs = state.kegs_next_to(sel.dest());
    let Some(&at) = kegs.first() else {
        return (back_to_entry(sel, state, MenuEntry::Kick), Effect::None);
    };
    let mode = Mode::KickTarget(KickTargeting {
        sel,
        kegs,
        index: 0,
    });
    (mode, Effect::Cursor(at))
}

/// Where the cursor goes to show `target`, the user of an item at `sel`'s
/// path end or another unit.
fn target_tile(state: &BattleState, sel: &Selection, target: UnitId) -> Option<Pos> {
    if target == sel.unit {
        Some(sel.dest())
    } else {
        state.unit(target).map(|u| u.pos)
    }
}

/// Picking on the map what a chosen action is used on (ticket 1161): an
/// attack's target, with the forecast; a spell's, a skill's or an item's;
/// who to talk to. [`step_target`] steps them all.
trait Picker: Sized {
    /// Moves to the next target (or the previous one), wrapping.
    fn cycle_target(&mut self, forward: bool, state: &BattleState);
    /// The tile the cursor shows the target on.
    fn tile(&self, state: &BattleState) -> Option<Pos>;
    /// What Confirm does: the command it sends, and the mode after it.
    fn confirm(self, state: &BattleState) -> (Mode, Effect);
    /// What Cancel goes back to: the list or menu it was opened from.
    fn back(self, state: &BattleState) -> Mode;
    /// The mode that picks with it.
    fn into_mode(self) -> Mode;
    /// What any other key does: nothing.
    fn other_key(self, _: &BattleState) -> (Mode, Effect) {
        (self.into_mode(), Effect::None)
    }
}

/// [`step`] while picking a target: the cursor keys and
/// `NextUnit`/`PrevUnit` cycle the targets (right, down and next go
/// forward; left, up and previous go back), the cursor on the one picked.
/// Confirm does what the picker does ([`Picker::confirm`]); Cancel goes
/// back to what it was opened from with the cursor on the unit.
fn step_target<P: Picker>(mut p: P, action: Action, state: &BattleState) -> (Mode, Effect) {
    let forward = match action {
        Action::CursorRight | Action::CursorDown | Action::NextUnit => true,
        Action::CursorLeft | Action::CursorUp | Action::PrevUnit => false,
        Action::Confirm => return p.confirm(state),
        Action::Cancel => {
            let back = p.back(state);
            let at = back.selection().map(Selection::dest);
            return (back, at.map_or(Effect::None, Effect::Cursor));
        }
        _ => return p.other_key(state),
    };
    p.cycle_target(forward, state);
    aim(p, state)
}

/// Picking with `p`, the cursor on its target.
fn aim<P: Picker>(p: P, state: &BattleState) -> (Mode, Effect) {
    let at = p.tile(state);
    (p.into_mode(), at.map_or(Effect::None, Effect::Cursor))
}

impl Picker for Targeting {
    fn cycle_target(&mut self, forward: bool, state: &BattleState) {
        self.cycle(forward, state);
    }

    fn tile(&self, state: &BattleState) -> Option<Pos> {
        state.unit(self.target()).map(|u| u.pos)
    }

    fn confirm(self, _: &BattleState) -> (Mode, Effect) {
        apply(self.command())
    }

    /// The arts list the forecast was opened from, else the action menu,
    /// on `Attack` (`Magic` for a spell).
    fn back(self, state: &BattleState) -> Mode {
        let entry = match self.with {
            Equipped::Weapon(_) => MenuEntry::Attack,
            Equipped::Spell(_) => MenuEntry::Magic,
        };
        match self.arts {
            Some(menu) => Mode::List {
                sel: self.sel,
                menu,
            },
            None => back_to_entry(self.sel, state, entry),
        }
    }

    fn into_mode(self) -> Mode {
        Mode::Targeting(Box::new(self))
    }
}

impl Picker for CastTargeting {
    fn cycle_target(&mut self, forward: bool, state: &BattleState) {
        self.cycle(forward, state);
    }

    fn tile(&self, state: &BattleState) -> Option<Pos> {
        target_pos(state, self.target())
    }

    fn confirm(self, _: &BattleState) -> (Mode, Effect) {
        apply(self.command())
    }

    fn back(self, _: &BattleState) -> Mode {
        let (sel, menu) = (self.sel, self.menu);
        Mode::List { sel, menu }
    }

    fn into_mode(self) -> Mode {
        Mode::CastTarget(Box::new(self))
    }
}

impl Picker for SkillTargeting {
    fn cycle_target(&mut self, forward: bool, _: &BattleState) {
        self.cycle(forward);
    }

    fn tile(&self, state: &BattleState) -> Option<Pos> {
        state.unit(self.target()).map(|u| u.pos)
    }

    fn confirm(self, _: &BattleState) -> (Mode, Effect) {
        apply(self.command())
    }

    fn back(self, _: &BattleState) -> Mode {
        let (sel, menu) = (self.sel, self.menu);
        Mode::List { sel, menu }
    }

    fn into_mode(self) -> Mode {
        Mode::SkillTarget(Box::new(self))
    }
}

impl Picker for ItemTargeting {
    fn cycle_target(&mut self, forward: bool, _: &BattleState) {
        self.cycle(forward);
    }

    fn tile(&self, state: &BattleState) -> Option<Pos> {
        target_tile(state, &self.sel, self.target())
    }

    fn confirm(self, _: &BattleState) -> (Mode, Effect) {
        apply(self.command())
    }

    fn back(self, _: &BattleState) -> Mode {
        let (sel, menu) = (self.sel, self.menu);
        Mode::List { sel, menu }
    }

    fn into_mode(self) -> Mode {
        Mode::ItemTarget(Box::new(self))
    }
}

/// Picking who to talk to (0705): the cursor keys and
/// `NextUnit`/`PrevUnit` cycle `targets`, Confirm talks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TalkTargeting {
    /// The unit talking and its path (it stands at the path's end).
    pub sel: Selection,
    /// The units it can talk to ([`BattleState::talk_targets`]).
    pub targets: Vec<UnitId>,
    /// The one under the cursor.
    pub index: usize,
}

impl Picker for TalkTargeting {
    fn cycle_target(&mut self, forward: bool, _: &BattleState) {
        self.index = wrap_step(self.index, self.targets.len(), forward);
    }

    fn tile(&self, state: &BattleState) -> Option<Pos> {
        let id = *self.targets.get(self.index)?;
        state.unit(id).map(|u| u.pos)
    }

    /// Talks: free, so the action menu opens again after the scene.
    fn confirm(self, state: &BattleState) -> (Mode, Effect) {
        let Some(&target) = self.targets.get(self.index) else {
            return (self.back(state), Effect::None);
        };
        let cmd = Command::Talk {
            unit: self.sel.unit,
            dest: self.sel.dest(),
            target,
        };
        (Mode::default(), Effect::ApplyStay(cmd, Box::new(self.sel)))
    }

    /// The action menu, on `Talk`.
    fn back(self, state: &BattleState) -> Mode {
        back_to_entry(self.sel, state, MenuEntry::Talk)
    }

    /// Puts the cursor back on the target.
    fn other_key(self, state: &BattleState) -> (Mode, Effect) {
        aim(self, state)
    }

    fn into_mode(self) -> Mode {
        Mode::TalkTarget(self)
    }
}

/// Picking which keg to kick (1443): the cursor keys and
/// `NextUnit`/`PrevUnit` cycle `kegs`, Confirm kicks it, which ends the
/// unit's action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KickTargeting {
    /// The unit kicking and its path (it stands at the path's end).
    pub sel: Selection,
    /// The kegs next to it ([`BattleState::kegs_next_to`]).
    pub kegs: Vec<Pos>,
    /// The one under the cursor.
    pub index: usize,
}

impl Picker for KickTargeting {
    fn cycle_target(&mut self, forward: bool, _: &BattleState) {
        self.index = wrap_step(self.index, self.kegs.len(), forward);
    }

    fn tile(&self, _: &BattleState) -> Option<Pos> {
        self.kegs.get(self.index).copied()
    }

    fn confirm(self, state: &BattleState) -> (Mode, Effect) {
        let Some(&keg) = self.kegs.get(self.index) else {
            return (self.back(state), Effect::None);
        };
        apply(Command::Act {
            unit: self.sel.unit,
            dest: self.sel.dest(),
            action: trpg_core::UnitAction::Kick { keg },
            mount: self.sel.mount_flag(),
        })
    }

    /// The action menu, on `Kick`.
    fn back(self, state: &BattleState) -> Mode {
        back_to_entry(self.sel, state, MenuEntry::Kick)
    }

    /// Puts the cursor back on the keg.
    fn other_key(self, state: &BattleState) -> (Mode, Effect) {
        aim(self, state)
    }

    fn into_mode(self) -> Mode {
        Mode::KickTarget(self)
    }
}

/// The unit on `pos`, if the player sees it there: on a dark floor a unit
/// in the dark is as good as not there (ticket 1278).
pub fn seen_unit_at(state: &BattleState, pos: Pos) -> Option<&trpg_core::Unit> {
    let unit = state.units().iter().find(|u| u.pos == pos)?;
    state.sees(Faction::Player, pos).then_some(unit)
}

/// [`step`] while browsing: Confirm selects a ready player unit or toggles
/// another faction's unit's threat area, and opens the map menu on an empty
/// tile; Cancel hides the threat area, or opens the map menu if none is
/// shown; `Info` opens the info screen of the unit under the cursor;
/// `EndTurn` ends the phase (asking first if units are still ready).
fn step_idle(threat: Option<Threat>, action: Action, at: MenuAt<'_>) -> (Mode, Effect) {
    let MenuAt { state, cursor, .. } = at;
    let idle = |threat| (Mode::Idle { threat }, Effect::None);
    match action {
        Action::Confirm => {
            let Some(unit) = seen_unit_at(state, cursor) else {
                return (at.open(MapEntry::Units), Effect::None);
            };
            if is_ready_player(state, unit.id) {
                return match Selection::new(state, unit.id) {
                    Some(sel) => (Mode::Selected(sel), Effect::None),
                    None => idle(threat),
                };
            }
            if unit.faction == Faction::Player {
                return idle(threat);
            }
            if threat.as_ref().is_some_and(|t| t.unit == unit.id) {
                idle(None)
            } else {
                idle(threat_of(state, unit.id))
            }
        }
        Action::Cancel if threat.is_some() => idle(None),
        Action::Cancel | Action::Menu => (at.open(MapEntry::Units), Effect::None),
        Action::Info => match seen_unit_at(state, cursor) {
            Some(unit) => {
                let info = Mode::Info {
                    unit: unit.id,
                    back: None,
                };
                (info, Effect::None)
            }
            None => idle(threat),
        },
        Action::EndTurn => end_turn(state),
        _ => idle(threat),
    }
}

#[cfg(test)]
mod tests {
    use trpg_core::Objective;

    use super::*;
    use crate::screen::tests::ctx;
    use crate::screens::battle::art_list::Technique;
    use crate::screens::battle::attack::can_hit;
    use crate::screens::battle::playback::TIMINGS;
    use crate::screens::battle::quick_battle;
    use crate::screens::battle::testing::{Lines as _, Values as _};
    use crate::screens::battle::testing::{battle_with, skirmish, vaulted, wait};
    use crate::widgets::menu::{Label, english};
    use trpg_core::UnitAction;

    use crate::screens::battle::testing::p;

    /// A keymap with `pairs` bound.
    fn keys(pairs: &[(&str, Action)]) -> Keymap {
        let bindings = pairs
            .iter()
            .filter_map(|&(c, a)| trpg_content::Chord::parse(c).ok().map(|c| (c, a)));
        Keymap::new(bindings, trpg_content::RepeatDef::default())
    }

    #[test]
    fn route_applies_the_optional_split_keys() {
        use Action::{Cancel, Confirm, ConfirmEndTurn, EndTurn, Select};
        let plain = keys(&[("f", Confirm), ("Space", EndTurn)]);
        let split = keys(&[
            ("f", Confirm),
            ("Space", EndTurn),
            ("g", Select),
            ("Enter", ConfirmEndTurn),
        ]);
        let map = [
            Mode::default(),
            Mode::MoveAfter {
                unit: UnitId(1),
                tiles: vec![],
            },
        ];
        for mode in &map {
            assert!(mode.picks_on_map());
            assert_eq!(mode.route(Confirm, &plain, Device::Keyboard), Some(Confirm));
            assert_eq!(mode.route(Confirm, &split, Device::Keyboard), None);
            assert_eq!(mode.route(Select, &split, Device::Keyboard), Some(Confirm));
            assert_eq!(mode.route(Cancel, &split, Device::Keyboard), Some(Cancel));
            assert_eq!(mode.route(EndTurn, &split, Device::Keyboard), Some(EndTurn));
        }
        // Menus keep Confirm; Select does nothing there.
        let menu = Mode::Objective;
        assert!(!menu.picks_on_map());
        assert_eq!(menu.route(Confirm, &split, Device::Keyboard), Some(Confirm));
        assert_eq!(menu.route(Select, &split, Device::Keyboard), Some(Select));
        let (menu, _) = step(
            menu,
            Select,
            p(0, 0),
            &quick_battle(&ctx().game.content).unwrap(),
        );
        assert_eq!(menu, Mode::Objective);
        // The end-turn prompt.
        let prompt = Mode::end_turn_prompt(2);
        assert_eq!(
            prompt.route(EndTurn, &plain, Device::Keyboard),
            Some(Confirm)
        );
        assert_eq!(
            prompt.route(Confirm, &plain, Device::Keyboard),
            Some(Confirm)
        );
        assert_eq!(prompt.route(EndTurn, &split, Device::Keyboard), None);
        assert_eq!(
            prompt.route(ConfirmEndTurn, &split, Device::Keyboard),
            Some(Confirm)
        );
        assert_eq!(
            prompt.route(Confirm, &split, Device::Keyboard),
            Some(Confirm)
        );
        assert_eq!(prompt.route(Cancel, &split, Device::Keyboard), Some(Cancel));
        // A pad has no button for Select or Confirm end turn: its Confirm
        // still picks and accepts (0230).
        let pad = Device::Pad(crate::input::PadKind::Xbox);
        assert_eq!(Mode::default().route(Confirm, &split, pad), Some(Confirm));
        assert_eq!(prompt.route(EndTurn, &split, pad), Some(Confirm));
    }

    /// Ticket 1185: each prompt is a yes/no `Ask`: Confirm says yes,
    /// Cancel no, the end-turn prompt's own action yes too, and the cursor
    /// keys nothing.
    #[test]
    fn the_prompts_answer_yes_to_confirm_and_no_to_cancel() {
        let s = quick();
        let at = p(0, 0);
        let end = Mode::end_turn_prompt(2);
        for yes in [Action::Confirm, Action::EndTurn] {
            let ended = (Mode::default(), Effect::Apply(Command::EndPhase));
            assert_eq!(step(end.clone(), yes, at, &s), ended, "{yes:?}");
        }
        let no = step(end.clone(), Action::Cancel, at, &s);
        assert_eq!(no, (Mode::default(), Effect::None));
        let moved = step(end.clone(), Action::CursorDown, at, &s);
        assert_eq!(moved, (end, Effect::None));
        for (prompt, yes) in [
            (Mode::restart_prompt(), Effect::Restart),
            (Mode::suspend_prompt(), Effect::Suspend),
        ] {
            assert_eq!(step(prompt.clone(), Action::Confirm, at, &s).1, yes);
            let (back, effect) = step(prompt.clone(), Action::Cancel, at, &s);
            assert!(matches!(back, Mode::MapMenu { .. }), "{back:?}");
            assert_eq!(effect, Effect::None);
            let moved = step(prompt.clone(), Action::CursorUp, at, &s);
            assert_eq!(moved, (prompt, Effect::None));
        }
    }

    /// The Quick Battle: lord 1 at (3, 5), knight 2 at (4, 6), archer 3 at
    /// (2, 4); brigands 4 at (8, 2) and 5 at (7, 4), raider 6 at (7, 1).
    fn quick() -> BattleState {
        quick_battle(&ctx().game.content).unwrap()
    }

    /// The Quick Battle with `objective`.
    fn with_objective(objective: Objective) -> BattleState {
        let c = ctx();
        let q = quick();
        battle_with(&c, q.map().clone(), q.units().to_vec(), objective)
    }

    /// `actions` from `mode` with the cursor on `cursor`, stopping at the
    /// first effect other than `None`.
    fn run(mode: Mode, actions: &[Action], cursor: Pos, s: &BattleState) -> (Mode, Effect) {
        let mut mode = mode;
        for &a in actions {
            let (m, effect) = step(mode, a, cursor, s);
            if effect != Effect::None {
                return (m, effect);
            }
            mode = m;
        }
        (mode, Effect::None)
    }

    /// The lord selected, with the cursor (and path) steered through
    /// `cursor`.
    fn selected(s: &BattleState, cursor: &[Pos]) -> Selection {
        let (Mode::Selected(mut sel), Effect::None) =
            step(Mode::default(), Action::Confirm, p(3, 5), s)
        else {
            panic!("the lord isn't selected");
        };
        for &to in cursor {
            sel.steer(to, s);
        }
        sel
    }

    #[test]
    fn confirm_on_a_ready_player_unit_selects_it_with_its_ranges() {
        let s = quick();
        let sel = selected(&s, &[]);
        assert_eq!((sel.unit, sel.path.clone()), (UnitId(1), vec![p(3, 5)]));
        assert_eq!((sel.origin(), sel.dest()), (p(3, 5), p(3, 5)));
        // Mov 5, through the knight's tile.
        assert!(sel.moves.contains(p(3, 5)) && sel.moves.contains(p(4, 6)));
        assert!(sel.moves.contains(p(5, 5)) && !sel.moves.contains(p(10, 5)));
        assert!(!sel.attack.is_empty());
        for pos in sel.attack.iter() {
            assert!(!sel.moves.contains(pos), "{pos:?} is in both");
        }
        // The knight's tile is passable but not a place to stop.
        assert!(!sel.reach.is_stoppable(p(4, 6)));
    }

    #[test]
    fn confirm_elsewhere_while_browsing_does_nothing() {
        let mut s = quick();
        // A player unit that has acted.
        wait(&mut s, 2);
        assert_eq!(
            step(Mode::default(), Action::Confirm, p(2, 4), &s),
            (Mode::default(), Effect::None)
        );
        // Other keys.
        for a in [Action::Info, Action::DangerZone, Action::EndTurn] {
            assert_eq!(step(Mode::default(), a, p(3, 5), &s).1, Effect::None);
        }
    }

    #[test]
    fn confirm_moves_only_to_a_stoppable_path_end() {
        let s = quick();
        // Onto the knight: passable, not stoppable. Ignored.
        let sel = selected(&s, &[p(4, 5), p(4, 6)]);
        assert_eq!(sel.dest(), p(4, 6));
        let (mode, effect) = step(Mode::Selected(sel.clone()), Action::Confirm, p(4, 6), &s);
        assert_eq!((mode, effect), (Mode::Selected(sel), Effect::None));
        // The cursor off the path's end (on an unreachable tile). Ignored.
        let sel = selected(&s, &[p(4, 5)]);
        let (mode, _) = step(Mode::Selected(sel.clone()), Action::Confirm, p(13, 0), &s);
        assert_eq!(mode, Mode::Selected(sel));
        // On an empty reachable tile: the walk starts.
        let sel = selected(&s, &[p(4, 5), p(5, 5)]);
        let (mode, effect) = step(Mode::Selected(sel.clone()), Action::Confirm, p(5, 5), &s);
        assert_eq!(effect, Effect::None);
        assert_eq!(
            mode,
            Mode::Moving {
                sel,
                t: 0.0,
                held: 0.0,
                pace: WALK_TILES_PER_S,
            }
        );
        // On the unit itself: straight to the menu.
        let sel = selected(&s, &[]);
        let (mode, _) = step(Mode::Selected(sel), Action::Confirm, p(3, 5), &s);
        assert!(matches!(mode, Mode::ActionMenu { .. }), "{mode:?}");
    }

    #[test]
    fn cancel_while_selected_puts_the_cursor_back_on_the_unit() {
        let s = quick();
        let sel = selected(&s, &[p(4, 5), p(5, 5)]);
        assert_eq!(
            step(Mode::Selected(sel.clone()), Action::Cancel, p(5, 5), &s),
            (Mode::default(), Effect::Cursor(p(3, 5)))
        );
        // Other keys keep the selection.
        assert_eq!(
            step(Mode::Selected(sel.clone()), Action::DangerZone, p(5, 5), &s),
            (Mode::Selected(sel), Effect::None)
        );
    }

    /// 1307: with a unit selected, Info on another unit's tile shows that
    /// unit (ours or the enemy's), on an empty tile the selected one; the
    /// action menu shows the selected one wherever the cursor is.
    #[test]
    fn info_while_selected_shows_the_unit_under_the_cursor() {
        let s = quick();
        let sel = selected(&s, &[p(4, 5)]);
        let lord = UnitId(1);
        let mode = Mode::Selected(sel.clone());
        let enemy = s.units().iter().find(|u| u.faction != Faction::Player);
        let ours = s
            .units()
            .iter()
            .find(|u| u.faction == Faction::Player && u.id != lord);
        for other in [enemy.unwrap(), ours.unwrap()] {
            assert_eq!(mode.info_unit(other.pos, &s), Some(other.id));
            let (info, _) = step(mode.clone(), Action::Info, other.pos, &s);
            let back = Some(Box::new(mode.clone()));
            assert_eq!(
                info,
                Mode::Info {
                    unit: other.id,
                    back
                }
            );
            assert_eq!(
                step(info, Action::Cancel, other.pos, &s),
                (mode.clone(), Effect::None)
            );
        }
        let empty = p(4, 5);
        assert!(s.units().iter().all(|u| u.pos != empty));
        assert_eq!(mode.info_unit(empty, &s), Some(lord));
        assert_eq!(mode.info_unit(p(3, 5), &s), Some(lord));
        assert_eq!(Mode::default().info_unit(p(3, 5), &s), None);
        let menu = open_menu(sel, &s);
        let far = enemy.unwrap().pos;
        assert_eq!(menu.info_unit(far, &s), Some(lord));
    }

    #[test]
    fn info_while_selected_shows_the_unit_and_cancel_returns_to_the_selection() {
        let s = quick();
        let sel = selected(&s, &[p(4, 5), p(5, 5)]);
        let lord = UnitId(1);
        let (info, effect) = step(Mode::Selected(sel.clone()), Action::Info, p(5, 5), &s);
        let back = Some(Box::new(Mode::Selected(sel.clone())));
        assert_eq!(
            (&info, effect),
            (&Mode::Info { unit: lord, back }, Effect::None)
        );
        // Paging through the faction keeps the way back.
        let (next, _) = step(info, Action::NextUnit, p(5, 5), &s);
        assert!(
            matches!(&next, Mode::Info { back: Some(_), .. }),
            "{next:?}"
        );
        // Cancel or Info: the same selection, the cursor where it was.
        for close in [Action::Cancel, Action::Info] {
            assert_eq!(
                step(next.clone(), close, p(5, 5), &s),
                (Mode::Selected(sel.clone()), Effect::None)
            );
        }
        // From the action menu too, back to the menu as it was.
        let (menu, _) = step(Mode::Selected(sel), Action::Confirm, p(5, 5), &s);
        let menu = (0..4).fold(menu, |m, _| m.tick(1.0, false, &s, Words::ENGLISH));
        assert!(matches!(menu, Mode::ActionMenu { .. }), "{menu:?}");
        let (info, _) = step(menu.clone(), Action::Info, p(5, 5), &s);
        assert!(
            matches!(&info, Mode::Info { unit, .. } if *unit == lord),
            "{info:?}"
        );
        assert_eq!(
            step(info, Action::Cancel, p(5, 5), &s),
            (menu, Effect::None)
        );
    }

    #[test]
    fn the_walk_steps_at_twelve_tiles_a_second_then_opens_the_menu() {
        let s = quick();
        let sel = selected(&s, &[p(4, 5), p(5, 5), p(6, 5)]);
        let mut mode = Mode::Moving {
            sel,
            t: 0.0,
            held: 0.0,
            pace: WALK_TILES_PER_S,
        };
        let lord = UnitId(1);
        assert_eq!(mode.drawn_pos(lord), Some(p(3, 5)));
        assert_eq!(mode.drawn_pos(UnitId(2)), None);
        assert!(!mode.cursor_free());
        let tick = 1.0 / WALK_TILES_PER_S;
        mode = mode.tick(tick * 1.01, false, &s, Words::ENGLISH);
        assert_eq!(mode.drawn_pos(lord), Some(p(4, 5)));
        mode = mode.tick(tick, false, &s, Words::ENGLISH);
        assert_eq!(mode.drawn_pos(lord), Some(p(5, 5)));
        // A bad frame time changes nothing.
        mode = mode.tick(f32::NAN, false, &s, Words::ENGLISH);
        mode = mode.tick(-1.0, false, &s, Words::ENGLISH);
        assert_eq!(mode.drawn_pos(lord), Some(p(5, 5)));
        // Keys other than Confirm are ignored while walking.
        for a in [Action::Cancel, Action::CursorLeft, Action::Info] {
            let (m, effect) = step(mode.clone(), a, p(6, 5), &s);
            assert_eq!((&m, effect), (&mode, Effect::None));
        }
        mode = mode.tick(tick, false, &s, Words::ENGLISH);
        // At the end: the menu, the unit drawn there.
        assert!(matches!(mode, Mode::ActionMenu { .. }), "{mode:?}");
        assert_eq!(mode.drawn_pos(lord), Some(p(6, 5)));
        assert_eq!(mode.drawn_pos(UnitId(2)), None);
        assert!(!mode.cursor_free());
        assert_eq!(mode.selection().map(|s| s.unit), Some(lord));
        // Browsing: nothing is drawn elsewhere, nothing is selected.
        assert_eq!(Mode::default().drawn_pos(lord), None);
        assert_eq!(Mode::default().selection(), None);
        assert_eq!(
            Mode::default().tick(1.0, true, &s, Words::ENGLISH),
            Mode::default()
        );
    }

    #[test]
    fn holding_or_pressing_confirm_skips_the_walk() {
        let s = quick();
        let sel = selected(&s, &[p(4, 5), p(5, 5), p(6, 5), p(7, 5)]);
        let walk = Mode::Moving {
            sel,
            t: 0.0,
            held: 0.0,
            pace: WALK_TILES_PER_S,
        };
        let menu = |m: &Mode| matches!(m, Mode::ActionMenu { .. });
        // Held, but not long enough; released; held again long enough.
        let short = HOLD_SKIP_S * 0.6;
        let mut mode = walk.clone().tick(short, true, &s, Words::ENGLISH);
        assert!(!menu(&mode));
        mode = mode
            .tick(0.0, false, &s, Words::ENGLISH)
            .tick(short, true, &s, Words::ENGLISH);
        assert!(!menu(&mode), "the hold restarted when released");
        mode = mode.tick(short, true, &s, Words::ENGLISH);
        assert!(menu(&mode));
        // The hold alone skips: early in the walk, held just past the limit.
        let Mode::Moving { sel, .. } = walk.clone() else {
            unreachable!()
        };
        let nearly = Mode::Moving {
            sel,
            t: 0.0,
            held: short,
            pace: WALK_TILES_PER_S,
        };
        assert!(menu(&nearly.clone().tick(short, true, &s, Words::ENGLISH)));
        assert!(!menu(&nearly.tick(short, false, &s, Words::ENGLISH)));
        // A new press skips at once.
        let (mode, _) = step(walk, Action::Confirm, p(7, 5), &s);
        assert!(menu(&mode));
    }

    /// The lord walked to (5, 5), its menu open.
    fn lord_menu(s: &BattleState) -> Mode {
        let sel = selected(s, &[p(4, 5), p(5, 5)]);
        let walk = Mode::Moving {
            sel,
            t: 0.0,
            held: 0.0,
            pace: WALK_TILES_PER_S,
        };
        walk.tick(1.0, false, s, Words::ENGLISH)
    }

    #[test]
    fn the_menu_offers_a_disabled_attack_and_wait_then_waits() {
        let s = quick();
        let mode = lord_menu(&s);
        let Mode::ActionMenu { menu, .. } = &mode else {
            panic!("{mode:?}");
        };
        let entries = menu.values();
        assert_eq!(
            entries,
            &[
                MenuEntry::Attack,
                MenuEntry::Arts,
                MenuEntry::Skill,
                MenuEntry::Item,
                MenuEntry::Equip,
                MenuEntry::Wait
            ]
        );
        let labels: Vec<(String, bool)> = menu
            .items()
            .iter()
            .map(|i| (english(&i.label), i.enabled))
            .collect();
        let labels: Vec<(&str, bool)> = labels.iter().map(|(l, e)| (l.as_str(), *e)).collect();
        // Nobody is hurt (no item to use) and nobody is in reach of a sword
        // or its arts, but the lord has two weapons and its Inspire has
        // allies near to inspire.
        let want = [
            ("Attack", false),
            ("Arts", false),
            ("Skill", true),
            ("Item", false),
            ("Equip", true),
            ("Wait", true),
        ];
        assert_eq!(labels, want);
        // Up and Down stay on Wait; Confirm sends the move and the wait.
        let (mode, effect) = run(
            mode,
            &[Action::CursorUp, Action::CursorDown, Action::Confirm],
            p(5, 5),
            &s,
        );
        assert_eq!(mode, Mode::default());
        assert_eq!(
            effect,
            Effect::Apply(Command::Act {
                unit: UnitId(1),
                dest: p(5, 5),
                action: UnitAction::Wait,
                mount: None,
            })
        );
    }

    #[test]
    fn cancel_in_the_menu_goes_back_to_the_same_path() {
        let s = quick();
        let mode = lord_menu(&s);
        let sel = mode.selection().cloned().unwrap();
        assert_eq!(sel.path, [p(3, 5), p(4, 5), p(5, 5)]);
        assert_eq!(
            step(mode, Action::Cancel, p(5, 5), &s),
            (Mode::Selected(sel), Effect::None)
        );
    }

    #[test]
    fn seize_is_offered_only_where_it_is_legal() {
        let seize = |by_lord| Objective::Seize {
            pos: p(5, 5),
            by_lord,
            turn_limit: None,
        };
        let s = with_objective(seize(true));
        let Mode::ActionMenu { menu, .. } = lord_menu(&s) else {
            panic!("no menu");
        };
        let entries = menu.values();
        let all = [
            MenuEntry::Attack,
            MenuEntry::Arts,
            MenuEntry::Seize,
            MenuEntry::Skill,
            MenuEntry::Item,
            MenuEntry::Equip,
            MenuEntry::Wait,
        ];
        assert_eq!(entries, all);
        assert_eq!(menu.focus(), 2, "focus on Seize");
        let (_, effect) = run(lord_menu(&s), &[Action::Confirm], p(5, 5), &s);
        assert_eq!(
            effect,
            Effect::Apply(Command::Act {
                unit: UnitId(1),
                dest: p(5, 5),
                action: UnitAction::Seize,
                mount: None,
            })
        );
        // Elsewhere, or by a non-lord where the lord must seize: no Seize.
        let sel = selected(&s, &[p(4, 5)]);
        let plain = [
            MenuEntry::Attack,
            MenuEntry::Arts,
            MenuEntry::Skill,
            MenuEntry::Item,
            MenuEntry::Equip,
            MenuEntry::Wait,
        ];
        assert_eq!(entries_at(&s, &sel), plain);
        let mut knight = sel;
        knight.unit = UnitId(2);
        knight.path = vec![p(5, 5)];
        assert_eq!(entries_at(&s, &knight), plain);
        let s = with_objective(seize(false));
        assert_eq!(entries_at(&s, &knight), all);
        assert_eq!(
            all.map(|entry| english(&entry.item(true).label)),
            ["Attack", "Arts", "Seize", "Skill", "Item", "Equip", "Wait"]
        );
    }

    /// The unit whose threat area `mode` shows, if any.
    fn shown(mode: &Mode) -> Option<UnitId> {
        match mode {
            Mode::Idle { threat: Some(t) } => Some(t.unit),
            _ => None,
        }
    }

    #[test]
    fn confirm_on_an_enemy_toggles_its_threat_area() {
        let s = quick();
        let (mode, effect) = step(Mode::default(), Action::Confirm, p(8, 2), &s);
        assert_eq!((shown(&mode), effect), (Some(UnitId(4)), Effect::None));
        let Mode::Idle {
            threat: Some(threat),
        } = &mode
        else {
            panic!("{mode:?}");
        };
        // Its own tile, a tile it can walk to and hit from, not a far one.
        assert!(threat.area.contains(p(8, 2)));
        assert!(threat.area.contains(p(8, 7)));
        assert!(!threat.area.contains(p(0, 7)));
        // Browsing on with it shown: the cursor may move, cycling doesn't
        // hide it.
        assert!(mode.cursor_free());
        let (mode, _) = step(mode, Action::NextUnit, p(8, 2), &s);
        assert_eq!(shown(&mode), Some(UnitId(4)));
        // Another enemy: its area instead.
        let (mode, _) = step(mode, Action::Confirm, p(7, 1), &s);
        assert_eq!(shown(&mode), Some(UnitId(6)));
        // The same enemy again hides it.
        let (mode, _) = step(mode, Action::Confirm, p(7, 1), &s);
        assert_eq!(mode, Mode::default());
        // Cancel hides it rather than leaving.
        let (mode, _) = step(Mode::default(), Action::Confirm, p(8, 2), &s);
        assert_eq!(
            step(mode, Action::Cancel, p(8, 2), &s),
            (Mode::default(), Effect::None)
        );
        let (menu, effect) = step(Mode::default(), Action::Cancel, p(8, 2), &s);
        assert!(matches!(menu, Mode::MapMenu { .. }), "{menu:?}");
        assert_eq!(effect, Effect::None);
    }

    #[test]
    fn a_player_unit_that_acted_keeps_the_threat_area_and_a_ready_one_hides_it() {
        let mut s = quick();
        wait(&mut s, 2);
        let (mode, _) = step(Mode::default(), Action::Confirm, p(8, 2), &s);
        let (mode, _) = step(mode, Action::Confirm, p(2, 4), &s);
        assert_eq!(shown(&mode), Some(UnitId(4)));
        let (mode, _) = step(mode, Action::Confirm, p(3, 5), &s);
        assert!(matches!(mode, Mode::Selected(_)), "{mode:?}");
    }

    #[test]
    fn a_move_after_an_attack_waits_for_a_tile_or_the_unit() {
        let s = vaulted(&ctx());
        let mode = Mode::after_command(&s);
        let Mode::MoveAfter { unit, tiles } = &mode else {
            panic!("{mode:?}");
        };
        assert_eq!(*unit, UnitId(3));
        assert_eq!(tiles, &s.move_after_tiles());
        assert_ne!(tiles.as_slice(), []);
        assert!(mode.cursor_free());
        assert_eq!(mode.selection(), None);
        let to = tiles[0];
        // Anything but Confirm on a highlighted tile or on the unit: waits.
        for (a, at) in [
            (Action::Cancel, to),
            (Action::Confirm, p(0, 0)),
            (Action::Info, p(8, 4)),
        ] {
            let (m, effect) = step(mode.clone(), a, at, &s);
            assert_eq!((&m, effect), (&mode, Effect::None));
        }
        let moved = |at| step(mode.clone(), Action::Confirm, at, &s);
        assert_eq!(
            moved(to),
            (
                Mode::default(),
                Effect::Apply(Command::MoveAfter {
                    unit: UnitId(3),
                    to: Some(to),
                })
            )
        );
        assert_eq!(
            moved(p(8, 4)).1,
            Effect::Apply(Command::MoveAfter {
                unit: UnitId(3),
                to: None,
            })
        );
        // Without a pending move: browsing.
        assert_eq!(Mode::after_command(&quick()), Mode::default());
    }

    /// The skirmish's lord walked to (7, 2), its menu open.
    fn skirmish_menu(s: &BattleState) -> Mode {
        let (Mode::Selected(mut sel), _) = step(Mode::default(), Action::Confirm, p(6, 2), s)
        else {
            panic!("the lord isn't selected");
        };
        sel.steer(p(7, 2), s);
        let (walk, _) = step(Mode::Selected(sel), Action::Confirm, p(7, 2), s);
        walk.tick(1.0, false, s, Words::ENGLISH)
    }

    /// The targeting state of `mode`.
    fn targeting(mode: &Mode) -> &Targeting {
        match mode {
            Mode::Targeting(t) => t,
            _ => panic!("{mode:?}"),
        }
    }

    #[test]
    fn attack_is_enabled_when_a_weapon_reaches_and_opens_the_forecast() {
        use trpg_core::Equipped::Weapon;

        let s = skirmish(&ctx(), 20);
        let menu = skirmish_menu(&s);
        let Mode::ActionMenu {
            menu: m, weapons, ..
        } = &menu
        else {
            panic!("{menu:?}");
        };
        assert!(m.items()[0].enabled);
        assert_eq!(m.focus(), 0, "focus on Attack");
        assert_eq!(weapons.len(), 2);
        // Attack: straight to the forecast with the equipped iron sword
        // (0442: no weapon list), the cursor on the first target.
        let (mode, effect) = step(menu, Action::Confirm, p(7, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(7, 1)));
        let t = targeting(&mode);
        assert_eq!((&t.with, t.target()), (&Weapon(0), UnitId(6)));
        assert_eq!(t.options, [Weapon(0), Weapon(1)]);
        assert_eq!((&t.technique, &t.arts), (&Technique::Attack, &None));
        assert_eq!(mode.selection().map(|s| s.unit), Some(UnitId(1)));
        assert_eq!(mode.drawn_pos(UnitId(1)), Some(p(7, 2)));
        assert!(!mode.cursor_free());
        // Right swaps to the steel sword, on the same target; left swaps
        // back (wrapping either way with two).
        let (steel, effect) = step(mode.clone(), Action::CursorRight, p(7, 1), &s);
        assert_eq!(effect, Effect::Cursor(p(7, 1)));
        let t = targeting(&steel);
        assert_eq!((&t.with, t.target()), (&Weapon(1), UnitId(6)));
        assert_eq!(t.options, [Weapon(0), Weapon(1)]);
        let (iron, _) = step(steel.clone(), Action::CursorLeft, p(7, 1), &s);
        assert_eq!(iron, mode);
        let (wrapped, _) = step(mode, Action::CursorLeft, p(7, 1), &s);
        assert_eq!(wrapped, steel);
        // Cancel: back to the menu, on Attack, the cursor on the lord.
        let (back, effect) = step(steel, Action::Cancel, p(7, 1), &s);
        assert_eq!(effect, Effect::Cursor(p(7, 2)));
        let Mode::ActionMenu { menu, .. } = &back else {
            panic!("{back:?}");
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MenuEntry::Attack);
    }

    #[test]
    fn targeting_cycles_with_up_down_and_the_unit_keys_and_confirm_attacks() {
        let s = skirmish(&ctx(), 20);
        let (mut mode, _) = step(skirmish_menu(&s), Action::Confirm, p(7, 2), &s);
        let target = |m: &Mode| targeting(m).target();
        // Up and down change the target (0442: there is no arts list), as
        // the unit keys do; down and next go forward.
        for (a, id, at) in [
            (Action::CursorDown, 4, p(8, 2)),
            (Action::NextUnit, 6, p(7, 1)),
            (Action::CursorUp, 4, p(8, 2)),
            (Action::PrevUnit, 6, p(7, 1)),
        ] {
            let (m, effect) = step(mode, a, p(0, 0), &s);
            assert_eq!(
                (target(&m), effect),
                (UnitId(id), Effect::Cursor(at)),
                "{a:?}"
            );
            assert_eq!(targeting(&m).with, trpg_core::Equipped::Weapon(0), "{a:?}");
            mode = m;
        }
        // With a single weapon to attack with, left and right change the
        // target too.
        let Mode::Targeting(mut single) = mode.clone() else {
            unreachable!()
        };
        single.options.truncate(1);
        let mut one = Mode::Targeting(single);
        for (a, id, at) in [
            (Action::CursorRight, 4, p(8, 2)),
            (Action::CursorLeft, 6, p(7, 1)),
        ] {
            let (m, effect) = step(one, a, p(0, 0), &s);
            assert_eq!(
                (target(&m), effect),
                (UnitId(id), Effect::Cursor(at)),
                "{a:?}"
            );
            one = m;
        }
        // Other keys do nothing.
        let (same, effect) = step(mode.clone(), Action::Info, p(7, 1), &s);
        assert_eq!((&same, effect), (&mode, Effect::None));
        let (after, effect) = step(mode, Action::Confirm, p(7, 1), &s);
        assert_eq!(after, Mode::default());
        assert_eq!(
            effect,
            Effect::Apply(Command::Act {
                unit: UnitId(1),
                dest: p(7, 2),
                action: UnitAction::Attack {
                    target: UnitId(6),
                    slot: 0,
                    active: None,
                    art: None,
                },
                mount: None,
            })
        );
    }

    /// Ticket 0442: an art is chosen in the arts menu, then its target; the
    /// attack carries the art, and Cancel goes back to the arts menu, then
    /// to the action menu on `Arts`.
    #[test]
    fn arts_opens_the_arts_menu_then_the_forecast_and_cancel_goes_back() {
        use trpg_core::Equipped::Weapon;

        let s = skirmish(&ctx(), 20);
        let menu = skirmish_menu(&s);
        let Mode::ActionMenu { menu: m, .. } = &menu else {
            panic!("{menu:?}");
        };
        let entries = m.values();
        assert_eq!(entries[..2], [MenuEntry::Attack, MenuEntry::Arts]);
        assert!(m.items()[1].enabled);
        let (on_arts, _) = step(menu, Action::CursorDown, p(7, 2), &s);
        let (arts, effect) = step(on_arts, Action::Confirm, p(7, 2), &s);
        assert_eq!(effect, Effect::None);
        let Mode::List { menu: m, .. } = &arts else {
            panic!("{arts:?}");
        };
        let lines = m.arts();
        let names: Vec<String> = lines
            .iter()
            .map(|l| l.technique.name(&s, Words::ENGLISH))
            .collect();
        assert_eq!(names, ["Flowing Cut", "Guard Break"]);
        assert!(lines.iter().all(|l| l.slots == [0, 1] && l.slot == 0));
        assert_eq!(m.focus(), 0);
        assert_eq!(arts.selection().map(|s| s.unit), Some(UnitId(1)));
        assert_eq!(arts.drawn_pos(UnitId(1)), Some(p(7, 2)));
        assert!(!arts.cursor_free() && !arts.picks_on_map());
        // Guard Break: its forecast on the first target, the cursor on it.
        let (on_break, _) = step(arts, Action::CursorDown, p(7, 2), &s);
        let (mode, effect) = step(on_break.clone(), Action::Confirm, p(7, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(7, 1)));
        let guard_break = Technique::Art(trpg_core::ArtId::new("guard_break"));
        let t = targeting(&mode);
        assert_eq!((&t.with, t.target()), (&Weapon(0), UnitId(6)));
        assert_eq!(t.technique, guard_break);
        assert_eq!(t.options, [Weapon(0), Weapon(1)]);
        assert_eq!(t.preview.art, Some(trpg_core::ArtId::new("guard_break")));
        // Down changes the target and right swaps the weapon; the art stays.
        let (mode, _) = step(mode, Action::CursorDown, p(7, 1), &s);
        let (mode, effect) = step(mode, Action::CursorRight, p(8, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 2)));
        let t = targeting(&mode);
        assert_eq!((&t.with, t.target()), (&Weapon(1), UnitId(4)));
        assert_eq!(t.technique, guard_break);
        assert_eq!(t.preview.art, Some(trpg_core::ArtId::new("guard_break")));
        // Confirm: the attack carries the art.
        let (after, effect) = step(mode.clone(), Action::Confirm, p(8, 2), &s);
        assert_eq!(after, Mode::default());
        assert_eq!(
            effect,
            Effect::Apply(Command::Act {
                unit: UnitId(1),
                dest: p(7, 2),
                action: UnitAction::Attack {
                    target: UnitId(4),
                    slot: 1,
                    active: None,
                    art: Some(trpg_core::ArtId::new("guard_break")),
                },
                mount: None,
            })
        );
        // Cancel: the arts menu as it was, the cursor on the lord; Cancel
        // again: the action menu, on Arts.
        let (back, effect) = step(mode, Action::Cancel, p(8, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(7, 2)));
        assert_eq!(back, on_break);
        let (back, effect) = step(back, Action::Cancel, p(7, 2), &s);
        assert_eq!(effect, Effect::None);
        let Mode::ActionMenu { menu, .. } = &back else {
            panic!("{back:?}");
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MenuEntry::Arts);
    }

    /// An enemy only an art reaches (the brigand beside the archer, with
    /// Close Shot) is attacked through `Arts`, not `Attack` or by pointing.
    #[test]
    fn an_enemy_only_an_art_reaches_is_attacked_through_arts() {
        let s = skirmish(&ctx(), 20);
        let (Mode::Selected(sel), _) = step(Mode::default(), Action::Confirm, p(8, 4), &s) else {
            panic!("the archer isn't selected");
        };
        assert!(can_hit(&s, UnitId(3), p(8, 4), UnitId(4)));
        assert!(!can_hit(&s, UnitId(3), p(8, 4), UnitId(5)));
        let (menu, _) = step(Mode::Selected(sel.clone()), Action::Confirm, p(8, 4), &s);
        let (on_arts, _) = step(menu, Action::CursorDown, p(8, 4), &s);
        let (arts, _) = step(on_arts, Action::Confirm, p(8, 4), &s);
        let Mode::List { menu, .. } = &arts else {
            panic!("{arts:?}");
        };
        let lines = menu.arts();
        let names: Vec<String> = lines
            .iter()
            .map(|l| l.technique.name(&s, Words::ENGLISH))
            .collect();
        assert_eq!(names, ["Close Shot", "Pinning Shot", "Vault"]);
        let (mode, effect) = step(arts, Action::Confirm, p(8, 4), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 2)));
        let t = targeting(&mode);
        assert_eq!(t.targets, [UnitId(4), UnitId(5)]);
        assert!(!t.can_swap());
        // With the brigand two tiles up gone, `Attack` is dimmed and the
        // menu opens on `Arts`.
        let mut units = s.units().to_vec();
        units.retain(|u| u.id != UnitId(4));
        let rout = Objective::Rout { turn_limit: None };
        let s = battle_with(&ctx(), s.map().clone(), units, rout);
        let (menu, _) = step(Mode::Selected(sel), Action::Confirm, p(8, 4), &s);
        let Mode::ActionMenu { menu, .. } = &menu else {
            panic!("{menu:?}");
        };
        let entries = menu.values();
        assert!(!menu.items()[0].enabled);
        assert_eq!(entries[menu.focus()], MenuEntry::Arts);
    }

    #[test]
    fn arts_with_nothing_to_use_stays_in_the_menu() {
        let s = skirmish(&ctx(), 20);
        let sel = Selection::new(&s, UnitId(1)).unwrap();
        // The lord where it starts reaches nobody: the lines are dimmed.
        let lines = super::super::art_list::art_lines(&s, sel.unit, sel.dest());
        assert_eq!(lines.len(), 2);
        assert!(!can_use_art(&lines));
        let (mode, effect) = open_list(MenuEntry::Arts, sel.clone(), (&s, Words::ENGLISH));
        assert_eq!(effect, Effect::None);
        assert!(matches!(mode, Mode::ActionMenu { .. }), "{mode:?}");
        // A dimmed line is never chosen.
        let menu = arts_menu(&s, Words::ENGLISH, &lines);
        let arts = Mode::List {
            sel: sel.clone(),
            menu: menu.clone(),
        };
        let (same, effect) = step(arts.clone(), Action::Confirm, p(6, 2), &s);
        assert_eq!((same, effect), (arts, Effect::None));
        assert_eq!(Targeting::art(&s, sel, menu, &lines[0]), None);
    }

    #[test]
    fn attack_with_no_weapon_in_reach_stays_in_the_menu() {
        let s = skirmish(&ctx(), 20);
        let sel = Selection::new(&s, UnitId(1)).unwrap();
        let (mode, effect) = choose_attack(sel, &[], &s);
        assert_eq!(effect, Effect::None);
        let Mode::ActionMenu { menu, .. } = &mode else {
            panic!("{mode:?}");
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MenuEntry::Wait, "Attack is disabled");
    }

    #[test]
    fn one_weapon_goes_straight_to_targeting_and_back_to_the_menu() {
        let s = skirmish(&ctx(), 20);
        // The archer at (8, 4) attacks from where it stands.
        let (Mode::Selected(sel), _) = step(Mode::default(), Action::Confirm, p(8, 4), &s) else {
            panic!("the archer isn't selected");
        };
        let (menu, _) = step(Mode::Selected(sel), Action::Confirm, p(8, 4), &s);
        let (mode, effect) = step(menu, Action::Confirm, p(8, 4), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 2)));
        let Mode::Targeting(t) = &mode else {
            panic!("{mode:?}");
        };
        // The brigand two tiles up; the one beside it only with Close Shot.
        assert_eq!((t.targets.clone(), t.can_swap()), (vec![UnitId(4)], false));
        let (back, effect) = step(mode, Action::Cancel, p(8, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 4)));
        let Mode::ActionMenu { menu, .. } = &back else {
            panic!("{back:?}");
        };
        let entries = menu.values();
        assert_eq!(entries[menu.focus()], MenuEntry::Attack);
    }

    #[test]
    fn during_a_combat_only_cancel_counts_and_the_end_goes_back_to_browsing() {
        let c = ctx();
        let before = skirmish(&c, 20);
        let mut after = before.clone();
        let cmd = Command::Act {
            unit: UnitId(1),
            dest: p(7, 2),
            action: UnitAction::Attack {
                target: UnitId(4),
                slot: 0,
                active: None,
                art: None,
            },
            mount: None,
        };
        let events = after.apply(&cmd).unwrap();
        let playback = Playback::new(
            Words::ENGLISH,
            &events,
            before.units(),
            after.fallen(),
            TIMINGS,
        )
        .unwrap();
        let total = playback.total();
        let combat = Mode::Combat(Box::new(playback));
        assert!(!combat.cursor_free());
        assert_eq!(
            (combat.selection(), combat.drawn_pos(UnitId(1))),
            (None, None)
        );
        for a in [Action::Confirm, Action::CursorLeft, Action::NextUnit] {
            let (m, effect) = step(combat.clone(), a, p(8, 2), &after);
            assert_eq!((&m, effect), (&combat, Effect::None));
        }
        // Halfway, still playing; at the end, browsing.
        let half = combat
            .clone()
            .tick(total / 2.0, false, &after, Words::ENGLISH);
        assert!(matches!(half, Mode::Combat(_)));
        assert_eq!(
            half.tick(total, false, &after, Words::ENGLISH),
            Mode::default()
        );
        // Cancel skips: the frame's tick ends it.
        let (skipped, effect) = step(combat, Action::Cancel, p(8, 2), &after);
        assert_eq!(effect, Effect::None);
        assert_eq!(
            skipped.tick(1.0 / 60.0, false, &after, Words::ENGLISH),
            Mode::default()
        );
    }

    /// The unit at `at` selected, its path at its origin.
    fn pick(s: &BattleState, at: Pos) -> Selection {
        let (Mode::Selected(sel), _) = step(Mode::default(), Action::Confirm, at, s) else {
            panic!("no unit at {at:?}");
        };
        sel
    }

    /// `sel` with the cursor moved onto `at`.
    fn aim(sel: Selection, at: Pos, s: &BattleState) -> Selection {
        let mut mode = Mode::Selected(sel);
        mode.cursor_moved(at, s);
        let Mode::Selected(sel) = mode else {
            panic!("not selected");
        };
        sel
    }

    #[test]
    fn pointing_at_an_enemy_aims_the_path_at_the_cheapest_tile_that_can_hit() {
        let s = skirmish(&ctx(), 20);
        // The lord at (6, 2), the raider (unit 6) at (7, 1): not adjacent.
        let start = pick(&s, p(6, 2));
        assert!(!can_hit(&s, UnitId(1), p(6, 2), UnitId(6)));
        let sel = aim(start.clone(), p(7, 1), &s);
        assert_eq!(sel.target, Some(UnitId(6)));
        let dest = sel.dest();
        assert!(start.reach.is_stoppable(dest) && can_hit(&s, UnitId(1), dest, UnitId(6)));
        for t in start.reach.stoppable().iter() {
            if can_hit(&s, UnitId(1), t, UnitId(6)) {
                assert!(start.reach.cost(dest) <= start.reach.cost(t), "{t:?}");
            }
        }
        assert_eq!(Some(sel.path), start.reach.path_to(dest));
    }

    #[test]
    fn pointing_at_an_enemy_keeps_a_path_that_already_hits() {
        let s = skirmish(&ctx(), 20);
        let mut start = pick(&s, p(6, 2));
        start.steer(p(7, 2), &s);
        for enemy in [p(7, 1), p(8, 2)] {
            let sel = aim(start.clone(), enemy, &s);
            assert_eq!(sel.path, start.path);
            assert!(sel.target.is_some());
        }
    }

    #[test]
    fn an_archer_points_from_two_tiles_away() {
        let s = quick();
        let enemy = s.unit(UnitId(5)).unwrap().pos;
        let sel = aim(pick(&s, p(2, 4)), enemy, &s);
        assert_eq!(sel.target, Some(UnitId(5)));
        let d = sel.dest();
        assert_eq!((d.x - enemy.x).abs() + (d.y - enemy.y).abs(), 2);
    }

    #[test]
    fn confirm_on_the_aimed_enemy_walks_then_opens_the_forecast_and_cancel_backs_out() {
        let s = skirmish(&ctx(), 20);
        let sel = aim(pick(&s, p(6, 2)), p(7, 1), &s);
        let dest = sel.dest();
        let (walk, effect) = step(Mode::Selected(sel), Action::Confirm, p(7, 1), &s);
        assert_eq!(effect, Effect::None);
        assert!(matches!(walk, Mode::Moving { .. }), "{walk:?}");
        let mut mode = walk.tick(1.0, false, &s, Words::ENGLISH);
        // Two swords reach the raider: the forecast with the equipped one
        // (0430); right and left swap between them, wrapping.
        let with = |mode: &Mode| match mode {
            Mode::Targeting(t) => (t.with.clone(), t.target()),
            other => panic!("{other:?}"),
        };
        assert_eq!(with(&mode), (Equipped::Weapon(0), UnitId(6)));
        for (key, slot) in [
            (Action::CursorRight, 1),
            (Action::CursorRight, 0),
            (Action::CursorLeft, 1),
            (Action::CursorLeft, 0),
        ] {
            let (next, effect) = step(mode, key, p(7, 1), &s);
            assert_eq!(effect, Effect::Cursor(p(7, 1)));
            assert_eq!(with(&next), (Equipped::Weapon(slot), UnitId(6)));
            mode = next;
        }
        // Cancel: the action menu at the tile, on Attack, then the path.
        let (menu, effect) = step(mode, Action::Cancel, p(7, 1), &s);
        assert_eq!(effect, Effect::Cursor(dest));
        let Mode::ActionMenu { sel, menu: m, .. } = &menu else {
            panic!("{menu:?}");
        };
        let entries = m.values();
        assert_eq!(sel.dest(), dest);
        assert_eq!(entries[m.focus()], MenuEntry::Attack);
        let (back, _) = step(menu, Action::Cancel, dest, &s);
        let Mode::Selected(sel) = back else {
            panic!("{back:?}");
        };
        assert_eq!((sel.target, sel.dest()), (None, dest));
    }

    #[test]
    fn a_single_weapon_goes_straight_to_the_forecast_without_walking() {
        let s = skirmish(&ctx(), 20);
        // The archer already hits the brigand from where it stands.
        let sel = aim(pick(&s, p(8, 4)), p(8, 2), &s);
        assert_eq!((sel.path.len(), sel.target), (1, Some(UnitId(4))));
        let (mode, effect) = step(Mode::Selected(sel), Action::Confirm, p(8, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 2)));
        assert!(matches!(mode, Mode::Targeting(_)), "{mode:?}");
    }

    #[test]
    fn an_enemy_no_tile_can_hit_leaves_the_path_and_confirm_does_nothing() {
        let s = quick();
        // The lord at (3, 5) can't reach the raider at (7, 1) this turn.
        let start = pick(&s, p(3, 5));
        let far = s.unit(UnitId(6)).unwrap().pos;
        let sel = aim(start.clone(), far, &s);
        assert_eq!((sel.target, &sel.path), (None, &start.path));
        let (mode, effect) = step(Mode::Selected(sel.clone()), Action::Confirm, far, &s);
        assert_eq!((mode, effect), (Mode::Selected(sel), Effect::None));
    }

    #[test]
    fn an_aim_no_weapon_reaches_from_the_path_end_falls_back_to_the_action_menu() {
        let s = skirmish(&ctx(), 20);
        // Aimed at the raider but still standing at (6, 2), out of reach.
        let mut sel = pick(&s, p(6, 2));
        sel.target = Some(UnitId(6));
        let (mode, effect) = open_aimed(sel, &s, Words::ENGLISH);
        assert_eq!(effect, Effect::None);
        assert!(matches!(mode, Mode::ActionMenu { .. }), "{mode:?}");
    }

    #[test]
    fn the_forecast_opens_on_the_aimed_enemy_even_when_it_is_not_the_first_target() {
        let s = skirmish(&ctx(), 20);
        // From (7, 2) the raider (7, 1) comes first in (y, x) order; aim at
        // the brigand (8, 2) instead.
        let mut start = pick(&s, p(6, 2));
        start.steer(p(7, 2), &s);
        let sel = aim(start, p(8, 2), &s);
        let (mode, _) = step(Mode::Selected(sel), Action::Confirm, p(8, 2), &s);
        let targeting = mode.tick(1.0, false, &s, Words::ENGLISH);
        let Mode::Targeting(t) = &targeting else {
            panic!("{targeting:?}");
        };
        assert_eq!(t.target(), UnitId(4));
        // The raider is still a target: the next one, wrapping.
        assert_eq!(t.targets, [UnitId(4), UnitId(6)]);
        // A swap keeps the brigand under the cursor.
        let (swapped, effect) = step(targeting, Action::CursorRight, p(8, 2), &s);
        assert_eq!(effect, Effect::Cursor(p(8, 2)));
        let Mode::Targeting(t) = &swapped else {
            panic!("{swapped:?}");
        };
        assert_eq!(
            (&t.with, &t.targets),
            (&Equipped::Weapon(1), &vec![UnitId(4), UnitId(6)])
        );
    }

    /// What the menu `mode` shows: each line's text in English (a list's
    /// text as it was written), the focus and the lines that can be chosen.
    fn menu_shown(mode: &Mode) -> (Vec<String>, usize, Vec<bool>) {
        let view = match mode {
            Mode::ActionMenu { menu, .. } => menu.view(),
            Mode::MapMenu { menu } => menu.view(),
            Mode::List { menu, .. } => menu.view(),
            Mode::UnitList { menu } => menu.view(),
            _ => panic!("{mode:?}"),
        };
        let labels = view.items.iter().map(|i| english(&i.label)).collect();
        let focus = view.items.iter().position(|i| i.focused);
        let enabled = view.items.iter().map(|i| i.enabled).collect();
        (labels, focus.unwrap_or(usize::MAX), enabled)
    }

    /// Ticket 0243: the action menu and the map menu hold text keys, which
    /// the skin puts in the player's language when it paints them (1162).
    #[test]
    fn the_action_and_map_menus_hold_keys_the_skin_tells() {
        let c = ctx();
        let s = skirmish(&c, 20);
        let code = trpg_content::LangCode::new(trpg_content::lang::TEST).unwrap();
        let words = Words::new(&c.game.content.lang, &code);
        // In the enemy's phase `End Turn` is dimmed.
        let mut theirs = s.clone();
        theirs.apply(&Command::EndPhase).unwrap();
        let open_map_menu = |state, focus| {
            let shortcuts = &[];
            let cursor = Pos::new(0, 0);
            MenuAt {
                state,
                words: Words::ENGLISH,
                cursor,
                shortcuts,
            }
            .open(focus)
        };
        let end_turn = open_map_menu(&s, MapEntry::EndTurn);
        let dimmed = open_map_menu(&theirs, MapEntry::Units);
        assert_ne!(menu_shown(&end_turn).2, menu_shown(&dimmed).2);
        let menus = [
            (skirmish_menu(&s), "Attack", "ATTACK"),
            (end_turn, "End Turn", "END TURN"),
            (dimmed, "Units", "UNITS"),
        ];
        for (mode, english, shouted) in menus {
            assert!(
                menu_shown(&mode).0.iter().any(|l| l == english),
                "{english}"
            );
            let labels = match &mode {
                Mode::ActionMenu { menu, .. } => menu.view().items,
                Mode::MapMenu { menu } => menu.view().items,
                _ => panic!("{mode:?}"),
            };
            let told: Vec<&str> = labels
                .iter()
                .map(|i| match &i.label {
                    Label::Key { key, .. } => words.text(key),
                    Label::Text(text) => panic!("{text:?} is not a key"),
                })
                .collect();
            assert!(told.contains(&shouted), "{shouted}");
            assert!(!told.contains(&english), "{english}");
        }
    }

    /// The lists are written in the player's language when they open
    /// (ticket 0235, 1162); what is played is the same in any language.
    #[test]
    fn a_list_is_written_in_the_language_it_opens_in() {
        use crate::words::testing::{shout, shouting};

        let c = ctx();
        let s = skirmish(&c, 20);
        let (lang, code) = (shouting(&c.game.content), shout());
        let words = Words::new(&lang, &code);
        let Mode::ActionMenu { sel, .. } = skirmish_menu(&s) else {
            panic!("no action menu");
        };
        // Each list, with a name it shows in English.
        let lists = |words| {
            let skills = ListKind::Skills(skill_choices(&s, &sel));
            [
                (
                    open_list(MenuEntry::Arts, sel.clone(), (&s, words)).0,
                    "Guard Break",
                ),
                // No ally is near enough to inspire: the list, unopened.
                (skills.open(sel.clone(), &s, words), "Inspire"),
                (
                    open_list(MenuEntry::Equip, sel.clone(), (&s, words)).0,
                    "Iron Sword",
                ),
                (
                    Mode::UnitList {
                        menu: unit_list(&s, words),
                    },
                    "Test Knight",
                ),
            ]
        };
        for ((ours, name), (told, _)) in lists(Words::ENGLISH).into_iter().zip(lists(words)) {
            // Move the focus off where a list opens, if it can move.
            let (ours, _) = step(ours, Action::CursorDown, p(7, 2), &s);
            let (told, _) = step(told, Action::CursorDown, p(7, 2), &s);
            let has = |mode: &Mode, name: &str| menu_shown(mode).0.join("\n").contains(name);
            assert!(has(&ours, name), "{name}: {:?}", menu_shown(&ours).0);
            assert!(has(&told, &name.to_uppercase()), "{name}");
            assert!(!has(&told, name), "{name}");
            let ((_, focus, enabled), (_, told_focus, told_enabled)) =
                (menu_shown(&ours), menu_shown(&told));
            assert_eq!((told_focus, told_enabled), (focus, enabled), "{name}");
            // Only the words differ: what each line stands for is the same.
            match (&ours, &told) {
                (Mode::List { menu, .. }, Mode::List { menu: theirs, .. }) => {
                    assert_eq!(theirs.values(), menu.values(), "{name}");
                }
                (Mode::UnitList { menu }, Mode::UnitList { menu: theirs }) => {
                    assert_eq!(theirs.values(), menu.values(), "{name}");
                }
                _ => panic!("{ours:?}"),
            }
            assert_eq!(told.selection(), ours.selection());
        }
    }
}
