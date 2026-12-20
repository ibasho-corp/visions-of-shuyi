//! The battle map's creatures (ticket 1547; `look-and-feel.md`, *Moving
//! tiles and effects* and *Creatures on the map*): the critters a battle
//! file names ([`BattleCritters`]), started on open plain from the
//! battle's seed, idling and wandering about their tile; one next to a
//! tile a unit steps onto startles, runs two or three tiles over open
//! plain away from it and settles again. The battle screen keeps them
//! ([`Herd`], in its [`Effects`](super::effects::Effects)) and its view
//! lists them ([`CritterView`]) for the map skins to paint. Decoration:
//! the rules, the bots and play records never see them (ADR-0038).
//!
//! Where a critter is, is its feet, in the map's art pixels (16 to a
//! tile, the pack's frame).

use crate::prelude::*;

use alloc::collections::{BTreeMap, VecDeque};

use trpg_content::effect::critters::{Act, BattleCritters, Critter, FEET_ROW, Facing};
use trpg_content::motion::Drawn;
use trpg_content::terrain::TerrainDisplayTable;
use trpg_core::{Grid, Pos, TerrainId};

use super::BattleScreen;
use crate::map_view::scene::CritterView;
use crate::screen::{Ctx, IdleMotion};

/// A tile's side in the art's pixels.
const TILE: f32 = 16.0;

/// How far a critter strays from its tile's middle as it wanders, across
/// and up, in the art's pixels (*Claude's starting rule*): its feet stay
/// on its tile.
const STRAY: (f32, f32) = (4.0, 4.0);

/// The ground the critters keep to: which tiles are open plain, and which
/// of those lie beside water.
#[derive(Debug, Clone, Default)]
pub struct Ground {
    /// Open plain, by tile.
    plain: Vec<Pos>,
    /// Plain beside water (orthogonally), by tile.
    by_water: Vec<Pos>,
}

impl Ground {
    /// The plain of `tiles`, whose terrains `terrains` names.
    pub fn of(tiles: &Grid<TerrainId>, terrains: &TerrainDisplayTable) -> Self {
        let id = |pos| {
            let terrain = tiles.get(pos).and_then(|&t| terrains.get(t));
            terrain.map_or("", |t| t.id.as_str())
        };
        let (w, h) = (i32::from(tiles.width()), i32::from(tiles.height()));
        let all = (0..h).flat_map(|y| (0..w).map(move |x| Pos::new(x, y)));
        let plain: Vec<Pos> = all.filter(|&p| id(p) == "plain").collect();
        let wet = |p: Pos| matches!(id(p), "water" | "sea");
        let by_water = plain.iter().copied();
        let by_water = by_water.filter(|&p| neighbours(p).into_iter().any(wet));
        Self {
            by_water: by_water.collect(),
            plain,
        }
    }

    fn is_plain(&self, pos: Pos) -> bool {
        self.plain.contains(&pos)
    }
}

/// The four tiles beside `pos`.
fn neighbours(pos: Pos) -> [Pos; 4] {
    let (x, y) = (pos.x, pos.y);
    [
        Pos::new(x, y - 1),
        Pos::new(x + 1, y),
        Pos::new(x, y + 1),
        Pos::new(x - 1, y),
    ]
}

/// Whether `a` and `b` are the same tile or next to each other, across a
/// corner too.
fn next_to(a: Pos, b: Pos) -> bool {
    (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1
}

/// `SplitMix64`: a critter's own run of numbers, from the battle's seed.
#[derive(Debug, Clone)]
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `n` (0 for none).
    fn below(&mut self, n: usize) -> usize {
        let n = u64::try_from(n.max(1)).unwrap_or(1);
        usize::try_from(self.next() % n).unwrap_or(0)
    }

    /// A number from `0.0` up to `1.0`.
    #[allow(clippy::cast_precision_loss)] // 24 bits of it
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1_u64 << 24) as f32
    }
}

/// What a critter is doing.
#[derive(Debug, Clone, PartialEq)]
enum Doing {
    /// Standing, for so many seconds.
    Idle(f32),
    /// Walking about its tile to a spot.
    Walk((f32, f32)),
    /// Startled, then running through these spots.
    Startled(VecDeque<(f32, f32)>),
    /// Running through these spots.
    Run(VecDeque<(f32, f32)>),
}

/// One critter on the map.
#[derive(Debug, Clone)]
pub struct Wild {
    /// Its id in the critters' table.
    pub kind: String,
    /// Its feet, in the map's art pixels.
    pub at: (f32, f32),
    /// Which way it faces.
    pub facing: Facing,
    doing: Doing,
    /// Seconds it has been doing it.
    t: f32,
    rng: Rng,
}

impl Wild {
    /// The tile its feet are on.
    #[allow(clippy::cast_possible_truncation)] // a map's pixels
    pub fn tile(&self) -> Pos {
        let (x, y) = self.at;
        Pos::new((x / TILE).floor() as i32, (y / TILE).floor() as i32)
    }

    /// What it is doing, as the pack's rows say it.
    pub fn act(&self) -> Act {
        match self.doing {
            Doing::Idle(_) => Act::Idle,
            Doing::Walk(_) => Act::Walk,
            Doing::Startled(_) => Act::Startle,
            Doing::Run(_) => Act::Run,
        }
    }

    /// Ms it has been doing it.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few seconds
    pub fn ms(&self) -> u64 {
        (self.t.max(0.0) * 1000.0) as u64
    }

    /// Whether it is startled or running.
    pub fn fleeing(&self) -> bool {
        matches!(self.doing, Doing::Startled(_) | Doing::Run(_))
    }

    /// How long it stands next, from `critter`'s idle times.
    fn idle_for(&mut self, critter: &Critter) -> f32 {
        let (min, max) = critter.idle_ms;
        #[allow(clippy::cast_precision_loss)] // a few seconds
        let (min, max) = (min as f32 / 1000.0, max as f32 / 1000.0);
        min + (max - min) * self.rng.unit()
    }

    /// Starts `doing`.
    fn start(&mut self, doing: Doing) {
        self.doing = doing;
        self.t = 0.0;
    }

    /// Faces the way from its feet to `to`.
    fn face(&mut self, to: (f32, f32)) {
        let (dx, dy) = (to.0 - self.at.0, to.1 - self.at.1);
        if dx == 0.0 && dy == 0.0 {
            return;
        }
        // Across wins a tie: the side is the pack's main view.
        self.facing = match (
            dx.abs() >= dy.abs(),
            dx.is_sign_positive(),
            dy.is_sign_positive(),
        ) {
            (true, true, _) => Facing::Right,
            (true, false, _) => Facing::Left,
            (false, _, true) => Facing::Front,
            (false, _, false) => Facing::Back,
        };
    }

    /// Moves its feet toward `to` by `step` pixels, facing that way:
    /// whether it is there.
    fn toward(&mut self, to: (f32, f32), step: f32) -> bool {
        self.face(to);
        let (dx, dy) = (to.0 - self.at.0, to.1 - self.at.1);
        let left = dx.hypot(dy);
        if left <= step {
            self.at = to;
            return true;
        }
        self.at = (self.at.0 + dx / left * step, self.at.1 + dy / left * step);
        false
    }

    /// Ages it by `dt` seconds, `critter` saying how it moves.
    fn tick(&mut self, dt: f32, critter: &Critter) {
        self.t += dt;
        #[allow(clippy::cast_precision_loss)] // pixels a second
        let (walk, run) = (critter.speed as f32 * dt, critter.run_speed as f32 * dt);
        #[allow(clippy::cast_precision_loss)] // under a second
        let startled = critter.length_ms(Act::Startle) as f32 / 1000.0;
        let doing = core::mem::replace(&mut self.doing, Doing::Idle(0.0));
        let (doing, done) = match doing {
            Doing::Idle(for_s) if self.t >= for_s => {
                (Doing::Walk(spot(self.tile(), &mut self.rng)), true)
            }
            Doing::Walk(to) if self.toward(to, walk) => (Doing::Idle(self.idle_for(critter)), true),
            Doing::Startled(path) if self.t >= startled => (Doing::Run(path), true),
            Doing::Run(mut path) => {
                let mut step = run;
                while let Some(&next) = path.front() {
                    let (dx, dy) = (next.0 - self.at.0, next.1 - self.at.1);
                    if !self.toward(next, step) {
                        break;
                    }
                    step -= dx.hypot(dy);
                    path.pop_front();
                }
                if path.is_empty() {
                    (Doing::Idle(self.idle_for(critter)), true)
                } else {
                    (Doing::Run(path), false)
                }
            }
            other => (other, false),
        };
        self.doing = doing;
        if done {
            self.t = 0.0;
        }
    }
}

/// The feet's spot on `tile` with no stray: its middle, on the feet's row.
#[allow(clippy::cast_precision_loss)] // a map's pixels
fn middle(tile: Pos) -> (f32, f32) {
    let x = tile.x as f32 * TILE + TILE / 2.0;
    let y = tile.y as f32 * TILE + FEET_ROW as f32;
    (x, y)
}

/// A spot to wander to on `tile`, within [`STRAY`] of its middle.
fn spot(tile: Pos, rng: &mut Rng) -> (f32, f32) {
    let (x, y) = middle(tile);
    let across = rng.unit() * 2.0 * STRAY.0;
    (x - STRAY.0 + across, y - rng.unit() * STRAY.1)
}

/// The critters on one battle's map.
#[derive(Debug, Clone, Default)]
pub struct Herd {
    /// Whether they have been placed (at the battle's first frame).
    placed: bool,
    /// The ground they keep to.
    ground: Ground,
    /// The critters.
    pub wild: Vec<Wild>,
}

impl Herd {
    /// Places `named`'s critters of `kinds` on `ground`, from its seed:
    /// each on open plain (beside water, for one that keeps to it), not
    /// on or next to one of `units`' tiles, one to a tile. Fewer when the
    /// plain runs out.
    pub fn place(
        kinds: &BTreeMap<String, Critter>,
        named: &BattleCritters,
        ground: Ground,
        units: &[Pos],
    ) -> Self {
        let mut rng = Rng(named.seed);
        let mut taken: Vec<Pos> = Vec::new();
        let mut wild = Vec::new();
        for (id, &count) in &named.count {
            let Some(critter) = kinds.get(id) else {
                continue;
            };
            let tiles = if critter.by_water {
                &ground.by_water
            } else {
                &ground.plain
            };
            for _ in 0..count {
                let free = |p: &&Pos| !taken.contains(p) && !units.iter().any(|&u| next_to(u, **p));
                let free: Vec<Pos> = tiles.iter().filter(free).copied().collect();
                let Some(&tile) = free.get(rng.below(free.len())) else {
                    break;
                };
                taken.push(tile);
                let mut one = Wild {
                    kind: id.clone(),
                    at: middle(tile),
                    facing: Facing::Right,
                    doing: Doing::Idle(0.0),
                    t: 0.0,
                    rng: Rng(rng.next()),
                };
                one.at = spot(tile, &mut one.rng);
                let idle = one.idle_for(critter);
                one.start(Doing::Idle(idle));
                wild.push(one);
            }
        }
        Self {
            placed: true,
            ground,
            wild,
        }
    }

    /// Ages them all by `dt` seconds.
    pub fn tick(&mut self, dt: f32, kinds: &BTreeMap<String, Critter>) {
        for one in &mut self.wild {
            if let Some(critter) = kinds.get(&one.kind) {
                one.tick(dt, critter);
            }
        }
    }

    /// A unit steps onto `tile` while `units` stand where they do: each
    /// critter on or next to it that isn't fleeing already startles, then
    /// runs from it over open plain ([`flight`]).
    pub fn startle(&mut self, kinds: &BTreeMap<String, Critter>, tile: Pos, units: &[Pos]) {
        let (ground, wild) = (&self.ground, &mut self.wild);
        let near = wild
            .iter_mut()
            .filter(|w| !w.fleeing() && next_to(w.tile(), tile));
        for one in near {
            let flees = kinds.get(&one.kind).map_or(2, |c| c.flees);
            let pick = one.rng.next();
            let path = flight(ground, (one.tile(), tile), units, (flees, pick));
            let path: VecDeque<_> = path.into_iter().map(middle).collect();
            one.face(middle(tile));
            // It looks at the unit, startled, then turns and runs.
            one.facing = match one.facing {
                Facing::Right => Facing::Left,
                Facing::Left => Facing::Right,
                Facing::Front => Facing::Back,
                Facing::Back => Facing::Front,
            };
            one.start(Doing::Startled(path));
        }
    }
}

/// Where a critter on `from` runs from a unit stepping onto `unit`: the
/// tiles it runs through, over open plain of `ground` with none of
/// `units` on it, to a tile `flees` steps away (fewer if it can't go so
/// far), the one farthest from the unit (`pick` choosing between those
/// as far). None when it can't move.
pub fn flight(
    ground: &Ground,
    (from, unit): (Pos, Pos),
    units: &[Pos],
    (flees, pick): (u32, u64),
) -> Vec<Pos> {
    let open = |p: Pos| ground.is_plain(p) && p != unit && !units.contains(&p);
    // Breadth first from `from`, each tile with the one it was reached
    // from, up to `flees` steps.
    let mut reached: Vec<(Pos, usize, u32)> = vec![(from, 0, 0)];
    let mut queue = VecDeque::from([0]);
    while let Some(i) = queue.pop_front() {
        let (at, _, steps) = reached[i];
        if steps >= flees {
            continue;
        }
        for next in neighbours(at) {
            if open(next) && !reached.iter().any(|r| r.0 == next) {
                queue.push_back(reached.len());
                reached.push((next, i, steps + 1));
            }
        }
    }
    let far = |p: Pos| (p.x - unit.x).pow(2) + (p.y - unit.y).pow(2);
    let deepest = reached.iter().map(|r| r.2).max().unwrap_or(0);
    if deepest == 0 {
        return Vec::new();
    }
    let last = reached.iter().enumerate().filter(|(_, r)| r.2 == deepest);
    let best = last.clone().map(|(_, r)| far(r.0)).max().unwrap_or(0);
    let ends: Vec<usize> = last
        .filter(|(_, r)| far(r.0) == best)
        .map(|(k, _)| k)
        .collect();
    let n = u64::try_from(ends.len().max(1)).unwrap_or(1);
    let mut k = ends[usize::try_from(pick % n).unwrap_or(0)];
    let mut path = Vec::new();
    while k != 0 {
        path.push(reached[k].0);
        k = reached[k].1;
    }
    path.reverse();
    path
}

impl BattleScreen {
    /// The tiles the units stand on and are drawn on now (a walking unit's
    /// as the walk shows it).
    fn unit_tiles(&self) -> Vec<Pos> {
        let units = self.state.units().iter();
        let drawn = units.flat_map(|u| [Some(u.pos), self.mode.drawn_pos(u.id)]);
        drawn.flatten().collect()
    }

    /// Ages the critters by `dt` seconds, placing them first at the
    /// battle's first frame, and startles those next to each of `entered`,
    /// the tiles a unit steps onto this frame.
    pub(super) fn tick_critters(&mut self, ctx: &Ctx, dt: f32, entered: &[Pos]) {
        let critters = &ctx.game.content.effects.critters;
        let herd = &self.effects.critters;
        if !herd.placed {
            let named = self
                .battle_id
                .as_deref()
                .and_then(|b| critters.battles.get(b));
            let ground = Ground::of(&self.state.map().tiles, &ctx.game.content.terrain.display);
            let units: Vec<Pos> = self.state.units().iter().map(|u| u.pos).collect();
            let none = BattleCritters::default();
            let named = named.unwrap_or(&none);
            self.effects.critters = Herd::place(&critters.kinds, named, ground, &units);
        }
        let units = self.unit_tiles();
        for &tile in entered {
            self.effects.critters.startle(&critters.kinds, tile, &units);
        }
        self.effects.critters.tick(dt, &critters.kinds);
    }

    /// The critters on the map now, as the skins paint them: none with
    /// idle motion off or at a tier below the one each moves at, none on
    /// the cursor's tile or a unit's, and none a dark floor hides.
    pub(super) fn critters(&self, ctx: &Ctx) -> Vec<CritterView> {
        if ctx.idle_motion == IdleMotion::Off {
            return Vec::new();
        }
        let kinds = &ctx.game.content.effects.critters.kinds;
        let tier = ctx.platform.graphics;
        let units = self.unit_tiles();
        let sight = self.state.is_dark().then(|| self.sight());
        let shown = |w: &&Wild| {
            let tile = w.tile();
            let seen = sight.as_ref().is_none_or(|s| s.contains(tile));
            seen && tile != self.cursor.pos && !units.contains(&tile)
        };
        let wild = self.effects.critters.wild.iter().filter(shown);
        let view = wild.filter_map(|w| {
            let critter = kinds.get(&w.kind)?;
            (critter.motion.drawn(tier) == Drawn::Moving).then(|| view_of(w, critter))
        });
        view.collect()
    }
}

/// How `wild`, a `critter`, shows now.
#[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // a tile's pixels
fn view_of(wild: &Wild, critter: &Critter) -> CritterView {
    let tile = wild.tile();
    let corner = middle(tile);
    let feet = (
        (wild.at.0 - (corner.0 - TILE / 2.0)).round() as i32,
        (wild.at.1 - (corner.1 - FEET_ROW as f32)).round() as i32,
    );
    let act = wild.act();
    CritterView {
        kind: wild.kind.clone(),
        pos: tile,
        feet,
        act,
        facing: wild.facing,
        frame: critter.frame_at(act, wild.ms()),
        flies: critter.flies,
    }
}

#[cfg(test)]
mod tests;
