---
id: "1654"
title: "Aiming a tile cast or a kick shows who it would hurt, the caster included: keg blast, blaze and shock"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
blocks: ["1444"]
nick_input: none
completed:
---

# 1654 — Aiming a tile cast or a kick shows who it would hurt, the caster included: keg blast, blaze and shock

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

*Seen on `test_kegs`:* with the mage at (4, 4), aim Fire at the keg on
(6, 4). *Expected:* a warning that it goes off now, for 10 to every unit in
its cross, her included. *Actual:* the panel and the line over the help bar
say `Plain → Oily ground`. Confirm costs her 10 of 16 HP. The rest is from
the code:

1. **The damage is worked out and thrown away.** `BattleState::preview_tiles`
   (`crates/core/src/battle/elements.rs`) applies the command to a copy and
   returns only the tiles that changed. Fire on oily ground (blaze, 5 each)
   and Lightning on water (shock) read just as harmless, and any element but
   Fire on a keg can show no line at all, though it lights the fuse.
2. **Kicking a keg previews nothing:** no line, no landing tile, no blast.
   `kick_end` and `blast_tiles` (`battle/kegs.rs`) have no caller outside
   `core`.
3. **The screen has its own copy of a rule.** `magic::changes`
   (`crates/ui/src/screens/battle/magic.rs`) decides whether a cast changes
   the terrain by the spell's own effect. It misses two cases of core's
   `plan_tile_cast`: a keg on the tile (Fire at a keg in a forest previews
   `Forest → Burning`), and the caster's own old tile, which it counts as
   taken (`(1 round)` is lost).
4. **The dry run plays Overwatch shots** at the caster's move with the
   battle's real rolls. If the shot would fell the caster, the preview is
   empty: it gives the luck away.

[`magic.md`](../../docs/design/magic.md) (*The forecast always shows it*)
asks for every reaction of an attack with its numbers, and for a tile cast
at least the state the tile gets. No shipped battle has a keg yet; 1444 may
place some, so this goes first.

## Nick input

None: no rule changes. *The agent's starting rules*, new on screen, so list
them in the Completion notes for him:

- The text names the event first, then each unit hurt as
  `Name HP 16 → 6`, friends and foes alike, the player's side first. The
  side panel has it all; the one-line message has the event, then the one
  unit or `N units hurt`.
- A blast is tinted with the lit keg's tint (`range::BLAST`); units a blaze
  or a shock would hurt get the attack tint on their tiles.
- A keg about to be kicked shows as a lit keg on the tile where it would
  stop, with its blast tinted. The line gives the enemy actions left and no
  damage, since units move before it goes off.

## Scope

**In:**
- One core preview for a tile cast and a kick; the UI's own rule goes.
- The text, tints and landing keg above, in the map scene (ADR-0038), so
  every map skin draws them, the Playdate's too.
- Words through text keys: `assets/lang/en/ui.ron` and the test pack
  `assets-test/lang/test/ui.ron`.

**Out (do not do):**
- Any number or rule; casts at units, which have the forecast (1626).
- Showing the damage once it happens (1653), the spells' own
  `terrain_effect` (1642), the burning preview over trees (1636), sounds.
- The bots' use of it (1638) needs the same core query: whichever is done
  second uses the first's.

**With 1642, either order:** if it is done, `magic::changes` is gone. Then
skip step 2 and keep its two tests, on 1642's lookup.

## Implementation steps

Expected size (ADR-0092): about 200 production lines, 300 of tests.

1. **Core.** Turn `preview_tiles` into a preview that returns, for an `Act`
   the rules accept: `tiles` as today; `hurt: Vec<(UnitId, StatValue)>`, the
   HP each unit loses in total by `ElementDamage`, `Pushed` and
   `CollisionDamage`; the kegs that blow, with their tiles (`KegBlew`); and
   the kegs lit, with their tile and fuse (`KegLit`). Read them from the
   events, not from HP before and after: a level-up may change HP. On the
   copy, first take off every stance that reacts with
   `StanceReaction::Overwatch`, so nothing rolls and the caster always
   arrives. The shock of a charged tile it walks onto does count. A keg
   already lit gives no `KegLit` when kicked: take its fuse from the copy.
2. **One rule.** Split the part of `plan_tile_cast` (`battle.rs`) that picks
   between the spell's own effect and a reaction into a public query, and
   use it in `CastTargeting::tile_changes` and `preview` in place of
   `magic::changes`. Delete `changes`.
3. **The cast.** `CastTargeting::after` becomes the whole preview, worked
   out when the target changes and never each frame, as now. Fill the panel
   and the message from it. A cast that hurts nobody and touches no keg
   reads exactly as today.
4. **The kick.** `KickTargeting` (`mode.rs`) keeps the same preview for the
   keg under the cursor, updated in `choose_kick` and `cycle_target`. Give
   `Mode::KickTarget` an arm in `message`, `panel_preview` and `add_ranges`
   (`mod.rs`). Draw the kicked keg only where it would land, by moving its
   prop in the scene (`map_view::scene::keg`), never in the state.
5. **The dark.** On a dark floor, leave out units the player can't see
   (`dark::shown`, with the caster at the end of its path). If a kicked
   keg's landing tile, or the next one past it, is out of sight, show no
   landing tile and no blast: where it stops would tell of a hidden unit.
6. **Room.** The panel wraps the preview and moves the rest down
   (`paint_panel_preview` in `glyph.rs`); the Playdate has the one line.
   Measure a blast on five units in both. If rows are lost, end the list
   with how many more units are hurt.
7. `cargo shuyi frame-png` pictures of Fire on a keg, Fire on oil and a
   kick, shown with the PR and never committed (ADR-0146). Check that the
   aimed keg is still visible under the oil it would leave.

## Acceptance criteria

- [ ] On `test_kegs`, aiming Fire from (4, 4) at (6, 4) says that the keg
      goes off, lists the mage with `HP 16 → 6` and tints the blast.
- [ ] Any other element on an unlit keg says that its fuse is lit, and for
      how many enemy actions.
- [ ] Picking a keg to kick shows where it stops and its blast; confirming
      puts it on that tile.
- [ ] Fire at a keg in a forest never previews `Burning` as a plain cast;
      Fire on the forest the caster just left keeps `(1 round)`.
- [ ] `magic::changes` is gone. No GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`core`): the preview of Fire on a keg, of a chain of two kegs, of a
  blaze, a shock and a Wind push into a wall, each with the caster among
  the units hurt; a unit that would fall loses its HP and no more; the
  preview with an Overwatch enemy in reach is the same for any seed.
- Property (`core`): for random legal tile casts and kicks with no
  Overwatch stance about, the preview's tiles, units hurt and kegs equal
  the applied command's.
- Screen, reading the view and the scene: the acceptance cases; Lightning on
  water naming a friend; a dark floor where a hidden enemy in the blast is
  not named and a kick into the dark marks nothing.
- Snapshot: the panel with a keg's preview, PC and Playdate.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
