//! What each strike throws on the stage (ticket 1333,
//! `docs/design/look-and-feel.md`, *Hits in the fight*): over the flash,
//! the shake and the result, the bursts of the content's table
//! ([`Bursts`]) for the strike's kind and result, from its impact on
//! ([`motion::burst_ms`]), and a pair reaction's over them on the strike
//! that set it off (1536); before a bow's blow, its arrow in flight
//! ([`motion::in_flight`]). From the playback's clock alone, so the same
//! fight at the same time shows the same bursts. Only on a tier they play
//! at (`ctx.platform.graphics`: none on the Playdate's).

use crate::prelude::*;

use trpg_content::effect::Bursts;
use trpg_content::effect::bursts::{Burst, Sheet, Spot};
use trpg_content::motion::Drawn;
use trpg_core::Strike;

use super::motion;
use super::view::{BurstView, Place};
use super::{Beat, Playback, index};
use crate::screens::battle::playback::reacted::REACTION_MS;
use crate::screen::Ctx;
use crate::screens::battle::event_sounds::Attack;

/// What `strike`, made with `with`, throws, the first under the rest: a
/// miss its own; a hit the crit's star (on a critical), then its kind's,
/// then a heal's (Absorb). A hit with an unknown attack throws only those.
fn thrown<'a>(table: &'a Bursts, strike: &Strike, with: Option<Attack>) -> Vec<&'a Burst> {
    if !strike.hit {
        return table.miss.iter().collect();
    }
    let kind = match with {
        Some(Attack::Weapon(kind)) => table.of_weapon(kind),
        Some(Attack::Spell(element)) => table.of_spell(element),
        None => &[],
    };
    let crit = if strike.crit { &table.crit[..] } else { &[] };
    let absorb = if strike.healed {
        &table.absorb[..]
    } else {
        &[]
    };
    crit.iter().chain(kind).chain(absorb).collect()
}

/// `sheet`, if it plays on `ctx`'s tier.
fn playing<'a>(ctx: &Ctx, table: &'a Bursts, sheet: &str) -> Option<&'a Sheet> {
    let sheet = table.sheets.get(sheet)?;
    (sheet.motion.drawn(ctx.platform.graphics) == Drawn::Moving).then_some(sheet)
}

/// Row `row` of `sheet` `t_ms` after it started, if it still plays.
#[allow(clippy::cast_precision_loss)] // a few thousand ms
fn shown(sheet: &Sheet, id: &str, row: u32, t_ms: u64) -> Option<(String, u32, u32, f32)> {
    let frame = sheet.book.frame_at(row, t_ms)?;
    let part = t_ms as f32 / sheet.book.length_ms(row).max(1) as f32;
    Some((id.to_owned(), row, frame, part.min(1.0)))
}

/// The bursts playback `pb` shows now, on a stage whose left fighter is
/// `left`: each of its combat's blows that has landed, while its sheet
/// still plays, a take each blow in turn; and an arrow flying to its
/// blow.
pub fn bursts(ctx: &Ctx, pb: &Playback, left: usize) -> Vec<BurstView> {
    let table = &ctx.game.content.effects.bursts;
    let (Some(bout), Some(combat)) = (pb.bout_index(), pb.bout()) else {
        return Vec::new();
    };
    let t = pb.time();
    let mut out = Vec::new();
    for step in pb.steps() {
        let (Beat::Flash { bout: b, strike: k } | Beat::Result { bout: b, strike: k }) = step.beat
        else {
            continue;
        };
        let Some(strike) = combat.strikes.get(k).filter(|_| b == bout) else {
            continue;
        };
        let (by, with) = (index(strike.by), pb.attack(b, strike.by));
        let target = 1 - by;
        let push = |out: &mut Vec<BurstView>, shown: Option<(String, u32, u32, f32)>, at| {
            if let Some((sheet, row, frame, part)) = shown {
                out.push(BurstView {
                    sheet,
                    row,
                    frame,
                    part,
                    fighter: target,
                    at,
                });
            }
        };
        if matches!(step.beat, Beat::Flash { .. }) {
            let Some(Attack::Weapon(kind)) = with else {
                continue;
            };
            let Some(flight) = table.flights.get(&kind) else {
                continue;
            };
            let Some(sheet) = playing(ctx, table, &flight.sheet) else {
                continue;
            };
            #[allow(clippy::cast_precision_loss)] // under a second
            let flight_s = flight.ms as f32 / 1000.0;
            let to_impact = step.start + step.len - t;
            let Some(part) = motion::in_flight(to_impact, flight_s) else {
                continue;
            };
            // Flying right from the left, left from the right.
            let row = if by == left {
                flight.rows.0
            } else {
                flight.rows.1
            };
            let flown = motion::burst_ms(flight_s - to_impact).unwrap_or(0);
            let at = Place::Flying(part);
            push(&mut out, shown(sheet, &flight.sheet, row, flown), at);
            continue;
        }
        let Some(t_ms) = motion::burst_ms(t - step.start) else {
            continue;
        };
        // A pair reaction's over the strike's own (1536), a looping one for
        // as long as the reaction shows.
        let reaction = pb
            .reacted(b, k)
            .map_or(&[][..], |r| table.of_reaction(&r.id));
        let reaction = reaction.iter().filter(|_| t_ms < REACTION_MS);
        for burst in thrown(table, strike, with).into_iter().chain(reaction) {
            let Some(sheet) = playing(ctx, table, &burst.sheet) else {
                continue;
            };
            // The blows take the artist's takes in turn.
            let takes = u32::try_from(sheet.book.clips.len()).unwrap_or(1).max(1);
            let row = u32::try_from(k).unwrap_or(0) % takes;
            let at = match burst.at {
                Spot::Edge => Place::Edge,
                Spot::Feet => Place::Feet,
            };
            push(&mut out, shown(sheet, &burst.sheet, row, t_ms), at);
        }
    }
    out
}
