---
id: "1439"
title: "Element marks on units and the pair reactions (melt, vaporize, overload, frozen, charged, brittle, swirl)"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["1091"]
nick_input: none
completed: 2026-12-11
---

# 1439 — Element marks on units and the pair reactions

## Context

0085 (2026-12-01, `docs/design/magic.md`, *Element states on tiles* →
*An element left on a unit*) decided that an elemental hit leaves its
element on the target, like Genshin Impact (Nick: "Yes, like Genshin"),
and that a second, different element reacts with it. One unit sets the
combo up and another sets it off. 1091 builds the elements and the tile
layer; this ticket adds the marks and their table of pairs. The look of
a mark and the forecast's line are 1440's.

## Nick input

None. The rules are decided (0085). Verified by tests and the bots.
How the pairs feel goes in the Completion notes, under `### For the Act
1 playtest (1064)`.

## Scope

**In:**
- A mark on a unit: one element, until the end of the unit's next phase
  (*tunable*); the same element renews it; an absorbed hit leaves none;
  a unit on a wet tile counts as marked with Water.
- The pair table from data (`assets/data/elements.ron`, 1091's file):
  melt and vaporize (×1.5), overload (5 to the 4 tiles around and a push
  of 1), ignite (+5, and the tile catches fire on forest or oily
  ground), frozen (rooted next phase), charged (half the damage jumps to
  Water-marked units within 2), brittle (Def −3 until the end of the
  target's next phase), washed off (Water + Oil), swirl (Wind spreads
  the mark to the units on the 4 tiles around), and an Oil mark's Mov −1.
- The order: the unit reaction first, then 1091's tile reaction; a
  multiplier on the damage after mitigation, before crit, rounded down;
  Weak's ×3 might still applies under it.
- The numbers in `AttackPreview` (`crates/core/src/battle/arts.rs`), so
  the forecast (1440) and the AI's scoring see a reaction's damage.

**Out (do not do):**
- The look of a mark, the forecast's words, the unit info line (1440).
- Innate elements on arts (1441). Until then, only spells strike with an
  element.

## Implementation steps

Expected size (ADR-0092): about **450 production lines** in `core`,
~80 in `content`. Comparable: 1091's reaction layer and `TimedMods`. PR
about 1,300 with tests and this file.

1. Read `magic.md` (*Element states on tiles*), and 1091's
   `crates/core/src/element.rs`.
2. `Unit` (or the battle's per-unit state) gets `mark: Option<(Element,
   expires: Phase)>`; saved, so raise `SAVE_VERSION` and regenerate the
   golden saves (`crates/core/tests/it/save_format.rs`).
3. The pair table in `elements.ron` and its loader; the content check
   refuses an unknown element or effect.
4. In `clash`: before damage, read the defender's mark (or its tile's
   Water) and apply the pair's multiplier or effect; after
   `CombatResolved`, set or use up the mark and run 1091's `react`.
   Events: `Event::Marked { unit, element }`, `Event::MarkReacted { unit,
   pair }`, `Event::MarkExpired`; damage and pushes through the
   existing events.
5. Marks expire at the end of the marked unit's next phase, in unit
   order.
6. `AttackPreview` carries the reaction (which pair, the damage with the
   multiplier, who else is hit).
7. The bots: `cargo xtask playtest` on Act 1; the bands hold, since no
   built battle has an elemental attacker beyond Fire and Ice spells
   (say so if one moves).

## Acceptance criteria

- [x] One test per pair, e.g. `fire_on_an_ice_marked_unit_melts_for_one_and_a_half`,
      `lightning_on_a_water_marked_unit_jumps_to_marked_units_within_2`,
      `wind_swirls_a_mark_to_the_four_units_around`.
- [x] `a_unit_on_a_wet_tile_counts_as_marked_with_water`.
- [x] `an_absorbed_hit_leaves_no_mark`, `the_same_element_renews_a_mark`,
      `a_mark_ends_with_the_units_next_phase`.
- [x] `the_unit_reaction_comes_before_the_tile_reaction`.
- [x] `AttackPreview` holds the reaction's damage.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the pair lookup; the multiplier's rounding.
- Property: a replay gives the same events twice; a unit holds at most
  one mark.
- Bots: Act 1's bands hold.

## Completion notes

**Done.** A hit with an element leaves it on the unit it hit
(`Unit::mark`, a `Mark` of one element), until the end of that unit's
next phase; a unit on a wet tile with no mark counts as marked with
Water (`BattleState::mark_on`). A second, different element sets off the
pair from `elements.ron`'s new `marks` table (`MarkRules`, loaded and
checked by `trpg_content::element`): melt and vaporize ×1.5, overload (5
to the units on the 4 tiles around, each pushed 1 tile away), ignite (+5,
and the target's forest or oily tile catches fire), frozen (rooted),
charged (half the hit to Water-marked units within 2), brittle (Def −3),
washed off (Water + Oil), swirl (Wind with any of the other five: the
mark spreads to the units around) and an Oil mark's Mov −1. A damage
change goes into the combat's forecast before it is fought
(`Reactions::boosts`, `HitBoost`), on the side's first hit that lands,
after mitigation and before a crit, rounded down; the rest happens after
`CombatResolved`, the unit reaction before 1091's tile reaction.
`Event::Marked`, `MarkReacted { unit, pair }` and `MarkExpired`; damage,
pushes and effects through the existing events. `AttackPreview` has
`reactions` (`ReactionPreview`: the pair, its id, the hit's damage with
it, who else it reaches and how much), and the forecast's own numbers
(`plan`, `attacker_all_hit`, the AI's `plain_forecast`) include the
boost. The rules are in `battle.rs`'s module docs (*Marks*).

**Tests.** `battle/tests/marks.rs`: one test per pair (the three the
ticket names among them), the wet tile, absorbed hits, renewing, the
end of a mark (a counter's lasting a phase more), the order of the unit
and tile reactions, a double reacting once, counters, felled units, the
preview (damage, overload's and charged's and swirl's others) and the
AI's forecast, and a property test (a replay gives the same events; a
mark never outlives its unit, lasts 1–2 phase ends, and matches its
events). `combat/tests.rs`: the boost on the first hit that lands only,
before the crit, on a counter, on a Deflect's strike back. Unit tests of
the pair lookup and the rounding; the content check's errors.

**Deviations.**
- `SAVE_VERSION` is not raised, as 1091 did: `Unit::mark` is left out of
  a save while `None` and `Reactions::boosts` while empty, so every
  version 2 save still reads and writes back the same and the golden
  saves pass unchanged.
- The mark counts the unit's own phase *ends* left (`phases_left`), not
  an expiry `Phase`: a mark a counter puts on a unit in its own phase has
  to outlast that phase's end, which a phase alone can't say.
- Brittle is a timed effect from a new `EffectSource::Reaction(id)`. The
  unit info names it by its id (`brittle`) until 1440 gives the
  reactions their words.
- Ice on a wet unit used to root it once (the tile); now frozen roots it
  and the tile's root, the same effect, isn't put on twice.
- The preview shows the combat's reactions (the attack and the counter),
  not those of an art's strikes at other units: no art strikes with an
  element until 1441.
- 1091's element tests gained the new `Marked`/`MarkReacted` events
  ahead of their tile reactions; nothing else in them changed.

**Bots.** Chapter 1 (`--bot all`, 100 tries each) with the marks and,
as main's baseline, the same build with `elements.ron`'s `marks` table
taken out (marks then do nothing, as on main; CI's last main run reused
cached reports): Casual 47/100 succeed (baseline 46, band 30–55), Normal
45 (baseline 46, band 50–75, "maybe too hard" in both), Hardcore 57
(baseline 57, band 50–75). The marks don't move Chapter 1; Normal's sit
just under its band is the code's without them (1091's run had 50).
`test_elements` (baseline, 30 tries): won 29, as after 1091. The rest of
Act 1 is CI's playtest job on this PR.
The bots' recorded wins (`crates/bots/wins/`) are re-recorded from
Chapter 2 on (`cargo xtask bot-wins ch02`): Chapter 2's line cast Frost
with a unit that now falls first (a mark changed a fight's numbers), so
it no longer replayed, and Chapter 3's followed from its army.
Chapter 1's line still replays.

**Engine friction:** estimate 550 production lines (the ticket's 450 in
`core` and 80 in `content`, judged against 1091's reaction layer),
measured 604 (1.1×), under 2×. No workaround, third copy or budget.

**PR size:** about 2,400 changed lines, past the 2,000 planned: a third
is the per-pair tests, and about 400 the bots' re-recorded wins. It doesn't split cleanly: the pairs are the
feature.

### For the Act 1 playtest (1064)

*The agent's starting rules*, where `magic.md` is silent:

- **Once per combat**: a side reacts with the target's mark through its
  first hit that lands; a doubling mage's second hit is plain (Fire on
  an Ice-marked unit: 7, then 5).
- **A reaction uses the mark up and leaves none**: after a melt the
  target holds no mark (Genshin's way), so a third element can't chain
  off the second.
- **A pair not in the table replaces the mark**: Ice or Lightning on an
  Oil-marked unit leaves Ice or Lightning.
- **Absorbed hits** neither mark nor react with the mark (the tile under
  the unit still reacts).
- **Swirl** spreads the pair's other element (Wind on a Fire mark, or
  Fire on a Wind mark, spreads Fire); a unit around that holds another
  mark keeps it, so a swirl never sets off a second reaction. Wind marks
  a unit like any element.
- **Overload** hits every unit on the 4 tiles around, the attacker too
  when it struck from next to the target, and pushes each one tile away,
  with no extra damage when the push is blocked.
- **Charged** reaches units of any side, its own target never; their
  Water marks stay.
- **Brittle and frozen** aren't put on a unit in its own phase (a
  counter's): they would end before its next phase, as 1091's root.
- **A counter's mark** on the attacker lasts through its next phase, a
  round later.
- **A unit's own mark counts before its wet tile.**
- Reaction damage (overload, charged) never marks, and can fell a unit.
- To judge: how often a Fire mage now vaporizes a unit standing in
  water (×1.5 with no setup at all), and whether overload hitting the
  melee attacker itself reads as fair.
