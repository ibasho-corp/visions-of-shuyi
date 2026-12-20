//! Enemy and Other phase playback (ticket 0502): the battle screen asks
//! [`trpg_core::next_command`] for each AI action, applies it, and shows it
//! as an [`AiAction`]: the camera pans to the unit, the cursor marks it for
//! a moment, it walks its path, then its combat plays
//! ([`Mode::Combat`]) as the player's do. The
//! battle already holds the result while the action is shown; until the
//! walk ends, the map shows the units as they were before it.
//!
//! Everything here is a pure function of the action and its clock
//! (ADR-0004 rule 3); the screen owns the camera and cursor and copies them
//! from it each frame.

use crate::prelude::*;
use shuyi_core::Lerp;
use shuyi_ui::HurryClock;
use trpg_core::{Pos, Unit, UnitId};

use super::mode::Mode;
use super::walk::{self, Gait, HELD_WALK_TILES_PER_S, WALK_TILES_PER_S};

// engine-friction: engine#3256, moves (game 1417 deletes it)
/// How long each part of an AI action takes. *Tunable.*
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pacing {
    /// The camera sliding over to the acting unit, in seconds (none if it
    /// is already in view).
    pub pan: f32,
    /// The cursor on the unit before it moves, in seconds.
    pub highlight: f32,
    /// Walking speed, in tiles per second.
    pub walk_tiles_per_s: f32,
    /// Walking speed while Confirm is held, in tiles per second.
    pub held_walk_tiles_per_s: f32,
    /// Speed-up while Confirm is held (the combat playback's is
    /// [`Timings::fast`](super::playback::Timings::fast)).
    pub fast: f32,
}

/// The game's pacing (ticket 0502: ~0.25 s pan, 0.2 s highlight; walks as
/// fast as the player's, which the screen sets from the map skin; ×4 while
/// Confirm is held).
pub const PACING: Pacing = Pacing {
    pan: 0.25,
    highlight: 0.2,
    walk_tiles_per_s: WALK_TILES_PER_S,
    held_walk_tiles_per_s: HELD_WALK_TILES_PER_S,
    fast: 4.0,
};

// engine-friction: engine#3256, moves (game 1417 deletes it)
impl Pacing {
    /// This pacing at the player's `speed` for the AI's phases (0805),
    /// walking at `walk` tiles per second (and its held speed): the pan
    /// and the mark take `speed` times less, and with Confirm held they
    /// play at this pacing's [`fast`](Self::fast) instead of `speed`, not
    /// on top of it (`docs/design/options.md`). The walk has its own
    /// speeds (`docs/design/look-and-feel.md`).
    #[must_use]
    pub fn at_speed(self, speed: f32, walk: (f32, f32)) -> Pacing {
        Pacing {
            pan: self.pan / speed,
            highlight: self.highlight / speed,
            fast: self.fast.max(speed) / speed,
            walk_tiles_per_s: walk.0,
            held_walk_tiles_per_s: walk.1,
        }
    }
}

/// One AI action being shown, before its combat (if any) plays.
#[derive(Debug, Clone, PartialEq)]
pub struct AiAction {
    /// The unit acting.
    unit: UnitId,
    /// The units before the action: what the map shows until the walk
    /// ends.
    before: Vec<Unit>,
    /// The camera's origin when the action starts, and once panned.
    pan: (Pos, Pos),
    /// The unit's move, its start tile first (just that tile if it stays).
    path: Vec<Pos>,
    /// Seconds played.
    t: f32,
    /// What follows: the combat's playback, or browsing.
    then: Mode,
    pacing: Pacing,
}

// engine-friction: engine#3256, moves (game 1417 deletes it)
impl AiAction {
    /// `unit`'s action, from the units `before` it: the camera pans from
    /// origin `from` to `to`, then `unit` walks `path` (its start first;
    /// empty means it stays where it is), then `then`.
    pub fn new(
        unit: UnitId,
        before: Vec<Unit>,
        (from, to): (Pos, Pos),
        path: Vec<Pos>,
        then: Mode,
        pacing: Pacing,
    ) -> Self {
        let path = if path.is_empty() {
            before
                .iter()
                .find(|u| u.id == unit)
                .map_or_default(|u| vec![u.pos])
        } else {
            path
        };
        Self {
            unit,
            before,
            pan: (from, to),
            path,
            t: 0.0,
            then,
            pacing,
        }
    }

    /// How long its parts take.
    pub fn pacing(&self) -> Pacing {
        self.pacing
    }

    /// The unit acting.
    pub fn unit(&self) -> UnitId {
        self.unit
    }

    /// Seconds played.
    pub fn time(&self) -> f32 {
        self.t
    }

    /// How long the pan lasts: as long whether or not the camera moves
    /// (1358), since how far it moves is the map skin's (its tiles' size,
    /// the zoom), and a skin never changes when anything is heard
    /// (ADR-0038).
    fn pan_len(&self) -> f32 {
        self.pacing.pan
    }

    /// Pans from origin `from` to `to` instead (the viewport changed size),
    /// in the same time as before, so the action plays out as it would
    /// have.
    pub fn repan(&mut self, (from, to): (Pos, Pos)) {
        self.pan = (from, to);
    }

    /// When the walk starts.
    pub fn walk_start(&self) -> f32 {
        self.pan_len() + self.pacing.highlight
    }

    /// How long the whole action takes.
    pub fn total(&self) -> f32 {
        let steps = self.path.len().saturating_sub(1);
        let steps = u16::try_from(steps).unwrap_or(u16::MAX);
        self.walk_start() + f32::from(steps) / self.pacing.walk_tiles_per_s
    }

    /// Whether it has played out.
    pub fn done(&self) -> bool {
        self.t >= self.total()
    }

    /// The time [`tick`](Self::tick) would advance the clock to.
    fn advanced(&self, dt: f32, confirm_held: bool) -> f32 {
        let mut pan = HurryClock::new()
            .with_delay(0.0)
            .with_factor(self.pacing.fast);
        let mut walk = HurryClock::new()
            .with_delay(0.0)
            .with_factor(self.pacing.held_walk_tiles_per_s / self.pacing.walk_tiles_per_s);
        pan.hold(confirm_held, dt);
        walk.hold(confirm_held, dt);
        // The pan and the highlight hurry until the walk starts; the walk
        // hurries whatever is left of the frame.
        let to_walk = (self.walk_start() - self.t).max(0.0);
        let panned = pan.passing(dt);
        let t = if panned <= to_walk {
            self.t + panned
        } else {
            self.t + to_walk + walk.passing(dt - dt * to_walk / panned)
        };
        t.min(self.total())
    }

    /// Advances the clock by `dt` seconds (`confirm_held`: Confirm is down
    /// this frame): while held, the pan and the highlight play
    /// [`Pacing::fast`] times faster and the unit walks at
    /// [`Pacing::held_walk_tiles_per_s`]. A bad `dt` counts as 0.
    pub fn tick(&mut self, dt: f32, confirm_held: bool) {
        self.t = self.advanced(dt, confirm_held);
    }

    /// How many path steps the unit has taken at time `t`.
    fn steps_at(&self, t: f32) -> usize {
        // Once played out, all of them, whatever rounding leaves of the
        // last tile.
        if t >= self.total() {
            return self.path.len().saturating_sub(1);
        }
        walk::steps(self.path.len(), self.walked_at(t))
    }

    /// How many tiles the unit has walked at time `t` (negative before
    /// the walk starts).
    fn walked_at(&self, t: f32) -> f32 {
        (t - self.walk_start()) * self.pacing.walk_tiles_per_s
    }

    /// How the unit looks between two tiles of its walk ([`walk::gait`]);
    /// `None` before it walks and once it has arrived.
    pub fn gait(&self) -> Option<Gait> {
        if !self.walking() || self.done() {
            return None;
        }
        let pace = self.pacing.walk_tiles_per_s;
        walk::gait(&self.path, self.walked_at(self.t), pace)
    }

    /// How many tiles the unit enters in the next [`tick`](Self::tick)
    /// with the same arguments (for its step sounds).
    pub fn tiles_entered(&self, dt: f32, confirm_held: bool) -> usize {
        self.entered(dt, confirm_held).len()
    }

    /// The tiles the unit enters in the next [`tick`](Self::tick) with the
    /// same arguments, in order (for its steps' sounds and touches, 1334).
    pub fn entered(&self, dt: f32, confirm_held: bool) -> &[Pos] {
        let (from, to) = (
            self.steps_at(self.t),
            self.steps_at(self.advanced(dt, confirm_held)),
        );
        self.path.get(from + 1..=to).unwrap_or_default()
    }

    /// Where the unit is drawn: along its path.
    pub fn walker_pos(&self) -> Pos {
        let at = self.path.get(self.steps_at(self.t)).copied();
        at.or_else(|| self.path.first().copied())
            .unwrap_or_default()
    }

    /// The tile the action starts on (the cursor marks it).
    pub fn start(&self) -> Pos {
        self.path.first().copied().unwrap_or_default()
    }

    /// Whether the unit is walking (the camera follows it).
    pub fn walking(&self) -> bool {
        self.t >= self.walk_start()
    }

    /// Whether the cursor marks the unit: after the pan (from the start
    /// when the camera stays), until it walks.
    pub fn shows_cursor(&self) -> bool {
        let panned = self.pan.0 == self.pan.1 || self.t >= self.pan_len();
        panned && !self.walking()
    }

    /// The camera's origin during the pan (it slides a tile at a time, in
    /// a straight line); where it ends up afterwards.
    pub fn camera(&self) -> Pos {
        let len = self.pan_len();
        if len <= 0.0 || self.t >= len {
            return self.pan.1;
        }
        // The part done, in 1/65536 (`ONE`, 65 536, as an `f32`).
        #[expect(clippy::cast_possible_truncation, reason = "0 to 65 536")]
        let k = (self.t / len * 65_536.0).round() as i32;
        let (from, to) = self.pan;
        let (x, y) = Lerp::mix((from.x, from.y), (to.x, to.y), k);
        Pos::new(x, y)
    }

    /// The units as drawn: as they were before the action, the acting unit
    /// on its way along the path.
    pub fn units(&self) -> Vec<Unit> {
        let pos = self.walker_pos();
        self.before
            .iter()
            .map(|u| {
                let mut u = u.clone();
                if u.id == self.unit {
                    u.pos = pos;
                }
                u
            })
            .collect()
    }

    /// What follows the action once shown.
    pub fn into_then(self) -> Mode {
        self.then
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::tests::ctx;
    use crate::screens::battle::testing::quick_units;

    fn unit(id: u32, pos: Pos) -> Unit {
        let (_, units) = quick_units(&ctx());
        let mut u = units[0].clone();
        u.id = UnitId(id);
        u.pos = pos;
        u
    }

    fn action(pan: (Pos, Pos), path: Vec<Pos>) -> AiAction {
        let before = vec![unit(4, Pos::new(1, 1)), unit(5, Pos::new(3, 3))];
        AiAction::new(UnitId(4), before, pan, path, Mode::default(), PACING)
    }

    fn line(n: i32) -> Vec<Pos> {
        (0..=n).map(|x| Pos::new(1 + x, 1)).collect()
    }

    #[test]
    fn pans_then_highlights_then_walks() {
        let still = Pos::new(1, 2);
        let mut a = action((still, Pos::new(5, 0)), line(3));
        let walk = 3.0 / PACING.walk_tiles_per_s;
        assert!((a.walk_start() - (PACING.pan + PACING.highlight)).abs() < 1e-6);
        assert!((a.total() - (a.walk_start() + walk)).abs() < 1e-6);
        // The pan: a tile at a time, in a straight line.
        assert_eq!(a.camera(), still);
        assert!(!a.shows_cursor());
        a.tick(PACING.pan / 2.0, false);
        assert_eq!(a.camera(), Pos::new(3, 1));
        assert!(!a.shows_cursor());
        // The highlight: the cursor on the unit, still on its tile.
        a.tick(PACING.pan / 2.0 + 0.01, false);
        assert_eq!(a.camera(), Pos::new(5, 0));
        assert!(a.shows_cursor());
        assert!(!a.walking());
        assert_eq!(a.walker_pos(), Pos::new(1, 1));
        // The walk.
        a.tick(PACING.highlight, false);
        assert!(a.walking());
        assert!(!a.shows_cursor());
        assert_eq!(a.tiles_entered(walk, false), 3);
        a.tick(1.5 / PACING.walk_tiles_per_s, false);
        assert_eq!(a.walker_pos(), Pos::new(2, 1));
        // One step taken, two to go.
        assert_eq!(a.tiles_entered(walk, false), 2);
        assert_eq!(a.units()[0].pos, Pos::new(2, 1));
        assert_eq!(a.units()[1].pos, Pos::new(3, 3), "others stay");
        assert!(!a.done());
        a.tick(10.0, false);
        assert!(a.done());
        assert_eq!(a.walker_pos(), Pos::new(4, 1));
        assert!((a.time() - a.total()).abs() < 1e-6);
        // The camera stays where the pan ended.
        assert_eq!(a.camera(), Pos::new(5, 0));
    }

    #[test]
    fn a_still_camera_takes_the_pan_s_time_and_no_walk_when_the_unit_stays() {
        let here = Pos::new(2, 2);
        let a = action((here, here), vec![]);
        // As long as a pan: how far the camera goes is the skin's (1358).
        assert!((a.total() - PACING.pan - PACING.highlight).abs() < 1e-6);
        assert_eq!(a.camera(), here);
        // The cursor marks the unit all that time.
        assert!(a.shows_cursor());
        assert_eq!(a.start(), Pos::new(1, 1));
        assert_eq!(a.walker_pos(), Pos::new(1, 1));
        assert_eq!(a.tiles_entered(1.0, false), 0);
    }

    #[test]
    fn holding_confirm_plays_four_times_as_fast() {
        let mut slow = action((Pos::new(0, 0), Pos::new(3, 0)), line(4));
        let mut fast = slow.clone();
        slow.tick(0.2, false);
        fast.tick(0.05, true);
        assert!((slow.time() - fast.time()).abs() < 1e-6);
        // Bad times count as nothing.
        fast.tick(f32::NAN, true);
        fast.tick(-1.0, false);
        assert!((slow.time() - fast.time()).abs() < 1e-6);
    }

    #[test]
    fn a_held_walk_goes_at_its_own_speed_however_fast_the_rest_plays() {
        // A sprite's pacing: 6 tiles a second, 12 held; the pan and the
        // highlight still four times as fast.
        let pacing = Pacing {
            walk_tiles_per_s: 6.0,
            held_walk_tiles_per_s: 12.0,
            ..PACING
        };
        let before = vec![unit(4, Pos::new(1, 1))];
        let pan = (Pos::new(0, 0), Pos::new(3, 0));
        let new = || {
            AiAction::new(
                UnitId(4),
                before.clone(),
                pan,
                line(6),
                Mode::default(),
                pacing,
            )
        };
        let start = new().walk_start();
        // Before the walk: ×4.
        let mut a = new();
        a.tick(0.05, true);
        assert!((a.time() - 0.2).abs() < 1e-6);
        // One frame over the walk's start: the rest of it at ×2.
        a.tick(start / 4.0, true);
        assert!(
            (a.time() - (start + 0.05 * 2.0)).abs() < 1e-5,
            "{}",
            a.time()
        );
        // In the walk: 12 tiles a second. Three tiles in a quarter second.
        let mut a = new();
        a.tick(start, false);
        assert_eq!(a.tiles_entered(0.25, true), 3);
        assert_eq!(a.tiles_entered(0.25, false), 1);
        a.tick(0.25, true);
        assert_eq!(a.walker_pos(), Pos::new(4, 1));
        assert!((a.time() - (start + 0.5)).abs() < 1e-5);
        // Never past the end.
        a.tick(9.0, true);
        assert!(a.done() && (a.time() - a.total()).abs() < 1e-6);
    }

    #[test]
    fn a_new_pan_takes_as_long_as_the_old_one() {
        let mut a = action((Pos::new(0, 0), Pos::new(4, 0)), line(2));
        let (start, total) = (a.walk_start(), a.total());
        a.tick(PACING.pan / 2.0, false);
        assert_eq!(a.camera(), Pos::new(2, 0));
        // Halfway through: from (0, 6) to (0, 2).
        a.repan((Pos::new(0, 6), Pos::new(0, 2)));
        assert_eq!(a.camera(), Pos::new(0, 4));
        assert!((a.walk_start() - start).abs() < 1e-6);
        assert!((a.total() - total).abs() < 1e-6);
        // A pan to where it is already: the camera stays, the time too.
        a.repan((Pos::new(1, 1), Pos::new(1, 1)));
        assert_eq!(a.camera(), Pos::new(1, 1));
        assert!((a.walk_start() - start).abs() < 1e-6);
        a.tick(10.0, false);
        assert_eq!(a.camera(), Pos::new(1, 1));
    }

    #[test]
    fn ends_in_what_follows() {
        let a = action((Pos::new(0, 0), Pos::new(0, 0)), line(1));
        assert_eq!(a.unit(), UnitId(4));
        assert_eq!(a.into_then(), Mode::default());
    }
}
