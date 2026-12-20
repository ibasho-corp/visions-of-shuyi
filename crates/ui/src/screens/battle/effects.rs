//! What plays over the map as the battle goes on, apart from a combat's
//! [`playback`](super::playback) (1291): the heal and burn numbers over
//! units, the tiles flashing after their terrain changed, the steps that
//! leave a touch on their tiles (1334), the critters (1547), the sounds of events no playback
//! plays (0424), and the speeds the walks and the AI's actions play at.
//! [`Effects`] keeps them and ages them every frame.

use crate::prelude::*;

use trpg_core::element::Mark;
use trpg_core::{BattleState, Event, Pos, StatValue, TerrainId, UnitId};

use super::critters::Herd;
use super::event_sounds::{self, CueQueue};
use super::mode::Mode;
use super::playback::reacted::REACTION_S;
use super::playback::{Reacted, TIMINGS};
use super::walk;
use crate::map_view::scene::ReactionView;
use crate::screen::Ctx;
use crate::settings::AnimSpeed;

/// How long a tile flashes when its terrain changes, in seconds. *Tunable.*
pub const TERRAIN_FLASH_S: f32 = 0.4;

/// A tile whose terrain or element state just changed (a tile cast, a fire
/// burning out, a reaction, a state ending: 1440): it
/// flashes for [`TERRAIN_FLASH_S`] seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainFlash {
    /// The tile.
    pub pos: Pos,
    /// Seconds it has flashed.
    pub t: f32,
}

impl TerrainFlash {
    /// How strong the flash is now: `1` at the change, fading to none.
    pub fn strength(&self) -> f32 {
        (1.0 - self.t / TERRAIN_FLASH_S).clamp(0.0, 1.0)
    }
}

/// How long a step is kept for its touches to play, in seconds: longer
/// than any terrain's touches last (the forest's leaves, 1.6 s).
pub const STEP_KEPT_S: f32 = 3.0;

/// A unit's step onto a tile (1334): its terrain's touches play from it
/// ([`touches`](super::touches)).
#[derive(Debug, Clone, PartialEq)]
pub struct Stepped {
    /// The tile.
    pub pos: Pos,
    /// Its terrain as the unit stepped onto it.
    pub terrain: TerrainId,
    /// Seconds since.
    pub t: f32,
}

/// How far apart the map's hit stars start, one blow after the other,
/// with combat animations off (1334; *Claude's starting rule*: each shows
/// for a tenth of a second, then a tenth with none), in seconds.
/// *Tunable.*
pub const BLOW_STEP_S: f32 = 0.2;

/// A blow that landed while combat animations are off (1334): the map's
/// hit star pops on its tile ([`touches`](super::touches)).
#[derive(Debug, Clone, PartialEq)]
pub struct Blow {
    /// The struck unit's tile.
    pub pos: Pos,
    /// Seconds since it lands: negative until it does, the blows before
    /// it popping first.
    pub t: f32,
}

/// A pair reaction kept with its blow while combat animations are off
/// (1546): it plays on the map with its blow's star.
#[derive(Debug, Clone, PartialEq)]
pub struct MapReaction {
    /// What set it off.
    pub reacted: Reacted,
    /// The tile its unit was struck on: where it plays once that unit
    /// has fallen (1548).
    pub pos: Pos,
    /// Seconds since its blow lands, as its [`Blow`]'s.
    pub t: f32,
}

/// What a [`HealPopup`] tells of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupKind {
    /// HP restored: `+10`, in `hp_high`.
    Heal,
    /// HP lost to a fire burning out under the unit: `-5`, in `hp_low`.
    Burn,
}

/// A `+10` shown over a unit that was healed, or a `-5` over one a fire
/// burnt, for [`Timings::heal_popup`](super::playback::Timings::heal_popup)
/// seconds (a burn's start once no banner is on screen).
#[derive(Debug, Clone, PartialEq)]
pub struct HealPopup {
    /// The tile it floats over.
    pub pos: Pos,
    /// HP restored or lost.
    pub amount: StatValue,
    /// Whether the HP was restored or lost.
    pub kind: PopupKind,
    /// Seconds it has been up.
    pub t: f32,
}

impl HealPopup {
    /// What it reads: `+10` for a heal, `-5` for a burn.
    pub fn text(&self) -> String {
        match self.kind {
            PopupKind::Heal => format!("+{}", self.amount),
            PopupKind::Burn => format!("-{}", self.amount),
        }
    }
}

/// The playback effects of one battle screen.
#[derive(Debug, Clone)]
pub struct Effects {
    /// Heal numbers floating over units.
    pub(super) popups: Vec<HealPopup>,
    /// Tiles flashing after their terrain changed.
    pub(super) flashes: Vec<TerrainFlash>,
    /// The steps of units on the ground, newest last (1334).
    pub(super) steps: Vec<Stepped>,
    /// The blows that landed with combat animations off, in order (1334).
    pub(super) blows: Vec<Blow>,
    /// The pair reactions those blows set off (1546).
    pub(super) reactions: Vec<MapReaction>,
    /// The tiles of the units healed and the seconds since (1334): their
    /// crosses play out after the number has gone.
    pub(super) heals: Vec<(Pos, f32)>,
    /// The critters on the map (1547).
    pub(super) critters: Herd,
    /// Sounds of events that no playback or walk plays (0424), waiting
    /// for their moment.
    pub(super) cues: CueQueue,
    /// The unit whose walk was shown since the last command: its move's
    /// steps have been heard.
    pub(super) walked: Option<UnitId>,
    /// Walking speed, in tiles per second, and an AI unit's while Confirm
    /// is held: the map skin's
    /// ([`walk`](shuyi_ui::grid::GridSkin::walk): its `normal` speed, or
    /// `fast` with Fast animations, and `held`), as of the frame's start.
    pub(super) pace: (f32, f32),
    /// How much faster the rest of an AI unit's action plays (the camera's
    /// pan, the mark on the unit): the player's speeds for the AI's phases
    /// ([`Settings::battle_speed`]), as of the frame's start.
    ///
    /// [`Settings::battle_speed`]: crate::settings::Settings::battle_speed
    pub(super) ai_speed: f32,
}

impl Default for Effects {
    fn default() -> Self {
        Self {
            popups: vec![],
            flashes: vec![],
            steps: vec![],
            blows: vec![],
            reactions: vec![],
            heals: vec![],
            critters: Herd::default(),
            cues: CueQueue::default(),
            walked: None,
            pace: (walk::WALK_TILES_PER_S, walk::HELD_WALK_TILES_PER_S),
            ai_speed: 1.0,
        }
    }
}

impl Effects {
    /// Takes the walking speed and the AI's speed for the walks and the
    /// actions that start this frame, from the map skin and the player's
    /// settings as they are now.
    pub(super) fn take_speeds(&mut self, ctx: &Ctx) {
        let (skin, settings) = (&ctx.game.map_skin, ctx.settings());
        let walk = skin.walk();
        let normal = match settings.game.anim_speed {
            AnimSpeed::Normal => walk.normal,
            AnimSpeed::Fast => walk.fast,
        };
        self.pace = (normal, walk.held);
        self.ai_speed = settings.game.battle_speed(true);
    }

    /// Shows what a command's `events` did over the map of `state` (as it
    /// left it): a number over each unit healed or burnt (a heal's crosses
    /// with it, 1334), a flash on each tile whose terrain changed.
    pub(super) fn show_events(&mut self, events: &[Event], state: &BattleState) {
        let shown = self.popups.len();
        self.popups.extend(events.iter().filter_map(|e| match *e {
            Event::Healed { target, amount } if amount > 0 => {
                let pos = state.unit(target)?.pos;
                Some(HealPopup {
                    pos,
                    amount,
                    kind: PopupKind::Heal,
                    t: 0.0,
                })
            }
            Event::BurnDamage { pos, amount, .. } if amount > 0 => Some(HealPopup {
                pos,
                amount,
                kind: PopupKind::Burn,
                t: 0.0,
            }),
            _ => None,
        }));
        // A heal's crosses play as its number shows (1334).
        let new = self.popups[shown..].iter();
        let healed = new
            .filter(|p| p.kind == PopupKind::Heal)
            .map(|p| (p.pos, 0.0));
        self.heals.extend(healed.collect::<Vec<_>>());
        // A tile flashes once when its terrain or its element state (1440)
        // changes, once however many of them change together.
        let mut changed: Vec<Pos> = Vec::new();
        for e in events {
            if let Event::TerrainChanged { pos, .. } | Event::TileStateChanged { pos, .. } = *e
                && !changed.contains(&pos)
            {
                changed.push(pos);
            }
        }
        let flashes = changed.into_iter().map(|pos| TerrainFlash { pos, t: 0.0 });
        self.flashes.extend(flashes);
    }

    /// Keeps a step onto each of `tiles` of `state`'s map, in order.
    fn stepped(&mut self, state: &BattleState, tiles: &[Pos]) {
        let on = |&pos| state.map().tiles.get(pos).map(|&terrain| (pos, terrain));
        let steps = tiles.iter().filter_map(on);
        let steps = steps.map(|(pos, terrain)| Stepped {
            pos,
            terrain,
            t: 0.0,
        });
        self.steps.extend(steps);
    }

    /// Ages the heal and burn numbers, the terrain flashes and the steps by `dt`
    /// seconds, dropping those whose time is up. A burn number waits while
    /// a `banner` is on screen: the fire burns out as the phase banner
    /// comes up, which would cover it for longer than it lasts.
    pub(super) fn tick(&mut self, dt: f32, banner: bool) {
        for p in &mut self.popups {
            if !(banner && p.kind == PopupKind::Burn) {
                p.t += dt;
            }
        }
        self.popups.retain(|p| p.t < TIMINGS.heal_popup);
        for f in &mut self.flashes {
            f.t += dt;
        }
        self.flashes.retain(|f| f.t < TERRAIN_FLASH_S);
        for s in &mut self.steps {
            s.t += dt;
        }
        self.steps.retain(|s| s.t < STEP_KEPT_S);
        for b in &mut self.blows {
            b.t += dt;
        }
        self.blows.retain(|b| b.t < STEP_KEPT_S);
        for r in &mut self.reactions {
            r.t += dt;
        }
        self.reactions.retain(|r| r.t < REACTION_S);
        for (_, t) in &mut self.heals {
            *t += dt;
        }
        self.heals.retain(|&(_, t)| t < STEP_KEPT_S);
    }

    /// Pops the map's hit star on each tile of `landed` (a fight's blows
    /// that landed, in order: [`Playback::landed`]), one after the other,
    /// [`BLOW_STEP_S`] apart, from now: the fight itself isn't played with
    /// combat animations off.
    ///
    /// [`Playback::landed`]: super::playback::Playback::landed
    pub(super) fn blows_landed(&mut self, landed: &[(Pos, f32)]) {
        #[allow(clippy::cast_precision_loss)] // a fight's few blows
        let blows = landed.iter().enumerate().map(|(i, &(pos, _))| Blow {
            pos,
            t: -(i as f32) * BLOW_STEP_S,
        });
        self.blows.extend(blows);
    }

    /// Keeps each of `reactions` (with its blow's place among the blows
    /// [`blows_landed`](Self::blows_landed) was given) to play with its
    /// blow's star (1546).
    pub(super) fn reactions_landed(&mut self, reactions: &[(usize, Pos, &Reacted)]) {
        #[allow(clippy::cast_precision_loss)] // a fight's few blows
        let kept = reactions.iter().map(|&(i, pos, r)| MapReaction {
            reacted: r.clone(),
            pos,
            t: -(i as f32) * BLOW_STEP_S,
        });
        self.reactions.extend(kept);
    }

    /// The reaction playing on unit `id` now, on the map (1546).
    pub(super) fn reaction_on(&self, id: UnitId) -> Option<ReactionView> {
        self.reactions
            .iter()
            .rev()
            .find(|r| r.reacted.unit == id && r.t >= 0.0)
            .map(|r| r.reacted.view(r.t))
    }

    /// The reactions playing now on the tiles of units not `on_map`
    /// (fallen: 1548), with no unit drawn there.
    pub(super) fn reactions_on_tiles(
        &self,
        on_map: impl Fn(UnitId) -> bool,
    ) -> Vec<(Pos, ReactionView)> {
        let playing = self.reactions.iter().filter(|r| r.t >= 0.0);
        playing
            .filter(|r| !on_map(r.reacted.unit))
            .map(|r| (r.pos, r.reacted.view(r.t)))
            .collect()
    }

    /// The mark unit `id` still shows: one a kept reaction uses up, until
    /// its blow lands (1546).
    pub(super) fn mark_until_hit(&self, id: UnitId) -> Option<Mark> {
        self.reactions
            .iter()
            .find(|r| r.reacted.unit == id && r.t < 0.0)?
            .reacted
            .mark
    }

    /// Plays this frame's sounds (0424): `mode`'s combat playback's and
    /// walk's that the coming tick of `dt` seconds reaches (`held`:
    /// Confirm is down), and the queued events' that are due.
    pub(super) fn play_sounds(
        &mut self,
        ctx: &mut Ctx,
        (mode, state): (&Mode, &BattleState),
        dt: f32,
        held: bool,
    ) {
        let mut due = match mode {
            Mode::Combat(playback) => playback.sounds(dt, held),
            _ => Vec::new(),
        };
        if let Some((id, tiles)) = mode.entered(dt, held) {
            self.walked = Some(id);
            let step = state
                .unit(id)
                .and_then(|u| event_sounds::unit_step_sound(state, u));
            due.extend(step.into_iter().cycle().take(tiles.len()));
            // A unit on the ground (one that makes a step's sound: not a
            // flier) leaves a touch on each tile it enters (1334).
            if step.is_some() {
                self.stepped(state, tiles);
            }
        }
        due.extend(self.cues.tick(dt));
        for cue in due {
            ctx.audio.play_sound(cue);
        }
    }
}

#[cfg(test)]
mod flash_tests {
    use super::*;
    use crate::screen::tests::ctx;
    use trpg_core::{StateId, TerrainId};

    #[test]
    fn a_tile_flashes_once_however_much_of_it_changes() {
        let state = super::super::testing::skirmish(&ctx(), 20);
        let (a, b) = (Pos::new(1, 1), Pos::new(2, 1));
        let terrain = |pos| Event::TerrainChanged {
            pos,
            from: TerrainId(0),
            to: TerrainId(1),
        };
        let state_of = |pos, to: Option<&str>| Event::TileStateChanged {
            pos,
            from: None,
            to: to.map(StateId::new),
        };
        let mut fx = Effects::default();
        // Its terrain and its state both change: one flash. A state
        // running out flashes too.
        fx.show_events(
            &[terrain(a), state_of(a, Some("wet")), state_of(b, None)],
            &state,
        );
        let at: Vec<Pos> = fx.flashes.iter().map(|f| f.pos).collect();
        assert_eq!(at, [a, b]);
        // Nothing changed: no flash.
        let mut none = Effects::default();
        none.show_events(&[], &state);
        assert_eq!(none.flashes, []);
    }
}

#[cfg(test)]
mod reaction_tests {
    use super::*;
    use trpg_core::Element;

    /// A melt on unit 4 set off by the second blow of a fight.
    fn melt() -> Reacted {
        Reacted {
            bout: 0,
            strike: 1,
            unit: UnitId(4),
            mark: Some(Mark {
                element: Element::Ice,
                phases_left: 1,
                slow: 0,
            }),
            hit: Element::Fire,
            id: "melt".into(),
            name: "MELT".into(),
        }
    }

    #[test]
    fn a_kept_reaction_plays_with_its_blow_its_mark_showing_until_then() {
        let mut fx = Effects::default();
        let melt = melt();
        fx.reactions_landed(&[(1, Pos::new(2, 4), &melt)]);
        let at = |fx: &Effects| {
            let ms = fx.reaction_on(UnitId(4)).map(|r| r.ms);
            (fx.mark_until_hit(UnitId(4)).map(|m| m.element), ms)
        };
        assert_eq!(at(&fx), (Some(Element::Ice), None));
        fx.tick(BLOW_STEP_S - 0.01, false);
        assert_eq!(at(&fx), (Some(Element::Ice), None));
        fx.tick(0.02, false);
        // It lands: the mark is used up and the reaction starts.
        assert_eq!(at(&fx).0, None);
        assert!(at(&fx).1.is_some_and(|ms| ms < 20), "{:?}", at(&fx));
        assert_eq!(fx.reaction_on(UnitId(1)), None);
        fx.tick(REACTION_S - 0.03, false);
        assert!(at(&fx).1.is_some());
        fx.tick(0.02, false);
        assert_eq!(at(&fx), (None, None));
        assert_eq!(fx.reactions, []);
    }

    #[test]
    fn the_first_blows_reaction_plays_at_once_and_stops_at_its_end() {
        let mut fx = Effects::default();
        let melt = melt();
        fx.reactions_landed(&[(0, Pos::new(2, 4), &melt)]);
        assert_eq!(fx.mark_until_hit(UnitId(4)), None);
        assert_eq!(fx.reaction_on(UnitId(4)).map(|r| r.ms), Some(0));
        fx.reactions[0].t = REACTION_S;
        fx.tick(0.0, false);
        assert_eq!(fx.reactions, []);
    }
}
