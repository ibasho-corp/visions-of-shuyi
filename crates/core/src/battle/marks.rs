//! Elements left on units and their pair reactions (`magic.md`, *An
//! element left on a unit*; the rules are in *Rules* below,
//! *Marks*, below). The table is `elements.ron`'s ([`MarkRules`]).
//!
//! # Rules
//!
//! **Marks** (`magic.md`, *An element left on a unit*, ticket 1439; the
//! pair table is `elements.ron`'s, [`MarkRules`];
//! *the agent's starting rules* where `magic.md` is silent are marked
//! (agent)). A unit holds at most one mark ([`Unit::mark`]); a unit
//! without one standing on a wet tile counts as marked with Water
//! ([`BattleState::mark_on`]).
//! - **Once per combat** (agent, as a tile reaction is): each side
//!   whose attack has an element reacts with the mark of the unit it
//!   hit through its first hit that lands. Before the combat, a pair's
//!   damage change goes in the forecast
//!   ([`Reactions::boosts`](crate::combat::Reactions::boosts)): it
//!   applies to that first hit only (agent), after mitigation (Weak's
//!   ×3 might under it) and before a crit, rounded down. Previews and
//!   the AI read the same forecast.
//! - **After the combat**, for the defender's hits then the attacker's:
//!   the unit reaction, then the tile's (`elements.rs`). With a pair: its
//!   [`Event::MarkReacted`], the mark used up, and the hit leaves no
//!   mark of its own (agent, like Genshin's), then what the pair does:
//!   overload's [`Event::ElementDamage`] to each unit on the 4 tiles
//!   around and [`Event::Pushed`] of each a tile away from the target
//!   (Shove's rule, no damage if it hits something; agent), in
//!   [`Dir::ALL`] order; ignite's fire under a forest or oily target (a
//!   Fire tile reaction there); frozen's root (as Ice on wet);
//!   charged's half of the hit to every other unit marked with Water
//!   within 2 (any side, its mark kept; agent); brittle's Def −3
//!   ([`Event::EffectApplied`], until the end of its next phase; not on
//!   a unit of the phase being played, as a root; agent); swirl's
//!   [`Event::Marked`] of the units on the 4 tiles around with the
//!   pair's other element, unless they hold another mark (agent: a
//!   swirl never sets off a second reaction). Without a pair the hit
//!   marks the unit ([`Event::Marked`]): a new element replaces the old
//!   one (Ice or Lightning on Oil; agent), the same one renews it. An
//!   absorbed hit (an Absorb affinity) neither marks nor reacts with the
//!   mark (agent; the tile still reacts), and nor does a hit of the
//!   unit's own innate element ([`Unit::element`], 1441: no mark; agent:
//!   no reaction either, as an absorbed hit). Damage a reaction does never
//!   marks; it may fell a unit, which leaves the map as
//!   [`Outcome`](super::Outcome)'s *Falling* says.
//! - **How long:** until the end of the marked unit's next phase
//!   (`phases`): at the end of each phase, before anything else, the
//!   marks of that phase's side count down and those at 0 end, in unit
//!   order ([`Event::MarkExpired`]). A mark put on in the unit's own
//!   phase (a counter's) lasts through its next one too (agent).
//! - **Oil**: an Oil mark takes 1 Mov away ([`Unit::move_points`]).

use super::elements::Hit;
use super::{BattleState, Event, Phase};
use crate::combat::{Forecast, SideForecast};
use crate::element::{Mark, MarkEffect, MarkRules, PairReaction, ReactionId};
use crate::geom::{Dir, Pos};
use crate::magic::{Affinity, Element};
use crate::prelude::*;
use crate::skill::{EffectSource, TimedEffect, TimedMods};
use crate::stats::{StatKind, StatValue};
use crate::unit::{Unit, UnitId};

/// A pair reaction an attack would set off if its hit lands
/// ([`super::AttackPreview::reactions`]): `by`'s first hit on `at`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReactionPreview {
    /// Who strikes.
    pub by: UnitId,
    /// The marked unit it hits.
    pub at: UnitId,
    /// The mark's element and the hit's.
    pub pair: (Element, Element),
    /// The reaction (`"melt"`).
    pub id: ReactionId,
    /// The hit's damage with the reaction (no crit), if the reaction
    /// changes it.
    pub damage: Option<StatValue>,
    /// The other units it reaches, in unit order, with the damage each
    /// takes: 0 for one a swirl only marks.
    pub others: Vec<(UnitId, StatValue)>,
}

impl BattleState {
    fn mark_rules(&self) -> &MarkRules {
        &self.tables.terrain.elements.marks
    }

    /// The element unit `unit` counts as marked with standing on `pos`:
    /// its mark, else the one its tile's state gives (wet: Water).
    pub fn mark_on(&self, unit: &Unit, pos: Pos) -> Option<Element> {
        unit.mark.map(|m| m.element).or_else(|| {
            let state = self.tile_state(pos)?;
            self.mark_rules().tiles.get(state).copied()
        })
    }

    /// Whether `unit` shrugs `element` off: it absorbs it, or it is its
    /// own innate element. Then a hit of it neither marks it nor reacts
    /// with its mark.
    fn absorbs(&self, unit: &Unit, element: Element) -> bool {
        unit.element == Some(element)
            || self
                .class_of(unit)
                .is_ok_and(|c| c.affinities.contains(&(element, Affinity::Absorb)))
    }

    /// The pair reaction a hit of `element` on `target`, standing on
    /// `pos`, sets off, with the element of the mark it meets.
    fn pair_with(
        &self,
        element: Element,
        target: &Unit,
        pos: Pos,
    ) -> Option<(Element, &PairReaction)> {
        if element == Element::None || self.absorbs(target, element) {
            return None;
        }
        let mark = self.mark_on(target, pos).filter(|&m| m != element)?;
        Some((mark, self.mark_rules().pair(mark, element)?))
    }

    /// Sets `forecast`'s boosts ([`crate::combat::Reactions::boosts`]) for
    /// a combat between `fighters` (`[attacker, defender]`, each with the
    /// tile it fights from) striking with `elements`.
    pub(super) fn set_boosts(
        &self,
        fighters: [(&Unit, Pos); 2],
        elements: [Element; 2],
        forecast: &mut Forecast,
    ) {
        forecast.reactions.boosts = [0, 1].map(|i| {
            let (target, pos) = fighters[1 - i];
            self.pair_with(elements[i], target, pos)
                .and_then(|(_, pair)| pair.boost())
        });
    }

    /// The pair reaction of `by`'s first hit on `at` with `numbers`, if it
    /// sets one off: `moved` is a unit and the tile it will fight from.
    pub(super) fn preview_reaction(
        &self,
        by: &Unit,
        at: &Unit,
        moved: (UnitId, Pos),
        element: Element,
        numbers: SideForecast,
    ) -> Option<ReactionPreview> {
        let pos_of = |u: &Unit| if u.id == moved.0 { moved.1 } else { u.pos };
        let target = pos_of(at);
        let (mark, pair) = self.pair_with(element, at, target)?;
        let damage = pair.boost().map(|b| b.apply(numbers.damage));
        let power = damage.unwrap_or(numbers.damage);
        // Outside a combat every unit on the map stands.
        let living = || self.units.iter().filter(|u| u.id != at.id);
        let mut others = Vec::new();
        for effect in &pair.effects {
            match *effect {
                MarkEffect::HurtAround(n) => others.extend(
                    living()
                        .filter(|u| Pos::manhattan(pos_of(u), target) == 1)
                        .map(|u| (u.id, n)),
                ),
                MarkEffect::Jump { mark, reach } => others.extend(
                    living()
                        .filter(|u| Pos::manhattan(pos_of(u), target) <= reach)
                        .filter(|u| self.mark_on(u, pos_of(u)) == Some(mark))
                        .map(|u| (u.id, power / 2)),
                ),
                MarkEffect::Spread(spread) => others.extend(
                    living()
                        .filter(|u| Pos::manhattan(pos_of(u), target) == 1)
                        .filter(|u| self.spreads_to(u, pos_of(u), spread))
                        .map(|u| (u.id, 0)),
                ),
                _ => {}
            }
        }
        Some(ReactionPreview {
            by: by.id,
            at: at.id,
            pair: (mark, element),
            id: pair.id.clone(),
            damage,
            others,
        })
    }

    /// Whether a swirl of `element` marks `unit` on `pos`: it holds no
    /// mark or that one, and doesn't absorb it.
    fn spreads_to(&self, unit: &Unit, pos: Pos, element: Element) -> bool {
        self.mark_on(unit, pos).is_none_or(|m| m == element) && !self.absorbs(unit, element)
    }

    /// A hit of `hit.element` landed on unit `at`, after its combat: the
    /// pair reaction with its mark ([`Event::MarkReacted`], the mark used
    /// up, then what the reaction does), else the hit marks it. Returns
    /// the units hurt, in the order hurt.
    pub(super) fn mark_hit(
        &mut self,
        at: UnitId,
        hit: Hit,
        events: &mut Vec<Event>,
    ) -> Vec<UnitId> {
        let mut hurt = Vec::new();
        let Some(target) = self.unit(at) else {
            return hurt;
        };
        let pos = target.pos;
        if hit.element == Element::None || self.absorbs(target, hit.element) {
            return hurt;
        }
        let Some((mark, pair)) = self
            .pair_with(hit.element, target, pos)
            .map(|(mark, pair)| (mark, pair.clone()))
        else {
            self.set_mark(at, hit.element, events);
            return hurt;
        };
        if let Some(u) = self.unit_mut(at) {
            u.mark = None;
        }
        events.push(Event::MarkReacted {
            unit: at,
            pair: (mark, hit.element),
            id: pair.id.clone(),
        });
        for effect in &pair.effects {
            self.mark_effect(effect, (at, pos), &pair.id, hit, &mut hurt, events);
        }
        hurt
    }

    /// Marks unit `id`, if it stands, with `element` ([`Event::Marked`]),
    /// replacing any mark it had. A unit of the phase being played (a
    /// counter marked it) keeps it one phase end more, so it still lasts
    /// through its next phase.
    fn set_mark(&mut self, id: UnitId, element: Element, events: &mut Vec<Event>) {
        let rules = self.mark_rules();
        let slow = rules.slows.get(&element).copied().unwrap_or(0);
        let phases = rules.phases;
        let phase = self.phase;
        let Some(u) = self.unit_mut(id).filter(|u| u.hp > 0) else {
            return;
        };
        let own = u8::from(Phase::of(u.faction) == phase);
        u.mark = Some(Mark {
            element,
            phases_left: phases.saturating_add(own),
            slow,
        });
        events.push(Event::Marked { unit: id, element });
    }

    /// Does one effect of `reaction` (see [`MarkEffect`]) set off on the
    /// `target` unit, standing on its tile, by `hit`.
    fn mark_effect(
        &mut self,
        effect: &MarkEffect,
        (at, pos): (UnitId, Pos),
        reaction: &ReactionId,
        hit: Hit,
        hurt: &mut Vec<UnitId>,
        events: &mut Vec<Event>,
    ) {
        match *effect {
            // In the combat already ([`Self::set_boosts`]).
            MarkEffect::Multiply(_) | MarkEffect::Plus(_) => {}
            MarkEffect::Burn => {
                if self.sets_burning(pos) {
                    let fire = Hit {
                        element: Element::Fire,
                        ..hit
                    };
                    hurt.extend(self.react(pos, fire, events));
                }
            }
            MarkEffect::Root => self.root(pos, events),
            MarkEffect::Jump { mark, reach } => {
                let tiles: Vec<Pos> = self
                    .units
                    .iter()
                    .filter(|u| u.id != at && Pos::manhattan(u.pos, pos) <= reach)
                    .filter(|u| self.mark_on(u, u.pos) == Some(mark))
                    .map(|u| u.pos)
                    .collect();
                // Only standing units are hurt ([`Self::hurt_on`]).
                self.hurt_on(&tiles, hit.power / 2, hurt, events);
            }
            MarkEffect::Stat(stat, amount) => self.mark_debuff(at, reaction, stat, amount, events),
            MarkEffect::HurtAround(damage) => {
                let around: Vec<Pos> = self.map.tiles.neighbors4(pos).collect();
                self.hurt_on(&around, damage, hurt, events);
            }
            MarkEffect::PushAround => {
                for dir in Dir::ALL {
                    let from = pos.step(dir);
                    let Some(id) = self.standing_on(from) else {
                        continue;
                    };
                    if let Some(step) = self.push_step(id, from, from.step(dir), None, 0) {
                        hurt.extend(self.apply_push(&step, events));
                    }
                }
            }
            MarkEffect::Spread(element) => {
                for dir in Dir::ALL {
                    let next = pos.step(dir);
                    let spreads = self
                        .standing_on(next)
                        .and_then(|id| self.unit(id))
                        .filter(|u| self.spreads_to(u, next, element))
                        .map(|u| u.id);
                    if let Some(id) = spreads {
                        self.set_mark(id, element, events);
                    }
                }
            }
        }
    }

    /// Puts `reaction`'s stat change on unit `id` until the end of its next
    /// phase, as an art's debuff ([`Event::EffectApplied`]). Not on a unit
    /// of the phase being played (one a counter hit): it would end before
    /// its next phase, as a root would.
    fn mark_debuff(
        &mut self,
        id: UnitId,
        reaction: &ReactionId,
        stat: StatKind,
        amount: StatValue,
        events: &mut Vec<Event>,
    ) {
        let source = EffectSource::Reaction(reaction.clone());
        let (phase, beasts) = (self.phase, self.has_beasts());
        let Some(u) = self
            .unit_mut(id)
            .filter(|u| u.hp > 0 && Phase::of(u.faction) != phase)
        else {
            return;
        };
        let until = TimedEffect::debuff_until(Phase::of(u.faction), beasts);
        u.add_effect(TimedEffect {
            source: source.clone(),
            mods: TimedMods {
                stats: vec![(stat, amount)],
                ..TimedMods::default()
            },
            until,
        });
        events.push(Event::EffectApplied {
            unit: id,
            source,
            until,
        });
    }

    /// At the end of the current phase: the marks on its side's units count
    /// one phase end down, and those at 0 end, in unit order
    /// ([`Event::MarkExpired`]).
    pub(super) fn expire_marks(&mut self, events: &mut Vec<Event>) {
        let phase = self.phase;
        for u in self
            .units
            .iter_mut()
            .filter(|u| Phase::of(u.faction) == phase)
        {
            let Some(mark) = u.mark.as_mut() else {
                continue;
            };
            mark.phases_left = mark.phases_left.saturating_sub(1);
            if mark.phases_left == 0 {
                let element = mark.element;
                u.mark = None;
                events.push(Event::MarkExpired {
                    unit: u.id,
                    element,
                });
            }
        }
    }
}
