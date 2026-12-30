//! The combat shot (ticket 0832, ADR-0062): the battle's own combat scene
//! for one attack. The rules work the combat out
//! ([`trpg_content::cinematic::fight`]); its events make the same [`Playback`] a
//! battle makes, and [`stage::view_for`] says what the stage shows at a
//! moment of it, as it does in a battle with combat animations on. A
//! [`Duel`] keeps the playback at its start and plays a copy to the
//! moment asked: nothing is carried from one frame to the next
//! (ADR-0060 §2). Its sound cues are the battle's own
//! ([`Playback::with_sounds`], ticket 0843).

use crate::prelude::*;
use trpg_content::CombatShot;
use trpg_core::{Event, LeadProfile};

use crate::screen::Ctx;
use crate::screens::battle::event_sounds;
use crate::screens::battle::playback::{Playback, SceneCue, TIMINGS};
use crate::screens::battle::stage::{self, view::StageView};

/// A combat shot's fight, played back.
#[derive(Debug, Clone, PartialEq)]
pub struct Duel {
    /// The fight's playback, at its start.
    playback: Playback,
    /// The string id of the terrain the defender stands on, if known: the
    /// backdrop's.
    ground: Option<String>,
    /// The light of the battle's map.
    light: String,
}

impl Duel {
    /// The fight of `shot` with `lead` as the lead (its name; the
    /// player's language as it is now), or `None` if the rules allow it
    /// no longer (the content check refuses a file whose fight they don't
    /// allow) or its battle isn't there. The scenes the attack may set off
    /// are left out: a cinematic plays only its own shots. Its sounds are
    /// the ones the battle's combat scene plays for the same attack.
    pub fn new(ctx: &Ctx, shot: &CombatShot, lead: &LeadProfile) -> Option<Self> {
        let def = ctx.game.content.battles.get(&shot.battle)?;
        let fight = trpg_content::cinematic::fight(&ctx.game.content, shot, lead.clone()).ok()?;
        let events: Vec<Event> = fight
            .events
            .into_iter()
            .filter(|e| SceneCue::of(e).is_none())
            .collect();
        let (before, fallen) = (&fight.before, fight.after.fallen());
        let looks = &ctx.game.content.spell_looks;
        let attacks = event_sounds::combat_attacks(&events, before, (&fight.after, looks));
        let playback = Playback::new(ctx.words(), &events, before, fallen, TIMINGS)?
            .with_sounds(&attacks, event_sounds::heals(&events));
        let ground = playback
            .bouts()
            .first()
            .and_then(|bout| fight.after.map().tiles.get(bout.defender.pos))
            .and_then(|id| ctx.game.content.terrain.display.get(*id))
            .map(|terrain| terrain.id.clone());
        Some(Self {
            playback,
            ground,
            light: ctx.game.content.battle_look(def).light,
        })
    }

    /// How long the fight lasts at normal speed, in seconds: as long as
    /// it plays in a battle.
    pub fn seconds(&self) -> f32 {
        self.playback.total()
    }

    /// The fight's sound cues, each with its time in seconds from the
    /// fight's start, in order.
    pub fn cues(&self) -> &[(f32, &'static str)] {
        self.playback.cues()
    }

    /// The stage `seconds` into the fight (at its end from then on), with
    /// `lead`'s picture for the lead.
    pub fn view(&self, ctx: &Ctx, lead: &LeadProfile, seconds: f32) -> Option<StageView> {
        let mut now = self.playback.clone();
        now.tick(seconds, false);
        stage::view_for(ctx, lead, &now, self.ground.as_deref(), &self.light)
    }
}
