//! The battle map's small touches (ticket 1334; `look-and-feel.md`,
//! *Particles and small touches*), as the battle's view lists them at a
//! moment: the touches a unit's steps left on the tiles it walked onto
//! ([`Stepped`]), a heal's crosses as its number shows, a level up's rays
//! as the EXP bar fills past 100, and, with combat animations off, the
//! small star on each unit a blow lands on, one after the other. Each is a
//! sheet of the content's bursts' table ([`MapTouches`]) and how long ago
//! it started: what the map skins paint ([`TouchView`]).
//!
//! None at a tier the sheet doesn't play at (the Playdate's), none with
//! idle motion off, and none on a tile a dark floor hides.
//!
//! [`MapTouches`]: trpg_content::effect::touches::MapTouches

use crate::prelude::*;

use trpg_content::effect::Bursts;
use trpg_content::effect::touches::{self, Touch};
use trpg_content::motion::Drawn;
use trpg_core::Pos;

use super::BattleScreen;
use super::effects::{PopupKind, Stepped};
use super::mode::Mode;
use crate::map_view::scene::{TouchKind, TouchView};
use crate::screen::{Ctx, IdleMotion};

/// Seconds as whole ms (0 before the start).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // a few seconds
fn ms(s: f32) -> u64 {
    (s.max(0.0) * 1000.0) as u64
}

/// `touches` played on `pos` from `since_ms` ago, those still playing: each
/// from its start ([`touches::starts`]) while its sheet's first row plays.
fn playing(
    table: &Bursts,
    (kind, list): (TouchKind, &[Touch]),
    pos: Pos,
    since_ms: u64,
) -> Vec<TouchView> {
    let starts = touches::starts(list, &table.sheets);
    let mut shown = Vec::new();
    for (touch, start) in list.iter().zip(starts) {
        let Some(ms) = since_ms.checked_sub(start) else {
            continue;
        };
        let sheet = table.sheets.get(&touch.sheet);
        if sheet.and_then(|s| s.book.frame_at(0, ms)).is_some() {
            shown.push(TouchView {
                kind,
                sheet: touch.sheet.clone(),
                pos,
                at: touch.at,
                ms,
                frame: None,
            });
        }
    }
    shown
}

impl BattleScreen {
    /// The touches on the map now, in the order they are painted: the
    /// steps', the heals', the level up's, the hits'.
    pub(super) fn touches(&self, ctx: &Ctx) -> Vec<TouchView> {
        if ctx.idle_motion == IdleMotion::Off {
            return Vec::new();
        }
        let table = &ctx.game.content.effects.bursts;
        let mut shown = self.steps_touches(ctx, table);
        let heals = self.effects.popups.iter();
        for p in heals.filter(|p| p.kind == PopupKind::Heal) {
            let list = (TouchKind::Heal, table.map.heal.as_slice());
            shown.extend(playing(table, list, p.pos, ms(p.t)));
        }
        let leveled = self.progress.as_ref().and_then(|p| p.leveled_ms());
        let leveled = leveled.and_then(|(id, ms)| Some((self.state.unit(id)?.pos, ms)));
        if let Some((pos, since)) = leveled {
            let list = (TouchKind::LevelUp, table.map.level_up.as_slice());
            shown.extend(playing(table, list, pos, since));
        }
        shown.extend(self.hit_touches(table));
        let tier = ctx.platform.graphics;
        let plays = |t: &TouchView| {
            let sheet = table.sheets.get(&t.sheet);
            sheet.is_some_and(|s| s.motion.drawn(tier) == Drawn::Moving)
        };
        let sight = self.state.is_dark().then(|| self.sight());
        let seen = |t: &TouchView| sight.as_ref().is_none_or(|s| s.contains(t.pos));
        shown.retain(|t| plays(t) && seen(t));
        shown
    }

    /// What the steps kept left on their tiles, still playing.
    fn steps_touches(&self, ctx: &Ctx, table: &Bursts) -> Vec<TouchView> {
        let terrains = &ctx.game.content.terrain.display;
        let touches = |s: &Stepped| {
            let terrain = terrains.get(s.terrain).map_or("", |t| t.id.as_str());
            let list = (TouchKind::Step, table.map.of_step(terrain));
            playing(table, list, s.pos, ms(s.t))
        };
        self.effects.steps.iter().flat_map(touches).collect()
    }

    /// With combat animations off, the map's hit star on each unit a blow
    /// of the playback lands on, for the star's time from the blow.
    fn hit_touches(&self, table: &Bursts) -> Vec<TouchView> {
        let (Mode::Combat(pb), false, Some(hit)) = (&self.mode, self.show_fights, &table.map.hit)
        else {
            return Vec::new();
        };
        let now = pb.time();
        let landed = pb.landed().into_iter();
        let since = landed.filter_map(|(pos, at)| (now >= at).then(|| (pos, ms(now - at))));
        since
            .filter(|&(_, since)| since < u64::from(hit.ms))
            .map(|(pos, since)| TouchView {
                kind: TouchKind::Hit,
                sheet: hit.sheet.clone(),
                pos,
                at: trpg_content::effect::bursts::Spot::Edge,
                ms: since,
                frame: Some(hit.frame),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
