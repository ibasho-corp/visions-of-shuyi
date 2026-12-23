---
id: "1642"
title: "Casting on a tile goes through the element table alone: the spells' own terrain_effect goes"
type: infra
milestone: M2 Core rules
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 1642 — Casting on a tile goes through the element table alone

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

Two mechanisms do one job. The older (0310) is a spell's own
`terrain_effect` (`TerrainEffect`, `EffectDuration` in
`crates/core/src/spell.rs`), carried out by `Step::Terrain` and
`cast_on_tile` in `crates/core/src/battle.rs`. The newer (1091) is the
reaction table, `assets/data/elements.ron`, carried out by `Step::React`
and `cast_reaction`. `plan_tile_cast` tries the older one first.

Only `fire`, `frost` and `cinder_oath` still carry the field, and the
table already has the same results:

- `(Fire, Terrain("forest"), [Ignite])`, with `burning` giving damage 5
  and `forest` leaving `burnt`;
- `(Ice, State("wet"), [Set("frozen"), Root])`: `water` and `sea` hold
  `wet`, and `ice` forms `over` them.

So the burn's damage is written three times and kept equal by hand. Read
side by side, the two paths leave the same map, `burning` list and
`states.under` on an empty forest, water or sea tile. They differ only in
events: the table's path adds `ElementReacted` and `TileStateChanged`.
Nobody has run that comparison yet; step 1 does.

1477 (flasks) and 1478 (lessons on reactions) build on tile casts. Either
order works: a flask has an element and no spell, so it calls
`BattleState::react`, which this ticket doesn't change.

## Nick input

None: no rule, number or picture changes.

## Scope

**In:**
- Core: remove `TerrainEffect`, `EffectDuration`,
  `SpellDef::terrain_effect`, `Step::Terrain` and `cast_on_tile`.
- Content (`crates/content/src/spell.rs`): remove `RawTerrainEffect`,
  `RawLasts`, `resolve_effect` and the field, and the terrain-table
  parameter of `load` and `from_source` if nothing else there uses it.
- One core lookup of what an element turns terrain into, used by the
  battle screen for the preview on every target tile, for `(1 round)` and
  for the spell list's line.
- The field and its format comment out of both `spells.ron` files
  (`assets/data/` and `assets-private/content/data/`), in one change: the
  loader refuses unknown fields. The private file follows the
  `content-change` skill (a private pull request and its pin file).
- `docs/design/magic.md`: the `terrain_effect` row of the spell fields
  goes, and *Terrain magic* says that its results are rows of
  `elements.ron`.

**Out (do not do):**
- Any change to a number, or to which tiles can be cast on.
- New words in the spell list for Water, Lightning, Wind and Oil, or an
  all-tiles preview of element states: that is new player-facing design.
  The tile under the cursor already previews every reaction (1440).
- Who a tile cast would hurt (1654), the look of the burning preview over
  trees (1636), the bots' use of tile casts (1638), splitting `battle.rs`
  (1646). Either order works with each.

## Implementation steps

Expected size (ADR-0092): 130–180 net production lines and about 100 test
lines go; the new lookup is about 20 lines. The PR is about 900 changed
lines.

1. **Compare first.** In `crates/core/src/battle/tests/elements.rs` (its
   rules are `elements.ron`'s), add a test that casts Fire on an empty
   forest and Frost on empty water and empty sea, and checks the terrain,
   `burning()`, `map().states`, the spell's uses, and the state after the
   burn-out. Write it so that it passes on today's code, then keep it
   unchanged through the removal.
2. **The lookup**, on `ElementRules` (`crates/core/src/element.rs`), for
   example `terrain_changes(element) -> Vec<(TerrainId, TerrainId)>`:
   - a row on `Terrain(t)` with `Ignite` gives `(t, burning.terrain)`;
   - a row on `State(s)` with `Set(n)` gives `(from, to)` for each terrain
     `to` that holds `n`, for each `from` of its `over` whose own state is
     `s`, unless `from` has a `Terrain` row of its own. Keep `over`'s
     order, so the line lists water before sea, as now.
   Ice melting back into water isn't in it: today only the cursor's tile
   shows that.
3. **Core.** `plan_tile_cast` keeps the element check, the range and
   off-map checks and the keg and reaction branch, with the same errors
   for an occupied tile and a wrong tile. Rename
   `CommandError::NoTerrainEffect` (and its message) to say that the
   spell's element doesn't react with tiles. `legal.rs`'s `cast_at` and
   the doc comments follow.
4. **UI** (`crates/ui/src/screens/battle/magic.rs`): `cast_targets`,
   `changes`, `tile_changes`, `preview` and the spell list's description
   read the lookup. `(1 round)` shows when the new terrain is the burning
   one. Keep the rule that only an empty tile with no stored state counts.
5. **Data and docs**, as in Scope.
6. **Tests.** Most of core's battle tests run with an empty
   `ElementRules`, so their Fire and Frost need the rules: give
   `battle/tests/terrain.rs` and `tests/it/replay.rs` a small element
   table (`element::tests::test_rules` is the full one). Don't put it in
   the shared `setup`: other tests rely on no reactions.
   `a_cast_at_a_unit_never_changes_terrain` describes the rule before 1091
   (`magic.md`, *Since 0085*) and passes only without the table: delete it
   if `fire_at_a_unit_in_a_forest_sets_it_burning` covers the case. Event
   lists gain the two events. Content's `terrain_effects` test goes.
   In the UI's `magic_tests.rs`,
   `an_element_that_reacts_aims_at_tiles_without_a_terrain_effect` has
   nothing left to compare and goes, and
   `only_an_empty_bare_forest_shows_fires_change` keeps its cases on the
   lookup.

## Acceptance criteria

- [ ] `grep -rnE --include=*.rs --include=*.ron --include=*.md "TerrainEffect|EffectDuration|terrain_effect" crates assets assets-private/content docs/design`
      finds nothing but the content test that the old field is refused
      (the proptest regression files' comments may keep the names).
- [ ] The test of step 1 passed before the removal and passes after it,
      unchanged.
- [ ] Recorded battles replay to the same state hashes, with no record
      made again.
- [ ] `a_tile_shows_what_it_becomes_and_is_picked_on_the_map` and the
      spell list's snapshot pass with no snapshot change.
- [ ] A test holds the lookup to the real tables: Fire gives forest →
      burning, Ice gives water and sea → ice, every other element nothing.
- [ ] No GDD part changes: the rules are the same (AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass, with the private content
      checked out.

## Tests required

- Unit (core): the three casts above; the lookup; the renamed error.
- Integration: the replay tests; the battle screen's cast tests.
- Content: both `spells.ron` files load; one with `terrain_effect` is
  refused as an unknown field.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
