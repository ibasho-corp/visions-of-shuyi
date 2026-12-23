---
id: "1477"
title: "A thrown flask for every element"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["1091", "1439"]
blocks: ["1064"] # 1444's Chapter 2 gives the party Wind through these flasks, and the Act 1 playtest plays it
nick_input: none
completed:
---

# 1477 — A thrown flask for every element

## Context

1442 (2026-12-11, `docs/design/magic.md`, *Who carries which element*,
*Flasks*) decided that every element is also a consumable (Nick: "prob
we can have all elements as consumables in some way"), as thrown flasks
("probably the flasks if we're giving chars innate element since
otherwise coating and innate ele conflict"). Six flasks, one per element
(Fire, Ice, Water, Lightning, Wind, Oil), like Baldur's Gate 3's Oil
Flask. The rules there are the agent's starting rules: **Throw** is an
action of its own that ends the unit's action; the flask lands on any
tile 1–3 away, occupied or not; it does what a tile cast of its element
does there (*An element meeting a tile*, built by 1091) and marks a unit
standing on the tile (marks: 1439), unless the unit absorbs the element
or carries it as its own; no damage of its own (what the tile reaction does
still hurts), no hit roll, no counter. A flask is a consumable in the
battle pack, one use, 200 gold. The Preparations
shop sells each from the chapter its element arrives: Fire, Water, Oil
and Wind from Chapter 2, Ice from Chapter 3, Lightning from Chapter 4.
Enemies carry no consumables (0501), so no enemy throws one.

Split from 1441 (innate elements and the new vows) by 1442 so that each
stays one PR (ADR-0101). The flasks give the party the chapter's new
element before a recruit brings it (Wind in Chapter 2), so 1444 uses
them.

Today: consumables are `ItemDef::Consumable` with a `ConsumableEffect`
(`crates/core/src/item.rs`), used through `UnitAction::UseItem`
(`crates/core/src/battle.rs`) on the unit itself or an adjacent ally;
the data is `assets-private/content/data/items.ron` (and its public
stand-in in `assets/`); the shop's stock and unlocks are
`basic_shop.ron` (`crates/content/src/basic_shop.rs`); the bots use
items in `crates/bots/`.

Amended 2026-12-22 (full audit, [report](../../docs/research/2026-12-22-full-audit.md)):
the cases below, which the code built since then raises.

## Cases the code now raises

A tile cast (`cast_reaction`, `crates/core/src/battle.rs`) reacts with the
tile and hits a keg, but never marks a unit; marks come from an attack's hit
(`mark_hit`, `crates/core/src/battle/marks.rs`). A flask does both, so these
need a rule. Each is *the agent's starting rule*: list them for Nick in the
PR and copy them to `magic.md`, *Flasks*.

- **A marked unit.** The flask goes through `mark_hit`: the unit's reaction
  first, then the tile's, as after an attack. A reaction that only boosts a
  hit (`melt`, `vaporize`, `ignite`) has no hit to boost, so the flask
  leaves the old mark in place and adds none. The others (`overload`,
  `frozen`, `charged`, `brittle`, `swirl`, `washed_off`) happen and use the
  mark up. *Example:* a Fire Flask on an enemy marked with Water doesn't
  waste the mark; an Ice Flask roots him.
- **Power.** A shock through wet tiles, or one that jumps to other units
  marked with Water, does half the power of what set it off. A flask has no
  might, so a Lightning Flask would do 0. Each flask's data has a `power`,
  used only for that. It starts at the matching vow's might: Fire 5, Ice 4,
  Water 3, Lightning 6 (so 3 to each unit), Wind 3, Oil 2.
- **Damage.** "No damage of its own": a blaze, a bump, a push into something
  and a shock hurt as they do after a tile cast.
- **A keg.** A flask on a keg's tile hits it as a tile cast does
  (`hit_keg`): Fire sets it off, any other element lights the fuse.
- **Nothing would happen.** If the tile doesn't react, no unit there can be
  marked or react, and there is no keg, the throw isn't offered, and core
  refuses it with an error. No flask is wasted.
- **EXP.** A throw gives none, as using a Potion gives none (a tile cast
  gives 24): gold shouldn't buy levels. What a flask that fells an enemy
  pays is asked in 1631; until it is answered, nothing.

## Nick input

None: the rules are decided (1442); their numbers and the cases above are
the agent's starting rules. Verified by tests and `cargo shuyi frame-png`
pictures of aiming a throw. How the flasks play goes in the Completion notes
under `### For the Act 1 playtest (1064)`.

## Scope

**In:**
- A consumable effect for a flask of an element, and the six flasks in
  the item data, with placeholder names (Fire Flask, Ice Flask, Water
  Flask, Lightning Flask, Wind Flask, Oil Flask), 200 gold each.
- `UnitAction::Throw { pack_index, target }` (or the name that fits
  beside `UseItem`): range 1–3 by Manhattan distance, any tile, the tile
  reaction of 1091 and the mark of 1439, the own-element and absorb
  exceptions, the action ends. Events for the tile change and the mark.
  The cases above.
- The places that match on `UseItem` today: the legal actions
  (`crates/core/src/legal.rs`), the rewind screen's action text
  (`crates/ui/src/screens/battle/rewind.rs`) and the bots' recorder
  (`crates/bots/src/record.rs`, `useful`).
- `docs/design/magic.md`, *Flasks*, and GDD Part 5 (*Flasks*), by the
  `content-change` skill.
- The action menu's `Throw` line when the pack holds a flask, aiming
  with the cursor over the tiles in range, and the line showing what the
  tile becomes (as aiming a tile cast does, `TileView::becomes`).
- The basic shop's unlocks by chapter, as above.
- The bots: the player-side bots may throw a flask when it sets up a
  reaction their attack then uses (a starting heuristic, kept simple).

**Out (do not do):**
- Enemies throwing flasks (0501: enemies carry no consumables).
- New pictures: 1440 and 1535 are done, so the tile states and marks a
  flask leaves use theirs, and a flask in flight has none.
- The innate elements and the new vows (1441, done); the battles' changes
  (1444).
- The flask's sound (1666).

## Implementation steps

Expected size (ADR-0092): about **450 production lines**: the effect and
action in `core` ~220, the menu, aiming and rewind text ~140, the shop and
data ~50, the bots ~40. Comparable: `UseItem` and its target picking (0513), and
aiming a tile cast (0410). PR about 1,400 with tests and this file.

1. Read `magic.md` (*Element states on tiles*, *Who carries which
   element*), `weapons-and-items.md` (*Battle pack*), and the code named
   in Context.
2. The effect and the data, with each flask's `power`; the content check
   refuses a flask of an unknown element.
3. The `Throw` action in `core`, as a `Command` with its `Event`s
   (ADR-0004): one check says whether a throw would do anything (used by the
   validation and `legal.rs`), then `mark_hit`, `react` and `hit_keg` in that
   order, and the units they felled leave the map.
4. The menu line, the aiming and the preview line (ADR-0054: the view
   holds the data, the skin paints it; ADR-0038: the aimed tiles are in
   the map scene).
5. The shop unlocks.
6. The bots' heuristic; `cargo xtask playtest` on Act 1 and the bands in
   the PR.

## Acceptance criteria

- [ ] `a_thrown_flask_changes_the_tile_as_a_tile_cast_would`,
      `a_thrown_flask_marks_the_unit_on_the_tile`,
      `a_flask_of_a_units_own_element_leaves_no_mark`,
      `throwing_ends_the_units_action`, `a_flask_reaches_three_tiles`.
- [ ] `a_fire_flask_keeps_a_water_mark` (the unit holds the mark and
      stands in a forest, so the throw is allowed), `a_lightning_flask_shocks_wet_neighbors`,
      `a_fire_flask_sets_off_a_keg`, `a_throw_that_does_nothing_is_refused`,
      `an_ice_flask_roots_a_unit_marked_with_water`.
- [ ] The rewind list names a throw.
- [ ] `magic.md`, *Flasks*, and GDD Part 5 have the cases above.
- [ ] The shop sells each flask only from its chapter (a content test).
- [ ] A snapshot of the `Throw` line and of aiming one, and a
      `cargo shuyi frame-png` picture in the PR.
- [ ] The bots' Act 1 bands in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the throw's effect, range, exceptions and each case above.
- Snapshot / integration: the menu line and the aiming.
- Content: the shop's unlocks.
- Bots: Act 1's bands reported.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
