---
id: "1723"
title: "Battle readouts: the tile's element state, a unit's mark, each spell's numbers, and the rewind list's counterattacks"
type: feature
milestone: Post–Chapter 1
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: []
blocks: ["1064"] # elements start in Chapter 1, and today the panel calls an oil slick "Plain"
nick_input: none
completed:
---

# 1723 — Battle readouts: the tile's element state, a unit's mark, each spell's numbers, and the rewind list's counterattacks

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)). Five readouts
leave out something the rules already know. No rule changes here.

1. **Tile state.** In `test_elements`, with the cursor on the oil slick, the
   side panel reads `Plain  DEF +0  AVO +0` (seen in a `frame-png` picture).
   `panel::view` (`crates/ui/src/screens/battle/panel.rs`) builds
   `TerrainView` from the terrain only. Nothing in words says that oil costs
   1 more to enter, that a charged tile shocks for 3, or that steam stops
   attacks from 2 tiles or more.
2. **Mark.** Neither the side panel nor unit info shows the element a unit is
   marked with; only a small rune on the map does.
3. **Spells.** Unit info gives each weapon a numbers row, but
   `InfoSpellView` holds only name and uses. An enemy caster's range and
   element can't be read anywhere.
4. **Rewind.** `combat_summary` (`rewind.rs`) counts only the attacker's
   strikes. A counter's damage, or an attacker felled by it, isn't written. And
   every enemy that stood still gets its own `waited` line: 11 of 17 lines
   after Chapter 1's first turn, by the audit's count.
5. **HP gauge.** Its picture is 26 pixels tall, its text row 16, and it is
   centered on that row (`dest` in `crates/ui/src/frames/gauge.rs`), so its caps cover
   letters above and below: the `Element` line in the side panel, `HP` and
   `Hit` in the forecast.

Two forecast lines are also short of `magic.md`, *The forecast always shows
it*: `{tile} steams` doesn't say that shots are then blocked, and Wind's
`pushed on, 5 if blocked` leaves the player to work out whether it is.

Rules: `docs/design/magic.md` (*Element states on tiles*, *An element left on
a unit*); numbers: `assets/data/elements.ron`. Built on 1440, 1441, 1382, 0307.

## Nick input

`None.` Nothing changes in the rules. The wording, the row order and the
folding of waits are the agent's starting rules: list them under
`### For the Act 1 playtest (1064)` in the Completion notes.

## Scope

**In:**
- The five readouts above, and the two forecast lines, plus Shove's preview.
- Every skin that paints them: `battle/glyph*` (the picture look uses it too)
  and `battle/playdate*`. On the Playdate, add what fits its lines and say
  in the Completion notes what didn't. Its corner window for a unit stays
  name and HP (Nick, `look-and-feel.md`, *Side panel*), so the mark shows
  only on its unit info.
- The gauge's other users: unit info, the fight box and the fight's stage.
  Check each; fix the ones that overlap.
- GDD part 8 (*The side panel*, *The attack forecast*, *Unit info*, *Rewind,
  banners, results and Game Over*) and part 3 (*The forecast and the side
  panel*), and `docs/design/look-and-feel.md` (*Side panel*, *Attack
  forecast*).

**Out (do not do):**
- Reasons in the forecast, and what the panel shows while a unit moves (1724).
- Who a tile cast or a kicked keg hurts, and their tints (1654).
- Reaction damage in the forecast's HP (1682); area arts' reactions (1626).
- The rewind map's camera (1684).
- Any new mark or arrow on the map. Any change to what steam does.
- The gauge's look, which Nick chose (1379). The title, its cinematic shots
  and the debug tools draw none of these windows.

Either order works with 1444 (elements in Act 1's battles) and 1478 (Vix's
element lessons), but this is best first: the lesson can then say to point
at the ground.

## Implementation steps

Expected size: about 90 production lines in `core`, 230 in `ui`, 450 of
tests. If it passes 2,000 changed lines, split off steps 5 and 6.

1. **Tile state.** In `core`, add a read-only query beside
   `BattleState::tile_state` (`battle/elements.rs`) giving the tile's
   *stored* state, its `rounds_left` and its `StateDef`. Water, sea and ice
   hold a state through their terrain and already say so by name: no row.
   `TerrainView` gets a row `Oily ground · 2 rounds` (the
   `battle.state.*_name` keys exist); a state that lasts for good
   (`rounds_left` is `None`, as every state a battle file starts with) shows
   its name alone. Then one effect row built from `StateDef`, never written
   per state: `move_cost` → `Costs 1 more to enter`, `shock` → `3 damage to
   who stops here`, `blocks_range` → `No attacks at 2+ tiles`; none of these
   → no effect row. A burning tile is a terrain already named `Burning`, and
   stores a state only when Oil made it burn longer: give it no name row, and
   the effect row `5 damage as it burns out` from its entry in
   `BattleState::burning()`. Each row must fit the panel's 26 cells
   (`TEXT_W`). In `paint_panel`, only two rows are free between the bonuses
   and the unit (one when the terrain heals): move the unit block down (`dy`)
   by what the new rows need, keeping one blank row.
2. **Mark.** `PanelUnitView` gets a line `Marked: Oil, Mov −1` under the side
   line (the stats move down a row when it shows), with the element's rune
   (`paint_element_mark`). Read it with `BattleState::mark_on(unit, unit.pos)`,
   **not** `unit.mark`: a unit on wet ground counts as marked with Water, and
   the forecast says so. In unit info put the same fact first in the Effects
   list, because `EFFECT_MAX` shows only two; its last line says how long
   (`Mark::phases_left`, or `while on wet ground`).
3. **Spells.** `InfoSpellView` gets `numbers`, `element` and whether it
   allows no counter: `Mt 9  Hit 80  Crit 0  Rng 1`, `HP +10  Rng 1` for a
   heal, then `no counter`. Build it as `weapons()` builds its row, from
   `SpellDef`. Two rows a spell up to 5 spells; with more, one row each as
   today, so none is dropped (`SPELL_ROWS`).
4. **Rewind.** In `combat_summary`, sum the `Side::Defender` strikes that hit
   and didn't heal: `(hit, 11 dmg; took 6)`, and `fell` when
   `outcome.attacker_hp` is 0. In `RewindScreen::new`, fold a run of
   consecutive `Wait`s of one non-player phase that didn't move (`dest` is the
   unit's tile in `before`, `mount` is `None`) into one entry, `11 enemies
   waited` (`beasts` in the Beast Phase, `units` in the other sides' phase),
   whose `point` and `before` are the first one's. The player's waits stay as
   lines, and so does a wait after a move. A run of one keeps today's line.
5. **Gauge.** Give the gauge room instead of shrinking it: when the picture is
   drawn (`frames::gauge::gauge(ctx)` is `Some`), pass `hp_gauge` and
   `hp_change` a rect two rows high (32 pixels, and `dest` centers the 26 in
   it) and move everything below down one, in the forecast and the side panel
   alike. Freeing only the row under it isn't enough: it also reaches 5 pixels
   into the row above. The glyph look's one-row bar stays as it is.
6. **Forecast words.** After `{tile} steams`, add a part `no shots in or out`
   when the new state has `blocks_range`. For Wind, work out the push in `core`
   with `push_step`, the function `react_effect` uses, and carry the result in
   `TileReactionPreview`: `pushed 1 tile` or `blocked: 5 damage`.
   `preview_tile_reaction` doesn't know where the striker stands: pass it that
   tile (`planned.dest`, or the target's tile for a counter), take the
   direction from `onward`, and don't count the attacker on the tile it left
   but on `dest`. `Shove`'s preview line (`skills.rs`) gets the same words from
   `plan_push`. Each part must fit the forecast's 26 cells with its `· `.
7. All words go in `assets/lang/en/ui.ron`, all numbers come from the rules.
8. `cargo shuyi frame-png` pictures of each window before and after, in the
   private repository's `pictures/` (ADR-0146).

## Acceptance criteria

- [ ] In `test_elements`, the cursor on the oil slick shows its name and that
      it costs 1 more to enter (no rounds: a starting state lasts for good);
      a tile made oily in play also shows its rounds left.
- [ ] A unit marked with Oil, and an unmarked unit on wet ground, both show
      their mark in the side panel and unit info.
- [ ] Unit info of an enemy mage shows each spell's might, hit, range and
      element.
- [ ] An attack answered by a counter names the damage taken; 11 enemies that
      stood still make one line, and rewinding to it restores the state
      before the first of them.
- [ ] No gauge sprite meets a text cell in the side panel, the forecast, unit
      info, the fight box or the stage.
- [ ] The forecast says steam blocks shots, and whether a push is blocked.
- [ ] The GDD's parts 3 and 8 are updated (`assets-private/gdd/`, AGENTS.md rule 11).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the panel view for each of the six states and for a tile without one;
  a state with rounds and one for good; a burning tile;
  the mark from a hit and from wet ground; an attack spell, a heal and a
  no-counter spell; a counter that hits, and one that fells the attacker.
- Unit: folding stops at a player's wait, at a wait after a move and at a
  phase's end.
- Property: when the strike hits and its target lives, the push the preview
  gives equals the push and damage events of the same command.
- Painted frame: in the picture look, each window above has no gauge sprite's
  rectangle over a cell holding a character.
- Snapshot: the panel with a state and a mark; a mage's unit info.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
