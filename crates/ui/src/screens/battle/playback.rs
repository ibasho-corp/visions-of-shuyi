//! Combat playback (ticket 0404): after an attack is applied, the battle
//! screen plays its [`Event::CombatResolved`]s strike by strike in a box at
//! the top of the map, then fades out the units that fell
//! ([`Event::UnitFell`]). Everything shown comes from the events; the
//! playback only times them.
//!
//! The timeline is a list of [`Beat`]s laid out when the playback starts:
//! for each combat an intro, then per strike the striker's name flashing,
//! then the result (`HIT -7`, `MISS`, `CRITICAL! -21`) while the target's
//! HP bar drains, with a pause between strikes; then one fall per fallen
//! unit and a short hold. Holding Confirm plays it [`Timings::fast`] times
//! as fast; Cancel skips to the end (ticket 0418, `docs/design/controls.md`).
//!
//! Triggered scenes (0705, [`Event::SceneTriggered`]) are [`Beat::Scene`]s
//! where their events put them: before the combat they come before (a boss
//! engaged), before the fall (a death quote, so the unit is still on the
//! map), or before the outro. The clock stops at a scene until the battle
//! screen [takes](Playback::take_scene) it and plays it; a skip stops there
//! too, then goes on skipping.
//!
//! [`Playback::with_sounds`] places the combat's sound cues (0424) on the
//! timeline: a spell's cast sound as its caster's name starts flashing,
//! each strike's sound as its result shows, a heal's as the outro starts.
//! [`Playback::sounds`] hands out the ones a frame reaches; a skip plays
//! none of those left.
//!
//! A pair reaction ([`Event::MarkReacted`], 1536) plays at the strike that
//! set it off ([`reacted`]): its name joins that strike's result (`MELT
//! -15`), its burst plays from that impact, and the struck unit's mark
//! shows until then.

use crate::prelude::*;
use alloc::collections::{BTreeMap, BTreeSet};
use shuyi_ui::HurryClock;

use trpg_core::{
    CharacterId, ClassId, Event, Faction, Pos, Side, SideForecast, StatKind, StatValue, Strike,
    StrikeReaction, Unit, UnitId,
};

use super::event_sounds::{Attack, cast_sound, sound_for_strike};
use super::info::stat_name;
use super::view::{BoxFighterView, FightBoxView};
use crate::words::Words;

pub mod reacted;

pub use reacted::Reacted;

/// How long each part of the playback takes, in seconds. *Tunable.*
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timings {
    /// The box on screen before a combat's first strike.
    pub intro: f32,
    /// The striker's name flashing before each strike.
    pub flash: f32,
    /// Shortest time a strike's result stays up (longer while HP drains).
    pub result: f32,
    /// How fast an HP bar drains (or fills, for Absorb), in HP per second.
    pub drain_hp_per_s: f32,
    /// Pause between strikes.
    pub gap: f32,
    /// A fallen unit fading into the terrain.
    pub fall: f32,
    /// The box stays up after everything, before the playback ends.
    pub outro: f32,
    /// Speed-up while Confirm is held.
    pub fast: f32,
    /// Half-period of the striker's name flashing.
    pub blink: f32,
    /// A heal's `+10` popup over the healed unit (0407).
    pub heal_popup: f32,
}

/// The game's timings (ticket 0404: ~30 HP/s drain, 0.25 s between
/// strikes, 0.5 s fade, ×4 while Confirm is held).
pub const TIMINGS: Timings = Timings {
    intro: 0.3,
    flash: 0.3,
    result: 0.5,
    drain_hp_per_s: 30.0,
    gap: 0.25,
    fall: 0.5,
    outro: 0.4,
    fast: 4.0,
    blink: 0.075,
    heal_popup: 0.6,
};

/// One side of a combat, as the box shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fighter {
    /// The unit.
    pub unit: UnitId,
    /// Its name.
    pub name: String,
    /// Its faction (the name's colour).
    pub faction: Faction,
    /// Its HP when the combat starts.
    pub start: StatValue,
    /// Its max HP.
    pub max: StatValue,
    /// Who it is, if it is a named character (for its picture).
    pub character: Option<CharacterId>,
    /// Its class (for its picture).
    pub class: ClassId,
    /// The tile it fights from.
    pub pos: Pos,
}

/// One combat ([`Event::CombatResolved`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bout {
    /// Who attacked.
    pub attacker: Fighter,
    /// Who was attacked.
    pub defender: Fighter,
    /// Every strike, in order.
    pub strikes: Vec<Strike>,
    /// The numbers the combat used: the attacker's, then the defender's
    /// (`None` if it couldn't counter).
    pub numbers: [Option<SideForecast>; 2],
}

impl Bout {
    /// Whether the two fight hand to hand: from tiles side by side (or
    /// the same tile).
    pub fn melee(&self) -> bool {
        Pos::manhattan(self.attacker.pos, self.defender.pos) <= 1
    }
}

/// A part of the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beat {
    /// Combat `bout`'s box before its first strike.
    Intro {
        /// Index into [`Playback::bouts`].
        bout: usize,
    },
    /// The striker's name flashes before strike `strike` of `bout`.
    Flash {
        /// Index into [`Playback::bouts`].
        bout: usize,
        /// Index into the bout's strikes.
        strike: usize,
    },
    /// Strike `strike`'s result is shown while the target's HP drains.
    Result {
        /// Index into [`Playback::bouts`].
        bout: usize,
        /// Index into the bout's strikes.
        strike: usize,
    },
    /// A pause after strike `strike` of `bout` (its result stays up).
    Gap {
        /// Index into [`Playback::bouts`].
        bout: usize,
        /// Index into the bout's strikes.
        strike: usize,
    },
    /// Fallen unit `fall` fades out with its message.
    Fall {
        /// Index into [`Playback::falls`].
        fall: usize,
    },
    /// Triggered scene `scene` plays (no time on the clock: it waits here
    /// until taken).
    Scene {
        /// Index into [`Playback::scenes`].
        scene: usize,
    },
    /// The end: everything stays up a moment.
    Outro,
}

/// A beat placed on the timeline.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Step {
    /// What happens.
    pub beat: Beat,
    /// When it starts, in seconds from the playback's start.
    pub start: f32,
    /// How long it lasts.
    pub len: f32,
}

/// A scene a trigger fired ([`Event::SceneTriggered`]): which, and who was
/// on the map at that moment (the scene plays for them, ADR-0055).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneCue {
    /// The scene's id.
    pub id: String,
    /// The characters whose units were on the map, on any side.
    pub present: BTreeSet<CharacterId>,
}

impl SceneCue {
    /// The scene `event` fires, if it fires one.
    pub fn of(event: &Event) -> Option<Self> {
        match event {
            Event::SceneTriggered { scene, present } => Some(Self {
                id: scene.clone(),
                present: present.clone(),
            }),
            _ => None,
        }
    }
}

/// A combat playback: the combats and falls of one command's events, a
/// timeline and a clock.
#[derive(Debug, Clone, PartialEq)]
pub struct Playback {
    bouts: Vec<Bout>,
    /// Units that fell, as they were when they fell (for drawing their
    /// fade), in [`Event::UnitFell`] order.
    falls: Vec<Unit>,
    /// Triggered scenes, in timeline order.
    scenes: Vec<SceneCue>,
    /// How many scenes have been taken.
    played: usize,
    /// Cancel was pressed: the clock jumps to the next scene or the end.
    skipping: bool,
    steps: Vec<Step>,
    /// Sound cues and when they play, in seconds from the start, in
    /// order.
    cues: Vec<(f32, &'static str)>,
    /// What each combat's attacker and defender strike with, if known.
    attacks: Vec<[Option<Attack>; 2]>,
    timings: Timings,
    t: f32,
    /// The name of the art or active used, shown in the box's top border.
    banner: Option<String>,
    /// The pair reactions the strikes set off, in order (1536).
    reactions: Vec<Reacted>,
}

/// What a triggered scene plays before.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Anchor {
    /// Combat `n`'s intro.
    Bout(usize),
    /// Fall `n`.
    Fall(usize),
    /// The outro.
    End,
}

impl Playback {
    /// The playback of `events` (one applied command), or `None` if they
    /// hold no combat. `before` is every unit before the command (for the
    /// combatants' names and starting HP); `fallen` is the battle's fallen
    /// units after it (to draw those that fall here).
    pub fn new(
        words: Words<'_>,
        events: &[Event],
        before: &[Unit],
        fallen: &[Unit],
        timings: Timings,
    ) -> Option<Self> {
        // HP as the combats go, starting from before the command.
        let mut hp: BTreeMap<UnitId, StatValue> = before.iter().map(|u| (u.id, u.hp)).collect();
        // Where each unit stands as the events go.
        let mut at: BTreeMap<UnitId, Pos> = before.iter().map(|u| (u.id, u.pos)).collect();
        let fighter = |id: UnitId, hp: &BTreeMap<UnitId, StatValue>, at: &BTreeMap<UnitId, Pos>| {
            let unit = before.iter().find(|u| u.id == id)?;
            Some(Fighter {
                unit: id,
                name: words.unit(unit).to_owned(),
                faction: unit.faction,
                start: hp.get(&id).copied().unwrap_or(unit.hp),
                max: unit.stats.hp,
                character: unit.character.clone(),
                class: unit.class.clone(),
                pos: at.get(&id).copied().unwrap_or(unit.pos),
            })
        };
        let mut bouts = Vec::new();
        let mut falls = Vec::new();
        let mut reactions = Vec::new();
        // Scenes and what each plays before (the outro until the combat or
        // fall after it comes).
        let mut scenes: Vec<(SceneCue, Anchor)> = Vec::new();
        let mut placed = 0;
        let mut place = |scenes: &mut Vec<(SceneCue, Anchor)>, at| {
            for s in &mut scenes[placed..] {
                s.1 = at;
            }
            placed = scenes.len();
        };
        for event in events {
            if let Some(cue) = SceneCue::of(event) {
                scenes.push((cue, Anchor::End));
            }
            match event {
                Event::UnitMoved { unit, path } => {
                    if let Some(to) = path.last() {
                        at.insert(*unit, *to);
                    }
                }
                Event::CombatResolved {
                    attacker,
                    defender,
                    forecast,
                    outcome,
                } => {
                    let (Some(a), Some(d)) =
                        (fighter(*attacker, &hp, &at), fighter(*defender, &hp, &at))
                    else {
                        continue;
                    };
                    hp.insert(*attacker, outcome.attacker_hp);
                    hp.insert(*defender, outcome.defender_hp);
                    place(&mut scenes, Anchor::Bout(bouts.len()));
                    bouts.push(Bout {
                        attacker: a,
                        defender: d,
                        strikes: outcome.strikes.clone(),
                        numbers: [Some(forecast.attacker), forecast.defender],
                    });
                }
                Event::MarkReacted { unit, pair, id } => {
                    let mark = before.iter().find(|u| u.id == *unit).and_then(|u| u.mark);
                    reactions.extend(Reacted::of(words, &bouts, (*unit, mark), *pair, id));
                }
                Event::UnitFell { unit } => {
                    if let Some(u) = fallen.iter().find(|u| u.id == *unit) {
                        place(&mut scenes, Anchor::Fall(falls.len()));
                        falls.push(u.clone());
                    }
                }
                _ => {}
            }
        }
        if bouts.is_empty() {
            return None;
        }
        let anchors: Vec<Anchor> = scenes.iter().map(|s| s.1).collect();
        let steps = timeline(&bouts, falls.len(), &anchors, &timings);
        Some(Self {
            bouts,
            falls,
            scenes: scenes.into_iter().map(|s| s.0).collect(),
            played: 0,
            skipping: false,
            steps,
            cues: Vec::new(),
            attacks: Vec::new(),
            timings,
            t: 0.0,
            banner: None,
            reactions,
        })
    }

    /// The same playback with `banner` (the name of the art or active a
    /// boss or a green unit attacks with, 0414) in the box's top border.
    #[must_use]
    pub fn with_banner(mut self, banner: Option<String>) -> Self {
        self.banner = banner;
        self
    }

    /// The art's or active's name shown over the box, if any.
    pub fn banner(&self) -> Option<&str> {
        self.banner.as_deref()
    }

    /// The playback with its sound cues: `attacks` says what each
    /// combat's attacker and defender strike with
    /// ([`combat_attacks`](super::event_sounds::combat_attacks)); `heal`: the
    /// command healed a unit. Each strike made with a spell plays the
    /// spell's cast sound as the striker's name starts flashing (a
    /// follow-up or counter casts again); each strike plays
    /// [`sound_for_strike`] as its result shows; a heal plays `heal` as
    /// the outro starts. The stage's bursts read `attacks` too
    /// ([`attack`](Self::attack)).
    #[must_use]
    pub fn with_sounds(mut self, attacks: &[[Option<Attack>; 2]], heal: bool) -> Self {
        let mut cues = Vec::new();
        for step in &self.steps {
            let cue = match step.beat {
                Beat::Flash { bout, strike } | Beat::Result { bout, strike } => {
                    let Some(s) = self.bouts.get(bout).and_then(|b| b.strikes.get(strike)) else {
                        continue;
                    };
                    let side = usize::from(s.by == Side::Defender);
                    let with = attacks.get(bout).and_then(|a| a[side]);
                    if matches!(step.beat, Beat::Flash { .. }) {
                        match with {
                            Some(Attack::Spell(element)) => cast_sound(element),
                            _ => None,
                        }
                    } else {
                        sound_for_strike(s, with)
                    }
                }
                Beat::Outro if heal => Some("heal"),
                _ => None,
            };
            cues.extend(cue.map(|c| (step.start, c)));
        }
        self.cues = cues;
        self.attacks = attacks.to_vec();
        self
    }

    /// What `side` of combat `bout` strikes with, if known
    /// ([`with_sounds`](Self::with_sounds)).
    pub fn attack(&self, bout: usize, side: Side) -> Option<Attack> {
        self.attacks.get(bout)?[usize::from(side == Side::Defender)]
    }

    /// The sound cues and when they play, in seconds from the start.
    pub fn cues(&self) -> &[(f32, &'static str)] {
        &self.cues
    }

    /// The sound cues the next [`tick`](Self::tick) with the same
    /// arguments reaches: those after the current time, up to and at the
    /// new one.
    pub fn sounds(&self, dt: f32, confirm_held: bool) -> Vec<&'static str> {
        let to = self.advanced(dt, confirm_held);
        self.cues
            .iter()
            .filter(|(at, _)| *at > self.t && *at <= to)
            .map(|(_, cue)| *cue)
            .collect()
    }

    /// The combats, in order.
    pub fn bouts(&self) -> &[Bout] {
        &self.bouts
    }

    /// The units that fell, in order.
    pub fn falls(&self) -> &[Unit] {
        &self.falls
    }

    /// The timeline.
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    /// Seconds played.
    pub fn time(&self) -> f32 {
        self.t
    }

    /// The whole playback's length at normal speed.
    pub fn total(&self) -> f32 {
        self.steps.last().map_or(0.0, |s| s.start + s.len)
    }

    /// The triggered scenes' ids, in order.
    pub fn scenes(&self) -> Vec<&str> {
        self.scenes.iter().map(|s| s.id.as_str()).collect()
    }

    /// Whether it has played to the end, every scene taken.
    pub fn done(&self) -> bool {
        self.t >= self.total() && self.played == self.scenes.len()
    }

    /// Where the clock stops next: at the next scene not taken yet, else
    /// at the end.
    fn limit(&self) -> f32 {
        let next = Beat::Scene { scene: self.played };
        self.step(next).map_or_else(|| self.total(), |s| s.start)
    }

    /// The triggered scenes not taken yet, in order.
    pub fn waiting_scenes(&self) -> &[SceneCue] {
        &self.scenes[self.played..]
    }

    /// The scene the clock has reached, if not taken yet, for the battle
    /// screen to play; the playback goes on after it.
    pub fn take_scene(&mut self) -> Option<SceneCue> {
        if self.played >= self.scenes.len() || self.t < self.limit() {
            return None;
        }
        let cue = self.scenes[self.played].clone();
        self.played += 1;
        if self.skipping {
            self.t = self.limit();
        }
        Some(cue)
    }

    /// The step playing now and the seconds into it (the last step once
    /// done).
    pub fn now(&self) -> Option<(Step, f32)> {
        let step = self
            .steps
            .iter()
            .find(|s| self.t < s.start + s.len)
            .or_else(|| self.steps.last())?;
        Some((*step, (self.t - step.start).clamp(0.0, step.len)))
    }

    /// Cancel was pressed: jump to the end, stopping at each scene on the
    /// way.
    pub fn skip(&mut self) {
        self.skipping = true;
        self.t = self.limit();
    }

    /// Advances the clock by `dt` seconds (`confirm_held`: Confirm is down
    /// this frame): [`Timings::fast`] times faster while held. A bad `dt`
    /// counts as 0.
    pub fn tick(&mut self, dt: f32, confirm_held: bool) {
        self.t = self.advanced(dt, confirm_held);
    }

    /// The time [`tick`](Self::tick) would advance the clock to.
    fn advanced(&self, dt: f32, confirm_held: bool) -> f32 {
        let passing = HurryClock::new()
            .with_delay(0.0)
            .with_factor(self.timings.fast)
            .tick(dt, confirm_held);
        (self.t + passing).min(self.limit())
    }

    /// The combat the box shows now: the current one, or the last during
    /// the falls and the end.
    pub fn bout(&self) -> Option<&Bout> {
        self.bouts.get(self.bout_index()?)
    }

    /// The index in [`bouts`](Self::bouts) of [`bout`](Self::bout)'s
    /// combat.
    pub fn bout_index(&self) -> Option<usize> {
        let index = match self.now()?.0.beat {
            Beat::Intro { bout }
            | Beat::Flash { bout, .. }
            | Beat::Result { bout, .. }
            | Beat::Gap { bout, .. } => bout,
            Beat::Fall { .. } | Beat::Scene { .. } | Beat::Outro => {
                self.bouts.len().checked_sub(1)?
            }
        };
        Some(index)
    }

    /// Unit `id`'s HP as shown now, if it fights in this playback: its
    /// HP before the combats, then each strike's result, draining at
    /// [`Timings::drain_hp_per_s`] while the result is up.
    pub fn hp(&self, id: UnitId) -> Option<StatValue> {
        let mut shown = None;
        for (b, bout) in self.bouts.iter().enumerate() {
            for f in [&bout.attacker, &bout.defender] {
                if f.unit == id && shown.is_none() {
                    shown = Some(f.start);
                }
            }
            let target_of = |s: &Strike| match s.by {
                Side::Attacker => bout.defender.unit,
                Side::Defender => bout.attacker.unit,
            };
            for (i, strike) in bout.strikes.iter().enumerate() {
                if target_of(strike) != id {
                    continue;
                }
                let before = shown.unwrap_or(strike.target_hp_after);
                let Some(step) = self.step(Beat::Result { bout: b, strike: i }) else {
                    continue;
                };
                // Before its result shows, a strike has drained nothing
                // (and neither have the later ones).
                let delta = strike.target_hp_after - before;
                let drained = (self.t - step.start).max(0.0) * self.timings.drain_hp_per_s;
                // HP values are small: exact in f32.
                #[allow(clippy::cast_precision_loss)]
                let whole = delta.abs() as f32;
                shown = Some(if drained >= whole {
                    strike.target_hp_after
                } else {
                    // 0 ≤ drained < |delta|, a small HP value: the cast
                    // is exact. The epsilon absorbs float error (0.2 s ×
                    // 30 HP/s is 6 HP, not 5.9999).
                    #[allow(clippy::cast_possible_truncation)]
                    let moved = (drained + 1e-3).floor() as StatValue;
                    before + delta.signum() * moved
                });
            }
        }
        shown
    }

    /// How far fallen unit `id` has faded (`0` = fully drawn, `1` = gone),
    /// if it falls in this playback.
    pub fn fade(&self, id: UnitId) -> Option<f32> {
        let fall = self.falls.iter().position(|u| u.id == id)?;
        let step = self.step(Beat::Fall { fall })?;
        Some(((self.t - step.start) / step.len.max(f32::EPSILON)).clamp(0.0, 1.0))
    }

    /// The message line: `<Name> has fallen.` from the start of a fall
    /// until the next one (or the end).
    pub fn message(&self, words: Words<'_>) -> Option<String> {
        let (step, _) = self.now()?;
        let fall = match step.beat {
            Beat::Fall { fall } => fall,
            Beat::Outro => self.falls.len().checked_sub(1)?,
            _ => return None,
        };
        self.falls
            .get(fall)
            .map(|u| words.text_with("battle.playback.fallen", &[("name", &words.unit(u))]))
    }

    /// The length of the half-period of a striker's name flashing.
    pub fn blink(&self) -> f32 {
        self.timings.blink
    }

    /// The step of `beat`, if the timeline has one.
    fn step(&self, beat: Beat) -> Option<Step> {
        self.steps.iter().find(|s| s.beat == beat).copied()
    }

    /// Each blow that lands, in order (1334): the tile of the fighter it
    /// strikes and when it lands, in seconds from the start (its result's
    /// beat, as a hit's flash).
    pub fn landed(&self) -> Vec<(Pos, f32)> {
        self.landed_strikes()
            .into_iter()
            .map(|(_, pos, at)| (pos, at))
            .collect()
    }

    /// [`landed`](Self::landed)'s blows with their combat's and strike's
    /// indexes.
    fn landed_strikes(&self) -> Vec<((usize, usize), Pos, f32)> {
        let mut landed = Vec::new();
        for (b, bout) in self.bouts.iter().enumerate() {
            for (s, strike) in bout.strikes.iter().enumerate() {
                let struck = match strike.by {
                    Side::Attacker => &bout.defender,
                    Side::Defender => &bout.attacker,
                };
                let beat = Beat::Result { bout: b, strike: s };
                if let Some(at) = self.step(beat).filter(|_| strike.hit) {
                    landed.push(((b, s), struck.pos, at.start));
                }
            }
        }
        landed
    }

    /// Each pair reaction with its strike's place among
    /// [`landed`](Self::landed)'s blows (1546) and the tile it struck
    /// (1548).
    pub fn reactions_landed(&self) -> Vec<(usize, Pos, &Reacted)> {
        let landed = self.landed_strikes();
        self.reactions
            .iter()
            .filter_map(|r| {
                let at = landed
                    .iter()
                    .position(|(bs, ..)| *bs == (r.bout, r.strike))?;
                Some((at, landed[at].1, r))
            })
            .collect()
    }
}

/// Lays out the beats: per combat an intro, then per strike a flash, the
/// result (at least [`Timings::result`], longer while HP drains) and a gap
/// (none after the very last strike); then each fall; then the outro. Each
/// scene goes just before what its anchor says, taking no time.
fn timeline(bouts: &[Bout], falls: usize, anchors: &[Anchor], t: &Timings) -> Vec<Step> {
    let mut steps = Vec::new();
    let mut at = 0.0;
    let mut push = |beat, len: f32| {
        steps.push(Step {
            beat,
            start: at,
            len,
        });
        at += len;
    };
    let scenes_before = |anchor, push: &mut dyn FnMut(Beat, f32)| {
        for (scene, _) in anchors.iter().enumerate().filter(|(_, a)| **a == anchor) {
            push(Beat::Scene { scene }, 0.0);
        }
    };
    let last_bout = bouts.len().saturating_sub(1);
    for (b, bout) in bouts.iter().enumerate() {
        scenes_before(Anchor::Bout(b), &mut push);
        push(Beat::Intro { bout: b }, t.intro);
        let mut hp = [bout.attacker.start, bout.defender.start];
        let last_strike = bout.strikes.len().saturating_sub(1);
        for (i, s) in bout.strikes.iter().enumerate() {
            let target = match s.by {
                Side::Attacker => 1,
                Side::Defender => 0,
            };
            let delta = (s.target_hp_after - hp[target]).abs();
            hp[target] = s.target_hp_after;
            // HP values are small: exact in f32.
            #[allow(clippy::cast_precision_loss)]
            let drain = delta as f32 / t.drain_hp_per_s;
            push(Beat::Flash { bout: b, strike: i }, t.flash);
            push(Beat::Result { bout: b, strike: i }, t.result.max(drain));
            if !(b == last_bout && i == last_strike) {
                push(Beat::Gap { bout: b, strike: i }, t.gap);
            }
        }
    }
    for fall in 0..falls {
        scenes_before(Anchor::Fall(fall), &mut push);
        push(Beat::Fall { fall }, t.fall);
    }
    scenes_before(Anchor::End, &mut push);
    push(Beat::Outro, t.outro);
    steps
}

/// What the box shows for strike `strike`: `HIT -7`, `MISS`, `CRITICAL!
/// -21`, `+9` for an Absorb heal, or `DEFLECTED` for a strike a Deflect
/// turned into a miss (the strike back then plays as a strike of its own).
/// One that set off a pair reaction has its name instead of `HIT` (`MELT
/// -15`) or before `CRITICAL!` (1536).
pub fn result_text(words: Words<'_>, strike: &Strike, reacted: Option<&Reacted>) -> String {
    if strike.reaction == Some(StrikeReaction::Deflected) {
        return words.text("battle.playback.deflected").to_owned();
    }
    if let Some(r) = reacted.filter(|_| strike.hit && !strike.healed) {
        let key = if strike.crit {
            "battle.playback.reacted_critical"
        } else {
            "battle.playback.reacted"
        };
        // check-text: not a data name (the reaction's name, already in the player's language)
        return words.text_with(key, &[("name", &r.name), ("n", &strike.damage)]);
    }
    let key = match (strike.hit, strike.crit, strike.healed) {
        (false, _, _) => "battle.playback.miss",
        (true, _, true) => "battle.playback.heal",
        (true, true, false) => "battle.playback.critical",
        (true, false, false) => "battle.playback.hit",
    };
    words.text_with(key, &[("n", &strike.damage)])
}

/// What the fight box shows now (combat animations off): both
/// combatants' names (the striker's flashing before its strike) and HP,
/// and the current strike's result under its target. `None` before the
/// first combat and once the playback is over.
pub fn box_view(words: Words<'_>, pb: &Playback) -> Option<FightBoxView> {
    let (bout, (step, local)) = (pb.bout()?, pb.now()?);
    let flashing = match step.beat {
        Beat::Flash { strike, .. } => {
            // Whole half-periods since the flash began: on, off, on, …
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let phase = (local / pb.timings.blink.max(f32::EPSILON)) as u32;
            bout.strikes
                .get(strike)
                .filter(|_| phase.is_multiple_of(2))
                .map(|s| s.by)
        }
        _ => None,
    };
    let result = match step.beat {
        Beat::Result { bout: b, strike } | Beat::Gap { bout: b, strike } => {
            bout.strikes.get(strike).map(|s| (s, pb.reacted(b, strike)))
        }
        _ => None,
    };
    let side = |side: Side, f: &Fighter| BoxFighterView {
        // check-text: not a data name (the fighter's, named when the playback began)
        name: f.name.clone(),
        faction: f.faction,
        flashing: flashing == Some(side),
        hp: pb.hp(f.unit).unwrap_or(f.start),
        max: f.max,
        // The result shows under the strike's target.
        result: result
            .filter(|(s, _)| s.by != side)
            .map(|(s, r)| result_text(words, s, r)),
    };
    Some(FightBoxView {
        banner: pb.banner().map(str::to_owned),
        hp_name: stat_name(words, StatKind::Hp).to_owned(),
        sides: [
            side(Side::Attacker, &bout.attacker),
            side(Side::Defender, &bout.defender),
        ],
    })
}

#[cfg(test)]
mod tests {
    use trpg_core::{CombatOutcome, Element, Forecast, SideForecast};

    use super::*;
    use crate::screen::tests::ctx;
    use crate::screens::battle::quick_battle;

    fn strike(by: Side, hit: bool, crit: bool, damage: StatValue, after: StatValue) -> Strike {
        Strike {
            by,
            hit,
            crit,
            damage,
            healed: false,
            reaction: None,
            target_hp_after: after,
        }
    }

    fn numbers() -> SideForecast {
        SideForecast {
            damage: 8,
            followup_damage: 9,
            hit: 90,
            crit: 3,
            strikes: 2,
            cascade: 0,
            effective: false,
            broken: false,
            affinity: None,
        }
    }

    /// The Quick Battle's units: lord 1 (19 HP), brigand 4 (20 HP), ...
    fn units() -> Vec<Unit> {
        quick_battle(&ctx().game.content).unwrap().units().to_vec()
    }

    /// The lord (19 HP) attacks brigand 4 (20 HP): hits for 8, the brigand
    /// misses, the lord crits for 27; the brigand falls.
    fn kill() -> (Vec<Event>, Vec<Unit>, Vec<Unit>) {
        let before = units();
        let strikes = vec![
            strike(Side::Attacker, true, false, 8, 12),
            strike(Side::Defender, false, false, 0, 19),
            strike(Side::Attacker, true, true, 27, 0),
        ];
        let events = vec![
            Event::UnitMoved {
                unit: UnitId(1),
                path: vec![],
            },
            Event::CombatResolved {
                attacker: UnitId(1),
                defender: UnitId(4),
                forecast: Forecast {
                    attacker: numbers(),
                    defender: Some(numbers()),
                    reactions: trpg_core::Reactions::default(),
                    after_first_hit: None,
                },
                outcome: CombatOutcome {
                    strikes,
                    attacker_hp: 19,
                    defender_hp: 0,
                },
            },
            Event::UnitFell { unit: UnitId(4) },
            Event::UnitActed { unit: UnitId(1) },
        ];
        let mut fallen = before[3].clone();
        fallen.hp = 0;
        (events, before, vec![fallen])
    }

    fn playback() -> Playback {
        let (events, before, fallen) = kill();
        Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap()
    }

    const T: Timings = TIMINGS;

    /// 1334: the lord's hit and crit land on the brigand's tile, each at
    /// its result's beat; the brigand's miss lands nowhere.
    #[test]
    fn each_blow_that_lands_is_listed_with_its_tile_and_moment_and_a_miss_is_not() {
        let pb = playback();
        let brigand = pb.bouts()[0].defender.pos;
        let at = |strike| pb.step(Beat::Result { bout: 0, strike }).unwrap().start;
        assert_eq!(pb.landed(), [(brigand, at(0)), (brigand, at(2))]);
        assert!(at(0) < at(1) && at(1) < at(2));
    }

    #[test]
    fn no_combat_no_playback() {
        let before = units();
        let wait = [Event::UnitActed { unit: UnitId(1) }];
        assert_eq!(
            Playback::new(Words::ENGLISH, &wait, &before, &[], TIMINGS),
            None
        );
    }

    #[test]
    fn the_timeline_lays_out_every_strike_then_the_fall() {
        let pb = playback();
        assert_eq!(pb.bouts().len(), 1);
        let bout = &pb.bouts()[0];
        let names = (bout.attacker.name.as_str(), bout.defender.name.as_str());
        assert_eq!(names, ("Test Lord", "Brigand"));
        assert_eq!((bout.attacker.start, bout.defender.start), (19, 20));
        let falls: Vec<UnitId> = pb.falls().iter().map(|u| u.id).collect();
        assert_eq!(falls, [UnitId(4)]);
        let beats: Vec<Beat> = pb.steps().iter().map(|s| s.beat).collect();
        let fl = |strike| Beat::Flash { bout: 0, strike };
        let re = |strike| Beat::Result { bout: 0, strike };
        let gap = |strike| Beat::Gap { bout: 0, strike };
        assert_eq!(
            beats,
            [
                Beat::Intro { bout: 0 },
                fl(0),
                re(0),
                gap(0),
                fl(1),
                re(1),
                gap(1),
                fl(2),
                re(2),
                Beat::Fall { fall: 0 },
                Beat::Outro,
            ]
        );
        // The crit drains 12 HP at 30 HP/s: 0.4 s, under the minimum.
        let lens: Vec<f32> = pb.steps().iter().map(|s| s.len).collect();
        assert_eq!(
            lens,
            [
                T.intro, T.flash, T.result, T.gap, T.flash, T.result, T.gap, T.flash, T.result,
                T.fall, T.outro
            ]
        );
        // Steps follow each other.
        for pair in pb.steps().windows(2) {
            assert!((pair[0].start + pair[0].len - pair[1].start).abs() < 1e-6);
        }
        let total: f32 = lens.iter().sum();
        assert!((pb.total() - total).abs() < 1e-5);
    }

    /// The event of scene `id`, with character `id` on the map.
    fn scene(id: &str) -> Event {
        Event::SceneTriggered {
            scene: id.into(),
            present: [CharacterId(id.into())].into(),
        }
    }

    /// The scene taken now, and who it names as on the map.
    fn taken(pb: &mut Playback) -> Option<(String, Vec<String>)> {
        let cue = pb.take_scene()?;
        Some((cue.id, cue.present.into_iter().map(|c| c.0).collect()))
    }

    fn cue(id: &str) -> (String, Vec<String>) {
        (id.to_owned(), vec![id.to_owned()])
    }

    /// [`kill`] with a scene before the combat and one before the fall.
    fn with_scenes() -> Playback {
        let (mut events, before, fallen) = kill();
        events.insert(2, scene("last_words"));
        events.insert(1, scene("engage"));
        Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap()
    }

    #[test]
    fn scenes_go_before_their_combat_and_their_fall() {
        let pb = with_scenes();
        assert_eq!(pb.scenes(), ["engage", "last_words"]);
        let beats: Vec<Beat> = pb.steps().iter().map(|s| s.beat).collect();
        assert_eq!(
            beats[..2],
            [Beat::Scene { scene: 0 }, Beat::Intro { bout: 0 }]
        );
        let n = beats.len();
        assert_eq!(
            beats[n - 3..],
            [
                Beat::Scene { scene: 1 },
                Beat::Fall { fall: 0 },
                Beat::Outro
            ]
        );
        // Scenes take no time: the timeline is as long as without them.
        assert!((pb.total() - playback().total()).abs() < 1e-6);
        assert!(pb.steps().iter().all(|s| match s.beat {
            Beat::Scene { .. } => s.len == 0.0,
            _ => s.len > 0.0,
        }));
        // A scene after the last fall goes before the outro.
        let (mut events, before, fallen) = kill();
        events.push(scene("after"));
        let pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        let beats: Vec<Beat> = pb.steps().iter().map(|s| s.beat).collect();
        assert_eq!(
            beats[beats.len() - 2..],
            [Beat::Scene { scene: 0 }, Beat::Outro]
        );
    }

    #[test]
    fn the_clock_waits_at_each_scene_until_it_is_taken() {
        let mut pb = with_scenes();
        // Held at the first scene, before the combat.
        pb.tick(1.0, true);
        assert!(pb.time().abs() < f32::EPSILON);
        assert!(!pb.done());
        assert_eq!(taken(&mut pb), Some(cue("engage")));
        assert_eq!(pb.take_scene(), None, "the next one isn't reached yet");
        // Then up to the death quote: the unit is still fully drawn.
        pb.tick(100.0, false);
        let fall = pb.step(Beat::Fall { fall: 0 }).unwrap();
        assert!((pb.time() - fall.start).abs() < 1e-6);
        assert_eq!(pb.fade(UnitId(4)), Some(0.0));
        assert!(!pb.done());
        assert_eq!(taken(&mut pb), Some(cue("last_words")));
        assert_eq!(pb.take_scene(), None);
        // Then the fade and the end.
        pb.tick(100.0, false);
        assert!(pb.done());
        assert_eq!(pb.fade(UnitId(4)), Some(1.0));
    }

    #[test]
    fn a_skip_stops_at_each_scene_then_skips_on() {
        let mut pb = with_scenes();
        pb.tick(0.1, false);
        pb.skip();
        assert_eq!(taken(&mut pb), Some(cue("engage")));
        // Still skipping: straight on to the next scene.
        let fall = pb.step(Beat::Fall { fall: 0 }).unwrap();
        assert!((pb.time() - fall.start).abs() < 1e-6);
        assert!(!pb.done());
        assert_eq!(taken(&mut pb), Some(cue("last_words")));
        assert!(pb.done());
        assert!((pb.time() - pb.total()).abs() < 1e-6);
    }

    #[test]
    fn a_long_drain_lengthens_the_result() {
        let (mut events, before, fallen) = kill();
        let Event::CombatResolved { outcome, .. } = &mut events[1] else {
            unreachable!()
        };
        // One crit for all 20 HP: 20 / 30 s.
        outcome.strikes = vec![strike(Side::Attacker, true, true, 60, 0)];
        let pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        assert!((pb.steps()[2].len - 20.0 / T.drain_hp_per_s).abs() < 1e-6);
    }

    /// The playback after frames of `dts` seconds with Confirm up.
    fn played(dts: &[f32]) -> Playback {
        let mut pb = playback();
        for &dt in dts {
            pb.tick(dt, false);
        }
        pb
    }

    #[test]
    fn positions_on_the_timeline_for_given_frame_times() {
        // The intro ends exactly where the first flash starts.
        let pb = played(&[T.intro]);
        assert_eq!(pb.now(), Some((pb.steps()[1], 0.0)));
        // The intro.
        let pb = played(&[0.1, 0.1]);
        assert!((pb.time() - 0.2).abs() < 1e-6);
        assert_eq!(pb.now().map(|(s, _)| s.beat), Some(Beat::Intro { bout: 0 }));
        assert_eq!((pb.hp(UnitId(1)), pb.hp(UnitId(4))), (Some(19), Some(20)));
        // The first flash, 0.1 s in.
        let pb = played(&[0.25, 0.15]);
        let (step, local) = pb.now().unwrap();
        assert_eq!(step.beat, Beat::Flash { bout: 0, strike: 0 });
        assert!((local - 0.1).abs() < 1e-5);
        // 0.2 s into the first result: 6 of its 8 HP drained.
        let pb = played(&[0.4, 0.4]);
        let beat = pb.now().unwrap().0.beat;
        assert_eq!(beat, Beat::Result { bout: 0, strike: 0 });
        assert_eq!(pb.hp(UnitId(4)), Some(14));
        // Its gap: the drain is over.
        let pb = played(&[1.0, 0.15]);
        assert_eq!(pb.now().unwrap().0.beat, Beat::Gap { bout: 0, strike: 0 });
        assert_eq!(pb.hp(UnitId(4)), Some(12));
        // The miss leaves the lord's HP alone.
        let pb = played(&[2.0]);
        assert_eq!(pb.hp(UnitId(1)), Some(19));
        // Bad frame times count as nothing.
        let pb = played(&[f32::NAN, -1.0, f32::INFINITY]);
        assert!(pb.time().abs() < f32::EPSILON);
        // Units not in the combat have no playback HP and no fade.
        assert_eq!(pb.hp(UnitId(2)), None);
        assert_eq!(pb.fade(UnitId(1)), None);
    }

    #[test]
    fn the_fall_fades_the_unit_and_shows_its_message_until_the_end() {
        let pb = playback();
        let fall = *pb
            .steps()
            .iter()
            .find(|s| s.beat == Beat::Fall { fall: 0 })
            .unwrap();
        let at = |t: f32| {
            let mut pb = playback();
            pb.tick(t, false);
            pb
        };
        let before = at(fall.start - 0.01);
        assert_eq!(
            (before.fade(UnitId(4)), before.message(Words::ENGLISH)),
            (Some(0.0), None)
        );
        assert_eq!(before.hp(UnitId(4)), Some(0));
        let mid = at(fall.start + fall.len / 2.0);
        assert!((mid.fade(UnitId(4)).unwrap() - 0.5).abs() < 1e-4);
        assert_eq!(
            mid.message(Words::ENGLISH).as_deref(),
            Some("Brigand has fallen.")
        );
        let end = at(pb.total() - 0.01);
        assert_eq!(end.now().unwrap().0.beat, Beat::Outro);
        assert_eq!(end.fade(UnitId(4)), Some(1.0));
        assert_eq!(
            end.message(Words::ENGLISH).as_deref(),
            Some("Brigand has fallen.")
        );
        assert!(!end.done());
        assert_eq!(end.bout().map(|b| b.defender.unit), Some(UnitId(4)));
        let done = at(pb.total() + 5.0);
        assert!(done.done());
        assert!(
            (done.time() - pb.total()).abs() < 1e-6,
            "clamped to the end"
        );
    }

    #[test]
    fn holding_confirm_is_four_times_as_fast_and_skip_ends_it() {
        // Held: four times as fast.
        let mut pb = playback();
        pb.tick(0.1, true);
        pb.tick(0.1, true);
        assert!((pb.time() - 0.8).abs() < 1e-5);
        // Released: normal speed again, and letting go never skips.
        pb.tick(0.1, false);
        assert!((pb.time() - 0.9).abs() < 1e-5);
        assert!(!pb.done());
        // Skip: at the end at once.
        pb.skip();
        assert!(pb.done());
        assert!((pb.time() - pb.total()).abs() < 1e-6);
    }

    #[test]
    fn results_read_hit_miss_crit_and_heal() {
        let s = |hit, crit, healed| Strike {
            healed,
            ..strike(Side::Attacker, hit, crit, 7, 3)
        };
        assert_eq!(
            result_text(Words::ENGLISH, &s(true, false, false), None),
            "HIT -7"
        );
        assert_eq!(
            result_text(Words::ENGLISH, &s(false, false, false), None),
            "MISS"
        );
        assert_eq!(
            result_text(Words::ENGLISH, &s(true, true, false), None),
            "CRITICAL! -7"
        );
        assert_eq!(
            result_text(Words::ENGLISH, &s(true, false, true), None),
            "HEAL +7"
        );
    }

    #[test]
    fn a_second_combat_starts_from_the_hp_the_first_left() {
        let (mut events, before, fallen) = kill();
        let Event::CombatResolved { outcome, .. } = &mut events[1] else {
            unreachable!()
        };
        outcome.strikes.truncate(1);
        outcome.defender_hp = 12;
        let second = Event::CombatResolved {
            attacker: UnitId(1),
            defender: UnitId(4),
            forecast: Forecast {
                attacker: numbers(),
                defender: None,
                reactions: trpg_core::Reactions::default(),
                after_first_hit: None,
            },
            outcome: CombatOutcome {
                strikes: vec![strike(Side::Attacker, true, false, 9, 3)],
                attacker_hp: 19,
                defender_hp: 3,
            },
        };
        events.insert(2, second);
        events.retain(|e| !matches!(e, Event::UnitFell { .. }));
        let mut pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        assert_eq!(pb.bouts()[1].defender.start, 12);
        assert_eq!(pb.falls(), []);
        assert_eq!(pb.bout_index(), Some(0));
        pb.tick(pb.total(), false);
        // The outro shows the last combat.
        assert_eq!(pb.bout_index(), Some(1));
        assert_eq!(pb.bout(), pb.bouts().get(1));
        assert_eq!(pb.hp(UnitId(4)), Some(3));
        assert_eq!(pb.message(Words::ENGLISH), None);
    }

    #[test]
    fn the_box_flashes_the_striker_then_shows_the_result_under_the_target() {
        let shown = |t: f32| {
            let mut pb = playback();
            pb.tick(t, false);
            box_view(Words::ENGLISH, &pb).expect("the box")
        };
        let flashing = |v: &FightBoxView| v.sides.each_ref().map(|s| s.flashing);
        let results = |v: &FightBoxView| v.sides.each_ref().map(|s| s.result.clone());
        // At the start: both of them, no result, nothing flashing.
        let v = shown(0.0);
        assert_eq!((v.banner.as_deref(), v.hp_name.as_str()), (None, "HP"));
        let [lord, brigand] = &v.sides;
        assert_eq!(
            (lord.name.as_str(), lord.faction),
            ("Test Lord", Faction::Player)
        );
        assert_eq!((brigand.hp, brigand.max), (20, 20));
        assert_eq!((lord.hp, lord.max), (19, 19));
        assert_eq!(flashing(&v), [false, false]);
        assert_eq!(results(&v), [None, None]);
        // The first flash's first half-period: the lord's name lit; its
        // second: not.
        assert_eq!(flashing(&shown(T.intro + T.blink / 2.0)), [true, false]);
        assert_eq!(flashing(&shown(T.intro + T.blink * 1.5)), [false, false]);
        // The result under the brigand; the drain done by the gap.
        let v = shown(T.intro + T.flash + T.result + T.gap / 2.0);
        assert_eq!(results(&v), [None, Some("HIT -8".into())]);
        assert_eq!(v.sides[1].hp, 12);
        // The brigand's miss shows under the lord.
        let second = T.intro + 2.0 * (T.flash + T.result + T.gap);
        let v = shown(second - T.gap / 2.0);
        assert_eq!(results(&v), [Some("MISS".into()), None]);
        // The art's or active's name, if any.
        let named = playback().with_banner(Some("Guard Break".into()));
        let v = box_view(Words::ENGLISH, &named).unwrap();
        assert_eq!(v.banner.as_deref(), Some("Guard Break"));
        // Through the fall to the end: the last combat, its result gone.
        let mut over = playback();
        over.skip();
        let v = box_view(Words::ENGLISH, &over).unwrap();
        assert_eq!((results(&v), v.sides[1].hp), ([None, None], 0));
    }

    /// [`kill`] with the brigand marked with Ice and a melt after the
    /// combat, the lord's hit Fire.
    fn melted() -> Playback {
        let (mut events, mut before, fallen) = kill();
        before[3].mark = Some(trpg_core::element::Mark {
            element: Element::Ice,
            phases_left: 1,
            slow: 0,
        });
        events.insert(
            2,
            Event::MarkReacted {
                unit: UnitId(4),
                pair: (Element::Ice, Element::Fire),
                id: trpg_core::element::ReactionId::new("melt"),
            },
        );
        Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap()
    }

    #[test]
    fn a_reaction_plays_at_the_first_hit_landed_on_its_unit() {
        let mut pb = melted();
        let r = &pb.reactions()[0];
        assert_eq!((r.bout, r.strike, r.unit), (0, 0, UnitId(4)));
        assert_eq!(
            (r.id.as_str(), r.name.as_str(), r.hit),
            ("melt", "MELT", Element::Fire)
        );
        assert_eq!(pb.reacted(0, 0), Some(r));
        assert_eq!(pb.reacted(0, 2), None);
        // Until the hit lands (its result, at 0.6 s), the mark shows and
        // the reaction doesn't; then the other way round for a while.
        pb.tick(0.55, false);
        assert_eq!(
            pb.mark_until_hit(UnitId(4)).map(|m| m.element),
            Some(Element::Ice)
        );
        assert_eq!(pb.reaction_on(UnitId(4)), None);
        pb.tick(0.1, false);
        assert_eq!(pb.mark_until_hit(UnitId(4)), None);
        let on = pb.reaction_on(UnitId(4)).expect("playing");
        assert_eq!((on.id.as_str(), on.element), ("melt", Element::Fire));
        assert!((40..=60).contains(&on.ms), "{}", on.ms);
        assert_eq!(pb.reaction_on(UnitId(1)), None);
        // The reaction's 1.2 s on from the impact.
        pb.tick(1.2, false);
        assert_eq!(pb.reaction_on(UnitId(4)), None);
    }

    #[test]
    fn a_reaction_with_no_hit_landed_or_no_words_plays_nowhere() {
        let (mut events, before, fallen) = kill();
        let reacted = |unit, id: &str| Event::MarkReacted {
            unit: UnitId(unit),
            pair: (Element::Ice, Element::Fire),
            id: trpg_core::element::ReactionId::new(id),
        };
        events.insert(2, reacted(4, "no_such_reaction"));
        let pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        assert_eq!(pb.reactions(), []);
        // The lord, struck only by the brigand's miss.
        events[2] = reacted(1, "melt");
        let pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        assert_eq!(pb.reactions(), []);
        // No mark of its own before (wet ground): none to show.
        assert_eq!(melted_mark_free().mark_until_hit(UnitId(4)), None);
    }

    fn melted_mark_free() -> Playback {
        let (mut events, before, fallen) = kill();
        events.insert(
            2,
            Event::MarkReacted {
                unit: UnitId(4),
                pair: (Element::Water, Element::Fire),
                id: trpg_core::element::ReactionId::new("vaporize"),
            },
        );
        Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap()
    }

    #[test]
    fn a_reactions_name_takes_hits_place_or_goes_before_critical() {
        let pb = melted();
        let r = pb.reacted(0, 0);
        let s = |crit, healed| Strike {
            healed,
            ..strike(Side::Attacker, true, crit, 15, 3)
        };
        assert_eq!(result_text(Words::ENGLISH, &s(false, false), r), "MELT -15");
        assert_eq!(
            result_text(Words::ENGLISH, &s(true, false), r),
            "MELT CRITICAL! -15"
        );
        // A heal or a miss keeps its own words.
        assert_eq!(result_text(Words::ENGLISH, &s(false, true), r), "HEAL +15");
        let miss = strike(Side::Attacker, false, false, 0, 3);
        assert_eq!(result_text(Words::ENGLISH, &miss, r), "MISS");
        // And the box shows it under the brigand as the hit lands.
        let mut pb = pb;
        pb.tick(0.7, false);
        let view = box_view(Words::ENGLISH, &pb).unwrap();
        assert_eq!(view.sides[1].result.as_deref(), Some("MELT -8"));
    }

    #[test]
    fn a_reaction_shows_for_its_time_from_the_very_moment_its_hit_lands() {
        assert!(reacted::shows(0) && reacted::shows(reacted::REACTION_MS - 1));
        assert!(!reacted::shows(reacted::REACTION_MS));
        let mut pb = melted();
        let impact = pb.steps()[2].start;
        assert_eq!(pb.steps()[2].beat, Beat::Result { bout: 0, strike: 0 });
        pb.tick(impact, false);
        assert_eq!(pb.mark_until_hit(UnitId(4)), None);
        assert_eq!(pb.reaction_on(UnitId(4)).map(|r| r.ms), Some(0));
    }

    #[test]
    fn a_reaction_plays_in_the_last_combat_its_unit_fought() {
        let (mut events, before, fallen) = kill();
        // A second combat after it, between two others: the knight misses
        // unit 5.
        let Event::CombatResolved { forecast, .. } = events[1].clone() else {
            panic!("{:?}", events[1]);
        };
        events.insert(
            2,
            Event::CombatResolved {
                attacker: UnitId(2),
                defender: UnitId(5),
                forecast,
                outcome: CombatOutcome {
                    strikes: vec![strike(Side::Attacker, false, false, 0, 20)],
                    attacker_hp: 20,
                    defender_hp: 20,
                },
            },
        );
        events.insert(
            3,
            Event::MarkReacted {
                unit: UnitId(4),
                pair: (Element::Ice, Element::Fire),
                id: trpg_core::element::ReactionId::new("melt"),
            },
        );
        let pb = Playback::new(Words::ENGLISH, &events, &before, &fallen, TIMINGS).unwrap();
        assert_eq!(pb.bouts().len(), 2);
        let r = &pb.reactions()[0];
        assert_eq!((r.bout, r.strike), (0, 0));
    }
}
