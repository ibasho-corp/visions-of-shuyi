//! The battle's one-time tips (0406): which triggers have fired, the tips
//! waiting to be shown, and which the player has already seen.

use crate::prelude::*;
use alloc::collections::VecDeque;

use trpg_content::{Tip, TipTrigger};

use crate::screen::Ctx;
use crate::tips::TipsSeen;

/// The tips of one battle screen. A trigger that fires is queued if its tip
/// has not been seen; the screen shows the queue front when the moment is
/// right, and only then is it recorded as seen (ticket 0467), so it shows
/// at most once per profile and a tip that never reached the screen (its
/// battle retried or left first) is queued again the next time its
/// trigger fires. The player dismisses it once it is on screen.
///
/// A tip shows only in its moment (Nick, 2026-11-17, ticket 1292): one
/// whose moment passes while it can't show (the battle's mode changed, or a
/// screen covered the battle, while a lesson, another tip or a playback was
/// in the way) is dropped from the queue unseen, and shows the next time
/// its trigger fires with nothing in the way. Nothing waits for a press on
/// the map; a key closes a tip only once it is on screen (0495), so a key
/// meant for a menu never closes one unread.
///
/// A tip on screen can be put away to one line (ticket 1517): it is not
/// seen then, gives the battle its keys back, and waits for the key to
/// show it again or for its moment to pass.
#[derive(Debug, Clone, Default)]
pub struct TipState {
    /// Loaded from storage on first use.
    seen: Option<TipsSeen>,
    /// Triggers that fired since the last [`absorb`](Self::absorb).
    fired: Vec<TipTrigger>,
    /// Tips waiting to be shown, first in front.
    queue: VecDeque<TipTrigger>,
    /// The tip on screen as the last frame ended, if any.
    on_screen: Option<TipTrigger>,
    /// Whether a screen is over the battle (a scene it started, ticket
    /// 0455; the rewind screen), so no tip shows.
    covered: bool,
    /// Whether tips are off, or the campaign's tutorial level shows none,
    /// as of the last [`absorb`](Self::absorb): the queue waits, hidden
    /// (ticket 0841).
    off: bool,
    /// The tip put away to one line (1517), while it is queued.
    tucked: Option<TipTrigger>,
}

impl TipState {
    /// Notes that `trigger` happened, unless a screen is over the battle:
    /// then its moment passes unseen (1292).
    pub fn fire(&mut self, trigger: TipTrigger) {
        if !self.covered && !self.fired.contains(&trigger) {
            self.fired.push(trigger);
        }
    }

    /// Queues the fired triggers whose tip exists and hasn't been seen
    /// (nor is queued already). With tips off, or a campaign whose tutorial
    /// level shows none, they are just forgotten, and the tips already
    /// queued wait hidden until tips show again (the level may change
    /// mid-battle in Options, 0841).
    pub fn absorb(&mut self, ctx: &mut Ctx) {
        let fired = core::mem::take(&mut self.fired);
        self.off = !crate::tips::shown_in(ctx);
        if self.off {
            return;
        }
        let seen = self
            .seen
            .get_or_insert_with(|| TipsSeen::load(&ctx.storage));
        for trigger in fired {
            let Some(tip) = ctx.game.content.tips.for_trigger(trigger) else {
                continue;
            };
            if !seen.contains(&tip.id) && !self.queue.contains(&trigger) {
                self.queue.push_back(trigger);
            }
        }
    }

    /// Notes which tip is on screen as the frame ends (`None` for none),
    /// and saves it as seen.
    pub fn show(&mut self, trigger: Option<TipTrigger>, ctx: &mut Ctx) {
        self.on_screen = trigger;
        let Some(tip) = trigger.and_then(|t| ctx.game.content.tips.for_trigger(t)) else {
            return;
        };
        let seen = self
            .seen
            .get_or_insert_with(|| TipsSeen::load(&ctx.storage));
        seen.mark(&tip.id, &mut ctx.storage);
    }

    /// Whether `trigger`'s tip was on screen as the last frame ended: only
    /// then may a key dismiss it.
    pub fn on_screen(&self, trigger: TipTrigger) -> bool {
        self.on_screen == Some(trigger)
    }

    /// Whether `trigger`'s tip is put away to one line (1517).
    pub fn tucked(&self, trigger: TipTrigger) -> bool {
        self.tucked == Some(trigger)
    }

    /// Puts `trigger`'s tip away to one line, or shows it whole again if
    /// it is. Put away, it is not seen (1517: putting it away isn't
    /// closing it), until it shows whole again.
    pub fn toggle_tucked(&mut self, trigger: TipTrigger, ctx: &mut Ctx) {
        if self.tucked(trigger) {
            self.tucked = None;
            return;
        }
        self.tucked = Some(trigger);
        self.on_screen = None;
        if let Some(tip) = ctx.game.content.tips.for_trigger(trigger) {
            self.seen = Some(crate::tips::forget_seen(&tip.id, &mut ctx.storage));
        }
    }

    /// The queued tips' triggers, first to show first: none while tips
    /// are off.
    pub fn queued(&self) -> impl Iterator<Item = TipTrigger> + '_ {
        self.queue.iter().copied().filter(|_| !self.off)
    }

    /// The tips not seen yet, in file order: none while tips are off,
    /// or before the first [`absorb`](Self::absorb) with them on.
    pub fn unseen<'a>(&'a self, ctx: &'a Ctx) -> impl Iterator<Item = &'a Tip> {
        let seen = self.seen.as_ref().filter(|_| !self.off);
        let tips = seen.map(|seen| {
            let tips = ctx.game.content.tips.tips.iter();
            tips.filter(move |tip| !seen.contains(&tip.id))
        });
        tips.into_iter().flatten()
    }

    /// Notes whether a screen is over the battle: while one is, no tip
    /// shows, and the moment of every tip queued passes.
    pub fn set_covered(&mut self, covered: bool) {
        self.covered = covered;
        if covered {
            self.go_stale();
        }
    }

    /// Whether a screen is over the battle.
    pub fn covered(&self) -> bool {
        self.covered
    }

    /// Drops `trigger`'s tip from the queue: it was closed.
    pub fn dismiss(&mut self, trigger: TipTrigger) {
        self.queue.retain(|&t| t != trigger);
        self.forget_tucked();
    }

    /// The tip put away has left the screen (1517): its moment has
    /// passed, so it leaves the queue unseen, to show whole the next time
    /// its trigger fires (1292).
    pub fn drop_tucked(&mut self) {
        if let Some(trigger) = self.tucked.take() {
            self.queue.retain(|&t| t != trigger);
        }
    }

    /// A tip put away that left the queue is put away no more: when its
    /// trigger fires again, it shows whole.
    fn forget_tucked(&mut self) {
        if self.tucked.is_some_and(|t| !self.queue.contains(&t)) {
            self.tucked = None;
        }
    }

    /// The moment of every tip queued has passed (the battle's mode
    /// changed, or a screen covered it): those not on screen leave the
    /// queue unseen, to be queued again when their trigger fires.
    pub fn go_stale(&mut self) {
        let on_screen = self.on_screen;
        self.queue.retain(|&t| Some(t) == on_screen);
        self.forget_tucked();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::tests::ctx;

    /// Ticket 1517: a tip put away isn't seen; shown again, it is; put
    /// away, it leaves the queue unseen when its moment passes or its
    /// strip leaves the screen, and is put away no more.
    #[test]
    fn a_tip_put_away_is_unseen_and_leaves_with_its_moment() {
        let mut c = ctx();
        c.game.tips_enabled = true;
        let mut tips = TipState::default();
        let start = TipTrigger::FirstBattleStart;
        tips.fire(start);
        tips.absorb(&mut c);
        tips.show(Some(start), &mut c);
        assert!(tips.unseen(&c).all(|t| t.id != "battle_start"));
        tips.toggle_tucked(start, &mut c);
        assert!(tips.tucked(start) && !tips.on_screen(start));
        assert!(tips.unseen(&c).any(|t| t.id == "battle_start"));
        assert!(!crate::tips::TipsSeen::load(&c.storage).contains("battle_start"));
        // Back whole, then seen when shown.
        tips.toggle_tucked(start, &mut c);
        assert!(!tips.tucked(start));
        tips.show(Some(start), &mut c);
        assert!(tips.unseen(&c).all(|t| t.id != "battle_start"));
        // Put away, its moment passes: gone unseen, put away no more.
        tips.toggle_tucked(start, &mut c);
        tips.show(None, &mut c);
        tips.go_stale();
        assert_eq!(tips.queued().count(), 0);
        assert!(!tips.tucked(start));
        // Its strip off the screen: the same.
        tips.fire(start);
        tips.absorb(&mut c);
        tips.show(Some(start), &mut c);
        tips.toggle_tucked(start, &mut c);
        tips.drop_tucked();
        assert_eq!(tips.queued().count(), 0);
        assert!(!tips.tucked(start));
        assert!(tips.unseen(&c).any(|t| t.id == "battle_start"));
    }

    /// Ticket 1292: when the moment passes, every queued tip but the one on
    /// screen leaves the queue unseen, and is queued again when its trigger
    /// fires.
    #[test]
    fn going_stale_drops_the_queued_tips_but_the_one_on_screen_unseen() {
        let mut c = ctx();
        c.game.tips_enabled = true;
        let mut tips = TipState::default();
        tips.fire(TipTrigger::FirstUnitSelected);
        tips.fire(TipTrigger::FirstSkillUnit);
        tips.absorb(&mut c);
        tips.show(Some(TipTrigger::FirstUnitSelected), &mut c);
        tips.go_stale();
        let queued: Vec<_> = tips.queued().collect();
        assert_eq!(queued, [TipTrigger::FirstUnitSelected]);
        let unseen: Vec<_> = tips.unseen(&c).map(|t| t.id.as_str()).collect();
        assert!(unseen.contains(&"skills"), "{unseen:?}");
        assert!(!unseen.contains(&"unit_selected"), "{unseen:?}");
        // Its trigger again: queued again.
        tips.fire(TipTrigger::FirstSkillUnit);
        tips.absorb(&mut c);
        let queued: Vec<_> = tips.queued().collect();
        assert_eq!(
            queued,
            [TipTrigger::FirstUnitSelected, TipTrigger::FirstSkillUnit]
        );
        // Under a screen, a trigger is not even noted.
        tips.set_covered(true);
        assert_eq!(
            tips.queued().collect::<Vec<_>>(),
            [TipTrigger::FirstUnitSelected]
        );
        tips.fire(TipTrigger::FirstSkillUnit);
        tips.absorb(&mut c);
        assert_eq!(
            tips.queued().collect::<Vec<_>>(),
            [TipTrigger::FirstUnitSelected]
        );
    }
}
