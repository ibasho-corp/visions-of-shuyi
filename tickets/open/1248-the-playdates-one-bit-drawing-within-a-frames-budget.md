---
id: "1248"
title: "The Playdate's frames that stay over budget: the enemy's choice, the danger zone and a portrait's first frame"
type: infra
milestone: Later
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: ["1622"]
nick_input: none
completed:
---

# 1248 — The Playdate's frames that stay over budget

## Context

`cargo shuyi bench` (ticket 1244, `docs/targets.md`) counts each frame's
instructions on every target. The Playdate's budget is 2 million a frame
(provisional, the engine profile's). A count of x86-64 instructions is a
proxy for the device's (engine ADR-0081); engine tickets 3011 and 3013
measure the device and may set another budget, but a budget only moves with
a device measurement.

Amended 2026-12-22 (full audit): this ticket was about one-bit drawing
taking half the budget on every frame. Most of that is the bench redrawing
the whole screen for each frame, which the device doesn't do: it draws only
the parts that changed (`onebit::render_changed`, ADR-0077), and nothing on a
frame that didn't change ([report](../../docs/research/2026-12-22-full-audit.md)).
1622 makes the bench do the same, so this ticket starts from its numbers.
As history, the first run (PR #558) had 4.53 M for the enemy turn, 4.74 M for
the portrait and 3.11 M for the cursor sweep.

CI's costliest frames on `main` (run 50699918159, 2026-12-21), **before 1622**, the whole screen
redrawn each frame. Step 1 replaces the last column:

| Scenario | Costliest frame | What is on top of the drawing | After 1622 |
| --- | ---: | --- | ---: |
| battle-enemy-turn | 5.14 M | the enemy's choice (`ai::Planner::decide`), about 3.3 M: 1051's | |
| battle-danger-zone | 3.33 M | showing the danger zone, about 1.5 M over an idle frame | |
| battle-attack | 2.84 M | the unit menu and the attack's first move | |
| dialogue-portrait | 2.55 M | the first frame that shows a portrait (`onebit::Columns::bits`) | |
| battle-cursor-sweep | 2.05 M | 1472's | |
| battle-idle | 1.84 M | (within) | |

**The portrait.** 1761, which comes first too (its `blocks`), makes the
bench's stand-in portraits the size of the real ones. That may bring
`dialogue-portrait` under by itself.

**The danger zone.** `danger_tiles` (`crates/ui/src/screens/battle/threat.rs`)
searches every enemy's moves on each showing, and again after every command
while the zone is shown. `ThreatDisplay` already keeps the same searches for
the threat arrows (`ThreatAreas`, 1259), and `threat_of`
(`battle/mode.rs`) searches one enemy once more on Confirm. 1259 didn't
share them because the zone then counted enemies that never move
differently; 0450 ended that, so on a lit map the zone is exactly the union
of the kept areas. The searches are at most about 0.9 M of the 1.5 M.

**The colour targets do the same work.** On desktop and web the enemy turn's
costliest frame is 5,135,971 instructions, nearly the Playdate's 5,142,103,
and the danger zone's is 3,969,149. Both are far under those targets' budget
of 20 million. The 3.3 M for the enemy's choice is the frame less an idle
one, not a profile: frame 63's dump wasn't opened.

**Heap is nearly full too.** The Playdate's peak heap is 9.6 MB of 10 in every
battle scenario (1300 lowers it), so a fix that keeps areas, pictures or
columns reports its heap as well.

**The search itself.** One enemy's threat area was measured at about 67,000
instructions (1259's bench, before 1180 and engine#2183 made the strike area
cheaper; measure again). Suspects read in the code, not profiled:

- `search` (`crates/core/src/movement.rs`) builds the occupied, closed and
  stopping sets from all units again for each enemy, though they are nearly
  the same for a whole side.
- Each step's cost (`BattleMap::move_cost`, then `element.rs`) looks in two
  or three `BTreeMap`s, one keyed by a string.
- The engine's search fills whole-map grids each time (engine 2198 and
  2199, both open).
- `threat_ranges` builds its lists again for each enemy, through the class,
  skill, item and art tables.

## Nick input

None.

## Scope

**In:**
- The table above filled in from the first bench run after 1622 and 1761, and in
  `docs/targets.md` (*Over budget*).
- **The danger zone from the kept areas** (small, needs no profile): on a lit
  map, `toggle_danger`, `battle_changed` and Confirm on an enemy read
  `ThreatAreas`, made once for the battle as it stands and kept. A showing
  after the first is then a union of tile sets. A dark floor keeps its own
  path (`danger_tiles` counts only the units the player sees there).
- **The search's cost:** only what the Callgrind dumps show is large, once
  1051 is done (it changes how many searches there are). A ticket of its
  own if it is big.
- **The portrait's first frame** and **`battle-attack`:** if still over, read
  their dumps and name what is slow, here or in a ticket each.
- `KNOWN_OVER` (`.github/workflows/ci.yml`; `bench/known-over.txt` once 0185
  is done) loses each scenario that comes under. The comments beside it in
  `ci.yml`, and the *Over budget* list in `docs/targets.md`, say what is
  still over and which ticket owns it.

**Out (do not do):**
- Raising the budget (only a device measurement changes one).
- The enemy's choice (1051), the cursor sweep (1472), and where the device's
  own frame time goes (1057).
- The one-bit renderer, unless 1622's numbers still show drawing as the
  largest part of an over-budget frame: then run the `engine-friction` skill
  on that finding, and any engine change needs Nick's OK first
  (`engine-change`).
- Keeping the areas of enemies a command didn't affect from one command to
  the next (a follow-up if the numbers ask for it).
- Moving the search or the threat types onto the engine (1419, 1420).

## Implementation steps

Expected size: about 60 production lines and 100 of tests for the danger
zone; the rest depends on the profile.

1. Fill in the table from the latest `bench` run on `main` (one after the
   pin move of 2026-12-24, whose engine #1059 cuts the sprites under a
   `fill_rect` in place and #1055 copies a frame into kept memory, so the
   numbers above are older than both), and read the
   Callgrind dumps of its `bench-report` artifact for each scenario still
   over (`runs/<scenario>-playdate/callgrind.out.<frame + 1>`).
2. **The danger zone.** Beside `ThreatAreas` in `movement.rs` add two
   game-side helpers over the kept areas: their union, and one enemy's area.
   In `ThreatDisplay` make the areas in one place, only when first asked for,
   and let the zone, the arrows and Confirm on an enemy read them.
   `battle_changed` drops them before it works the zone out again.
   Confirm's search is in `mode.rs` (`threat_of`, called by the mode's step),
   which sees only the battle's state: pass it the kept areas, or a closure
   that reads them. The areas hold only units hostile to the player; for any
   other unit (an ally) keep `threat_of`'s own search. If 1420
   is done, the areas are the engine's type: 1420 and this ticket keep the
   helpers in the game, whose closures do each search and give the ranges,
   so nothing new is asked of engine#2152.
3. The first showing with no areas kept still pays every search, so
   `battle-danger-zone`'s costliest frame may not move. Don't take it out of
   `KNOWN_OVER` unless the bench says so.
4. **The search**, after 1051: write each function's share in the completion
   notes, then fix only the large ones. Likely cheap: the side's sets built
   once and passed in, with the mover left out by a check; a terrain's own
   extra step cost worked out when the table loads.
5. Run the bench again and record the numbers in `docs/targets.md`.

## Acceptance criteria

- [ ] The numbers in this ticket and in `docs/targets.md` are from a bench
      run after 1622 and 1761, and *Over budget* no longer blames the one-bit drawing
      for work the device doesn't do.
- [ ] On a lit map, showing, hiding and showing the danger zone, then
      Confirm on an enemy, searches each enemy once (a test with the
      `search-count` feature).
- [ ] Every Playdate scenario's costliest frame is under 2,000,000
      instructions, or each one over has a ticket naming what is slow.
- [ ] The PR gives the Playdate's peak heap before and after, under 10 MB in
      every scenario.
- [ ] This changes no game system, so the GDD stays as it is.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: over the existing property test's random battles, the union of the
  kept areas equals `danger_zone`, and one enemy's area equals
  `threat_tiles`; on a dark floor the zone still counts only the units the
  player sees; after a command the zone is the new battle's.
- Unit: the search count above.
- CI: the `bench` job's table.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations,
follow-up tickets created, notes for Nick.)*
