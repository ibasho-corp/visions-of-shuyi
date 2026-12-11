//! Playtest bots (ADR-0033, tickets 0505 and 0506): players made of code,
//! which play a battle through `core`'s [`Command`](trpg_core::Command)s,
//! and the measures of how a try went. Dev tooling: used by `cargo xtask
//! playtest` and tests, never by the game.
//!
//! Pure like `core` (ADR-0004): no I/O and no clock. The caller loads the
//! battle and the data files, times the tries and writes the report. Bots
//! know nothing about the look of the game (ADR-0038).
//!
//! The bot trait, the play loop, the turn planner and the playtest runner
//! are the engine's (`shuyi_core::bots`, tickets 1116, engine#2125,
//! engine#2126 and engine#2128); this crate holds the game's parts:
//!
//! - [`PlayerBot`]: what plays the Player phase, any engine
//!   `Bot<BattleState>`. [`BaselineBot`] is the enemy AI on the player's
//!   side; [`PersonaBot`] is a persona (Casual, Normal, Hardcore) on the
//!   engine's turn planner, with its [`order`] of candidates and its
//!   scoring ([`Tally`], [`Weights`]), from `personas.ron`.
//! - [`BattleEntrant`]: one named player of a battle for the engine's
//!   runner, and [`BattleMeasure`]: what happened in a try, as the
//!   engine's named measures, from [`BattleMeasures`].
//! - [`Targets`]: what the personas should achieve, from `targets.ron`,
//!   as the engine's checks for a battle's tier.
//! - [`knobs`]: what the autobalance may change in a battle file
//!   ([`TunedBattle`], ticket 0509), the engine's `Knob`s.
//! - [`generate`]: a skirmish to order, and [`reference_army`], what the
//!   bots judge it with (ticket 0510).
//! - [`arrival`]: the armies a player brings to a later chapter, one per
//!   line of the bots' own recorded [`Wins`] (tickets 0520, 0531), and
//!   [`record()`], the search that records a win.
//! - [`can_hurt`] and [`flags`]: each player unit at a battle's start, and
//!   whether it falls behind (ticket 0527).

mod army;
mod arrival;
mod balance;
mod bot;
mod measures;
mod persona;
mod playtest;
mod record;
mod skirmish;
mod units;
mod wins;

pub use army::{field_army, reference_army, reference_pack, roster_by, story_chapters, tier_at};
pub use arrival::{arrival, arrival_with, chapters_before, prepare, start_of, won_on_the_way};
pub use balance::{TunedBattle, generated_knobs, knobs};
pub use bot::{BaselineBot, PlayerBot};
pub use measures::{BattleMeasures, UnitTally};
pub use persona::{
    Counts, FEATURES, Persona, PersonaBot, PersonaGame, PersonaHooks, PersonaOrder, Personas,
    Scoring, Tally, Weights, order, personas_from_ron, scoring, weights_of,
};
pub use playtest::{
    BattleEntrant, BattleMeasure, BattleStage, HOLD, Player, SKIRMISH, StageArmy, Targets,
    UNIT_DEALT, UNIT_EXP, UNIT_KILLS, UNIT_LEVELS, is_hold, unit_measure,
};
pub use record::{Recorded, Wanted, lost, play, play_others, record};
pub use skirmish::{Generated, Kind, Request, Units, add_place, add_to_pool, generate};
pub use units::{
    CAN_HURT_AT_LEAST, EXP_SHARE_DIVISOR, Flag, LEVELS_BEHIND, Standing, can_hurt, enemies_hurt,
    flags,
};
pub use wins::{LINES, Wins, file_text, line_of};

#[cfg(test)]
mod testkit;
