---
id: "1655"
title: "The rewind map shows tile states, goals and downed units, and dark floors never show unseen enemies"
type: bug
milestone: M3 Battle UI
model: sonnet-5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
blocks: ["1281"]
nick_input: none
completed:
---

# 1655 — The rewind map shows tile states, goals and downed units, and dark floors never show unseen enemies

## Context

Found by the full audit of 2026-12-22
([report](../../docs/research/2026-12-22-full-audit.md)).

**The rewind map is a second, poorer copy of the battle map.**
`RewindScreen::scene` (`crates/ui/src/screens/battle/rewind.rs`) lays only
the terrain, the kegs and the standing units. `BattleScreen::scene_of_size`,
`add_ranges` and `add_units` (`mod.rs`) also lay the tile states, the exit
and seize tiles, a lit keg's blast area, downed units, units' own-element
marks and the dark.

- *Seen on `test_elements`:* the battle shows a puddle and three oily tiles.
  Press Rewind: they are gone.
- *From the code:* on a Seize map the seize point's mark is missing on the
  rewind map. So is a downed unit (0319).

The player spends a limited charge by judging that picture.

**On a dark floor (1278) four things give hidden enemies away.** Players
meet dark floors first with 1281, so this goes before it.
[`delves.md`](../../docs/design/delves.md) (*The dark*): units in the dark
are hidden.

1. The rewind map is fully lit with every enemy on it, and opening it costs
   no charge. Its list also names what each hidden enemy did.
2. `apply_ai` hides an enemy's action only if its whole path is dark. If one
   tile is lit, the camera pans to the dark start tile and the cursor jumps
   there; `follow_ai_action` then follows it into the dark again.
3. `panel_view` checks no sight while an action or a fight plays, so the
   side panel prints the hidden walker's name, HP and stats.
4. Heal and burn numbers and tile flashes aren't filtered by sight, as
   `touches()` is.

And one thing is hidden that shouldn't be: `apply_ai` works out sight after
the command, so when an enemy fells the only unit that saw it, its walk
isn't shown, and with *Combat animations* off neither is the killer.

## Nick input

None. *The agent's starting rule*, since `delves.md` doesn't cover it: the
rewind list **leaves out** an enemy's action that the player saw nothing of
(steps below). Going back to an entry works as before. 1457 (a question for
Nick about unseen enemies) is still open: add this rule to its Context, so
that he can change it there.

## Scope

**In:**
- One function that lays a battle state's map, used by both screens.
- The four leaks and the lookout's killer.
- The rewind map keeps its choice of no cursor, path, flashes, danger zone
  or move ranges. Goal tiles and the blast area belong to the state, so they
  show: correct the doc comment of `RewindScreen::scene`.
- Every skin, the Playdate's too: they all paint the scene (ADR-0038).

**Out (do not do):**
- What happens when a move meets a hidden enemy (1457), lights (1445) and how
  the dark is drawn (1458).
- When an action's effects start (1651) and new damage numbers (1653). Either
  order works: whatever numbers exist go through step 5's filter.
- A fight with an attacker in the dark: it plays as today (1278).
- The title, its cinematic shots and the debug tools must look as before.
- *Optional, only if it stays small:* `BattleScreen::place`, the backdrop of
  a scene marked `@place battle`, already hides unseen units but has no kegs
  or tile states, and `Place` (`map_view/place.rs`) has no field for them. No
  shipped scene was found that shows it.

## Implementation steps

Expected size (ADR-0092): about 170 production lines, 300 of tests. Write
each failing test first.

1. **The base scene.** Add `state_scene` in `mod.rs`, from a `BattleState`,
   the origin and size, the map's look, the clock, the player's sight, the
   *Unseen enemies* option and the units as drawn (`Vec<UnitView>`). It lays
   the terrain, kegs, tile states, the Escape, Way Down or Seize tiles, the
   blast area, the units `dark::shown` allows, and `dark::lay`. Taking the
   units as an argument means no caller can forget the sight filter.
2. **The battle screen** starts from it in `scene_of_size` and adds the
   flashes, danger zone, ranges, motion, cursor and path. Its units stay the
   ones `add_all_units` works out. No existing snapshot may change: keep the
   goal tiles and blast under the danger zone, as now. `dark::lay` runs
   after the ranges today and would now run before them. The skins take the
   dark's layers off first, but the scene's text and `MapScene::tints` keep
   the order: put them back on top after the ranges (`scene::dark::take`,
   then push them).
3. **The rewind screen** starts from it too, with `player_sight(shown,
   None)` of the state shown, and with `shown.units()` and `shown.down()`,
   each with its own-element mark by the player's option.
4. **The rewind list.** In `RewindScreen::new`, on a dark map, skip an `Act`
   or `MoveAfter` of a unit not allied to the player when all of this holds:
   it stood out of sight before, no tile of its `UnitMoved` path was in
   sight, and its events hold no `CombatResolved`. `Entry::point` is the
   command's index, so the entries left still rewind to the right place.
5. **Enemy actions on a dark floor.**
   - Keep the sight from before a command until its action and fight have
     played, and let `BattleScreen::sight` return it joined with the sight
     now. That shows a lookout's killer. Use the same in `apply_ai`.
   - Cut the shown path to the part from its first to its last lit tile. The
     pan, the cursor and the walk use only that, and a dark tile between
     them moves neither camera nor cursor. A wholly dark path stays unshown.
   - In `panel_view`'s playing branch, take a unit only if
     `self.shows(u.faction, pos)`, as `looked_at` does.
   - Filter `view.popups` and the flashes by sight, as `touches()` does.
6. On a lit map nothing of step 5 may change a frame or cost a sight search
   (1620 removes the ones there are).
7. `cargo shuyi frame-png` pictures of `test_elements` before and after
   Rewind, shown with the PR and never committed (ADR-0146).

## Acceptance criteria

- [ ] On `test_elements` the rewind map shows the puddle and the oil.
- [ ] `scene_of_size` and `RewindScreen::scene` both start from the one
      function, and neither lays kegs, states, goals or the dark itself.
- [ ] On a dark floor the rewind map shows the same units and dark tiles as
      the battle map of that state, and its list names no unseen action.
- [ ] During an enemy's action the cursor and the panel never show a hidden
      enemy or its tile.
- [ ] An enemy that fells the only unit that saw it is shown walking up, and
      stays on the map until the fight ends.
- [ ] 1457 names the rewind list's starting rule.
- [ ] No GDD part changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Screen, `rewind_tests.rs`, reading the scene: for a state with a wet tile,
  a lit keg, an exit area and a downed unit, the rewind scene equals the
  battle's base scene of that state; the same with a seize point.
- Screen, `dark/tests.rs`, on its dark Quick Battle:
  - the rewind scene has the battle scene's units and `UNLIT` tiles;
  - a hidden enemy's wait has no entry, and picking the entry before it
    rewinds to the right command;
  - an enemy walking dark, lit, dark: at every frame the cursor is on a lit
    tile and the panel holds no hidden unit;
  - a heal and a tile change in the dark give no number and no flash;
  - a lone lookout felled by an enemy beside it: the action plays with the
    attacker in the scene, with combat animations on and off.
- `an_enemy_acting_in_the_dark_isnt_shown_one_in_sight_is` and every battle
  snapshot pass unchanged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
