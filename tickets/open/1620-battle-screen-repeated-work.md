---
id: "1620"
title: "The battle screen stops repeating path searches and building what is hidden"
type: infra
milestone: M3 Battle UI
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
blocks: ["1057"]
nick_input: none
completed:
---

# 1620 — The battle screen stops repeating path searches and building what is hidden

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)), by reading the
code; the instruction counts below are estimates from ticket 1247's
measure of about 39,000 per path search (a mounted unit).

1247, 1251 and 1259 removed the searches of the unit menu and the threat
arrows. These repeats are left, in `crates/ui/src/screens/battle/`:

- **Pointing a selected unit at another unit.** `Mode::cursor_moved`
  (`mode.rs`) calls `attack_tile`, then `heal_tile`, for any unit under
  the cursor, allies too. `aim_tile` (`attack.rs`) tests every tile the
  unit can stop on, and each test (`can_hit`, or `can_heal` in
  `magic.rs`) runs a full path search, though `Selection::reach` already
  holds that search. That is about 20 to 80 searches for one cursor step,
  up to about 3 M instructions for a mounted unit. The Playdate's whole
  frame budget is 2 M.
- **The weapon-swap lesson.** `swaps` (`doable.rs`) runs one search per
  unit left, per tile, per unit on the map, own side included: hundreds,
  and up to about 2,500 in the worst case, in one frame. It needs that
  lesson open and no unit left that can swap, so it is a rare hitch in a
  new player's first battle. The art and tile-spell checks beside it
  search once per tile.
- **An aimed heal** plans its move again twice a frame
  (`CastTargeting::heal`).
- **A full-screen fight** covers the map and the side panel
  (`STAGE` in `stage/glyph.rs`), yet `glyph::paint` paints both under it
  and `BattleScreen::view` builds them. A fight frame measured about
  1.6 ms on the PC, an idle map frame 1.4 ms, and the Options screen
  0.2 ms; without the hidden part a fight frame should be about 3 to 5
  times cheaper (an estimate). The Playdate's `paint` already skips it.
- **Copies.** `shown_units` (`mod.rs`) deep-copies every unit, twice a
  frame, during every enemy action and fight. The view copies the
  terrain grid each frame.
- **What the Playdate never paints** (`map`, `drifts`, `touches`,
  `reactions`, `critters`) is built there all the same.
- **Sight** is worked out twice a frame even on a lit map, where
  everything is visible.

1057 (the Playdate's battle frame) measures on Nick's device; this ticket
goes first so that his one run measures what is really left.

## Nick input

None. Nothing the player sees changes.

## Scope

**In:** the seven repeats above, plus three one-liners in the same code:
`help_of_screen` checking the aimed weapons with a search each time the
help line is built, `open_menu` listing a caster's spells twice, and
`accepted` (`skills.rs`) cloning the whole battle to ask what
`BattleState::check` answers.

**Out (do not do):**
- Any change of a picture, a rule, a text or a snapshot.
- The enemy AI's thinking (1051), the Playdate's one-bit drawing (1248)
  and its fight at 30 frames a second (1078).
- `magic::changes` and the tile-cast rules (1642), merging the target
  pickers, splitting `mod.rs` and `mode.rs` (1399).
- How dark floors are lit or drawn (1458).

**Either order:** 1419 swaps the game's `Reach` for the engine's: if it is
done, step 1 takes that type. 1622 makes the bench draw the picture look:
compare before and after on the same bench.

## Implementation steps

Expected size: about 250 production lines changed and 300 of tests, in
separate commits in this order. Read the bench's `battle-*` rows from the
last `main` run first.

1. **Core** (`crates/core/src/battle.rs`): `plan_move_in(&self, reach:
   &Reach, id, dest) -> Result<PlannedMove, CommandError>`, with the
   checks and errors of `plan_move`, which now calls it. Its doc says the
   reach must be of that unit in this state.
2. **Aiming.** `AttackFrom` (`attack.rs`) gets a constructor from a
   `Selection` and a tile that uses `sel.reach`. `Selection::attacks`
   (`mount.rs`; a change of mount keeps its own planned move),
   `aimed_options`, `can_hit`, `can_heal` (through `AttackFrom::check`),
   the help line and `heal_choices` use it. In `aim_tile`'s callers, drop
   a tile farther from the target than the unit's longest reach
   (`AttackFrom`'s `reach`: the core's `attack_reach` counts heal spells
   too; work it out once, not per tile) before anything else. The tile chosen stays the same: the path's end, else
   lowest cost, then path length, then `(y, x)`.
3. **An aimed heal's gain** is worked out in `CastTargeting::new` and
   `cycle`, as `after` is, and only read by the view.
4. **Lessons** (`doable.rs`): in `swaps`, `has_art`, `attacks_with_art`
   and `aims_tile`, one `AttackFrom` per tile from the selection's reach.
   `swaps` skips a unit with fewer than two usable weapons and attack
   spells, and looks only at hostile units in `AttackFrom::units(true)`.
   `open_menu` lists the spells once and hands them to `MenuEntry::enabled`,
   as it does the arts.
5. **The hidden map.** In `glyph::paint`, with `view.stage` set, skip
   everything between the clear and the stage (the map, the menu beside its
   tile, the pop-ups, the fight box, the EXP pages, the forecast, the side
   panel): `STAGE` covers all of it, and its `fill_rect` already removes
   the sprites under it. Keep the clear, the stage and all that is painted
   after it. In
   `BattleScreen::view`, leave `panel`, `map`, `drifts`, `touches`,
   `reactions` and `critters` empty then. Keep `scene`: the lesson box is
   placed by it and tests read it.
6. **No copies.** `shown_units` yields a small borrowed value (`&Unit`,
   and the position, HP, acted flag, mark and fade that differ), and the
   overrides go on the `UnitView`. `panel_view` looks up only the unit on
   the cursor's tile and copies that one at most.
7. **What a skin paints.** On the Playdate's skin set, leave the five
   fields it never reads empty, as the help bar already is. For the PC,
   the screen keeps the grid in an `Rc` renewed where the guide's
   `Doable` is (after each command and rewind), and the view shares it.
   The rewind screen (`rewind.rs`) builds a `map` too.
8. **Sight** once in `scene_of_size`, `None` on a lit map, passed to
   `dark::lay` and `add_units` (`critters.rs` and `touches.rs` already use
   `is_dark().then(..)`).
9. **The bench.** From the PR's `bench` job, take each `playdate/...` key
   now under its budget out of `KNOWN_OVER` (`.github/workflows/ci.yml`, or
   `bench/known-over.txt` once 0185 made it) and update
   `docs/targets.md`.

## Acceptance criteria

- [ ] `Mode::cursor_moved` onto an enemy in reach, an enemy out of reach,
      an ally and the unit's own tile runs **0** path searches, for a
      fighter and for a healer; so does a frame with a heal aimed.
- [ ] A lesson question runs at most one search per unit left, also when
      the answer is no.
- [ ] Opening the unit menu runs 0 searches for the archer of
      `opening_the_unit_menu_searches_the_move_once` (1 today) and for a
      mage.
- [ ] Every frame of a whole fight is the same picture as before step 5,
      its first and last frames and a banner, tip or question over it
      included.
- [ ] No snapshot, play record or bot result changes.
- [ ] The PR body has the bench's `battle-idle`, `battle-cursor-sweep`,
      `battle-enemy-turn` and `battle-attack` rows before and after, on
      every target; none is higher, `battle-enemy-turn` and
      `battle-attack` are lower, and `docs/targets.md` has the new
      numbers. No device is needed.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Property (core): `plan_move_in` answers as `plan_move` does for random
  maps, units and tiles, errors too.
- Unit: the search counts above, with `trpg_core::movement::searches()`;
  `aim_tile`'s answer against today's rule over every target of a battle.
- Integration: a Harness test that plays a fight and compares each
  frame's buffer with the old paint order, kept as a test-only function.
  The fight's view no longer holds the map and the panel, so the old
  order needs a view built with them (a test-only switch in the builder).
- Unit: the Playdate's view leaves its five fields empty; a lit map asks
  for no sight; the existing dark-floor tests pass unchanged.
- Bench: `battle-cursor-sweep` keeps its route (its numbers are compared
  over time); add a scenario that selects the rider and steps onto an
  enemy and an ally, with its row in `docs/targets.md`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
