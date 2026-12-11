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
or carries it as its own; no damage, no hit roll, no counter. A flask is
a consumable in the battle pack, one use, 200 gold. The Preparations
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

## Nick input

None: the rules are decided (1442), their numbers are the agent's
starting rules. Verified by tests and `cargo shuyi frame-png` pictures
of aiming a throw. How the flasks play goes in the Completion notes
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
- The action menu's `Throw` line when the pack holds a flask, aiming
  with the cursor over the tiles in range, and the line showing what the
  tile becomes (as aiming a tile cast does, `TileView::becomes`).
- The basic shop's unlocks by chapter, as above.
- The bots: the player-side bots may throw a flask when it sets up a
  reaction their attack then uses (a starting heuristic, kept simple).

**Out (do not do):**
- Enemies throwing flasks (0501: enemies carry no consumables).
- The pictures of a flask in flight or the state it leaves (1440 picks
  the states' pictures; reuse them if 1440 is done, else the tile's
  state shows as 1091 left it).
- The innate elements and the new vows (1441); the battles' changes
  (1444).

## Implementation steps

Expected size (ADR-0092): about **350 production lines**: the effect and
action in `core` ~150, the menu and aiming ~120, the shop and data ~40,
the bots ~40. Comparable: `UseItem` and its target picking (0513), and
aiming a tile cast (0410). PR about 1,100 with tests and this file.

1. Read `magic.md` (*Element states on tiles*, *Who carries which
   element*), `weapons-and-items.md` (*Battle pack*), and the code named
   in Context.
2. The effect and the data; the content check refuses a flask of an
   unknown element.
3. The `Throw` action in `core`, through 1091's tile reaction and 1439's
   mark, as a `Command` with its `Event`s (ADR-0004).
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
- [ ] The shop sells each flask only from its chapter (a content test).
- [ ] A snapshot of the `Throw` line and of aiming one, and a
      `cargo shuyi frame-png` picture in the PR.
- [ ] The bots' Act 1 bands in the PR.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the throw's effect, range and exceptions.
- Snapshot / integration: the menu line and the aiming.
- Content: the shop's unlocks.
- Bots: Act 1's bands reported.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
