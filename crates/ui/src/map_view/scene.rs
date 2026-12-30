//! What is on the visible battle map, as plain data (ADR-0038): the
//! tactics kit's scene (`shuyi_ui::grid::scene`, ticket 1115) of this
//! game's units ([`UnitView`]), with its ranges ([`range`], the exit area
//! of an escape map among them) and its
//! terrains' names ([`TerrainLooks`]). No colours, glyphs, cells or pixels:
//! a [`MapSkin`](super::MapSkin) turns a scene into those.

use crate::prelude::*;
use core::fmt::Write as _;

use shuyi_ui::grid::scene::MapUnit;
use shuyi_ui::grid::skin::{TerrainGlyphs, Terrains};
use trpg_content::effect::bursts::Spot;
use trpg_content::effect::critters::{Act, Facing as CritterFacing};
use trpg_content::terrain::TerrainDisplayTable;
use trpg_core::skill::TimedMods;
use trpg_core::{CharacterId, ClassId, Defeat, Faction, Pos, StatValue, TerrainId, Unit, UnitId};

pub use shuyi_ui::grid::scene::{
    CursorStyle, CursorView, RangeLayer, RangeName, ThreatView, TileView,
};
pub use shuyi_ui::grid::walk::{Facing, STANDING_FRAME};

/// The visible part of a battle map: the kit's scene of this game's units.
pub type MapScene = shuyi_ui::grid::MapScene<UnitView>;

/// The ranges shown on the battle map: the kit's range names, each its
/// colour's, so a skin tints it with that colour, and the scene's text
/// marks it with its first letter (`d`, `m`, `a`, `h`, `e`, `s`).
pub mod range {
    use shuyi_ui::grid::scene::RangeName;

    use crate::color::UiColor;

    /// Tiles the enemy could attack this turn (the danger zone).
    pub const DANGER: RangeName = RangeName(UiColor::DangerZone.name());
    /// Tiles a unit can move to.
    pub const MOVE: RangeName = RangeName(UiColor::MoveRange.name());
    /// Tiles a unit can attack, or the targets of an attack or a skill.
    pub const ATTACK: RangeName = RangeName(UiColor::AttackRange.name());
    /// The targets of a heal.
    pub const HEAL: RangeName = RangeName(UiColor::HealRange.name());
    /// The exit area of an escape map (0319): always shown.
    pub const EXIT: RangeName = RangeName(UiColor::ExitArea.name());
    /// The tile a Seize objective is won on (0488): always shown, under
    /// whoever stands on it.
    pub const SEIZE: RangeName = RangeName(UiColor::SeizePoint.name());
    /// Where the lit powder kegs would blow up (1443): always shown while
    /// a fuse burns, in the fire's colour (the palette has no room for a
    /// colour of its own: the debug sampler's 65, `debug.rs`).
    pub const BLAST: RangeName = RangeName("fire");

    /// Every range.
    pub const ALL: [RangeName; 7] = [DANGER, MOVE, ATTACK, HEAL, EXIT, SEIZE, BLAST];
}

/// The powder kegs on the battle map (ticket 1443), as the scene's props
/// ([`MapScene::look`]): the picture look draws them from its tileset by
/// these names, the glyph looks paint them themselves.
pub mod keg {
    use crate::prelude::*;

    use trpg_core::BattleState;

    use super::MapScene;

    /// A keg whose fuse isn't lit.
    pub const UNLIT: &str = "keg";
    /// A keg whose fuse burns.
    pub const LIT: &str = "keg_lit";

    /// Places `state`'s kegs on `scene`'s props, by their tiles.
    pub fn lay(scene: &mut MapScene, state: &BattleState) {
        for keg in state.kegs() {
            let name = if keg.fuse.is_some() { LIT } else { UNLIT };
            scene
                .look
                .props
                .insert((keg.pos.x, keg.pos.y), name.to_owned());
        }
    }

    /// Whether `scene` has a keg on `pos` (in map coordinates), and
    /// whether it is lit.
    pub fn at(scene: &MapScene, pos: (i32, i32)) -> Option<bool> {
        match scene.look.props.get(&pos)?.as_str() {
            UNLIT => Some(false),
            LIT => Some(true),
            _ => None,
        }
    }
}

/// What a dark floor lays on the battle map (ticket 1278, `delves.md`,
/// *The dark*): the tiles the player doesn't see, and the hints of the
/// enemies hidden there, as layers of the scene beside the [`range`]s.
/// Not ranges: this game's skins paint them ([`MapSkin`](super::MapSkin)
/// takes them off the scene before the kit's skin paints the rest). The
/// scene's text marks them `u` (unlit), `w` (watching eyes) and `r` (red
/// glow).
pub mod dark {
    use crate::prelude::*;

    use shuyi_ui::grid::scene::{MapScene, RangeLayer, RangeName};

    /// The tiles the player doesn't see.
    pub const UNLIT: RangeName = RangeName("unlit");
    /// Where a pair of eyes blinks.
    pub const EYES: RangeName = RangeName("watching_eyes");
    /// The red glow on the light's edge, faint, plain and strong.
    pub const GLOW: [RangeName; 3] = [
        RangeName("red_glow_faint"),
        RangeName("red_glow"),
        RangeName("red_glow_strong"),
    ];

    /// Whether `kind` is one of a dark floor's layers.
    pub fn is_dark(kind: RangeName) -> bool {
        kind == UNLIT || kind == EYES || GLOW.contains(&kind)
    }

    /// The tiles of `scene`'s layers of `kind`.
    pub fn tiles<U>(scene: &MapScene<U>, kind: RangeName) -> impl Iterator<Item = trpg_core::Pos> {
        scene
            .ranges
            .iter()
            .filter(move |l| l.kind == kind)
            .flat_map(|l| l.tiles.iter().copied())
    }

    /// `scene`'s dark-floor layers, taken off it.
    pub fn take<U>(scene: &mut MapScene<U>) -> Vec<RangeLayer> {
        let (dark, rest) = core::mem::take(&mut scene.ranges)
            .into_iter()
            .partition(|l| is_dark(l.kind));
        scene.ranges = rest;
        dark
    }
}

/// This game's terrains, as the kit's skins and the scene's text look them
/// up: their string ids, glyphs and colour names.
#[derive(Debug, Clone, Copy)]
pub struct TerrainLooks<'a>(pub &'a TerrainDisplayTable);

impl Terrains for TerrainLooks<'_> {
    fn name(&self, id: TerrainId) -> Option<&str> {
        self.0.get(id).map(|t| t.id.as_str())
    }

    fn glyphs(&self, id: TerrainId) -> Option<TerrainGlyphs<'_>> {
        self.0
            .get(id)
            .map(|t| TerrainGlyphs::new(t.glyphs, &t.fg, &t.bg))
    }
}

/// The kinds of timed effect a unit is under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct UnitEffects {
    /// One that helps it: a stance, a buff.
    pub bonus: bool,
    /// One that hinders it: a debuff.
    pub penalty: bool,
}

/// Whether a unit shown on the map is in the fight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fight {
    /// In it, as every unit is until it falls.
    #[default]
    In,
    /// Down (0319): a unit that can't be killed, beaten, on its tile.
    Down,
}

/// How a unit shown on the map stands (1455): a type rather than a fifth
/// bool on [`UnitView`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Seat {
    /// As its class has it: a rider on her horse, anyone else on foot.
    #[default]
    AsItsClass,
    /// A rider off her horse (0334).
    OnFoot,
}

/// A unit as shown on the map.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitView {
    /// Which unit.
    pub id: UnitId,
    /// The tile it is shown on (along its path while it walks).
    pub pos: Pos,
    /// Its side.
    pub faction: Faction,
    /// Its two-letter map label.
    pub label: String,
    /// Its class.
    pub class: ClassId,
    /// The named character, or `None` for a generic unit.
    pub character: Option<CharacterId>,
    /// Whether it is a rider off her horse (0334; with the change
    /// remembered while its action menu is open, 1455). The sprite skin
    /// paints its class's picture on foot; the glyph look and the combat
    /// picture show nothing yet (0089).
    pub seat: Seat,
    /// Whether it has acted this phase.
    pub acted: bool,
    /// Whether it is in the fight or down (0319): a unit that can't be
    /// killed, at 0 HP on its tile, out of the fight. Skins draw one down
    /// grayed out.
    pub fight: Fight,
    /// Current and max HP.
    pub hp: (StatValue, StatValue),
    /// The kinds of timed effect (0412) it is under.
    pub effects: UnitEffects,
    /// How far it has fallen (0404): `0` = standing … `1` = gone.
    pub fade: f32,
    /// Whether it is picked out right now: a battle note on screen is
    /// about it (0411). It blinks, so this goes on and off.
    pub highlight: bool,
    /// Which way it is turned: the way it walks, else towards the camera.
    pub facing: Facing,
    /// Its walking frame: `0` one foot forward, `1` standing
    /// ([`STANDING_FRAME`]), `2` the other foot forward. It changes as the
    /// unit steps on the spot (one that can still act) or walks.
    pub frame: u8,
    /// How far it is from [`pos`](Self::pos) towards the next tile of its
    /// walk, in tiles across and down, each in `-1.0..=1.0`; `(0, 0)` when
    /// it isn't walking.
    pub offset: (f32, f32),
    /// How strongly it flashes from a blow that just landed on it (a
    /// cinematic's strike, 0827): `1` as it lands, fading to `0`.
    pub flash: f32,
    /// Whether it is shown as one of a battle's sides: its outline (the
    /// glyph skin's label) in its side's colour, its HP bar and effect
    /// marks. Not someone standing on a conversation's place, who isn't
    /// fighting (0734): they have none of these (0738).
    pub sided: bool,
}

// engine-friction: 1316 (the kit's MapScene has no slot for a look of the game's own over the whole map, so the battle's view carries the touches beside its scene)
/// A small touch on the battle map (1334; `look-and-feel.md`, *Particles
/// and small touches*): a sheet of the bursts' table playing on a tile,
/// at the scene's time. The battle's view carries them beside its scene,
/// as it carries the drifting effect ([`Drift`](super::sprite::drift::Drift)).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TouchView {
    /// What it marks.
    pub kind: TouchKind,
    /// Its sheet's id in the bursts' table.
    pub sheet: String,
    /// The tile it plays on.
    pub pos: Pos,
    /// Where on the tile: its feet or its middle.
    pub at: Spot,
    /// How long ago it started, in ms.
    pub ms: u64,
    /// The one frame of its sheet's first row it holds, if it holds one
    /// (the map's hit star); else the frame its time reaches.
    pub frame: Option<u32>,
}

/// What a [`TouchView`] marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchKind {
    /// A unit's step onto its tile.
    Step,
    /// A heal, as its number shows.
    Heal,
    /// A level up, as the EXP bar fills past 100.
    LevelUp,
    /// A blow that landed, with combat animations off.
    Hit,
}

// engine-friction: 1316 (the kit's MapScene has no slot for a look of the game's own over the whole map, so the battle's view carries the critters beside its scene)
/// A critter on the battle map (1547; `look-and-feel.md`, *Creatures on
/// the map*): a frame of its sheet, at the scene's time. The battle's view
/// carries them beside its scene, as it carries the touches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CritterView {
    /// Its id in the critters' table.
    pub kind: String,
    /// The tile its feet are on.
    pub pos: Pos,
    /// Its feet on that tile, in the art's pixels from its top-left corner.
    pub feet: (i32, i32),
    /// What it is doing: the pack's row.
    pub act: Act,
    /// Which way it faces.
    pub facing: CritterFacing,
    /// The frame of its act shown now.
    pub frame: u32,
    /// Whether it flies: painted over the units.
    pub flies: bool,
}

impl UnitView {
    /// Whether it is a rider off her horse ([`Seat::OnFoot`]).
    pub fn is_on_foot(&self) -> bool {
        self.seat == Seat::OnFoot
    }

    /// Whether it is down ([`Fight::Down`]).
    pub fn is_down(&self) -> bool {
        self.fight == Fight::Down
    }

    /// `unit` standing on its own tile.
    pub fn of(unit: &Unit) -> Self {
        Self {
            id: unit.id,
            pos: unit.pos,
            faction: unit.faction,
            label: unit.map_label.clone(),
            class: unit.class.clone(),
            character: unit.character.clone(),
            seat: if unit.mount.on_foot {
                Seat::OnFoot
            } else {
                Seat::AsItsClass
            },
            acted: unit.acted,
            fight: if unit.hp <= 0 && unit.defeat == Defeat::GoesDown {
                Fight::Down
            } else {
                Fight::In
            },
            hp: (unit.hp, unit.stats.hp),
            effects: UnitEffects {
                bonus: unit.effects.iter().any(|e| !hinders(&e.mods)),
                penalty: unit.effects.iter().any(|e| hinders(&e.mods)),
            },
            fade: 0.0,
            highlight: false,
            facing: Facing::Down,
            frame: STANDING_FRAME,
            offset: (0.0, 0.0),
            flash: 0.0,
            sided: true,
        }
    }

    /// The same unit standing on a conversation's place, on no side
    /// ([`sided`](Self::sided), 0738): not acted, not under an effect.
    #[must_use]
    pub fn on_no_side(self) -> Self {
        Self {
            sided: false,
            acted: false,
            effects: UnitEffects::default(),
            ..self
        }
    }

    /// Whether it is between two tiles of a walk.
    pub fn between_tiles(&self) -> bool {
        self.offset != (0.0, 0.0)
    }

    /// Whether it is under any timed effect.
    pub const fn has_effect(&self) -> bool {
        self.effects.bonus || self.effects.penalty
    }

    /// This unit shown on `pos` instead.
    #[must_use]
    pub fn at(self, pos: Pos) -> Self {
        Self { pos, ..self }
    }

    /// This unit `fade` of the way through falling.
    #[must_use]
    pub fn fading(self, fade: f32) -> Self {
        Self { fade, ..self }
    }

    /// This unit picked out, or not.
    #[must_use]
    pub fn highlighted(self, highlight: bool) -> Self {
        Self { highlight, ..self }
    }
}

impl MapUnit for UnitView {
    type Id = UnitId;

    fn id(&self) -> UnitId {
        self.id
    }

    fn pos(&self) -> Pos {
        self.pos
    }

    fn text(&self) -> String {
        unit_text(self)
    }
}

/// Whether a timed effect of `mods` hinders the unit it is on (a debuff:
/// Pinning Shot's Mov −3) rather than helps it (a stance: Sidestep's avoid
/// +20): whether it lowers any number. One that both raises and lowers
/// counts as hindering.
pub fn hinders(mods: &TimedMods) -> bool {
    let c = &mods.combat;
    let combat = [c.hit, c.crit, c.might, c.avoid, c.attack_speed, c.pierce];
    mods.stats.iter().any(|&(_, amount)| amount < 0)
        || combat.iter().any(|&n| n < 0)
        || c.single_strike
}

/// A unit's line in [`MapScene::to_text`](shuyi_ui::grid::MapScene::to_text):
/// `#4 Br enemy brigand (7,3) hp 20/30 acted bonus penalty fade=0.25`
/// (`down` after `acted` for a unit that is down).
/// A unit of a named character has it in brackets after its class,
/// `bonus` or `penalty` (or both) if it is under a timed effect, and
/// `highlight` if it is picked out. A unit on its walk also has the way it
/// faces (`facing=right`; none when it faces the camera), how far it is
/// towards the next tile (`offset=(0.50,0.00)`) and its walking frame
/// (`frame=0`). The frame of a unit stepping on the spot isn't shown: it
/// goes by the clock alone.
// check-text: not player text (the scene as text, for tests)
fn unit_text(u: &UnitView) -> String {
    let faction = match u.faction {
        Faction::Player => "player",
        Faction::Enemy => "enemy",
        Faction::Ally => "ally",
        Faction::Neutral => "neutral",
        Faction::Beast => "beast",
    };
    let mut text = format!("#{} {} {faction} {}", u.id.0, u.label, u.class.0);
    if let Some(c) = &u.character {
        let _ = write!(text, " [{}]", c.0);
    }
    let _ = write!(text, " ({},{}) hp {}/{}", u.pos.x, u.pos.y, u.hp.0, u.hp.1);
    if u.acted {
        text.push_str(" acted");
    }
    if u.is_down() {
        text.push_str(" down");
    }
    if u.effects.bonus {
        text.push_str(" bonus");
    }
    if u.effects.penalty {
        text.push_str(" penalty");
    }
    if u.fade > 0.0 {
        let _ = write!(text, " fade={:.2}", u.fade);
    }
    if u.highlight {
        text.push_str(" highlight");
    }
    let walking = u.facing != Facing::Down || u.between_tiles();
    if u.facing != Facing::Down {
        let _ = write!(text, " facing={}", u.facing.name());
    }
    if u.between_tiles() {
        let _ = write!(text, " offset=({:.2},{:.2})", u.offset.0, u.offset.1);
    }
    if walking && u.frame != STANDING_FRAME {
        let _ = write!(text, " frame={}", u.frame);
    }
    if u.flash > 0.0 {
        let _ = write!(text, " flash={:.2}", u.flash);
    }
    if !u.sided {
        text.push_str(" no-side");
    }
    text
}

#[cfg(test)]
mod tests;
