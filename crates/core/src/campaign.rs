//! The campaign: what carries over from one battle to the next (ticket
//! 0801), and the battles it plays.
//!
//! # Rules
//!
//! Sources: `docs/design/death-and-difficulty.md` (falling units, rewind
//! charges and their bonus, game mode), `docs/design/weapons-and-items.md`
//! (the battle pack) and `docs/design/battle-scenes-and-recruitment.md`
//! (recruits join after the battle).
//!
//! - **Roster.** Every character in the army, one [`Unit`] each with its
//!   levels, stats, loadout, weapon ranks and durability. Roster units are
//!   always named characters (the lead, story joins, recruits).
//! - **A battle** ([`BattleDef`], from a battle file) names the tile of each
//!   roster member it deploys ([`PlayerSlot`]). A slot whose character isn't
//!   in the roster (a Classic death) stays empty; a roster member without a
//!   slot stays out of the battle. [`Campaign::battle_setup`] builds the
//!   [`BattleSetup`]: each slot's unit gets the slot's id (slot `i` has id
//!   `i + 1` and the battle file's enemies are numbered after the slots,
//!   [`BattleDef::first_enemy_id`]; a slot the file marks `after_enemies`
//!   is numbered after them instead), the units in id order,
//!   the battle's default pack (empty in a battle with Preparations, where
//!   the player fills it from the stock, [`crate::prep`]), the campaign's
//!   gold, stock and mode, and the rewind charges of the battle's
//!   [`Difficulty`]. The lead fields with its element if the battle offers
//!   it ([`BattleDef::lead_choices`], 1441), else with the battle's first
//!   (what the game's question starts on; Preparations and the question
//!   change it). The roster members without a slot are the battle's
//!   bench ([`Campaign::bench`]): Preparations may still trade their gear
//!   ([`crate::prep`]), and [`Campaign::set_members`] puts them back.
//! - **After a victory** ([`Campaign::apply_result`]), in this order:
//!   1. Every deployed player unit's roster entry becomes the battle's unit
//!      (levels, EXP, loadout, weapon ranks, durability all carry over); one
//!      that escaped ([`BattleState::escaped`]) counts as standing. A
//!      fallen one in **Classic** leaves the roster and everything in its
//!      loadout goes to the stock (weapons keep their durability); in
//!      **Casual** it stays, with what it had earned before falling.
//!   2. Every deployed unit still in the roster (standing, or retreated in
//!      Casual) gets the unused-charge bonus: [`UNUSED_CHARGE_PERCENT`]% of
//!      one level's EXP ([`EXP_PER_LEVEL`]) per unused rewind charge, as one
//!      award ([`grant_exp`]: only the level cap limits it; no 100-EXP cap,
//!      Nick), in slot order. Level ups roll on a copy of the battle's RNG,
//!      so the same battle always gives the same result. The
//!      [`BattleRewards`] returned hold those units as they were before the
//!      bonus and what each got, for the results screen (0810).
//!   3. The battle's recruits ([`BattleState::recruited`]) join the roster,
//!      as player units.
//!   4. The stock becomes the battle's (with what was bought or found),
//!      plus the pack's unused items and the battle's `clear_items`; gold
//!      becomes the battle's plus the battle's `clear_gold`.
//!   5. The supports become the battle's ([`BattleState::supports`]: the
//!      points every battle gives, story battle or skirmish). In
//!      **Classic**, every support of a dead character ends
//!      ([`SupportBook::end_for`]); a **Casual** retreat keeps them.
//!   6. The battle is added to the battles won
//!      ([`Campaign::battles_won`]), which camp events wait for
//!      ([`crate::camp`]).
//!   7. Every roster unit is made ready for the next battle: full HP, not
//!      acted, no timed effects (*Claude's starting rule* for standing
//!      units, as in Fire Emblem; the design says it for Casual retreats).
//!
//!   A defeat changes nothing ([`ApplyError::NotWon`]): the game is over,
//!   and Retry starts the battle again from its setup.
//! - **A scripted death** (`death-and-difficulty.md`, 0069): a
//!   scene can remove a named character for good, in **every** mode
//!   ([`Campaign::dies_in_scene`], the dialogue's `@dies`): it leaves the
//!   roster, its loadout goes to the stock and its supports end, as for a
//!   Classic death. A lord (the lead) never does.
//! - **A scripted join** (`battle-scenes-and-recruitment.md`, *In a scene,
//!   on a story beat*, 0069): a scene can add a named character to
//!   the army ([`Campaign::joins_in_scene`], the dialogue's `@joins`), as
//!   a player unit at the end of the roster, unless it is already in it.
//! - **Supports** (`docs/design/supports.md`, rules in [`crate::support`]):
//!   between battles, [`Campaign::view_support`] views a pair's unlocked
//!   conversation, which is what raises its rank. Both characters must be
//!   in the army, so a dead character's conversations can't be viewed.
//! - **Camp events** ([`crate::camp`], 1003): [`Campaign::see_camp_event`]
//!   marks one seen ([`Campaign::camp_seen`]), so it is no longer new.
//! - **Mode.** Classic → Casual only ([`Campaign::downgrade_mode`]).
//! - **Tutorial level** ([`TutorialLevel`], `docs/design/tutorial.md`):
//!   picked at New Game after the mode (0835); [`Campaign::new_game`] starts
//!   at [`TutorialLevel::Full`]. A save made before the level existed loads
//!   as `Full`, as the game behaved then (*Claude's starting rule*).
//! - **Lessons done** ([`Campaign::lessons_done`], 0456): the ids of the
//!   checklist lessons finished, so none shows twice in a campaign
//!   (*Claude's starting rule*). A new game has none.
//! - **World map** (1007, rules in [`crate::worldmap`]): from the first
//!   world-map chapter of an act, [`Campaign::world`] says where the army
//!   is on the act's map and which of its places are cleared.
//! - **Delves** (1277, rules in [`crate::delve`]): [`Campaign::delve`] is
//!   the delve in progress; while there is one, a battle's rewind charges
//!   are the delve's ([`Campaign::battle_setup`]), and its floors carry HP
//!   down instead of resting the army.
//! - **Lead.** [`Campaign::new_game`] gives the lead's unit (character
//!   [`LEAD_ID`]) the player's name, and a map label of that name's first
//!   two letters (*Claude's starting rule*).

use crate::prelude::*;

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::art::ArtTable;
use crate::battle::{
    BattleNote, BattleSetup, BattleState, Event, GameMode, Objective, Outcome, Reinforcement,
    Trigger, VillageGoal,
};
use crate::class::ClassTable;
use crate::delve::DelveState;
use crate::geom::Pos;
use crate::item::{BattlePack, ItemId, ItemTable, Stock};
use crate::magic::Element;
use crate::lead::{LEAD_ID, LeadProfile};
use crate::map::BattleMap;
use crate::progression::{EXP_PER_LEVEL, grant_exp};
use crate::shop::{self, Gold};
use crate::skill::SkillTable;
use crate::spell::SpellTable;
use crate::support::{SupportBook, SupportError, SupportPair, SupportTable, SupportViewed};
use crate::terrain::TerrainTable;
use crate::unit::{CharacterId, Faction, Role, Unit, UnitId, default_map_label};
use crate::worldmap::WorldState;

/// EXP bonus per unused rewind charge, in percent of one level's EXP
/// (`death-and-difficulty.md`: 7% of a level, 7 EXP at 100 per level).
pub const UNUSED_CHARGE_PERCENT: u32 = 7;

/// A battle's difficulty tier, which sets its rewind charges
/// (`death-and-difficulty.md`).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum Difficulty {
    /// 2 charges.
    Easy,
    /// 3 charges.
    #[default]
    Normal,
    /// 5 charges.
    Hard,
    /// A big, hard map (a finale): 8 charges.
    Finale,
}

impl Difficulty {
    /// Every tier, easiest first.
    pub const ALL: [Difficulty; 4] = [
        Difficulty::Easy,
        Difficulty::Normal,
        Difficulty::Hard,
        Difficulty::Finale,
    ];

    /// Rewind charges a battle of this tier starts with.
    pub const fn rewind_charges(self) -> u8 {
        match self {
            Difficulty::Easy => 2,
            Difficulty::Normal => 3,
            Difficulty::Hard => 5,
            Difficulty::Finale => 8,
        }
    }
}

/// Where a battle deploys a roster member.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlayerSlot {
    /// The roster member.
    pub character: CharacterId,
    /// Its starting tile.
    pub pos: Pos,
    /// Its unit id in the battle: [`BattleDef::slot_id`] of its place among
    /// the slots, or one after the enemies' for a slot the battle file
    /// numbers after them.
    pub id: UnitId,
}

/// What kind of battle it is (`docs/design/playtest-bots.md`,
/// *Autobalancing*): it decides what the autobalance may change. No rule
/// of play reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BattleKind {
    /// A battle of the story: its map, named units and objective stay as
    /// authored.
    #[default]
    Story,
    /// A skirmish authored once, on a fixed map.
    FixedSkirmish,
    /// A side quest's battle.
    SideQuest,
    /// A skirmish made by the generator (0510).
    RandomSkirmish,
}

/// The music a battle plays from start to end (`docs/design/audio.md`):
/// names from the audio manifest, checked by `content`. Core plays nothing
/// and picks nothing; a pool's track is the UI's choice, never the
/// simulation RNG's (ADR-0019).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum BattleMusic {
    /// One music cue: a story battle's chosen theme.
    Cue(String),
    /// A pool of music cues, one picked at random each time the battle
    /// starts: skirmishes.
    Pool(String),
}

/// The army a battle is judged with: who the player has recruited by
/// `chapter`, at `level`, with that chapter's ordinary gear
/// (`docs/playtesting.md`, *Generating skirmishes*).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BotsArmy {
    /// The chapter, by id.
    pub chapter: String,
    /// Every unit's character level.
    pub level: crate::unit::Level,
}

/// One battle, as a battle file describes it (validated by `content`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleDef {
    /// The battle's id (its file stem).
    pub id: String,
    /// The battlefield.
    pub map: BattleMap,
    /// Where roster members are placed, each with its unit id.
    pub player_slots: Vec<PlayerSlot>,
    /// The other units on the map at the start, numbered from
    /// [`first_enemy_id`](Self::first_enemy_id).
    pub enemies: Vec<Unit>,
    /// Units that arrive later, numbered after the enemies.
    pub reinforcements: Vec<Reinforcement>,
    /// Whether the Preparations screen (0408) comes first.
    pub preparations: bool,
    /// How many consumables the pack may hold.
    pub pack_cap: usize,
    /// The pack brought in without Preparations. Empty with Preparations:
    /// there the player packs from the stock.
    pub default_pack: Vec<ItemId>,
    /// The stock when the battle is played on its own (the debug Quick
    /// Battle), one entry per item. The story uses the campaign's stock.
    pub solo_stock: Vec<ItemId>,
    /// The gold when the battle is played on its own (the Quick Battle's,
    /// to try the Preparations shop with). The story uses the campaign's.
    pub solo_gold: Gold,
    /// Characters in the army but not in the battle when it is played on
    /// its own (the Quick Battle's bench, to try trading gear with).
    pub solo_bench: Vec<CharacterId>,
    /// The army the playtest bots field here instead of the characters as
    /// the character data has them (a generated skirmish, ticket 0510). No
    /// rule of play reads it.
    pub bots_army: Option<BotsArmy>,
    /// Gold for winning.
    pub clear_gold: Gold,
    /// Items for winning, into the stock (the Hound lieutenant's axe,
    /// Chapter 2: `combat-arts.md`, *Special weapons*).
    pub clear_items: Vec<ItemId>,
    /// How to win.
    pub objective: Objective,
    /// The battle's story moments (0705).
    pub triggers: Vec<Trigger>,
    /// The battle's strategy hints (0411).
    pub battle_notes: Vec<BattleNote>,
    /// The place an escape map's exit leads to (`the far bank`; 0324),
    /// or a seize map's Seize point (`the scriptorium`; 0331), named on
    /// the objective line. English: the screen translates it. Only on an
    /// [`Objective::Escape`] or [`Objective::Seize`] battle.
    pub place_name: Option<String>,
    /// The houses to save, if the battle has a village goal (0313).
    pub village: Option<VillageGoal>,
    /// Sets the rewind charges.
    pub difficulty: Difficulty,
    /// What the autobalance may change.
    pub kind: BattleKind,
    /// What plays during the battle.
    pub music: BattleMusic,
    /// The elements the battle brings (`magic.md`, *The chapter ramp*):
    /// the ones the lead may pick from. Empty: all six.
    pub elements: Vec<Element>,
    /// Seed of the battle's RNG.
    pub seed: u64,
}

impl BattleDef {
    /// The elements the lead may pick from before this battle (`magic.md`,
    /// *The lead picks one*): the battle's, in [`Element::SIX`]'s order,
    /// or all six if it names none.
    pub fn lead_choices(&self) -> Vec<Element> {
        Element::SIX
            .into_iter()
            .filter(|e| self.elements.is_empty() || self.elements.contains(e))
            .collect()
    }

    /// Whether the lead must pick before this battle: it has no element,
    /// or one this battle doesn't offer.
    pub fn lead_must_pick(&self, lead: Option<Element>) -> bool {
        lead.is_none_or(|e| !self.lead_choices().contains(&e))
    }

    /// The unit id of player slot `index`.
    pub fn slot_id(index: usize) -> UnitId {
        UnitId(u32::try_from(index + 1).unwrap_or(u32::MAX))
    }

    /// The id of the first enemy: the one after the last slot's, so that
    /// slot ids and enemy ids never clash.
    pub fn first_enemy_id(slots: usize) -> u32 {
        u32::try_from(slots + 1).unwrap_or(u32::MAX)
    }
}

/// The shared content tables every battle reads.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GameTables {
    /// Terrain rules.
    pub terrain: Arc<TerrainTable>,
    /// Classes.
    pub classes: Arc<ClassTable>,
    /// Items.
    pub items: Arc<ItemTable>,
    /// Spells.
    pub spells: Arc<SpellTable>,
    /// Skills.
    pub skills: Arc<SkillTable>,
    /// Combat Arts.
    pub arts: Arc<ArtTable>,
    /// Support rules and pairs.
    pub supports: Arc<SupportTable>,
}

/// How much the game teaches (`docs/design/tutorial.md`, *How familiar
/// are you?*), picked at New Game and kept by the campaign (0835).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum TutorialLevel {
    /// Not familiar: every lesson and every tip.
    #[default]
    Full,
    /// Familiar with other strategy RPGs: only the lessons on what this
    /// game does differently; no tips.
    Short,
    /// Familiar with this game: no lessons, no tips.
    None,
}

impl TutorialLevel {
    /// Whether the battles' one-time tips show: only at
    /// [`Full`](Self::Full).
    pub fn shows_tips(self) -> bool {
        self == Self::Full
    }

    /// Whether this is [`Full`](Self::Full), the level a save without one
    /// loads as (and so the one it is left out of a save for).
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde's skip_serializing_if passes a reference"
    )]
    fn is_full(&self) -> bool {
        *self == Self::Full
    }
}

/// The player's game between battles: saved by 0802.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Campaign {
    /// Classic or Casual, picked at New Game.
    pub mode: GameMode,
    /// How much the game teaches, picked at New Game after the mode. Left
    /// out of the save at `Full`, and a save without it loads as `Full`,
    /// so saves of `SAVE_VERSION` 2 made before it existed still load
    /// (ADR-0039: a deliberate `#[serde(default)]`, 0835).
    #[serde(default, skip_serializing_if = "TutorialLevel::is_full")]
    pub tutorial: TutorialLevel,
    /// The checklist lessons finished, by id (0456): each shows once per
    /// campaign. Plain data; the game decides when one is done. Left out
    /// of the save while empty, and a save without it has none, so saves
    /// of `SAVE_VERSION` 2 made before it still load (as `tutorial`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub lessons_done: BTreeSet<String>,
    /// Who the player made the lead.
    pub lead: LeadProfile,
    /// The chapter being played (or next, between chapters), by id.
    pub chapter: String,
    /// The army, in roster order.
    pub roster: Vec<Unit>,
    /// Items not in a loadout.
    pub stock: Stock,
    /// The party's gold.
    pub gold: Gold,
    /// Story flags set by chapters.
    pub flags: BTreeMap<String, bool>,
    /// The battles won, by id (1003: camp events wait for them). Left out
    /// of the save while empty, and a save without it has none, so saves
    /// of `SAVE_VERSION` 2 made before it still load (as `tutorial`).
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub battles_won: BTreeSet<String>,
    /// The camp events viewed, by id (1003): no longer new. Saved as
    /// `battles_won` is.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub camp_seen: BTreeSet<String>,
    /// Every pair's support so far.
    pub supports: SupportBook,
    /// Where the army is on its act's world map (1007,
    /// [`crate::worldmap`]); `None` in the linear chapters. Left out of the
    /// save while `None`, and a save without it has none, so saves of
    /// `SAVE_VERSION` 2 made before it still load (as `tutorial`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world: Option<WorldState>,
    /// The delve in progress (1277, [`crate::delve`]); `None` outside one.
    /// Left out of the save while `None`, as `world` is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delve: Option<DelveState>,
    /// The deepest Way Out floor reached in each delve, by delve id: a
    /// visit may start there. Saved as `battles_won` is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub delves_reached: BTreeMap<String, u32>,
    /// Campaign RNG for world-map rolls; absent in older saves until first used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rng: Option<crate::SimRng>,
    /// Seconds played.
    pub playtime_s: u64,
}

/// What a won battle gave, for the results (0810).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BattleRewards {
    /// The battle's clear gold.
    pub clear_gold: Gold,
    /// Unused rewind charges.
    pub unused_charges: u8,
    /// EXP each deployed unit was offered for them.
    pub bonus_exp: u32,
    /// The deployed units still in the roster (standing, or retreated in
    /// Casual), as they were before the bonus, in slot order.
    pub deployed: Vec<Unit>,
    /// The bonus's EXP and level-up events, with the battle's unit ids.
    pub events: Vec<Event>,
    /// Characters who died (Classic) and left the roster.
    pub lost: Vec<CharacterId>,
    /// Characters who joined.
    pub joined: Vec<CharacterId>,
}

impl BattleRewards {
    /// The bonus EXP `unit` got: [`bonus_exp`](Self::bonus_exp), or less
    /// (down to 0) for a unit at or near the level cap.
    pub fn exp_gained(&self, unit: UnitId) -> u32 {
        let gained = |e: &Event| match *e {
            Event::ExpGained { unit: u, amount } if u == unit => amount,
            _ => 0,
        };
        self.events.iter().map(gained).sum()
    }
}

/// Why a battle's result wasn't applied. Nothing changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError {
    /// The battle wasn't won (a defeat, or not over).
    NotWon,
}

impl core::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ApplyError::NotWon => f.write_str("the battle wasn't won"),
        }
    }
}

impl core::error::Error for ApplyError {}

impl Campaign {
    /// A new game at `chapter`, with `roster` (made from the character
    /// data), `gold` and `stock`. The lead's unit takes `lead`'s name.
    pub fn new_game(
        mode: GameMode,
        lead: LeadProfile,
        chapter: impl Into<String>,
        mut roster: Vec<Unit>,
        gold: Gold,
        stock: Stock,
    ) -> Self {
        for u in &mut roster {
            if u.character.as_ref().is_some_and(|c| c.0 == LEAD_ID) {
                u.name.clone_from(&lead.name);
                u.map_label = default_map_label(&lead.name);
            }
            rest(u);
        }
        Self {
            mode,
            tutorial: TutorialLevel::Full,
            lessons_done: BTreeSet::new(),
            lead,
            chapter: chapter.into(),
            roster,
            stock,
            gold,
            flags: BTreeMap::new(),
            battles_won: BTreeSet::new(),
            camp_seen: BTreeSet::new(),
            supports: SupportBook::default(),
            world: None,
            delve: None,
            delves_reached: BTreeMap::new(),
            rng: None,
            playtime_s: 0,
        }
    }

    /// The roster member playing `character`.
    pub fn member(&self, character: &CharacterId) -> Option<&Unit> {
        self.roster
            .iter()
            .find(|u| u.character.as_ref() == Some(character))
    }

    /// The battle `def` with this campaign's army (see the module docs).
    pub fn battle_setup(&self, def: &BattleDef, tables: &GameTables) -> BattleSetup {
        let players = def.player_slots.iter().filter_map(|slot| {
            let mut unit = self.member(&slot.character)?.clone();
            unit.id = slot.id;
            unit.pos = slot.pos;
            if slot.character.0 == LEAD_ID && def.lead_must_pick(unit.element) {
                unit.element = def.lead_choices().first().copied();
            }
            Some(unit)
        });
        // In id order: a slot numbered after the enemies comes after them.
        let mut units: Vec<Unit> = players.chain(def.enemies.iter().cloned()).collect();
        units.sort_by_key(|u| u.id);
        BattleSetup {
            map: def.map.clone(),
            terrain: Arc::clone(&tables.terrain),
            classes: Arc::clone(&tables.classes),
            items: Arc::clone(&tables.items),
            spells: Arc::clone(&tables.spells),
            skills: Arc::clone(&tables.skills),
            arts: Arc::clone(&tables.arts),
            supports: Arc::clone(&tables.supports),
            bonds: self.supports.clone(),
            pack: BattlePack {
                items: def.default_pack.clone(),
                cap: def.pack_cap,
            },
            gold: self.gold,
            stock: self.stock.clone(),
            units,
            reinforcements: def.reinforcements.clone(),
            objective: def.objective,
            // A delve's floor has the rewinds left for its stretch.
            rewind_charges: self
                .delve
                .as_ref()
                .map_or(def.difficulty.rewind_charges(), |d| d.rewinds),
            seed: def.seed,
            triggers: def.triggers.clone(),
            mode: self.mode,
            battle_notes: def.battle_notes.clone(),
            village: def.village.clone(),
        }
    }

    /// Applies the won battle `state` of `def`, with `unused_charges`
    /// rewind charges left (see the module docs).
    pub fn apply_result(
        &mut self,
        def: &BattleDef,
        state: &BattleState,
        unused_charges: u8,
    ) -> Result<BattleRewards, ApplyError> {
        if state.outcome() != Some(Outcome::Victory) {
            return Err(ApplyError::NotWon);
        }
        let mut rewards = BattleRewards {
            clear_gold: def.clear_gold,
            unused_charges,
            ..BattleRewards::default()
        };
        let mut stock = state.stock().clone();
        self.battles_won.insert(def.id.clone());
        self.supports = state.supports().clone();
        let is_player = |u: &&Unit| u.faction == Faction::Player && u.character.is_some();
        let standing = state
            .units()
            .iter()
            .chain(state.escaped())
            .filter(is_player);
        let fallen = state.fallen().iter().filter(is_player);
        // Deployed units still in the roster, for the bonus, in slot order.
        let mut deployed: Vec<Unit> = Vec::new();
        for u in standing {
            deployed.push(u.clone());
        }
        for u in fallen {
            match self.mode {
                GameMode::Classic => {
                    self.lose(u, &mut stock);
                    if let Some(dead) = &u.character {
                        self.supports.end_for(dead, state.support_table());
                    }
                    rewards.lost.extend(u.character.clone());
                }
                GameMode::Casual => deployed.push(u.clone()),
            }
        }
        deployed.sort_by_key(|u| u.id);
        rewards.deployed.clone_from(&deployed);
        let per_charge = EXP_PER_LEVEL * UNUSED_CHARGE_PERCENT / 100;
        rewards.bonus_exp = per_charge * u32::from(unused_charges);
        let mut rng = state.rng().clone();
        for mut u in deployed {
            let events = grant_exp(&mut u, rewards.bonus_exp, state.classes(), &mut rng);
            rewards.events.extend(events);
            self.replace(u);
        }
        for r in state.recruited() {
            let joined = r.character.clone();
            if joined.as_ref().is_some_and(|c| self.member(c).is_none()) {
                self.roster.push(Unit {
                    faction: Faction::Player,
                    role: Role::Regular,
                    ..r.clone()
                });
                rewards.joined.extend(joined);
            }
        }
        stock.unpack(state.pack().clone());
        for item in &def.clear_items {
            let _ = shop::add_to_stock(&mut stock, state.items(), item);
        }
        self.stock = stock;
        self.gold = state.gold().saturating_add(def.clear_gold);
        for u in &mut self.roster {
            rest(u);
        }
        Ok(rewards)
    }

    /// Removes `character` from the army for good, whatever the mode: a
    /// scene's death (see the module docs). Its loadout goes to the stock
    /// and its supports end. Returns whether it was in the army (nothing
    /// changes if not, or if it is a lord: the lead).
    pub fn dies_in_scene(&mut self, character: &CharacterId, table: &SupportTable) -> bool {
        let Some(unit) = self.member(character).filter(|u| !u.is_lord).cloned() else {
            return false;
        };
        let mut stock = core::mem::take(&mut self.stock);
        self.lose(&unit, &mut stock);
        self.stock = stock;
        self.supports.end_for(character, table);
        true
    }

    /// Adds `unit` (a named character's, fresh from the character data) to
    /// the army: a scene's recruit (see the module docs). Returns whether
    /// it joined (nothing changes for a unit with no character, or one
    /// already in the army).
    pub fn joins_in_scene(&mut self, unit: Unit) -> bool {
        let Some(character) = &unit.character else {
            return false;
        };
        if self.member(character).is_some() {
            return false;
        }
        self.roster.push(Unit {
            faction: Faction::Player,
            role: Role::Regular,
            ..unit
        });
        true
    }

    /// Views the unlocked support conversation of characters `a` and `b`,
    /// at camp: the pair gains its rank, and the conversation to play is
    /// returned. Both must be in the army.
    pub fn view_support(
        &mut self,
        a: &CharacterId,
        b: &CharacterId,
        table: &SupportTable,
    ) -> Result<SupportViewed, SupportError> {
        for character in [a, b] {
            if self.member(character).is_none() {
                return Err(SupportError::NotInArmy(character.clone()));
            }
        }
        let pair = SupportPair::new(a.clone(), b.clone());
        self.supports.view(&pair, table)
    }

    /// Marks camp event `id` seen (`crate::camp`). Returns whether it was
    /// new.
    pub fn see_camp_event(&mut self, id: &str) -> bool {
        self.camp_seen.insert(id.to_owned())
    }

    /// The roster's units that battle `def` leaves out (no slot of its
    /// names them), in roster order: the bench of its Preparations.
    pub fn bench(&self, def: &BattleDef) -> Vec<Unit> {
        let deployed = |u: &&Unit| {
            let slots = &mut def.player_slots.iter();
            slots.any(|s| u.character.as_ref() == Some(&s.character))
        };
        self.roster
            .iter()
            .filter(|u| !deployed(u))
            .cloned()
            .collect()
    }

    /// Replaces the roster entries of `units` (by character) with them:
    /// the bench as Preparations left it. Units not in the roster are
    /// ignored.
    pub fn set_members(&mut self, units: &[Unit]) {
        for unit in units {
            self.replace(unit.clone());
        }
    }

    /// Classic → Casual. Returns whether the mode changed (Casual never
    /// goes back).
    pub fn downgrade_mode(&mut self) -> bool {
        let was = self.mode;
        self.mode = GameMode::Casual;
        was != self.mode
    }

    /// Replaces `unit`'s roster entry (by character) with it.
    pub(crate) fn replace(&mut self, unit: Unit) {
        if let Some(entry) = self
            .roster
            .iter_mut()
            .find(|r| r.character == unit.character)
        {
            *entry = unit;
        }
    }

    /// Removes the dead `unit` from the roster; its loadout goes to `stock`.
    pub(crate) fn lose(&mut self, unit: &Unit, stock: &mut Stock) {
        self.roster.retain(|r| r.character != unit.character);
        let loadout = &unit.loadout;
        stock
            .weapons
            .extend(loadout.weapons.iter().flatten().cloned());
        for item in loadout.armour.iter().chain(&loadout.accessory) {
            stock.add(item.clone());
        }
    }
}

/// Makes `unit` ready for the next battle: a player unit at full HP, not
/// acted, with no timed effects or mark, on its horse.
pub(crate) fn rest(unit: &mut Unit) {
    unit.hp = unit.stats.hp;
    unit.acted = false;
    unit.effects.clear();
    unit.mark = None;
    unit.mount = crate::mount::Mount::default();
}

#[cfg(test)]
mod tests;
